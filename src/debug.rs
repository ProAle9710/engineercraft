use crate::runner;
use regex::Regex;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

pub enum Cmd {
    Step,
    Stop,
}

pub enum Event {
    Paused {
        line: usize,
        exec_line: Option<usize>,
        locals: Vec<(String, String)>,
    },
    Ended {
        output: String,
    },
    Failed {
        message: String,
    },
}

pub fn start(
    source: String,
    prefix_newlines: usize,
    lang: crate::codelang::CodeLang,
    cmd_rx: Receiver<Cmd>,
    ev_tx: Sender<Event>,
) {
    thread::spawn(move || {
        let result = match lang {
            crate::codelang::CodeLang::Python => {
                session_python(&source, prefix_newlines, &cmd_rx, &ev_tx)
            }
            crate::codelang::CodeLang::CSharp => {
                let src = crate::transpile::cs_to_java(&source);
                session(&src, prefix_newlines, &cmd_rx, &ev_tx)
            }
            crate::codelang::CodeLang::Java => session(&source, prefix_newlines, &cmd_rx, &ev_tx),
        };
        if let Err(message) = result {
            let _ = ev_tx.send(Event::Failed { message });
        }
    });
}

fn session(
    source: &str,
    prefix_newlines: usize,
    cmd_rx: &Receiver<Cmd>,
    ev_tx: &Sender<Event>,
) -> Result<(), String> {
    let work = prepare(source)?;
    let dir = work.path.clone();
    let mut dbg = spawn_debuggee(&dir)?;
    let port = match wait_port(&dbg.port_rx, Duration::from_secs(8)) {
        Ok(p) => p,
        Err(e) => {
            let _ = dbg.java.kill();
            return Err(e);
        }
    };

    let bridge_dir = prepare_bridge()?;
    let mut bridge = spawn_bridge(&bridge_dir, port)?;
    let out_rx = bridge.out_rx;
    let mut stdin = bridge.stdin;

    let first = read_block(&out_rx, Duration::from_secs(20))?;
    if first.iter().any(|l| l == "EXITED") {
        let _ = ev_tx.send(Event::Ended {
            output: drain_program(&dbg.prog_rx),
        });
        shutdown(&mut stdin, &mut bridge.child, &mut dbg.java);
        return Ok(());
    }
    if let Some(err) = first.iter().find(|l| l.starts_with("ERR ")) {
        shutdown(&mut stdin, &mut bridge.child, &mut dbg.java);
        return Err(err.trim_start_matches("ERR ").to_string());
    }

    let (full, locals) = parse_block(&first);
    let mut prev_full = Some(full);
    send_pause(full, locals, prefix_newlines, None, ev_tx);

    loop {
        match cmd_rx.recv_timeout(Duration::from_millis(150)) {
            Ok(Cmd::Stop) => {
                shutdown(&mut stdin, &mut bridge.child, &mut dbg.java);
                return Ok(());
            }
            Ok(Cmd::Step) => {
                if let Err(e) = send(&mut stdin, "step") {
                    let mut extra = String::new();
                    while let Ok(c) = out_rx.recv_timeout(Duration::from_millis(60)) {
                        extra.push_str(&c);
                    }
                    eprintln!("[dbg] send fallo: {e} | cola: {extra}");
                    let _ = ev_tx.send(Event::Ended {
                        output: drain_program(&dbg.prog_rx),
                    });
                    shutdown(&mut stdin, &mut bridge.child, &mut dbg.java);
                    return Ok(());
                }
                let block = read_block(&out_rx, Duration::from_secs(8))?;
                if block.iter().any(|l| l == "EXITED") {
                    let _ = ev_tx.send(Event::Ended {
                        output: drain_program(&dbg.prog_rx),
                    });
                    shutdown(&mut stdin, &mut bridge.child, &mut dbg.java);
                    return Ok(());
                }
                if let Some(err) = block.iter().find(|l| l.starts_with("ERR ")) {
                    shutdown(&mut stdin, &mut bridge.child, &mut dbg.java);
                    return Err(err.trim_start_matches("ERR ").to_string());
                }
                let (full, locals) = parse_block(&block);
                send_pause(full, locals, prefix_newlines, prev_full, ev_tx);
                prev_full = Some(full);
            }
            Err(RecvTimeoutError::Timeout) => {
                if let Ok(Some(_status)) = dbg.java.try_wait() {
                    let _ = ev_tx.send(Event::Ended {
                        output: drain_program(&dbg.prog_rx),
                    });
                    let _ = bridge.child.kill();
                    return Ok(());
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                shutdown(&mut stdin, &mut bridge.child, &mut dbg.java);
                return Ok(());
            }
        }
    }
}

fn prepare_bridge() -> Result<PathBuf, String> {
    let cache = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("engineercraft")
        .join("dbgc");
    std::fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
    let src_path = cache.join("DebugBridge.java");
    let stamp = cache.join("stamp");
    let fresh = std::fs::read_to_string(&stamp).ok().as_deref() == Some(BRIDGE_SRC)
        && cache.join("DebugBridge.class").is_file();
    if !fresh {
        std::fs::write(&src_path, BRIDGE_SRC)
            .map_err(|e| format!("No pude escribir DebugBridge.java: {e}"))?;
        let out = runner::command("javac")
            .current_dir(&cache)
            .args(["-encoding", "UTF-8", "DebugBridge.java"])
            .output()
            .map_err(|e| format!("No pude lanzar javac para el bridge: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "No pude compilar el depurador:\n{}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        let _ = std::fs::write(&stamp, BRIDGE_SRC);
    }
    Ok(cache)
}

struct Bridge {
    child: Child,
    stdin: ChildStdin,
    out_rx: Receiver<String>,
}

fn spawn_bridge(dir: &PathBuf, port: u16) -> Result<Bridge, String> {
    let mut cmd = runner::command("java");
    cmd.current_dir(dir)
        .args(["-cp", ".", "DebugBridge", &port.to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_window(&mut cmd);
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("No pude abrir el bridge JDI: {e}"))?;
    let stdin = child.stdin.take().ok_or("bridge sin stdin")?;
    let (tx, rx) = mpsc::channel();
    if let Some(out) = child.stdout.take() {
        let tx2 = tx.clone();
        thread::spawn(move || pump(out, None, tx2));
    }
    if let Some(err) = child.stderr.take() {
        let dir2 = dir.clone();
        thread::spawn(move || {
            let mut buf = [0u8; 4096];
            let mut rd = err;
            let mut all = String::new();
            loop {
                match rd.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => all.push_str(&String::from_utf8_lossy(&buf[..n])),
                }
            }
            let _ = std::fs::write(dir2.join("bridge.err"), all);
        });
    }
    Ok(Bridge {
        child,
        stdin,
        out_rx: rx,
    })
}

fn read_block(rx: &Receiver<String>, timeout: Duration) -> Result<Vec<String>, String> {
    let mut acc = String::new();
    let start = Instant::now();
    while start.elapsed() < timeout {
        match rx.recv_timeout(Duration::from_millis(80)) {
            Ok(chunk) => {
                acc.push_str(&chunk);
                if acc
                    .lines()
                    .any(|l| l == "END" || l == "EXITED" || l.starts_with("ERR "))
                {
                    return Ok(acc.lines().map(|l| l.to_string()).collect());
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                if acc.is_empty() {
                    return Err("El depurador se cerró antes de responder.".into());
                }
                return Ok(acc.lines().map(|l| l.to_string()).collect());
            }
        }
    }
    Err(format!(
        "El depurador no respondió a tiempo.\n{}",
        acc.trim()
    ))
}

fn parse_block(lines: &[String]) -> (usize, Vec<(String, String)>) {
    let mut line = 1usize;
    let mut locals = Vec::new();
    for l in lines {
        if let Some(rest) = l.strip_prefix("PAUSE ") {
            line = rest.trim().parse().unwrap_or(1);
        } else if let Some(rest) = l.strip_prefix("LOCAL\t") {
            if let Some((k, v)) = rest.split_once('\t') {
                locals.push((k.to_string(), v.to_string()));
            }
        }
    }
    (line, locals)
}

const BRIDGE_SRC: &str = include_str!("DebugBridge.java");

fn map_line(full: usize, prefix_newlines: usize) -> usize {
    full.saturating_sub(prefix_newlines).max(1)
}

fn send_pause(
    full: usize,
    locals: Vec<(String, String)>,
    prefix_newlines: usize,
    prev_full: Option<usize>,
    ev_tx: &Sender<Event>,
) -> Option<usize> {
    let line = map_line(full, prefix_newlines);
    let exec_line = prev_full.map(|p| map_line(p, prefix_newlines));
    let _ = ev_tx.send(Event::Paused {
        line,
        exec_line,
        locals,
    });
    Some(full)
}

fn prepare(source: &str) -> Result<runner::TempWork, String> {
    match runner::compile_debug(source) {
        Ok(work) => Ok(work),
        Err(runner::CompileStatus::NoJdk) => Err("No encuentro JDK / jdb.".into()),
        Err(runner::CompileStatus::Ok) => Err("No pude preparar el debug.".into()),
        Err(runner::CompileStatus::Errors(errors)) => {
            let msg = errors
                .iter()
                .map(|e| format!("Línea {}: {}", e.line, e.message))
                .collect::<Vec<_>>()
                .join("\n");
            Err(if msg.is_empty() {
                "El código no compila. Completa los TODO y vuelve a intentar.".into()
            } else {
                format!("El código no compila:\n{msg}")
            })
        }
    }
}

struct Debuggee {
    java: Child,
    port_rx: Receiver<String>,
    prog_rx: Receiver<String>,
}

fn spawn_debuggee(dir: &PathBuf) -> Result<Debuggee, String> {
    let mut cmd = Command::new("java");
    runner::harden(&mut cmd, dir);
    cmd.args([
        "-agentlib:jdwp=transport=dt_socket,server=y,suspend=y,address=127.0.0.1:0",
        "-Dfile.encoding=UTF-8",
        "Starter",
    ])
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    hide_window(&mut cmd);
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("No pude lanzar java: {e}"))?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let (port_tx, port_rx) = mpsc::channel();
    let (prog_tx, prog_rx) = mpsc::channel();
    if let Some(err) = stderr {
        let port_tx = port_tx.clone();
        let prog_tx = prog_tx.clone();
        thread::spawn(move || pump(err, Some(port_tx), prog_tx));
    }
    if let Some(out) = stdout {
        thread::spawn(move || pump(out, Some(port_tx), prog_tx));
    }
    Ok(Debuggee {
        java: child,
        port_rx,
        prog_rx,
    })
}

fn pump(mut stream: impl Read, port_tx: Option<Sender<String>>, text_tx: Sender<String>) {
    let mut buf = [0u8; 2048];
    let mut acc = String::new();
    loop {
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                let chunk = String::from_utf8_lossy(&buf[..n]);
                acc.push_str(&chunk);
                if let Some(tx) = &port_tx {
                    if let Some(p) = parse_port(&acc) {
                        let _ = tx.send(p.to_string());
                    }
                }
                let _ = text_tx.send(chunk.into_owned());
            }
            Err(_) => break,
        }
    }
}

fn parse_port(text: &str) -> Option<u16> {
    let re = Regex::new(r"address:\s*(\d+)").ok()?;
    re.captures(text)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse().ok())
}

