# Tarea 27 — Buscar un valor en un arreglo

Si prefieres inglés, abre `TASK.md`.

## Objetivo
Comprobar si un nombre existe en un `String[]` con un ciclo y `.equals`.

## Lógica

```
encontrado empieza en false
por cada nombre:
    si ese nombre equals al objetivo:
        encontrado = true
```

`nombres[i]` es un String, así que puedes usar el **punto**: `nombres[i].equals(objetivo)`

## Elección de ciclo

Típico para buscar: `while` (`!encontrado && i < nombres.longitud`) para poder parar al encontrar.
Un `for` que recorre todo también es **correcto**.
Esta tarea: busca con **`while`**, imprime todos los nombres con **`for`**.

## Dónde trabajar
- Archivo: `Starter-es.java`

## Pasos

1. Crea String[] `nombres` con 4 nombres.
2. Crea String `objetivo` (luego prueba un nombre que no esté).
3. Crea boolean `encontrado` empezando en false.
4. Busca con un **`while`** usando `.equals`.
5. Imprime cada nombre con un **`for`**.
6. Asigna String `mensaje` con if/else: User encontrado / User not encontrado.

## Listo cuando
`"Maria"` da true, y un nombre que no está da false.

## Cómo ejecutar

Sigue estos pasos. No ejecutes los comandos desde una carpeta cualquiera.

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-27-search-in-array
```

### 3) Compila: `javac Starter-es.java`
### 4) Ejecuta: `java Starter` (no `java Starter-es.java`)
