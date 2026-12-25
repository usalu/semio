//! ⚠️ The named refusals and warnings of nesting interchange, in English and German.

/// 🗣️ The two languages reports and refusals are written in; there is no default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    En,
    De,
}

/// 📶️ Progress and cancellation: called with `(done, total)`; returning `false` cancels.
pub type Watch<'a> = &'a mut dyn FnMut(usize, usize) -> bool;

/// 🚫️ Why a foreign file was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Encoding,
    Malformed,
    UnsupportedUnit,
    UnsupportedElement,
    UnsupportedEntity,
    UnsupportedTransform,
    OpenContour,
    DegenerateContour,
    NonFinite,
    InvalidValue,
    MissingColumn,
    DuplicateId,
    ZoneOutsideStock,
    MissingBlock,
    Empty,
    Cancelled,
}

impl Refusal {
    /// 🔤️ The stable code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Encoding => "interchange.encoding",
            Self::Malformed => "interchange.malformed",
            Self::UnsupportedUnit => "interchange.unsupported-unit",
            Self::UnsupportedElement => "interchange.unsupported-element",
            Self::UnsupportedEntity => "interchange.unsupported-entity",
            Self::UnsupportedTransform => "interchange.unsupported-transform",
            Self::OpenContour => "interchange.open-contour",
            Self::DegenerateContour => "interchange.degenerate-contour",
            Self::NonFinite => "interchange.non-finite",
            Self::InvalidValue => "interchange.invalid-value",
            Self::MissingColumn => "interchange.missing-column",
            Self::DuplicateId => "interchange.duplicate-id",
            Self::ZoneOutsideStock => "interchange.zone-outside-stock",
            Self::MissingBlock => "interchange.missing-block",
            Self::Empty => "interchange.empty",
            Self::Cancelled => "interchange.cancelled",
        }
    }

    /// 💬️ The sentence in `language`.
    pub const fn message(self, language: Language) -> &'static str {
        let (en, de) = match self {
            Self::Encoding => ("the file is not UTF-8 text", "die Datei ist kein UTF-8-Text"),
            Self::Malformed => ("the file is malformed", "die Datei ist fehlerhaft aufgebaut"),
            Self::UnsupportedUnit => ("the length unit is not supported", "die Längeneinheit wird nicht unterstützt"),
            Self::UnsupportedElement => ("the element is not supported", "das Element wird nicht unterstützt"),
            Self::UnsupportedEntity => ("the entity is not supported", "das Objekt wird nicht unterstützt"),
            Self::UnsupportedTransform => ("the transformation is not supported", "die Transformation wird nicht unterstützt"),
            Self::OpenContour => ("a contour is not closed", "eine Kontur ist nicht geschlossen"),
            Self::DegenerateContour => ("a contour encloses no area", "eine Kontur umschließt keine Fläche"),
            Self::NonFinite => ("a number is not finite", "eine Zahl ist nicht endlich"),
            Self::InvalidValue => ("a value is invalid", "ein Wert ist ungültig"),
            Self::MissingColumn => ("a required column is missing", "eine Pflichtspalte fehlt"),
            Self::DuplicateId => ("an id occurs twice", "eine Id kommt doppelt vor"),
            Self::ZoneOutsideStock => ("a zone lies on no stock sheet", "eine Zone liegt auf keiner Materialtafel"),
            Self::MissingBlock => ("an inserted block is not defined", "ein eingefügter Block ist nicht definiert"),
            Self::Empty => ("the file contains nothing to import", "die Datei enthält nichts zum Importieren"),
            Self::Cancelled => ("the operation was cancelled", "der Vorgang wurde abgebrochen"),
        };
        match language {
            Language::En => en,
            Language::De => de,
        }
    }
}

/// 🧨️ One refusal with where and what.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterchangeError {
    pub refusal: Refusal,
    pub detail: String,
    pub line: Option<usize>,
}

impl InterchangeError {
    /// 🏗️ A refusal about `detail`.
    pub fn new(refusal: Refusal, detail: impl Into<String>) -> Self {
        Self { refusal, detail: detail.into(), line: None }
    }

    /// 📍️ The same refusal at a line.
    pub fn at(mut self, line: usize) -> Self {
        self.line = Some(line);
        self
    }

    /// 💬️ The localized message with the detail and line.
    pub fn localized(&self, language: Language) -> String {
        let line = match (self.line, language) {
            (Some(line), Language::En) => format!(" (line {line})"),
            (Some(line), Language::De) => format!(" (Zeile {line})"),
            (None, _) => String::new(),
        };
        format!("{}: {}{line}", self.refusal.message(language), self.detail)
    }
}

impl std::fmt::Display for InterchangeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {} / {}", self.refusal.code(), self.localized(Language::En), self.localized(Language::De))
    }
}

impl std::error::Error for InterchangeError {}

/// 🔔️ What an import dropped or assumed without refusing the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Warning {
    UnitAssumed,
    Ignored(String),
    UnknownColumn(String),
    Approximated(String),
}

impl Warning {
    /// 💬️ The sentence in `language`.
    pub fn localized(&self, language: Language) -> String {
        match (self, language) {
            (Self::UnitAssumed, Language::En) => "the file states no unit, millimetres or the format default were assumed".into(),
            (Self::UnitAssumed, Language::De) => "die Datei nennt keine Einheit, Millimeter oder die Formatvorgabe wurden angenommen".into(),
            (Self::Ignored(what), Language::En) => format!("ignored: {what}"),
            (Self::Ignored(what), Language::De) => format!("ignoriert: {what}"),
            (Self::UnknownColumn(name), Language::En) => format!("unknown column: {name}"),
            (Self::UnknownColumn(name), Language::De) => format!("unbekannte Spalte: {name}"),
            (Self::Approximated(what), Language::En) => format!("approximated: {what}"),
            (Self::Approximated(what), Language::De) => format!("angenähert: {what}"),
        }
    }
}

/// ⏱️ Calls `watch` and refuses when it cancels.
pub fn advance(watch: Watch<'_>, done: usize, total: usize) -> Result<(), InterchangeError> {
    if watch(done, total) {
        Ok(())
    } else {
        Err(InterchangeError::new(Refusal::Cancelled, format!("{done}/{total}")))
    }
}
