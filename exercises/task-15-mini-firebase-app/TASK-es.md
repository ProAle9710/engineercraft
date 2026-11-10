# Tarea 15 — Mini app Firebase (juntar todo)

Si prefieres inglés, abre `TASK.md`.

## Objetivo
Combinar variables Java + lógica simple + ideas iniciales de Firebase.

## Regla para guardar
Una nota se puede guardar solo si:
- `estaConectado` es `true` **y**
- (en esta tarea) usamos `puedeGuardar` a partir de `estaConectado`

## Dónde trabajar
- Archivo: `Starter-es.java`

## Pasos

### A) Config Firebase (demo)
1. Crea String `idProyecto` con class-demo.
2. Crea boolean `esModoDemo` en true.

### B) Usuario
3. Crea String `nombreUsuario`.
4. Crea boolean `estaConectado`.

### C) Documento nota
5. Crea String `idNota`.
6. Crea String `textoNota`.
7. Crea String `rutaNota` concatenando notes/ y idNota.

### D) Lógica
8. Crea boolean `puedeGuardar` a partir de `estaConectado`.
9. Asigna String `mensajeGuardado` con if/else:
   - Si puede guardar → Note listo to save to Firebase
   - Si no → Cannot save yet

## Listo cuando
Todas las variables usen tipos Java correctos y la lógica cumpla la regla.

## Cómo ejecutar

Sigue estos pasos. No ejecutes los comandos desde una carpeta cualquiera.

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-15-mini-firebase-app
```

### 3) Compila: `javac Starter-es.java`
### 4) Ejecuta: `java Starter` (no `java Starter-es.java`)
