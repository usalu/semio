//! ⚠️ Why a rewrite is refused, named in English and German.
use std::fmt;

use semio_s_trinity_port_graph_rewriting::{Diagnostic, DiagnosticCode};

/// 🧱️ The kind of Puzzle 2D element a refusal names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Puzzle2dElement {
    Node,
    Handle,
    Edge,
}

impl Puzzle2dElement {
    fn words(self) -> [&'static str; 2] {
        match self {
            Self::Node => ["node", "Knoten"],
            Self::Handle => ["handle", "Anschluss"],
            Self::Edge => ["edge", "Kante"],
        }
    }
}

/// 🚫️ One named refusal; the document stays untouched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Puzzle2dRefusal {
    DuplicateId { element: Puzzle2dElement, id: String },
    AmbiguousHandle { handle: String },
    UnknownHandle { edge: String, handle: String },
    Rule(Diagnostic),
    StepLimit,
    SizeLimit,
    MatchLimit,
    ChangeLimit,
    ItemLimit,
    Cycle { start: u32, period: u32 },
    Cancelled,
    Locked { element: Puzzle2dElement, id: String },
    UnknownKind { element: Puzzle2dElement, kind: String },
    AbstractKind { kind: String },
    PortRequired { edge: String },
    UnknownElement { id: String },
    SameHandle { handle: String },
    HandleOccupied { handle: String },
    IncompatibleKinds { source: String, target: String },
    UnsupportedProperty { property: String },
    InvalidValue { property: String },
    Mutation { message: String },
}

impl Puzzle2dRefusal {
    pub(crate) fn rule(mut diagnostics: Vec<Diagnostic>) -> Self {
        diagnostics.truncate(1);
        Self::Rule(diagnostics.pop().unwrap_or(Diagnostic { code: DiagnosticCode::UnknownElement, element: None, severity: semio_s_trinity_port_graph_rewriting::Severity::Error }))
    }

    /// 🔖️ The stable name of this refusal.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::DuplicateId { .. } => "duplicate-id",
            Self::AmbiguousHandle { .. } => "ambiguous-handle",
            Self::UnknownHandle { .. } => "unknown-handle",
            Self::Rule(_) => "rule",
            Self::StepLimit => "step-limit",
            Self::SizeLimit => "size-limit",
            Self::MatchLimit => "match-limit",
            Self::ChangeLimit => "change-limit",
            Self::ItemLimit => "item-limit",
            Self::Cycle { .. } => "cycle",
            Self::Cancelled => "cancelled",
            Self::Locked { .. } => "locked",
            Self::UnknownKind { .. } => "unknown-kind",
            Self::AbstractKind { .. } => "abstract-kind",
            Self::PortRequired { .. } => "port-required",
            Self::UnknownElement { .. } => "unknown-element",
            Self::SameHandle { .. } => "same-handle",
            Self::HandleOccupied { .. } => "handle-occupied",
            Self::IncompatibleKinds { .. } => "incompatible-kinds",
            Self::UnsupportedProperty { .. } => "unsupported-property",
            Self::InvalidValue { .. } => "invalid-value",
            Self::Mutation { .. } => "mutation",
        }
    }

    /// 🗣️ The English and German wording, in that order.
    #[must_use]
    pub fn messages(&self) -> [String; 2] {
        let both = |en: &str, de: &str| [en.to_string(), de.to_string()];
        match self {
            Self::DuplicateId { element, id } => [format!("Two {}s share the id {id}.", element.words()[0]), format!("Die Id {id} ist mehrfach vergeben ({}).", element.words()[1])],
            Self::AmbiguousHandle { handle } => [format!("The handle id {handle} is ambiguous."), format!("Die Anschluss-Id {handle} ist mehrdeutig.")],
            Self::UnknownHandle { edge, handle } => [format!("Edge {edge} names the missing handle {handle}."), format!("Kante {edge} nennt den fehlenden Anschluss {handle}.")],
            Self::Rule(diagnostic) => {
                let code = format!("{:?}", diagnostic.code);
                let element = diagnostic.element.as_deref().unwrap_or("-");
                [format!("The rule is refused: {code} at {element}."), format!("Die Regel wird abgelehnt: {code} bei {element}.")]
            }
            Self::StepLimit => both("The rule did not finish within its step limit.", "Die Regel wurde nicht innerhalb ihrer Schrittgrenze fertig."),
            Self::SizeLimit => both("The rule grows the board beyond its size limit.", "Die Regel vergrößert die Fläche über ihre Größengrenze hinaus."),
            Self::MatchLimit => both("The rule has more matches than its limit.", "Die Regel hat mehr Treffer als ihre Grenze."),
            Self::ChangeLimit => both("The rewrite needs too many changes for one step.", "Die Umschreibung braucht zu viele Änderungen für einen Schritt."),
            Self::ItemLimit => both("The board is too large to rewrite.", "Die Fläche ist zu groß zum Umschreiben."),
            Self::Cycle { start, period } => [format!("The rule runs in a cycle of length {period} from step {start}."), format!("Die Regel dreht sich ab Schritt {start} im Kreis der Länge {period}.")],
            Self::Cancelled => both("The rewrite was cancelled.", "Die Umschreibung wurde abgebrochen."),
            Self::Locked { element, id } => [format!("The {} {id} is locked.", element.words()[0]), format!("Gesperrt: {} {id}.", element.words()[1])],
            Self::UnknownKind { element, kind } => [format!("The {} kind {kind} is unknown.", element.words()[0]), format!("Unbekannte Art ({}): {kind}.", element.words()[1])],
            Self::AbstractKind { kind } => [format!("The node kind {kind} is abstract."), format!("Die Knotenart {kind} ist abstrakt.")],
            Self::PortRequired { edge } => [format!("Connection {edge} needs a handle on both ends."), format!("Verbindung {edge} braucht an beiden Enden einen Anschluss.")],
            Self::UnknownElement { id } => [format!("The element {id} does not exist."), format!("Das Element {id} gibt es nicht.")],
            Self::SameHandle { handle } => [format!("Handle {handle} cannot connect to itself."), format!("Anschluss {handle} kann nicht mit sich selbst verbunden werden.")],
            Self::HandleOccupied { handle } => [format!("Handle {handle} is already connected."), format!("Anschluss {handle} ist bereits verbunden.")],
            Self::IncompatibleKinds { source, target } => [format!("Handle kinds {source} and {target} may not connect."), format!("Die Anschlussarten {source} und {target} dürfen nicht verbunden werden.")],
            Self::UnsupportedProperty { property } => [format!("The property {property} cannot be rewritten."), format!("Die Eigenschaft {property} kann nicht umgeschrieben werden.")],
            Self::InvalidValue { property } => [format!("Invalid value for {property}."), format!("Ungültiger Wert für {property}.")],
            Self::Mutation { message } => [format!("The change is refused: {message}."), format!("Die Änderung wird abgelehnt: {message}.")],
        }
    }
}

impl fmt::Display for Puzzle2dRefusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [english, german] = self.messages();
        write!(formatter, "{}: {english} / {german}", self.name())
    }
}

impl std::error::Error for Puzzle2dRefusal {}
