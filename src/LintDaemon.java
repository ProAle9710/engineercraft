import javax.tools.*;
import java.io.*;
import java.net.URI;
import java.util.*;

public class LintDaemon {
    public static void main(String[] a) throws Exception {
        JavaCompiler comp = ToolProvider.getSystemJavaCompiler();
        if (comp == null) {
            System.out.println("ERR sin compilador (JDK requerido)");
            System.out.flush();
            return;
        }
        BufferedReader in = new BufferedReader(new InputStreamReader(System.in, "UTF-8"));
        StringBuilder src = new StringBuilder();
        String line;
        while ((line = in.readLine()) != null) {
            if (line.equals("<<<END>>>")) {
                DiagnosticCollector<JavaFileObject> dc = new DiagnosticCollector<>();
                final String code = src.toString();
                SimpleJavaFileObject file = new SimpleJavaFileObject(
                        URI.create("string:///Starter.java"),
                        JavaFileObject.Kind.SOURCE) {
                    @Override
                    public CharSequence getCharContent(boolean ignore) {
                        return code;
                    }
                };
                try (StandardJavaFileManager fm = comp.getStandardFileManager(dc, null, null)) {
                    comp.getTask(null, fm, dc,
                            java.util.List.of("-proc:none"),
                            null, java.util.List.of(file)).call();
                } catch (Throwable t) {
                    System.out.println("DIAG\t1\t" + t.getMessage());
                }
                for (Diagnostic<? extends JavaFileObject> d : dc.getDiagnostics()) {
                    if (d.getKind() == Diagnostic.Kind.ERROR) {
                        System.out.println("DIAG\t" + d.getLineNumber() + "\t" + d.getMessage(null));
                    }
                }
                System.out.println("END");
                System.out.flush();
                src.setLength(0);
            } else {
                src.append(line).append('\n');
            }
        }
    }
}
