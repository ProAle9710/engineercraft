# Tarea 22 — array.length (¿cuántos elementos?)

Si prefieres inglés, abre `TASK.md`.

## Objetivo
Preguntarle a un arreglo cuántos elementos tiene.

## Diferencia importante

| Código | Se usa en | Significado |
|--------|-----------|-------------|
| `texto.longitud()` | String | método con `()` |
| `items.longitud` | arreglo | propiedad **sin** `()` |

```java
String[] items = {"A", "B", "C"};
int cantidad = items.longitud; // 3
```

Fíjate: **sin paréntesis** después de `longitud` en arreglos.

## Dónde trabajar
- Archivo: `Starter-es.java`

## Pasos

1. Crea String[] `usuarios` con 4 valores (práctica).
2. Crea int `cantidadUsuarios` usando `.longitud` del arreglo (nuevo — sin `()`).
3. Crea int[] `calificaciones` con 3 valores.
4. Crea int `cantidadCalificaciones` usando `.longitud`.
5. Crea boolean `tieneTresCalificaciones` (¿cantidadCalificaciones es igual a 3?).

## Listo cuando
Hayas usado `.longitud` (sin `()`) en arreglos y el programa corra.

## Cómo ejecutar

Sigue estos pasos. No ejecutes los comandos desde una carpeta cualquiera.

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-22-array-length
```

### 3) Compila: `javac Starter-es.java`
### 4) Ejecuta: `java Starter` (no `java Starter-es.java`)
