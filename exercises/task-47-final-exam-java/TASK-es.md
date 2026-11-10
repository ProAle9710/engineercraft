# Tarea 47 — EXAMEN FINAL (Java): Sistema de registros de estudiantes

## Enunciado
Una escuela guarda tres arreglos paralelos de 6 estudiantes: `nombres`,
`calificaciones` (0-100) y `faltas` — ya declarados en `Starter-es.java`,
no los cambies. Con esos datos debes calcular e imprimir un reporte
completo de la clase.

Escribe **toda** tu lógica dentro de `main`, debajo de los datos. Tú
decides cómo resolver cada parte — el examen no te dice qué estructuras usar.

## Incisos — imprime cada resultado con su etiqueta EXACTA

a) `PROM=` + el promedio de la clase **con 2 decimales**.
b) `MAX=` + nombre del mejor + `:` + nota · `MIN=` + nombre del peor + `:` + nota.
c) `APROBADOS=` cuántos aprobaron (nota ≥ 60) · `RIESGO=` cuántos tienen ≥ 3
   faltas · `HONOR=` cuántos aprobaron con menos de 3 faltas.
d) `LETRA=` la nota más alta en letra: A ≥ 90, B ≥ 80, C ≥ 70, si no D.
e) `INDICE=` la posición de `nombres[0]` buscada en el arreglo (o -1).
f) Una línea por estudiante en este formato exacto:
   `Ana | 85 | faltas:2 | APROBADO`
   Estados: `REPROBADO` si nota < 60, `REPROBADO-RIESGO` si además faltas ≥ 3,
   `APROBADO-RIESGO` si aprobó con faltas ≥ 3, si no `APROBADO`.
g) `DECISION=` `SEMESTRE CERRADO` si aprobó más de la mitad Y nadie está
   en riesgo, si no `REQUIERE REVISION`.

## Calificación
La app revisa tu salida línea por línea. Las líneas esperadas están en el
bloque comentado arriba de `Starter-es.java` — las tuyas deben coincidir todas.

## Cómo ejecutar

### 1) Abre una consola (terminal)

- **VS Code**: menú **Terminal → New Terminal**
- **IntelliJ IDEA**: menú **View → Tool Windows → Terminal**
- O abre **PowerShell** / **Símbolo del sistema** en Windows

### 2) Entra a ESTA carpeta

```bash
cd student-tasks\task-47-final-exam-java
```

### 3) Compila: `javac Starter-es.java`
### 4) Ejecuta: `java Starter`
