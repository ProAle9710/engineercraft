# Auditoría EngineerCraft v0.2.6 (2026-11-28)

Alcance: src/*.rs (~8.9k líneas) con foco en los cambios sin commitear (modo examen, tarea 47) y zonas de riesgo (procesos, actualizador, concurrencia). `cargo test`: 7/7 OK. `cargo clippy --all-targets`: 5 warnings menores.

## Alta

1. **src/runner.rs:326-370 — Deadlock de pipes en `run_java`.** stdout/stderr se leen solo tras `try_wait()` = salida. Si el programa del alumno escribe más que el buffer del pipe (~4 KB en Windows), el hijo se bloquea en write y la app lo reporta como **Timeout** (falso). Mismo patrón probable en runner.rs:~800 (C#/Python). *Propuesta:* lanzar un hilo lector por pipe (`thread::spawn(read_to_end)`) antes del bucle de espera, con límite de bytes (p.ej. 1 MB) para no agotar memoria con bucles infinitos de println.
2. **src/update.rs:162-185 — Integridad del MSI depende del mismo origen.** El SHA-256 viene del `digest` del propio release de GitHub; Authenticode solo rechaza `HashMismatch/UnknownError` (acepta `NotSigned`). Si la cuenta/release se compromete, el MSI pasa. *Propuesta:* exigir `Status == Valid` y comparar el `SignerCertificate.Thumbprint` con uno fijado en el binario; o firmar con clave propia (minisign/ed25519) embebida.

## Media

3. **src/app.rs:1136-1143 — Salir del examen no vuelve al ejercicio previo.** `rposition(!is_free && id!="47")` selecciona el ÚLTIMO ejercicio no libre, no el que el usuario tenía. *Propuesta:* guardar `pre_exam: usize` al iniciar (app.rs:1181) y restaurarlo al salir.
4. **src/app.rs:150,1140,1141,2143 + catalog.rs:93 — "47" y nivel 9 como números mágicos duplicados.** Añadir/renumerar ejercicios rompe el examen silenciosamente. *Propuesta:* `const EXAM_ID: &str = "47"` en catalog.rs y `Exercise::is_exam()`; usarlo en todos los sitios (y en `level`).
5. **src/app.rs:1181-1183 — El modo examen no persiste estado propio.** Cerrar la app durante el examen pierde el modo (intencional según news), pero el borrador del examen sí se guarda vía `persist_draft`; al reiniciar el examen el alumno ve su respuesta previa. Decidir: limpiar borrador al iniciar examen o documentarlo.
6. **src/app.rs:1900-1974 — Indentación incoherente tras envolver en `if !self.exam`.** El bloque no se reindentó (rustfmt no aplicado); dificulta revisión. *Propuesta:* `cargo fmt`.
7. **src/update.rs:166-173 — Descarga sin límite de tamaño ni timeout.** `read_to_end` sin tope; `ureq` sin `timeout`. *Propuesta:* `AgentBuilder::timeout(60s)` y `.take(200 MB)`.
8. **src/update.rs:194-203 — MSI en %TEMP% con nombre predecible.** Ventana TOCTOU entre verificar hash y `msiexec` (otro proceso del usuario puede reemplazar). *Propuesta:* crear en directorio propio con `lock_private` (progress.rs:122) o abrir con share-mode exclusivo y verificar hash tras escribir.
9. **src/runner.rs:849-853 — `LINT_DAEMON.lock().ok()?`** : un panic en el hilo con el mutex lo envenena y el lint queda desactivado para siempre sin aviso. *Propuesta:* `lock().unwrap_or_else(|e| e.into_inner())`.

## Baja

10. src/runner.rs:385,429,723,745,760; complete.rs:142,161; transpile.rs:247,349 — `Regex::new` en cada llamada: compilar una vez con `LazyLock`/`OnceLock`.
11. src/runner.rs:29-45 `harden`: WINDIR se escribe dos veces (SystemRoot y WINDIR); simplificar.
12. src/update.rs:138-142 `parse`: ignora sufijos pre-release (`0.3.0-beta` → 0.3.0 > 0.2.6 se instala). Rechazar versiones no numéricas.
13. src/progress.rs:135 `icacls` sin ruta absoluta (PATH hijacking); usar `%SystemRoot%\System32\icacls.exe`. Igual para `powershell`/`msiexec` en update.rs:211,239.
14. Clippy: 2× "replacing text with itself", `&PathBuf`→`&Path`, `unwrap_or` sobre `Some`, guard redundante. Aplicar `cargo clippy --fix`.
15. src/app.rs (3009 líneas): monolito; extraer sidebar, brief, modales y examen a módulos (`ui/`).
16. src/catalog.rs:214 `lines.pop().unwrap()`: verificar invariante o usar `if let`.
17. Dependencias: `ureq 2` → `ureq 3` disponible (API distinta); `sha2 0.10` ok. Ejecutar `cargo outdated`.
18. Tests: solo 7; faltan tests para `parse_runtime`, `parse` de versiones, `allowed_msi_url` y selección inicial con last_exercise="47".

## Plan de acción

1. Arreglar deadlock de pipes en runner (#1) + test con salida de 100 KB.
2. Endurecer actualizador: timeout/tope (#7), Authenticode `Valid` + thumbprint (#2), ruta privada (#8), rutas absolutas (#13), versiones (#12).
3. Centralizar EXAM_ID / is_exam (#4) y restaurar ejercicio previo al salir (#3); decidir borrador del examen (#5).
4. `cargo fmt` + `cargo clippy --fix` (#6, #14); mutex envenenado (#9).
5. Regex estáticas (#10), limpieza menor (#11, #16).
6. Ampliar tests (#18); después, refactor de app.rs en módulos (#15) y migración ureq 3 (#17).
