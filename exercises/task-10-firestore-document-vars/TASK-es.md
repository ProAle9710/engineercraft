# Tarea 10 — Un documento Firestore como variables

Si prefieres inglés, abre `TASK.md`.

## Objetivo
Representar un documento de Firestore con variables Java.

## Dónde trabajar
- Archivo: `Starter-es.java`

## Pasos

Escribe las variables tú. Concatena con `+` como en la Tarea 05.

1. Crea String `nombreColeccion` con el texto books.
2. Crea String `idDocumento` con el texto book_1.
3. Crea String `titulo`.
4. Crea String `autor`.
5. Crea int `paginas`.
6. Crea boolean `disponible`.
7. Crea String `ruta` uniendo nombreColeccion, `/` y idDocumento.
   Idea esperada: books/book_1

## Listo cuando
Todos los campos tengan tipos correctos y `ruta` se vea como books/book_1.

## Cómo ejecutar

Sigue estos pasos. No ejecutes los comandos desde una carpeta cualquiera.

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-10-firestore-documento-vars
```

### 3) Compila: `javac Starter-es.java`
### 4) Ejecuta: `java Starter` (no `java Starter-es.java`)
