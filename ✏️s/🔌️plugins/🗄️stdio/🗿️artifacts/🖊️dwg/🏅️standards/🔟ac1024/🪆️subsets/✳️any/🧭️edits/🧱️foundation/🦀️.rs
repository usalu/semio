//! 🧱️ Shared DWG edit types and validation.
use semio_s_artifact_stdio_dwg_mutations::standards::v_ac1024::subsets::any::schema::mutations::DwgMutation;
use semio_ui_locale::LocalizedLabel;
#[path = "../📐️geometry/🦀️.rs"]
pub mod geometry;
use geometry::Point;

//#region 🔖️Outcome
/// ✅️ The mutations an operation raises and the handles to select afterwards.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DwgEdit {
    pub mutations: Vec<DwgMutation>,
    pub selection: Vec<u64>,
}

impl DwgEdit {
    /// 🕳️ Whether nothing changes.
    pub fn is_empty(&self) -> bool {
        self.mutations.is_empty()
    }

    /// 🔔️ Every put and removed handle, and every block record whose owned entities changed.
    pub fn changed_handles(&self) -> Vec<u64> {
        let mut handles = Vec::new();
        for mutation in &self.mutations {
            if let DwgMutation::EditObjects(edit) = mutation {
                handles.extend(edit.put.iter().map(|put| put.object.handle));
                handles.extend(edit.removed.iter().copied());
                handles.extend(edit.owned.iter().map(|splice| splice.owner));
            }
        }
        handles.sort_unstable();
        handles.dedup();
        handles
    }
}

/// 🚫️ Why an operation is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DwgEditFault {
    NonFinite,
    Degenerate,
    OutOfRange,
    EmptySelection,
    MissingObject,
    NotAnEntity,
    Unsupported,
    LockedLayer,
    NoIntersection,
    InvalidName,
    DuplicateName,
    LayerZero,
    CurrentLayer,
    InUse,
    BrokenDocument,
    InvalidClipboard,
}

impl DwgEditFault {
    /// 🏷️ The stable code.
    pub fn code(&self) -> &'static str {
        match self {
            Self::NonFinite => "non-finite",
            Self::Degenerate => "degenerate",
            Self::OutOfRange => "out-of-range",
            Self::EmptySelection => "empty-selection",
            Self::MissingObject => "missing-object",
            Self::NotAnEntity => "not-an-entity",
            Self::Unsupported => "unsupported",
            Self::LockedLayer => "locked-layer",
            Self::NoIntersection => "no-intersection",
            Self::InvalidName => "invalid-name",
            Self::DuplicateName => "duplicate-name",
            Self::LayerZero => "layer-zero",
            Self::CurrentLayer => "current-layer",
            Self::InUse => "in-use",
            Self::BrokenDocument => "broken-document",
            Self::InvalidClipboard => "invalid-clipboard",
        }
    }

    /// 🌐️ The message in every supported language.
    pub fn label(&self) -> LocalizedLabel {
        let (en, de) = match self {
            Self::NonFinite => ("Enter finite numbers.", "Bitte endliche Zahlen eingeben."),
            Self::Degenerate => ("The result would have no size.", "Das Ergebnis hätte keine Ausdehnung."),
            Self::OutOfRange => ("The value is out of range.", "Der Wert liegt ausserhalb des zulässigen Bereichs."),
            Self::EmptySelection => ("Select at least one object.", "Mindestens ein Objekt auswählen."),
            Self::MissingObject => ("The object no longer exists.", "Das Objekt ist nicht mehr vorhanden."),
            Self::NotAnEntity => ("The object is not a drawing entity.", "Das Objekt ist kein Zeichnungselement."),
            Self::Unsupported => ("This operation does not support this kind of object.", "Dieser Befehl unterstützt diese Objektart nicht."),
            Self::LockedLayer => ("The layer is locked.", "Der Layer ist gesperrt."),
            Self::NoIntersection => ("The objects do not meet there.", "Die Objekte schneiden sich dort nicht."),
            Self::InvalidName => ("The name is empty or contains characters that are not allowed.", "Der Name ist leer oder enthält unzulässige Zeichen."),
            Self::DuplicateName => ("The name is already in use.", "Der Name ist bereits vergeben."),
            Self::LayerZero => ("Layer 0 cannot be renamed or deleted.", "Layer 0 kann nicht umbenannt oder gelöscht werden."),
            Self::CurrentLayer => ("This is not possible for the current layer.", "Für den aktuellen Layer ist das nicht möglich."),
            Self::InUse => ("It is still in use.", "Wird noch verwendet."),
            Self::BrokenDocument => ("The drawing lacks a standard object needed for this.", "Der Zeichnung fehlt ein dafür nötiges Standardobjekt."),
            Self::InvalidClipboard => ("The clipboard holds no drawing content.", "Die Zwischenablage enthält keinen Zeichnungsinhalt."),
        };
        LocalizedLabel::native(en, de)
    }
}

