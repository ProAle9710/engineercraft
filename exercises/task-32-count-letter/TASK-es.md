# Tarea 32 — Contar una letra en una palabra

Si prefieres inglés, abre `TASK.md`.

## Objetivo
Usar `toCharArray()`, un ciclo e `if` para contar cuántas veces aparece una letra.

## Recuerdo (char)

```java
char letter = 'a';
if (letras[i] == letter) { ... }
```

Para `char` usa `==` (no `.equals`). Comillas simples: `'a'`.

## Elección de ciclo

Típico para cada carácter: `for`. `while` también es correcto.
Esta tarea: **`for`** para contar, **`while`** para imprimir cada char.

## Dónde trabajar
- Archivo: `Starter-es.java`

## Pasos

1. Crea String `palabra` con al menos 6 letras.
2. Crea char `objetivo` (la letra a contar).
3. Crea `char[] letras` a partir de la palabra.
4. Crea int `cantidad` empezando en 0.
5. Usa un **`for`**. Si el char actual es igual a `objetivo`, suma 1.
6. Usa un **`while`** para imprimir cada carácter.
7. Crea String `reporte` concatenando palabra, letra y conteo.
8. Crea String `estado` con un ternario: encontrado vs not encontrado (`cantidad > 0`).

## Listo cuando
Si la palabra es banana y la letra es a, cantidad es 3.

## Cómo ejecutar

Sigue estos pasos. No ejecutes los comandos desde una carpeta cualquiera.

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-32-cantidad-letter
```

### 3) Compila: `javac Starter-es.java`
### 4) Ejecuta: `java Starter` (no `java Starter-es.java`)
