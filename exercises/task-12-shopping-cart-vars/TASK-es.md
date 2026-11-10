# Tarea 12 — Carrito con ternario + String largo

Si prefieres inglés, abre `TASK.md`.

## Objetivo
Calcular un total, elegir un valor con un **ternario**, y armar un recibo largo.

## Ternario para un número

```java
int totalFinal = tieneDescuento ? subtotal - 2 : subtotal;
```

Misma idea que if/else, pero en una línea, y **devuelve un valor**.

## Dónde trabajar
- Archivo: `Starter-es.java`

## Pasos

1. Crea String `nombreProducto`.
2. Crea int `precioUnitario`.
3. Crea int `cantidad`.
4. Crea int `subtotal` (precio por cantidad).
5. Crea boolean `tieneDescuento`.
6. Crea int `totalFinal` con un **ternario** (descuento de 2 si tieneDescuento, si no subtotal).
   El ejemplo de arriba es la idea nueva — escríbelo tú.
7. Crea String `etiquetaDescuento` con un ternario: YES o NO.
8. Crea String `recibo` concatenando varias piezas (usa `\n` para nueva línea).
   Incluye producto, unidad, cantidades, subtotal, descuento, total.

## Consejo
`\n` significa salto de línea dentro de un String.

## Listo cuando
`totalFinal` y `etiquetaDescuento` usen ternarios, y `recibo` sea un String largo.

## Cómo ejecutar

Sigue estos pasos. No ejecutes los comandos desde una carpeta cualquiera.

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-12-shopping-cart-vars
```

### 3) Compila: `javac Starter-es.java`
### 4) Ejecuta: `java Starter` (no `java Starter-es.java`)
