# Tarea 05 — Cambiar valores y concatenar Strings

Si prefieres inglés, abre `TASK.md`.

## Objetivo
1) Cambiar una variable después de crearla.
2) Unir Strings con `+` para armar un texto más largo.

## Cambiar un valor

```java
int vidas = 3;
vidas = 2; // ahora es 2
```

## Concatenación (unir texto)

```java
String a = "Welcome";
String b = " player";
String textoFinal = a + b; // "Welcome player"
```

Puedes unir varias piezas:

```java
String completo = "User: " + "Ana" + " | Level: " + 5;
// Resultado: "User: Ana | Level: 5"
```

Los números también se pueden concatenar a un String. Java los convierte en texto.

## Dónde trabajar
- Archivo: `Starter-es.java`

## Pasos

1. Crea String `mensaje` con Hello (práctica).
2. Crea int `puntos` en 0 (práctica).
3. Cambia `mensaje` a Welcome (nuevo: reasignar, sin el tipo otra vez).
4. Cambia `puntos` a 10.
5. Crea String `textoFinal` concatenando `mensaje` y ` player`.
6. Crea un String más largo `textoLargo` concatenando `textoFinal`, has, `puntos` y más texto.
   Idea esperada: Welcome player has 10 puntos today.

## Listo cuando
`textoLargo` sea un String largo armado con varios `+`.

## Cómo ejecutar

Sigue estos pasos. No ejecutes los comandos desde una carpeta cualquiera.

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-05-rename-and-reuse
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