impl std::fmt::Display for DwgEditFault {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.code())
    }
}

impl std::error::Error for DwgEditFault {}

pub type DwgEditResult = Result<DwgEdit, DwgEditFault>;
//#endregion 🔖️Outcome

//#region 🔖️Arguments
/// 🗺️ Where new entities go: model space, a layout (its layout object or block record handle) or a block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DwgEditSpace {
    #[default]
    Model,
    Layout(u64),
    Block(u64),
}

/// 🎨️ An entity or layer colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DwgEditColor {
    ByLayer,
    ByBlock,
    Aci(u8),
    True(u32),
}

/// ┈️ An entity linetype.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DwgEditLinetype {
    ByLayer,
    ByBlock,
    Continuous,
    Named(u64),
}

/// ▬️ An entity or layer lineweight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DwgEditLineweight {
    ByLayer,
    ByBlock,
    Default,
    Millimetres(f64),
}

/// 📍️ One polyline vertex with the bulge of the segment that leaves it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DwgEditVertex {
    pub point: [f64; 2],
    pub bulge: f64,
}

const LINEWEIGHTS: [f64; 24] = [0.0, 0.05, 0.09, 0.13, 0.15, 0.18, 0.2, 0.25, 0.3, 0.35, 0.4, 0.5, 0.53, 0.6, 0.7, 0.8, 0.9, 1.0, 1.06, 1.2, 1.4, 1.58, 2.0, 2.11];

/// ▬️ The DWG lineweight code of a choice; millimetres snap to the nearest standard width.
pub fn lineweight_code(weight: DwgEditLineweight) -> Result<u8, DwgEditFault> {
    Ok(match weight {
        DwgEditLineweight::ByLayer => 29,
        DwgEditLineweight::ByBlock => 30,
        DwgEditLineweight::Default => 31,
        DwgEditLineweight::Millimetres(value) => {
            finite(&[value])?;
            if !(0.0..=2.11).contains(&value) {
                return Err(DwgEditFault::OutOfRange);
            }
            LINEWEIGHTS.iter().enumerate().min_by(|a, b| (a.1 - value).abs().total_cmp(&(b.1 - value).abs())).map_or(31, |(code, _)| code as u8)
        }
    })
}

pub fn finite(values: &[f64]) -> Result<(), DwgEditFault> {
    values.iter().all(|value| value.is_finite()).then_some(()).ok_or(DwgEditFault::NonFinite)
}

pub fn finite_points(points: &[Point]) -> Result<(), DwgEditFault> {
    points.iter().try_for_each(|point| finite(point))
}

pub fn positive(value: f64) -> Result<f64, DwgEditFault> {
    finite(&[value])?;
    (value > geometry::EPSILON).then_some(value).ok_or(DwgEditFault::Degenerate)
}

pub fn valid_name(name: &str) -> Result<&str, DwgEditFault> {
    let trimmed = name.trim();
    (!trimmed.is_empty() && trimmed.chars().count() <= 255 && !trimmed.chars().any(|c| c.is_control() || "<>/\\\":;?*|,=`".contains(c))).then_some(trimmed).ok_or(DwgEditFault::InvalidName)
}

pub fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}
//#endregion 🔖️Arguments

