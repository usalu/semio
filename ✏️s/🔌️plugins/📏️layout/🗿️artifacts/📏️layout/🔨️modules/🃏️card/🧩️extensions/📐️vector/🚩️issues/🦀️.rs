//! 🚩️ One warning per unsupported or bounded feature, in every language.

use semio_s_artifact_layout_card::{CardIssue, CardSeverity};

const TEXTS: &[(&str, &str, &str)] = &[
    ("vector.empty", "There is no drawing yet: link an SVG file or type SVG source.", "Noch keine Zeichnung: eine SVG-Datei verknüpfen oder SVG-Quelltext eingeben."),
    ("vector.encoding", "The linked file is not UTF-8 or UTF-16 text; save it as plain SVG.", "Die verknüpfte Datei ist kein UTF-8- oder UTF-16-Text; als einfaches SVG speichern."),
    ("vector.compressed", "Compressed SVG (svgz) is not supported; save it as plain SVG.", "Komprimiertes SVG (svgz) wird nicht unterstützt; als einfaches SVG speichern."),
    ("vector.too-large", "The file is too large to draw.", "Die Datei ist zu groß zum Zeichnen."),
    ("vector.syntax", "The text is not well-formed XML.", "Der Text ist kein wohlgeformtes XML."),
    ("vector.not-svg", "The text is not an SVG drawing.", "Der Text ist keine SVG-Zeichnung."),
    ("vector.limit", "The drawing is too complex; parts of it were left out.", "Die Zeichnung ist zu komplex; Teile wurden ausgelassen."),
    ("vector.gradient", "Gradients are not supported; their average color is used.", "Verläufe werden nicht unterstützt; ihre Durchschnittsfarbe wird verwendet."),
    ("vector.pattern", "Patterns are not supported; a solid color is used.", "Muster werden nicht unterstützt; eine Vollfarbe wird verwendet."),
    ("vector.filter", "Filters are not supported and were ignored.", "Filter werden nicht unterstützt und wurden ignoriert."),
    ("vector.mask", "Masks are not supported; the content is drawn unmasked.", "Masken werden nicht unterstützt; der Inhalt wird ohne Maske gezeichnet."),
    ("vector.marker", "Line markers are not supported and were left out.", "Linienmarkierungen werden nicht unterstützt und wurden ausgelassen."),
    ("vector.blend", "Blend modes are not supported; normal blending is used.", "Mischmodi werden nicht unterstützt; es wird normal gemischt."),
    ("vector.vector-effect", "Non-scaling strokes are not supported; strokes scale with the drawing.", "Nicht skalierende Konturen werden nicht unterstützt; Konturen skalieren mit."),
    ("vector.script", "Scripts are not run.", "Skripte werden nicht ausgeführt."),
    ("vector.animation", "Animations are not played; the still drawing is shown.", "Animationen werden nicht abgespielt; das Standbild wird gezeigt."),
    ("vector.external", "References outside the file are never loaded.", "Verweise außerhalb der Datei werden nie geladen."),
    ("vector.image", "Embedded images are not supported; a grey box stands in.", "Eingebettete Bilder werden nicht unterstützt; ein grauer Kasten steht dafür."),
    ("vector.foreign-object", "Foreign objects are not supported and were left out.", "Fremdobjekte werden nicht unterstützt und wurden ausgelassen."),
    ("vector.element", "Unsupported elements were left out.", "Nicht unterstützte Elemente wurden ausgelassen."),
    ("vector.css", "Only simple style sheet selectors are supported; other rules were ignored.", "Nur einfache Stylesheet-Selektoren werden unterstützt; andere Regeln wurden ignoriert."),
    ("vector.clip", "A clip path on a shape inside a clip path was ignored.", "Ein Beschneidungspfad auf einer Form innerhalb eines Beschneidungspfads wurde ignoriert."),
    ("vector.font", "A font is missing; bars stand in for the text.", "Eine Schrift fehlt; Balken stehen für den Text."),
    ("vector.font-style", "Bold and italic text is drawn in the regular face.", "Fetter und kursiver Text wird im normalen Schnitt gezeichnet."),
    ("vector.text-feature", "Text on a path, rotated letters, spacing and decoration are not supported.", "Text auf Pfaden, gedrehte Buchstaben, Sperrung und Verzierungen werden nicht unterstützt."),
];

/// 🏷️ The issue named `code`.
pub fn issue(code: &str, severity: CardSeverity) -> CardIssue {
    let &(code, en, de) = TEXTS.iter().find(|text| text.0 == code).unwrap_or(&TEXTS[5]);
    CardIssue { code, severity, en: en.into(), de: de.into() }
}

/// 🗒️ The warnings of one drawing, each code once, in order of discovery.
#[derive(Debug, Default)]
pub struct Issues(pub Vec<CardIssue>);

impl Issues {
    /// ➕️ Records `code` unless it is there.
    pub fn note(&mut self, code: &str) {
        if self.0.iter().all(|issue| issue.code != code) {
            self.0.push(issue(code, CardSeverity::Warning));
        }
    }
}
