# Tarea 26 — Contar + ternario (if corto)

Si prefieres inglés, abre `TASK.md`.

## Objetivo
1) Contar notas aprobadas con un ciclo.
2) Aprender el **operador ternario**: un if/else corto que devuelve un valor.

## Ternario = otra forma de if/else

```java
String label = aprobo ? "Pass" : "Fail";
```

Léelo: `condicion ? valorSiTrue : valorSiFalse`

## Elección de ciclo

Típico: `for` para visitar cada puntaje. `while` también es correcto.
Esta tarea: **`for`** para contar aprobados, **`while`** para imprimir cada puntaje.

## Dónde trabajar
- Archivo: `Starter-es.java`

## Pasos

1. Crea int[] `calificaciones` con 55, 80, 42, 90, 60.
2. Crea int `cantidadAprobados` empezando en 0.
3. Usa un **`for`**: si un puntaje es al menos 60, suma 1 a `cantidadAprobados`.
4. Usa un **`while`** para imprimir cada puntaje.
5. Crea int `cantidadFallidos` con length menos cantidadAprobados.
6. Crea boolean `mayoriaAprobada`.
7. Crea String `resumen` con un ternario.
8. Crea String `primerResultado` con un ternario para calificaciones[0] (Pass / Fail).

## Listo cuando
`cantidadAprobados` es `3`, `cantidadFallidos` es `2`, y ambos Strings ternarios existen.

## Cómo ejecutar

Sigue estos pasos. No ejecutes los comandos desde una carpeta cualquiera.

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-26-cantidad-with-if
```

### 3) Compila: `javac Starter-es.java`
### 4) Ejecuta: `java Starter` (no `java Starter-es.java`)