fn wait_port(rx: &Receiver<String>, timeout: Duration) -> Result<u16, String> {
    match rx.recv_timeout(timeout) {
        Ok(s) => s.parse().map_err(|_| format!("Puerto JDWP inválido: {s}")),
        Err(_) => Err("Java no abrió el puerto de debug (JDWP).".into()),
    }
}

fn send(stdin: &mut ChildStdin, line: &str) -> Result<(), String> {
    writeln!(stdin, "{line}").map_err(|e| e.to_string())?;
    stdin.flush().map_err(|e| e.to_string())
}

fn drain_program(rx: &Receiver<String>) -> String {
    let mut s = String::new();
    while let Ok(chunk) = rx.try_recv() {
        if chunk.contains("Listening for transport") || chunk.contains("address:") {
            continue;
        }
        s.push_str(&chunk);
    }
    s
}

fn shutdown(stdin: &mut ChildStdin, jdb: &mut Child, java: &mut Child) {
    let _ = writeln!(stdin, "exit");
    let _ = stdin.flush();
    let _ = jdb.kill();
    let _ = java.kill();
    let _ = jdb.wait();
    let _ = java.wait();
}

fn hide_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
}

// ---------- Python (bdb) ----------

enum PyEvt {
    Pause {
        full: usize,
        locals: Vec<(String, String)>,
    },
    Ended,
}

