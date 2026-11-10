# Tarea 16 — El punto ( . ) en una variable

Si prefieres inglés, abre `TASK.md`.

## Objetivo
Aprender que una variable no es solo una caja con un valor.
En Java, algunos tipos (como `String`) también pueden **hacer acciones**.
Esas acciones se llaman con un **punto** `.`

## Idea nueva: el punto

```java
String nombre = "Ana";
int tamano = nombre.longitud();
```

Qué pasa:

1. `nombre` guarda el texto `"Ana"`.
2. El **punto** `.` significa: "usa algo que pertenece a esta variable".
3. `longitud()` es una **acción** (un **método**) que cuenta los caracteres.
4. Para `"Ana"`, `tamano` queda en `3`.

Así: `variable.metodo()`

- Izquierda del punto = la variable
- Derecha del punto = la acción

## Importante

- Escribes los paréntesis `()` aunque no haya nada adentro: `longitud()`
- Esto NO es matemática. El punto no es multiplicación.
- Los `int` no usan `.longitud()` igual. Esta tarea es de `String`.

## Dónde trabajar
- Archivo: `Starter-es.java`

## Pasos

1. Crea un String `nombreCompleto` con tu nombre (ya sabes cómo).
2. Crea int `numeroLetras` usando `.longitud()` en `nombreCompleto` (nuevo — mira el ejemplo).
3. Crea un String `saludo`.
4. Crea int `tamanoSaludo` usando `.longitud()` en `saludo`.
5. El print ya está hecho. Revisa que los números tengan sentido.

## Listo cuando
Hayas usado el punto `.` al menos dos veces con `.longitud()` y el programa corra.

## Cómo ejecutar

Sigue estos pasos. No ejecutes los comandos desde una carpeta cualquiera.

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-16-the-dot-operator
```

### 3) Compila: `javac Starter-es.java`
### 4) Ejecuta: `java Starter` (no `java Starter-es.java`)
