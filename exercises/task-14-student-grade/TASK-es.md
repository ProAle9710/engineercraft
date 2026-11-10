# Tarea 14 — Nota del estudiante con ternario

Si prefieres inglés, abre `TASK.md`.

## Objetivo
Decidir aprobado / reprobado con un **boolean** y un **ternario** (`? :`).
También armar un reporte largo concatenando.

## Ternario (if/else corto que da un valor)

```java
String estado = aprobo ? "Pass" : "Fail";
```

Léelo: `condicion ? valorSiTrue : valorSiFalse`

## Dónde trabajar
- Archivo: `Starter-es.java`

## Pasos

Práctica. **No** copies una línea terminada — escríbela.

1. Crea String `nombreEstudiante`.
2. Crea String `nombreCurso`.
3. Crea int `puntaje` (0 a 100).
4. Crea int `puntajeAprobacion` en 60.
5. Crea boolean `aprobo` usando `>=`.
6. Crea String `estado` con un ternario: Pass o Fail.
7. Crea String `semaforo` con un ternario: GREEN o RED.
8. Crea un String largo `reporte` concatenando nombre, curso, puntaje, estado, semaforo.
9. Crea String `coleccionFirebase` con el texto calificaciones.

## Listo cuando
`estado` y `semaforo` salgan de ternarios, y `reporte` sea un String largo.

## Cómo ejecutar

Sigue estos pasos. No ejecutes los comandos desde una carpeta cualquiera.

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-14-student-nota
```

### 3) Compila: `javac Starter-es.java`
### 4) Ejecuta: `java Starter` (no `java Starter-es.java`)