fn session_python(
    source: &str,
    prefix_newlines: usize,
    cmd_rx: &Receiver<Cmd>,
    ev_tx: &Sender<Event>,
) -> Result<(), String> {
    let Some((bin, extra)) = crate::codelang::python_invocation() else {
        return Err("No encuentro Python 3.".into());
    };
    let work = runner::TempWork::create().map_err(|e| e.to_string())?;
    std::fs::write(work.path.join("Starter.py"), source)
        .map_err(|e| format!("No pude escribir Starter.py: {e}"))?;
    std::fs::write(work.path.join("_ecdbg.py"), PY_HARNESS)
        .map_err(|e| format!("No pude escribir el depurador: {e}"))?;

    let mut cmd = Command::new(&bin);
    runner::harden(&mut cmd, &work.path);
    for a in &extra {
        cmd.arg(a);
    }
    cmd.args(["-I", "-X", "utf8", "_ecdbg.py", "Starter.py"])
        .env("PYTHONIOENCODING", "utf-8")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    hide_window(&mut cmd);
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("No pude lanzar python: {e}"))?;
    let mut stdin = child.stdin.take().ok_or("python sin stdin")?;
    let (proto_tx, proto_rx) = mpsc::channel();
    let (prog_tx, prog_rx) = mpsc::channel();
    if let Some(err) = child.stderr.take() {
        thread::spawn(move || pump(err, None, proto_tx));
    }
    if let Some(out) = child.stdout.take() {
        thread::spawn(move || pump(out, None, prog_tx));
    }

    let mut acc = String::new();
    let mut tail = String::new();
    let mut prev_full = match py_next(&proto_rx, &mut acc, &mut tail, Duration::from_secs(10))? {
        PyEvt::Pause { full, locals } => send_pause(full, locals, prefix_newlines, None, ev_tx),
        PyEvt::Ended => {
            let _ = ev_tx.send(Event::Ended {
                output: py_output(&prog_rx, &tail),
            });
            let _ = child.wait();
            return Ok(());
        }
    };

    loop {
        match cmd_rx.recv_timeout(Duration::from_millis(150)) {
            Ok(Cmd::Stop) => {
                let _ = send(&mut stdin, "stop");
                let _ = child.kill();
                let _ = child.wait();
                return Ok(());
            }
            Ok(Cmd::Step) => {
                let _ = send(&mut stdin, "next");
                match py_next(&proto_rx, &mut acc, &mut tail, Duration::from_secs(8))? {
                    PyEvt::Pause { full, locals } => {
                        prev_full = send_pause(full, locals, prefix_newlines, prev_full, ev_tx);
                    }
                    PyEvt::Ended => {
                        let _ = ev_tx.send(Event::Ended {
                            output: py_output(&prog_rx, &tail),
                        });
                        let _ = child.wait();
                        return Ok(());
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if let Ok(Some(_)) = child.try_wait() {
                    let _ = ev_tx.send(Event::Ended {
                        output: py_output(&prog_rx, &tail),
                    });
                    let _ = child.wait();
                    return Ok(());
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                let _ = send(&mut stdin, "stop");
                let _ = child.kill();
                let _ = child.wait();
                return Ok(());
            }
        }
    }
}

fn py_next(
    rx: &Receiver<String>,
    acc: &mut String,
    tail: &mut String,
    timeout: Duration,
) -> Result<PyEvt, String> {
    let start = Instant::now();
    while start.elapsed() < timeout {
        while let Some(pos) = acc.find('\n') {
            let line = acc[..pos].trim_end_matches('\r').to_string();
            acc.drain(..=pos);
            if let Some(rest) = line.strip_prefix("@@PAUSE ") {
                let (n, js) = rest.split_once(' ').unwrap_or((rest, "{}"));
                let full = n.trim().parse().unwrap_or(1);
                return Ok(PyEvt::Pause {
                    full,
                    locals: parse_py_locals(js),
                });
            }
            if line.starts_with("@@END") {
                return Ok(PyEvt::Ended);
            }
            if let Some(rest) = line.strip_prefix("@@ERR ") {
                let (n, msg) = rest.split_once(' ').unwrap_or(("1", rest));
                return Err(format!("Línea {}: {}", n.trim(), msg.trim()));
            }
            tail.push_str(&line);
            tail.push('\n');
        }
        match rx.recv_timeout(Duration::from_millis(60)) {
            Ok(chunk) => acc.push_str(&chunk),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                tail.push_str(acc);
                acc.clear();
                return Ok(PyEvt::Ended);
            }
        }
    }
    Err(format!(
        "El depurador no respondió a tiempo.\n{}",
        tail.trim()
    ))
}

fn parse_py_locals(js: &str) -> Vec<(String, String)> {
    let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(js) else {
        return Vec::new();
    };
    map.iter()
        .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("?").to_string()))
        .collect()
}

