# Tarea 36 — El menor y el mayor número

Si prefieres inglés, abre `TASK.md`.

## Objetivo
Recorrer un int[] y guardar el valor más pequeño y el más grande.

## Idea
Empieza `minimo` y `maximo` como `numeros[0]`.
Luego recorre desde el índice 1.
Si el actual es más pequeño, actualiza `minimo`.
Si es más grande, actualiza `maximo`.

## Dónde trabajar
- Archivo: `Starter-es.java`

## Pasos

1. Crea int[] `numeros` con al menos 5 valores (mezcla altos y bajos).
2. Crea int `minimo` e int `maximo` desde el índice 0.
3. Usa un **`for`** para actualizar minimo / maximo (típico para cada número).
3b. Imprime cada número con un **`while`**.
4. Crea int `diferencia` como maximo menos minimo.
5. Crea String `resumen` concatenando.
6. Crea String `alerta` con un ternario (diferencia mayor que 50 o no).

## Listo cuando
Min, maximo y diferencia coincidan con una comprobación a mano.

## Cómo ejecutar

Sigue estos pasos. No ejecutes los comandos desde una carpeta cualquiera.

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-36-minimo-and-maximo
```

### 3) Compila: `javac Starter-es.java`
### 4) Ejecuta: `java Starter` (no `java Starter-es.java`)
