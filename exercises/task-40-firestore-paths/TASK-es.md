# Tarea 40 — Armar muchos paths de Firestore

Si prefieres inglés, abre `TASK.md`.

## Objetivo
A partir de un arreglo de ids, armar paths como `usuarios/u1`.

## Dónde trabajar
- Archivo: `Starter-es.java`

## Pasos

1. Crea String `nombreColeccion` con usuarios.
2. Crea String[] `ids` con 4 ids.
3. Crea String[] `rutas` con `new String[ids.longitud]`.
4. Llena cada `rutas[i]` con un **`for`** (concatenación).
5. Crea String `idBuscado`.
6. Busca con un **`while`** y asigna boolean `existe` (típico para buscar; `for` también es correcto).
7. Crea String `rutaBuscada` con un ternario: si existe, arma el ruta; si no, NOT_FOUND.
8. Imprime todos los paths con **`for`** o **`while`** (tú eliges — ambos correctos), luego rutaBuscada.

## Listo cuando
Se impriman cuatro paths, y rutaBuscada sea correcto tanto para un id real como para uno que no esté.

## Cómo ejecutar

Sigue estos pasos. No ejecutes los comandos desde una carpeta cualquiera.

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-40-firestore-paths
```

### 3) Compila: `javac Starter-es.java`
### 4) Ejecuta: `java Starter` (no `java Starter-es.java`)