fn py_output(prog_rx: &Receiver<String>, tail: &str) -> String {
    format!("{}{}", drain_program(prog_rx), tail)
}

const PY_HARNESS: &str = r#"import bdb
import json
import os
import sys
import traceback


class Stepper(bdb.Bdb):
    def __init__(self, target):
        bdb.Bdb.__init__(self)
        self.target = target
        self.done = False

    def user_line(self, frame):
        if self.done:
            raise bdb.BdbQuit
        if frame.f_code.co_filename != self.target:
            self.set_step()
            return
        loc = {}
        for k, v in frame.f_locals.items():
            if k.startswith("__"):
                continue
            try:
                loc[k] = repr(v)
            except Exception:
                loc[k] = "?"
        sys.stderr.write("@@PAUSE %d %s\n" % (frame.f_lineno, json.dumps(loc)))
        sys.stderr.flush()
        cmd = sys.stdin.readline().strip()
        if cmd != "next":
            self.done = True
            raise bdb.BdbQuit
        self.set_step()


def main():
    target = os.path.abspath(sys.argv[1])
    globs = {"__name__": "__main__", "__file__": target}
    try:
        src = open(target, encoding="utf-8").read()
        code = compile(src, target, "exec")
    except SyntaxError as e:
        sys.stderr.write("@@ERR %s %s\n" % (e.lineno or 1, e.msg))
        sys.stderr.flush()
        return
    d = Stepper(target)
    d.set_step()
    try:
        d.runctx("exec(_code)", {"_code": code}, globs)
    except bdb.BdbQuit:
        pass
    except Exception:
        traceback.print_exc()
    sys.stderr.write("@@END\n")
    sys.stderr.flush()


