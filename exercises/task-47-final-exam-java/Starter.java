// ============================================
// FINAL EXAM — Student Records System
// ============================================
// Rules:
// - The data below is fixed — DO NOT change it.
// - Write ALL your logic in the marked area.
// - Your variables MUST use the exact names the EVALUATION
//   block expects (see TASK.md).
// - The EVALUATION block grades each item and prints your score.
//   DO NOT modify it.
//
// Perfect output (answer key — the app checks every line):
// System.out.println("A) average | esperado: 69.33 | obtenido: 69.33 | CORRECTO");
// System.out.println("B) max/min | esperado: Mia:92 Luis:40 | obtenido: Mia:92 Luis:40 | CORRECTO");
// System.out.println("C) counts | esperado: 4/3/3 | obtenido: 4/3/3 | CORRECTO");
// System.out.println("D) grade | esperado: A | obtenido: A | CORRECTO");
// System.out.println("E) found | esperado: 0 | obtenido: 0 | CORRECTO");
// System.out.println("F) roster | esperado: 6/6 | obtenido: 6/6 | CORRECTO");
// System.out.println("G) decision | esperado: NEEDS REVIEW | obtenido: NEEDS REVIEW | CORRECTO");
// System.out.println("NOTA=7/7");
// System.out.println("RESULT=APROBADO");

public class Starter {
    public static void main(String[] args) {

        // ---- Exam data (fixed, do not change) ----
        String[] names = {"Ana", "Luis", "Mia", "Jose", "Kira", "Tom"};
        int[] scores = {85, 40, 92, 67, 74, 58};
        int[] absences = {2, 5, 0, 3, 1, 4};

        // ---- Write your exam code below ----








        // ============ EVALUATION — DO NOT CHANGE ============
        int nota = 0, incisos = 0;
        boolean ok;
        String obt;

        incisos++;
        ok = average > 69.32 && average < 69.34;
        if (ok) nota++;
        System.out.println("A) average | esperado: 69.33 | obtenido: " + String.format("%.2f", average) + " | " + (ok ? "CORRECTO" : "INCORRECTO"));

        incisos++;
        obt = (maxIndex >= 0 && maxIndex < names.length ? names[maxIndex] : "?") + ":" + maxScore
            + " " + (minIndex >= 0 && minIndex < names.length ? names[minIndex] : "?") + ":" + minScore;
        ok = obt.equals("Mia:92 Luis:40");
        if (ok) nota++;
        System.out.println("B) max/min | esperado: Mia:92 Luis:40 | obtenido: " + obt + " | " + (ok ? "CORRECTO" : "INCORRECTO"));

        incisos++;
        obt = passCount + "/" + riskyCount + "/" + honorCount;
        ok = obt.equals("4/3/3");
        if (ok) nota++;
        System.out.println("C) counts | esperado: 4/3/3 | obtenido: " + obt + " | " + (ok ? "CORRECTO" : "INCORRECTO"));

        incisos++;
        ok = "A".equals(topGrade);
        if (ok) nota++;
        System.out.println("D) grade | esperado: A | obtenido: " + topGrade + " | " + (ok ? "CORRECTO" : "INCORRECTO"));

        incisos++;
        ok = foundIndex == 0;
        if (ok) nota++;
        System.out.println("E) found | esperado: 0 | obtenido: " + foundIndex + " | " + (ok ? "CORRECTO" : "INCORRECTO"));

        incisos++;
        String[] esperadas = {
            "Ana | 85 | abs:2 | PASS",
            "Luis | 40 | abs:5 | FAIL-RISKY",
            "Mia | 92 | abs:0 | PASS",
            "Jose | 67 | abs:3 | PASS-RISKY",
            "Kira | 74 | abs:1 | PASS",
            "Tom | 58 | abs:4 | FAIL-RISKY",
        };
        int bien = 0;
        for (String esperada : esperadas) {
            if (roster.contains(esperada)) bien++;
        }
        ok = bien == esperadas.length;
        if (ok) nota++;
        System.out.println("F) roster | esperado: 6/6 | obtenido: " + bien + "/6 | " + (ok ? "CORRECTO" : "INCORRECTO"));

        incisos++;
        ok = "NEEDS REVIEW".equals(decision);
        if (ok) nota++;
        System.out.println("G) decision | esperado: NEEDS REVIEW | obtenido: " + decision + " | " + (ok ? "CORRECTO" : "INCORRECTO"));

        System.out.println("NOTA=" + nota + "/" + incisos);
        System.out.println("RESULT=" + (nota * 10 >= incisos * 6 ? "APROBADO" : "REPROBADO"));
    }
}
