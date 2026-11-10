// ============================================
// Tarea 13 — Lógica de alerta de temperatura
// ============================================

class Starter {
    public static void main(String[] args) {

        // TODO 1: Crea String idSensor


        // TODO 2: Crea int temperatura


        // TODO 3: Crea String unidad


        // TODO 4: Completa la alerta lógica
        String mensajeAlerta = "";
        if (temperatura > 30) {
            // Caliente

        } else if (temperatura < 10) {
            // Frío

        } else {
            // Normal

        }

        // TODO 5: Crea boolean necesitaAtencion usando || (hot OR cold)


        // -----------------------------------------
        // No cambies las líneas de abajo
        // -----------------------------------------
        System.out.println("Sensor: " + idSensor);
        System.out.println("Temperature: " + temperatura + " " + unidad);
        System.out.println("Alert: " + mensajeAlerta);
        System.out.println("Needs attention: " + necesitaAtencion);
    }
}
