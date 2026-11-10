# Task 47 — FINAL EXAM (Java): Student Records System

## Statement
A school keeps three parallel arrays for 6 students: `names`,
`scores` (0-100) and `absences` — already declared in `Starter.java`,
do not change them. With that data you must compute and print a
complete class report.

Write **all** your logic inside `main`, under the data. You decide how
to do each part — the exam does not tell you which structures to use.

## Items — print each result with its EXACT label

a) `AVG=` + the class average **with 2 decimals**.
b) `MAX=` + top student's name + `:` + score · `MIN=` + bottom student's name + `:` + score.
c) `PASS=` how many passed (score ≥ 60) · `RISKY=` how many have ≥ 3 absences ·
   `HONOR=` how many passed with fewer than 3 absences.
d) `GRADE=` the top score as a letter: A ≥ 90, B ≥ 80, C ≥ 70, else D.
e) `FOUND=` the position of `names[0]` searched inside the array (or -1).
f) One line per student in this exact format:
   `Ana | 85 | abs:2 | PASS`
   Statuses: `FAIL` if score < 60, `FAIL-RISKY` if it also has absences ≥ 3,
   `PASS-RISKY` if passed with absences ≥ 3, otherwise `PASS`.
g) `DECISION=` `SEMESTER CLOSED` if more than half passed AND nobody is
   risky, otherwise `NEEDS REVIEW`.

## Grading
The app checks your output line by line. The expected lines are in the
comment block at the top of `Starter.java` — yours must match them all.

## How to run

### 1) Open a console (terminal)

- **VS Code**: menu **Terminal → New Terminal**
- **IntelliJ IDEA**: menu **View → Tool Windows → Terminal**
- Or open **PowerShell** / **Command Prompt** on Windows

### 2) Go to THIS task folder

```bash
cd student-tasks\task-47-final-exam-java
```

### 3) Compile: `javac Starter.java`
### 4) Run: `java Starter`
