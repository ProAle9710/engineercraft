# Tarea 39 — Corregir notas demasiado altas

Si prefieres inglés, abre `TASK.md`.

## Objetivo
Recorrer un int[] y cambiar cualquier valor mayor que 100 a 100.

## Dónde trabajar
- Archivo: `Starter-es.java`

## Pasos

1. Crea int[] `calificaciones` que incluya valores por encima de 100 y algunos por debajo de 60.
2. Usa un **`for`** y limita los valores por encima de 100.
3. Crea int `cantidadAprobados` empezando en 0.
4. Usa un **`while`** para contar cuántos calificaciones son >= 60.
5. Crea int `cantidadFallidos` con length menos cantidadAprobados.
6. Crea String `resumen` concatenando.
7. Crea String `semaforo` con un ternario (GREEN si cantidadAprobados >= failCount, si no RED).

## Listo cuando
Ningún puntaje impreso sea mayor que 100, y los conteos coincidan con los valores ya limitados.

## Cómo ejecutar

Sigue estos pasos. No ejecutes los comandos desde una carpeta cualquiera.

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-39-cap-calificaciones
```

### 3) Compila: `javac Starter-es.java`
### 4) Ejecuta: `java Starter` (no `java Starter-es.java`)
