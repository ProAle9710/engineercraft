// ============================================
// Tarea 15 — Mini app de Firebase
// Sintaxis correcta: String x = ""; int n = 0; boolean b = true;
// ============================================

class Starter {
    public static void main(String[] args) {

        // --- A) Configuración de Firebase (demo) ---

        // TODO 1: Crea String idProyecto


        // TODO 2: Crea boolean esModoDemo


        // --- B) Usuario ---

        // TODO 3: Crea String nombreUsuario


        // TODO 4: Crea boolean estaConectado


        // --- C) Documento de nota ---

        // TODO 5: Crea String idNota


        // TODO 6: Crea String textoNota


        // TODO 7: Crea String rutaNota con concatenation


        // --- D) Lógica ---

        // TODO 8: Crea boolean puedeGuardar desde estaConectado


        // TODO 9: Asigna mensajeGuardado usando if / else
        String mensajeGuardado = "";
        if (puedeGuardar) {
            // listo para guardar

        } else {
            // todavía no se puede guardar

        }

        // -----------------------------------------
        // No cambies las líneas de abajo
        // -----------------------------------------
        System.out.println("=== Mini Firebase App Preview ===");
        System.out.println("Project: " + idProyecto + " | Demo: " + esModoDemo);
        System.out.println("User: " + nombreUsuario + " | Logged in: " + estaConectado);
        System.out.println("Note path: " + rutaNota);
        System.out.println("Note text: " + textoNota);
        System.out.println("Can save: " + puedeGuardar);
        System.out.println("Message: " + mensajeGuardado);
    }
}
