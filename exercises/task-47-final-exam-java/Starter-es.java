// ============================================
// EXAMEN FINAL — Sistema de registros de estudiantes
// ============================================
// Reglas:
// - Los datos de abajo son fijos — NO los cambies.
// - Escribe TODA tu lógica en la zona marcada.
// - Tus variables DEBEN usar los nombres exactos que espera el
//   bloque de EVALUACIÓN (ver TASK-es.md).
// - El bloque de EVALUACIÓN califica cada inciso e imprime tu nota.
//   NO lo modifiques.
//
// Salida perfecta (clave — la app revisa línea por línea):
// System.out.println("A) promedio | esperado: 69.33 | obtenido: 69.33 | CORRECTO");
// System.out.println("B) max/min | esperado: Mia:92 Luis:40 | obtenido: Mia:92 Luis:40 | CORRECTO");
// System.out.println("C) conteos | esperado: 4/3/3 | obtenido: 4/3/3 | CORRECTO");
// System.out.println("D) letra | esperado: A | obtenido: A | CORRECTO");
// System.out.println("E) indice | esperado: 0 | obtenido: 0 | CORRECTO");
// System.out.println("F) lista | esperado: 6/6 | obtenido: 6/6 | CORRECTO");
// System.out.println("G) decision | esperado: REQUIERE REVISION | obtenido: REQUIERE REVISION | CORRECTO");
// System.out.println("NOTA=7/7");
// System.out.println("RESULT=APROBADO");

class Starter {
    public static void main(String[] args) {

        // ---- Datos del examen (fijos, no los cambies) ----
        String[] nombres = {"Ana", "Luis", "Mia", "Jose", "Kira", "Tom"};
        int[] calificaciones = {85, 40, 92, 67, 74, 58};
        int[] faltas = {2, 5, 0, 3, 1, 4};

        // ---- Escribe tu código del examen abajo ----








        // ============ EVALUACIÓN — NO LO CAMBIES ============
        int nota = 0, incisos = 0;
        boolean ok;
        String obt;

        incisos++;
        ok = promedio > 69.32 && promedio < 69.34;
        if (ok) nota++;
        System.out.println("A) promedio | esperado: 69.33 | obtenido: " + String.format("%.2f", promedio) + " | " + (ok ? "CORRECTO" : "INCORRECTO"));

        incisos++;
        obt = (indiceMax >= 0 && indiceMax < nombres.length ? nombres[indiceMax] : "?") + ":" + notaMaxima
            + " " + (indiceMin >= 0 && indiceMin < nombres.length ? nombres[indiceMin] : "?") + ":" + notaMinima;
        ok = obt.equals("Mia:92 Luis:40");
        if (ok) nota++;
        System.out.println("B) max/min | esperado: Mia:92 Luis:40 | obtenido: " + obt + " | " + (ok ? "CORRECTO" : "INCORRECTO"));

        incisos++;
        obt = aprobados + "/" + enRiesgo + "/" + honorRoll;
        ok = obt.equals("4/3/3");
        if (ok) nota++;
        System.out.println("C) conteos | esperado: 4/3/3 | obtenido: " + obt + " | " + (ok ? "CORRECTO" : "INCORRECTO"));

        incisos++;
        ok = "A".equals(letraMaxima);
        if (ok) nota++;
        System.out.println("D) letra | esperado: A | obtenido: " + letraMaxima + " | " + (ok ? "CORRECTO" : "INCORRECTO"));

        incisos++;
        ok = indiceEncontrado == 0;
        if (ok) nota++;
        System.out.println("E) indice | esperado: 0 | obtenido: " + indiceEncontrado + " | " + (ok ? "CORRECTO" : "INCORRECTO"));

        incisos++;
        String[] esperadas = {
            "Ana | 85 | faltas:2 | APROBADO",
            "Luis | 40 | faltas:5 | REPROBADO-RIESGO",
            "Mia | 92 | faltas:0 | APROBADO",
            "Jose | 67 | faltas:3 | APROBADO-RIESGO",
            "Kira | 74 | faltas:1 | APROBADO",
            "Tom | 58 | faltas:4 | REPROBADO-RIESGO",
        };
        int bien = 0;
        for (String esperada : esperadas) {
            if (lista.contains(esperada)) bien++;
        }
        ok = bien == esperadas.length;
        if (ok) nota++;
        System.out.println("F) lista | esperado: 6/6 | obtenido: " + bien + "/6 | " + (ok ? "CORRECTO" : "INCORRECTO"));

        incisos++;
        ok = "REQUIERE REVISION".equals(decision);
        if (ok) nota++;
        System.out.println("G) decision | esperado: REQUIERE REVISION | obtenido: " + decision + " | " + (ok ? "CORRECTO" : "INCORRECTO"));

        System.out.println("NOTA=" + nota + "/" + incisos);
        System.out.println("RESULT=" + (nota * 10 >= incisos * 6 ? "APROBADO" : "REPROBADO"));
    }
}
