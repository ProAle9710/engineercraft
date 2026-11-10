// ============================================
// Tarea 24 — Ciclos: for y while
// LEE primero los bloques EJEMPLO. Ya funcionan.
// Luego completa TU TURNO (TODO).
//
// for: típico when you know how many times (arrays)
// while: típico until a condition changes
// Cualquier loop puede do any trabajo. Typical = más fácil to lee, not el solo legal forma.
// ============================================

class Starter {
    public static void main(String[] args) {

        // ----------------------------------------------------------
        // EJEMPLO 1 — for sobre un arreglo (típico)
        // Tres partes: inicio ; condición ; paso
        //   int i = 0           -> empieza en el índice 0
        //   i < nombresDemo.length -> sigue mientras i sea válido
        //   i++                 -> siguiente índice después de cada vuelta
        // ----------------------------------------------------------
        String[] nombresDemo = {"Ana", "Luis", "Maria"};
        System.out.println("EXAMPLE 1 — for (every name):");
        for (int i = 0; i < nombresDemo.length; i++) {
            System.out.println("  index " + i + " = " + nombresDemo[i]);
        }

        // ----------------------------------------------------------
        // EJEMPLO 2 — while haciendo EL MISMO recorrido del arreglo
        // No es la opción habitual para recorrer todo un arreglo, pero es 100% correcto.
        // Creas i ANTES del ciclo.
        // DEBES escribir i++ DENTRO, o el ciclo nunca termina.
        // ----------------------------------------------------------
        System.out.println("EXAMPLE 2 — while (same names, also correct):");
        int n = 0;
        while (n < nombresDemo.length) {
            System.out.println("  index " + n + " = " + nombresDemo[n]);
            n++;
        }

        // ----------------------------------------------------------
        // EJEMPLO 3 — while hasta que cambie una condición (típico)
        // Historia: sigue MIENTRAS vidas > 0.
        // ----------------------------------------------------------
        System.out.println("EXAMPLE 3 — while (lives until 0):");
        int vidasDemo = 3;
        while (vidasDemo > 0) {
            System.out.println("  lives = " + vidasDemo);
            vidasDemo = vidasDemo - 1;
        }

        // ----------------------------------------------------------
        // EJEMPLO 4 — LA MISMA cuenta atrás con for (poco típico, pero correcto)
        // Creatividad: for también puede detenerse con una condición, no solo con arreglos.
        // ----------------------------------------------------------
        System.out.println("EXAMPLE 4 — for (same countdown, also correct):");
        for (int vida = 3; vida > 0; vida = vida - 1) {
            System.out.println("  lives = " + vida);
        }

        // ----------------------------------------------------------
        // TU TURNO — escribe TUS ciclos. No copies solo los ejemplos.
        // Usa nombres de variables nuevos: ciudades, numeros, vidas, vidasFor
        // ----------------------------------------------------------

        // TODO 1: Crea String[] ciudades con 3 nombres de ciudades


        System.out.println("=== Cities (your for) ===");
        // TODO 2: Imprime cada ciudad con un ciclo for
        // Mira EJEMPLO 1. Escribe el for tú mismo.


        // TODO 3: Crea int[] numeros con 4 números


        System.out.println("=== Numbers (your while) ===");
        // TODO 4: Imprime cada número con un ciclo while
        // Mira EJEMPLO 2: int i = 0; while (...); i++;


        // TODO 5: Crea int vidas como 3


        System.out.println("=== Lives (your while until 0) ===");
        // TODO 6: while vidas > 0: imprime vidas y luego resta 1
        // Mira EJEMPLO 3.


        System.out.println("=== Lives again (your for — not typical, still correct) ===");
        // TODO 7: La misma cuenta atrás con un ciclo for
        // Mira EJEMPLO 4. Use a nuevo nombre, for example vidasFor.

    }
}
