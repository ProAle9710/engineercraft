use crate::i18n::Lang;

pub struct Release {
    pub version: &'static str,
    pub es: &'static [&'static str],
    pub en: &'static [&'static str],
}

/// Añade un bloque arriba al publicar (versión = CARGO_PKG_VERSION).
pub const RELEASES: &[Release] = &[
    Release {
        version: "0.2.7",
        es: &[
            "Los programas con mucha salida ya no se marcan como Timeout por error.",
            "Al salir del examen vuelves al ejercicio en el que estabas.",
            "Actualizador más robusto: tiempo límite, tope de tamaño y descarga en carpeta privada.",
        ],
        en: &[
            "Programs with large output are no longer wrongly reported as Timeout.",
            "Leaving the exam returns you to the exercise you were on.",
            "Sturdier updater: timeout, size cap and download to a private folder.",
        ],
    },
    Release {
        version: "0.2.6",
        es: &[
            "Examen final (tarea 47): en su propia sección, con modo examen que oculta ejercicios y autocompletado.",
            "Datos fijos + bloque de EVALUACIÓN que califica cada inciso y da NOTA=x/7 con APROBADO/REPROBADO.",
            "El examen nunca se restaura al abrir la app: hay que confirmar para iniciarlo.",
        ],
        en: &[
            "Final exam (task 47): its own section, with exam mode that hides exercises and autocomplete.",
            "Fixed data + EVALUATION block that grades each item and shows NOTA=x/7 with pass/fail.",
            "The exam never restores on startup: you must confirm to begin it.",
        ],
    },
    Release {
        version: "0.2.5",
        es: &[
            "Paso a paso con depurador real (JDI): los arreglos muestran sus valores en una línea, como [1, 4, 5].",
            "Errores al escribir mucho más rápidos: compilación en memoria sin arrancar javac cada vez.",
            "Las líneas con error ya no invierten colores: texto y cursor siempre legibles.",
            "El panel de variables ya no salta ni parpadea al avanzar con F10.",
        ],
        en: &[
            "Step debug with a real JDI debugger: arrays show their values on one line, like [1, 4, 5].",
            "Much faster live error checking: in-memory compilation, no javac spawn per keystroke.",
            "Error lines no longer invert colors: text and cursor stay readable.",
            "The variables panel no longer jumps or flickers when stepping with F10.",
        ],
    },
    Release {
        version: "0.2.3",
        es: &[
            "Ejercicios en español de verdad: cada tarea tiene Starter-es.java con comentarios e identificadores en español.",
            "Los TASK-es.md usan los mismos nombres de variables que el código en español.",
            "La app recuerda el último ejercicio o práctica libre abierto y los borradores se guardan por idioma y lenguaje.",
            "Paso a paso: los arreglos ya aparecen en la lista de variables.",
        ],
        en: &[
            "Real Spanish exercises: every task now has Starter-es.java with Spanish comments and identifiers.",
            "TASK-es.md files now use the same variable names as the Spanish code.",
            "The app remembers the last open exercise or free practice, and drafts are saved per language and programming language.",
            "Step debug: arrays now appear in the variables watch.",
        ],
    },
    Release {
        version: "0.2.2",
        es: &[
            "Ya puedes borrar comillas y paréntesis autocerrados: el autocierre solo actúa al escribir.",
        ],
        en: &[
            "Auto-closed quotes and brackets delete normally now: auto-close only triggers while typing.",
        ],
    },
    Release {
        version: "0.2.1",
        es: &[
            "Selector Java / C# / Python: el mismo ejercicio en el otro lenguaje.",
            "Si falta JDK, .NET o Python: guía con winget/brew/apt y enlaces oficiales.",
            "Pasa a llamarse EngineerCraft (actualiza JavaCraft).",
            "Cierre automático de comillas y snippets if/for/while.",
            "Paso a paso (F10) también en C# y Python, con watch de variables.",
        ],
        en: &[
            "Java / C# / Python switcher: same exercise in the other language.",
            "Missing JDK, .NET or Python: guide with winget/brew/apt and official links.",
            "Renamed EngineerCraft (upgrades JavaCraft).",
            "Auto-close quotes and if/for/while snippets.",
            "Step debug (F10) now works in C# and Python too, with variable watch.",
        ],
    },
    Release {
        version: "0.1.6",
        es: &[
            "Cierre automático de comillas, paréntesis y llaves.",
            "Asignar String con = \" deja = \"\"; y el punto y coma.",
            "Tab en if / for / while / switch: cursor entre paréntesis y bloque { }.",
            "SIMPLE / AVANZADO: archivo Java completo + consola real.",
            "Tema claro/oscuro y Novedades al actualizar.",
        ],
        en: &[
            "Auto-close quotes, parentheses, and braces.",
            "String assign = \" becomes = \"\"; with semicolon.",
            "Tab on if / for / while / switch: caret in parens and { } block.",
            "SIMPLE / ADVANCED: full Java file + real console.",
            "Light/dark theme and What's New on update.",
        ],
    },
    Release {
        version: "0.1.5",
        es: &[
            "SIMPLE / AVANZADO: archivo Java completo + consola real.",
            "Tema claro/oscuro (icono sol/luna, esquina derecha).",
            "Pantalla Novedades al actualizar (clic en la versión).",
            "Autocomplete con explicación del método o tipo (Ctrl+Espacio).",
            "Práctica libre y copiar comentarios en el editor.",
        ],
        en: &[
            "SIMPLE / ADVANCED: full Java file + real console.",
            "Light/dark theme (sun/moon, top-right).",
            "What's New on update (click the version).",
            "Autocomplete docs for methods and types (Ctrl+Space).",
            "Free practice and copyable comments.",
        ],
    },
    Release {
        version: "0.1.4",
        es: &[
            "SIMPLE / AVANZADO: archivo Java completo + consola real.",
            "Tema claro/oscuro (icono sol/luna, esquina derecha).",
            "Autocomplete con explicación del método o tipo (Ctrl+Espacio).",
            "Práctica libre y copiar comentarios en el editor.",
            "Actualización desde GitHub Releases.",
        ],
        en: &[
            "SIMPLE / ADVANCED: full Java file + real console.",
            "Light/dark theme (sun/moon, top-right).",
            "Autocomplete docs for methods and types (Ctrl+Space).",
            "Free practice and copyable comments.",
            "Updates from GitHub Releases.",
        ],
    },
];

/// Releases más nuevos que `since` (última versión vista). Con `since` vacío
/// (instalación nueva) devuelve solo la entrada de `current`.
pub fn unseen(since: &str, current: &str) -> Vec<&'static Release> {
    if since.is_empty() {
        return RELEASES
            .iter()
            .find(|r| r.version == current)
            .into_iter()
            .collect();
    }
    let rels: Vec<&'static Release> = RELEASES
        .iter()
        .filter(|r| semver_gt(r.version, since))
        .collect();
    if rels.is_empty() {
        return RELEASES
            .iter()
            .find(|r| r.version == current)
            .into_iter()
            .collect();
    }
    rels
}

fn semver_gt(a: &str, b: &str) -> bool {
    fn parse(v: &str) -> (u32, u32, u32) {
        let mut it = v.split('.').map(|p| p.parse().unwrap_or(0));
        (
            it.next().unwrap_or(0),
            it.next().unwrap_or(0),
            it.next().unwrap_or(0),
        )
    }
    parse(a) > parse(b)
}

pub fn items(rel: &Release, lang: Lang) -> &'static [&'static str] {
    match lang {
        Lang::Es => rel.es,
        Lang::En => rel.en,
    }
}
