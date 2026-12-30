//! ✍️ The refusals of the text drafts on the property sheet: each names its cause in English and German and the draft line at which it stands.

use semio_framework_diagnostic::TextSpan;
use semio_plugin::{Fault, FaultCode, FaultOrigin};
use semio_s_artifact_norm_iso16757_model::part_2::{OccurrenceCountError, ShapeFingerprintError};
use semio_ui_locale::LocalizedLabel;

/// 🚫️ One cause for which a draft is not written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftCause {
    Label,
    ExtraLine,
    ConditionId,
    ConditionIdTaken,
    PropertyMissing,
    PropertyTwice,
    PropertyKind,
    Operator,
    Number,
    TargetMissing,
    GeometryId,
    Recognition,
    Assessor,
    AssessedAt,
    ResultMissing,
    ClassMissing,
    ShapeMissing,
    ShapeEmpty,
    ShapeCycle,
    ShapeSize,
    ShapeParameters,
    ShapeBoolean,
    ShapeNumber,
}

impl DraftCause {
    pub const ALL: [Self; 23] = [
        Self::Label, Self::ExtraLine, Self::ConditionId, Self::ConditionIdTaken, Self::PropertyMissing, Self::PropertyTwice, Self::PropertyKind, Self::Operator,
        Self::Number, Self::TargetMissing, Self::GeometryId, Self::Recognition, Self::Assessor, Self::AssessedAt, Self::ResultMissing, Self::ClassMissing,
        Self::ShapeMissing, Self::ShapeEmpty, Self::ShapeCycle, Self::ShapeSize, Self::ShapeParameters, Self::ShapeBoolean, Self::ShapeNumber,
    ];

    /// 🗣️ The code, the English and the German notice; `{value}` stands for the refused entry.
    const fn notice(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Label => ("norm.iso16757.draft-label", "Line {value} of the draft is missing or does not begin with its label and an equals sign.", "Zeile {value} des Entwurfs fehlt oder beginnt nicht mit ihrer Feldbezeichnung und einem Gleichheitszeichen."),
            Self::ExtraLine => ("norm.iso16757.draft-extra-line", "Line {value} of the draft is one too many. Remove it.", "Zeile {value} des Entwurfs ist zu viel. Diese Zeile entfernen."),
            Self::ConditionId => ("norm.iso16757.draft-condition-id", "The condition needs an ID without control characters.", "Die Bedingung braucht eine ID ohne Steuerzeichen."),
            Self::ConditionIdTaken => ("norm.iso16757.draft-condition-id-taken", "Another condition already has the ID '{value}'.", "Eine andere Bedingung hat bereits die ID '{value}'."),
            Self::PropertyMissing => ("norm.iso16757.draft-property-missing", "The catalogue defines no property with the ID '{value}'.", "Der Katalog definiert keine Eigenschaft mit der ID '{value}'."),
            Self::PropertyTwice => ("norm.iso16757.draft-property-twice", "The catalogue defines the property ID '{value}' more than once.", "Der Katalog definiert die Eigenschafts-ID '{value}' mehrfach."),
            Self::PropertyKind => ("norm.iso16757.draft-property-kind", "The property '{value}' holds no decimal number.", "Die Eigenschaft '{value}' enthält keine Dezimalzahl."),
            Self::Operator => ("norm.iso16757.draft-operator", "'{value}' is no operator. Use equal, not equal, less than or greater than.", "'{value}' ist kein Operator. Gleich, ungleich, kleiner als oder größer als verwenden."),
            Self::Number => ("norm.iso16757.draft-number", "'{value}' is no finite number with a decimal point.", "'{value}' ist keine endliche Zahl mit Dezimalpunkt."),
            Self::TargetMissing => ("norm.iso16757.draft-target-missing", "The row this draft belongs to no longer exists.", "Die Zeile, zu der dieser Entwurf gehört, existiert nicht mehr."),
            Self::GeometryId => ("norm.iso16757.draft-geometry-id", "Recognition, assessor and time need a geometry ID. Clear all fields to remove the association.", "Erkennung, Prüfperson und Zeit brauchen eine Geometrie-ID. Zum Entfernen der Zuordnung alle Felder leeren."),
            Self::Recognition => ("norm.iso16757.draft-recognition", "'{value}' is no recognition result. Use recognized or not recognized.", "'{value}' ist kein Erkennungsergebnis. Erkannt oder nicht erkannt verwenden."),
            Self::Assessor => ("norm.iso16757.draft-assessor", "A recognition result needs an assessor.", "Ein Erkennungsergebnis braucht eine Prüfperson."),
            Self::AssessedAt => ("norm.iso16757.draft-assessed-at", "'{value}' is no UTC time such as 2026-12-10T12:00:00Z.", "'{value}' ist keine UTC-Zeit wie 2026-12-10T12:00:00Z."),
            Self::ResultMissing => ("norm.iso16757.draft-result-missing", "An assessor or a time needs a recognition result.", "Eine Prüfperson oder eine Zeit braucht ein Erkennungsergebnis."),
            Self::ClassMissing => ("norm.iso16757.draft-class-missing", "The product '{value}' has no product class to assess, because its series is not in the catalogue.", "Das Produkt '{value}' hat keine Produktklasse zum Beurteilen, weil seine Serie nicht im Katalog steht."),
            Self::ShapeMissing => ("norm.iso16757.draft-shape-missing", "There is no geometry object '{value}'.", "Es gibt kein Geometrieobjekt '{value}'."),
            Self::ShapeEmpty => ("norm.iso16757.draft-shape-empty", "The geometry object '{value}' has no detailed body to assess.", "Das Geometrieobjekt '{value}' hat keinen Detailkörper zum Beurteilen."),
            Self::ShapeCycle => ("norm.iso16757.draft-shape-cycle", "The references of the geometry object '{value}' lead back to it.", "Die Verweise des Geometrieobjekts '{value}' führen auf es zurück."),
            Self::ShapeSize => ("norm.iso16757.draft-shape-size", "The shape of the geometry object '{value}' has more nodes than this application reads.", "Die Form des Geometrieobjekts '{value}' hat mehr Knoten, als diese Anwendung liest."),
            Self::ShapeParameters => ("norm.iso16757.draft-shape-parameters", "The geometry object '{value}' takes dimensions from parameters. Only a shape with fixed dimensions can be assessed.", "Das Geometrieobjekt '{value}' bezieht Maße aus Parametern. Nur eine Form mit festen Maßen kann beurteilt werden."),
            Self::ShapeBoolean => ("norm.iso16757.draft-shape-boolean", "The shape of the geometry object '{value}' has a boolean node without children.", "Die Form des Geometrieobjekts '{value}' hat einen booleschen Knoten ohne Kinder."),
            Self::ShapeNumber => ("norm.iso16757.draft-shape-number", "The shape of the geometry object '{value}' has a number that is not finite.", "Die Form des Geometrieobjekts '{value}' hat eine Zahl, die nicht endlich ist."),
        }
    }

    pub const fn code(self) -> &'static str {
        self.notice().0
    }
}

