import com.sun.jdi.*;
import com.sun.jdi.connect.*;
import com.sun.jdi.event.*;
import com.sun.jdi.request.*;
import java.io.*;
import java.util.*;

public class DebugBridge {
    static VirtualMachine vm;
    static BufferedReader in = new BufferedReader(new InputStreamReader(System.in));

    public static void main(String[] a) throws Exception {
        int port = Integer.parseInt(a[0]);
        VirtualMachineManager vmm = Bootstrap.virtualMachineManager();
        AttachingConnector ac = null;
        for (AttachingConnector c : vmm.attachingConnectors()) {
            if (c.name().equals("com.sun.jdi.SocketAttach")) ac = c;
        }
        if (ac == null) {
            System.out.println("ERR sin conector JDWP");
            System.out.flush();
            return;
        }
        Map<String, Connector.Argument> args = ac.defaultArguments();
        args.get("hostname").setValue("127.0.0.1");
        args.get("port").setValue(Integer.toString(port));
        try {
            vm = ac.attach(args);
        } catch (Exception e) {
            System.out.println("ERR no pude adjuntar: " + e.getMessage());
            System.out.flush();
            return;
        }
        try {
            vm.suspend();
        } catch (Exception e) {}

        EventRequestManager erm = vm.eventRequestManager();
        ClassPrepareRequest cpr = erm.createClassPrepareRequest();
        cpr.addClassFilter("Starter");
        cpr.enable();
        vm.resume();

        EventQueue q = vm.eventQueue();
        while (true) {
            EventSet set;
            try {
                set = q.remove();
            } catch (Exception e) {
                System.out.println("EXITED");
                System.out.flush();
                System.exit(0);
                return;
            }
            LocatableEvent pause = null;
            boolean died = false;
            try {
                for (Event ev : set) {
                    if (ev instanceof ClassPrepareEvent) {
                        ReferenceType rt = ((ClassPrepareEvent) ev).referenceType();
                        for (Method m : rt.methods()) {
                            if (m.name().equals("main")) {
                                BreakpointRequest br = erm.createBreakpointRequest(m.locationOfCodeIndex(0));
                                br.setSuspendPolicy(EventRequest.SUSPEND_ALL);
                                br.enable();
                            }
                        }
                    } else if (ev instanceof BreakpointEvent || ev instanceof StepEvent) {
                        pause = (LocatableEvent) ev;
                    } else if (ev instanceof VMDeathEvent || ev instanceof VMDisconnectEvent) {
                        died = true;
                    }
                }
            } catch (Exception e) {
                died = true;
            }
            if (died) {
                try { set.resume(); } catch (Exception e) {}
                System.out.println("EXITED");
                System.out.flush();
                System.exit(0);
            }
            if (pause != null) {
                ThreadReference thread = pause.thread();
                try {
                    emit(thread);
                } catch (Exception e) {
                    System.out.println("ERR leyendo variables: " + e.getMessage());
                    System.out.flush();
                }
                String cmd = in.readLine();
                if (cmd == null || cmd.equals("exit")) {
                    try { vm.dispose(); } catch (Exception e2) {}
                    System.exit(0);
                }
                if (cmd.equals("step")) {
                    try {
                        for (StepRequest old : erm.stepRequests()) {
                            erm.deleteEventRequest(old);
                        }
                        StepRequest sr = erm.createStepRequest(
                            thread, StepRequest.STEP_LINE, StepRequest.STEP_OVER);
                        sr.setSuspendPolicy(EventRequest.SUSPEND_ALL);
                        sr.addCountFilter(1);
                        sr.enable();
                    } catch (Exception e) {
                        System.out.println("EXITED");
                        System.out.flush();
                        System.exit(0);
                    }
                }
            }
            set.resume();
        }
    }

    static void emit(ThreadReference t) throws Exception {
        if (t.frameCount() == 0) {
            System.out.println("EXITED");
            System.out.flush();
            return;
        }
        StackFrame f = t.frame(0);
        System.out.println("PAUSE " + f.location().lineNumber());
        try {
            List<LocalVariable> vars = f.visibleVariables();
            Map<LocalVariable, Value> values = f.getValues(vars);
            for (LocalVariable v : vars) {
                String name = v.name();
                if (name.equals("args") || name.equals("this")) continue;
                System.out.println("LOCAL\t" + name + "\t" + fmt(values.get(v)));
            }
        } catch (AbsentInformationException e) {
            // no debug info; no locals
        }
        System.out.println("END");
        System.out.flush();
    }

    static String fmt(Value v) {
        if (v == null) return "null";
        if (v instanceof ArrayReference) {
            List<Value> vals = ((ArrayReference) v).getValues();
            StringBuilder b = new StringBuilder("[");
            int n = Math.min(vals.size(), 24);
            for (int i = 0; i < n; i++) {
                if (i > 0) b.append(", ");
                b.append(fmt(vals.get(i)));
            }
            if (vals.size() > n) b.append(", … +").append(vals.size() - n);
            return b.append("]").toString();
        }
        if (v instanceof StringReference) {
            return "\"" + ((StringReference) v).value() + "\"";
        }
        if (v instanceof ObjectReference) {
            return "instance of " + ((ObjectReference) v).referenceType().name();
        }
        return v.toString();
    }
}
