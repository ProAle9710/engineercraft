# Tarea 06 — Lógica simple (if / else)

Si prefieres inglés, abre `TASK.md`.

## Objetivo
Usar un boolean para elegir qué mensaje mostrar.

## Idea

```java
if (estaLloviendo) {
    consejo = "Take an umbrella";
} else {
    consejo = "Enjoy the sun";
}
```

## Dónde trabajar
- Archivo: `Starter-es.java`

## Pasos

1. Crea boolean `estaLloviendo`.
2. Crea String `consejo` (empieza vacío).
3. Dentro del `if / else`, asigna `consejo` correctamente.

## Listo cuando
- Si `estaLloviendo` es `true`, consejo es `"Take an umbrella"`.
- Si `estaLloviendo` es `false`, consejo es `"Enjoy the sun"`.

## Cómo ejecutar

Sigue estos pasos. No ejecutes los comandos desde una carpeta cualquiera.

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-06-simple-logic
```

### 3) Compila

```bash
javac Starter-es.java
```

### 4) Ejecuta

```bash
java Starter
```

- Correcto: `java Starter`
- Incorrecto: `java Starter-es.java`