/// 📍️ A refused draft: its cause, the line it stands at and the refused entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftFault {
    pub cause: DraftCause,
    pub line: Option<u32>,
    pub value: String,
}

const MAX_SHOWN: usize = 80;

impl DraftFault {
    /// 📍️ A refusal of the entry `value` in the draft line `line`, counted from 1.
    pub fn at(cause: DraftCause, line: u32, value: &str) -> Self {
        Self { line: Some(line), ..Self::whole(cause, value) }
    }

    /// 📄️ A refusal that belongs to no single line.
    pub fn whole(cause: DraftCause, value: &str) -> Self {
        Self { cause, line: None, value: value.chars().take(MAX_SHOWN).collect() }
    }

    /// 🧊️ The refusal of the shape of `geometry`, named in the draft line `line`.
    pub fn shape(error: &ShapeFingerprintError, geometry: &str, line: u32) -> Self {
        let (cause, object) = match error {
            ShapeFingerprintError::Traversal(OccurrenceCountError::MissingGeometry(id)) => (DraftCause::ShapeMissing, id.as_str()),
            ShapeFingerprintError::Traversal(OccurrenceCountError::MissingShape(id)) => (DraftCause::ShapeEmpty, id.as_str()),
            ShapeFingerprintError::Traversal(OccurrenceCountError::CyclicReference(id)) => (DraftCause::ShapeCycle, id.as_str()),
            ShapeFingerprintError::Traversal(OccurrenceCountError::WorkLimit | OccurrenceCountError::Cancelled) => (DraftCause::ShapeSize, geometry),
            ShapeFingerprintError::ParameterBindings(id) => (DraftCause::ShapeParameters, id.as_str()),
            ShapeFingerprintError::EmptyBoolean => (DraftCause::ShapeBoolean, geometry),
            ShapeFingerprintError::NonFiniteNumber => (DraftCause::ShapeNumber, geometry),
        };
        Self::at(cause, line, object)
    }
}

impl From<DraftFault> for Fault {
    fn from(refused: DraftFault) -> Self {
        let code = refused.cause.code();
        let mut fault = Fault::new(FaultOrigin::App, FaultCode::new(code), code).with_param("value", refused.value);
        fault.span = refused.line.map(|line| TextSpan::at(line, 1));
        fault
    }
}

/// 📢️ The notice of every refused draft.
pub fn notices() -> impl Iterator<Item = (&'static str, LocalizedLabel)> {
    DraftCause::ALL.into_iter().map(|cause| {
        let (code, en, de) = cause.notice();
        (code, LocalizedLabel::native(en, de))
    })
}

/// 📝️ The entries of a draft whose lines read `label = entry`, each label in either language; a missing, renamed or further line is refused by its number.
pub fn entries<'a, const N: usize>(text: &'a str, english: &[&str; N], german: &[&str; N]) -> Result<[&'a str; N], DraftFault> {
    let mut lines = text.lines();
    let mut found = [""; N];
    for (index, entry) in found.iter_mut().enumerate() {
        let number = index as u32 + 1;
        let (label, value) = lines.next().and_then(|line| line.split_once('=')).ok_or_else(|| DraftFault::at(DraftCause::Label, number, &number.to_string()))?;
        if label.trim() != english[index] && label.trim() != german[index] {
            return Err(DraftFault::at(DraftCause::Label, number, &number.to_string()));
        }
        *entry = value.trim();
    }
    match lines.next() {
        Some(_) => Err(DraftFault::at(DraftCause::ExtraLine, N as u32 + 1, &(N + 1).to_string())),
        None => Ok(found),
    }
}