main()
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jdwp_can_pause() {
        let src = r#"
public class Starter {
    public static void main(String[] args) {
        int x = 1;
        String name = "Ana";
        System.out.println(name);
    }
}
"#;
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (ev_tx, ev_rx) = mpsc::channel();
        start(
            src.into(),
            3,
            crate::codelang::CodeLang::Java,
            cmd_rx,
            ev_tx,
        );
        let ev = ev_rx
            .recv_timeout(Duration::from_secs(15))
            .expect("no debug event");
        match ev {
            Event::Paused { line, .. } => {
                assert!(line >= 1, "line={line}");
                let _ = cmd_tx.send(Cmd::Stop);
            }
            Event::Failed { message } => panic!("failed: {message}"),
            Event::Ended { output } => panic!("ended early: {output}"),
        }
    }

    #[test]
    fn jdwp_can_pause_csharp() {
        let src = r#"
using System;

class Starter {
    static void Main(string[] args) {
        int x = 1;
        string name = "Ana";
        Console.WriteLine(name);
    }
}
"#;
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (ev_tx, ev_rx) = mpsc::channel();
        start(
            src.into(),
            3,
            crate::codelang::CodeLang::CSharp,
            cmd_rx,
            ev_tx,
        );
        let ev = ev_rx
            .recv_timeout(Duration::from_secs(15))
            .expect("no debug event");
        match ev {
            Event::Paused { line, .. } => {
                assert!(line >= 1, "line={line}");
                let _ = cmd_tx.send(Cmd::Stop);
            }
            Event::Failed { message } => panic!("failed: {message}"),
            Event::Ended { output } => panic!("ended early: {output}"),
        }
    }

    #[test]
    fn bdb_can_pause_python() {
        if crate::codelang::python_invocation().is_none() {
            return;
        }
        let src = "x = 1\nname = \"Ana\"\nprint(name)\n";
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (ev_tx, ev_rx) = mpsc::channel();
        start(
            src.into(),
            0,
            crate::codelang::CodeLang::Python,
            cmd_rx,
            ev_tx,
        );
        let ev = ev_rx
            .recv_timeout(Duration::from_secs(15))
            .expect("no debug event");
        match ev {
            Event::Paused { line, locals, .. } => {
                assert_eq!(line, 1, "line={line}");
                assert!(locals.is_empty() || locals.iter().all(|(k, _)| !k.is_empty()));
                let _ = cmd_tx.send(Cmd::Stop);
            }
            Event::Failed { message } => panic!("failed: {message}"),
            Event::Ended { output } => panic!("ended early: {output}"),
        }
    }

    #[test]
    fn jdwp_steps_through_loop() {
        let src = r#"
public class Starter {
    public static void main(String[] args) {
        int[] cosas = {1, 4, 5};
        for (int i = 0; i < cosas.length; i++) {
            System.out.println(cosas[i]);
        }
        System.out.println("fin");
    }
}
"#;
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let (ev_tx, ev_rx) = mpsc::channel();
        start(
            src.into(),
            2,
            crate::codelang::CodeLang::Java,
            cmd_rx,
            ev_tx,
        );
        let mut pauses = 0usize;
        let mut saw_array = false;
        for _ in 0..12 {
            let ev = ev_rx
                .recv_timeout(Duration::from_secs(25))
                .expect("no debug event");
            match ev {
                Event::Paused { locals, .. } => {
                    pauses += 1;
                    for (k, v) in &locals {
                        if k == "cosas" && v.starts_with('[') {
                            saw_array = true;
                        }
                    }
                    let _ = cmd_tx.send(Cmd::Step);
                }
                Event::Ended { .. } => break,
                Event::Failed { message } => panic!("failed: {message}"),
            }
        }
        assert!(pauses > 1, "solo {pauses} pausas");
        assert!(saw_array, "el arreglo no aparecio con valores");
        let _ = cmd_tx.send(Cmd::Stop);
    }

    #[test]
    fn parse_block_formats() {
        let lines: Vec<String> = vec![
            "PAUSE 5".into(),
            "LOCAL	x	1".into(),
            "LOCAL	cosas	[1, 4, 5]".into(),
            "END".into(),
        ];
        let (line, locals) = parse_block(&lines);
        assert_eq!(line, 5);
        assert_eq!(locals.len(), 2);
        assert_eq!(locals[1], ("cosas".into(), "[1, 4, 5]".into()));
    }
}
