# Tarea 41 — Quiz: ¿cuántas respuestas son correctas?

Si prefieres inglés, abre `TASK.md`.

## Objetivo
Dos String[] de la misma longitud: `respuestas` (estudiante) y `clave` (correctas).
Cuenta coincidencias con `.equals`.

## Dónde trabajar
- Archivo: `Starter-es.java`

## Pasos

1. Crea String[] `clave` con 5 respuestas cortas (ejemplo: A, B, C, A, D).
2. Crea String[] `respuestas` con 5 respuestas del estudiante (algunas mal).
3. Crea int `correctas` empezando en 0.
4. Usa un **`for`**: si respuestas[i] equals clave[i], suma 1.
4b. Imprime cada par (clave vs respuesta) con un **`while`**.
5. Crea int `incorrectas` con length menos correctas.
6. Crea int `porcentaje` como correctas * 100 / clave.length (división entera está bien).
7. Crea String `nota` con if / else if / else:
   - porcentaje >= 80 → A
   - porcentaje >= 60 → B
   - si no → F
8. Crea un String largo `reporte`.

## Listo cuando
correctas + incorrectas sea 5, y nota coincida con la regla del porcentaje.

## Cómo ejecutar

Sigue estos pasos. No ejecutes los comandos desde una carpeta cualquiera.

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-41-quiz-matches
```

### 3) Compila: `javac Starter-es.java`
### 4) Ejecuta: `java Starter` (no `java Starter-es.java`)
