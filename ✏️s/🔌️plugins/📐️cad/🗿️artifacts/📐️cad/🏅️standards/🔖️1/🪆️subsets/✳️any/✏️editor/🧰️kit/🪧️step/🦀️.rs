//! 🪧️ What the last engagement step left for the HUD: stored as a language-neutral key in the window's state and worded
//! by the window in the viewer's language. A stored value that is no step key is an interaction state's name.

use crate::editor::cad::terminology::CadLabels;
use semio_s_artifact_cad_cad_interaction::{value_title, CommitRefusal, Quantity, RefusalReason};
use semio_ui_locale::{Locale, Terminology};

/// 🪧️ The outcome of one engagement step.
#[derive(Clone, Debug, PartialEq)]
pub enum CadStep {
    Idle,
    Moved,
    Copied,
    Rotated,
    Scaled,
    Nothing,
    /// ✋️ A confirmation the running tool cannot take yet.
    NotYet,
    /// ✋️ A confirmation without a running tool.
    NoTool,
    Committed(usize),
    Annotated,
    PlaneSet,
    Measured(Quantity, f64),
    Refused(CommitRefusal),
    Unknown(String),
    /// ❔️ A typed name several values answer to, by their events.
    Ambiguous(Vec<String>),
}

impl CadStep {
    /// 🔑️ The stored form.
    pub fn key(&self) -> String {
        match self {
            Self::Idle => "Idle".into(),
            Self::Moved => "Moved".into(),
            Self::Copied => "Copied".into(),
            Self::Rotated => "Rotated".into(),
            Self::Scaled => "Scaled".into(),
            Self::Nothing => "Nothing to commit".into(),
            Self::NotYet => "Not yet".into(),
            Self::NoTool => "No tool".into(),
            Self::Committed(0) => "Committed".into(),
            Self::Annotated => "Annotated".into(),
            Self::PlaneSet => "Plane set".into(),
            Self::Committed(count) => format!("Committed {count} object(s)"),
            Self::Measured(quantity, value) => format!("Measured {} {value}", quantity.key()),
            Self::Refused(refusal) => format!("Refused {}", refusal.key()),
            Self::Unknown(input) => format!("Unknown: {input}"),
            Self::Ambiguous(events) => format!("Ambiguous: {}", events.join(",")),
        }
    }

    /// 🔎️ Reads [`CadStep::key`] back.
    pub fn parse(key: &str) -> Option<Self> {
        Some(match key {
            "Idle" => Self::Idle,
            "Moved" => Self::Moved,
            "Copied" => Self::Copied,
            "Rotated" => Self::Rotated,
            "Scaled" => Self::Scaled,
            "Nothing to commit" => Self::Nothing,
            "Not yet" => Self::NotYet,
            "No tool" => Self::NoTool,
            "Committed" => Self::Committed(0),
            "Annotated" => Self::Annotated,
            "Plane set" => Self::PlaneSet,
            _ => {
                if let Some(count) = key.strip_prefix("Committed ").and_then(|rest| rest.strip_suffix(" object(s)")) {
                    Self::Committed(count.parse().ok()?)
                } else if let Some(measure) = key.strip_prefix("Measured ") {
                    let (quantity, value) = measure.split_once(' ')?;
                    let quantity = [Quantity::Distance, Quantity::Area, Quantity::Volume, Quantity::Angle].into_iter().find(|candidate| candidate.key() == quantity)?;
                    Self::Measured(quantity, value.parse().ok()?)
                } else if let Some(refusal) = key.strip_prefix("Refused ") {
                    Self::Refused(CommitRefusal::parse(refusal)?)
                } else if let Some(events) = key.strip_prefix("Ambiguous: ") {
                    Self::Ambiguous(events.split(',').map(str::to_string).collect())
                } else {
                    Self::Unknown(key.strip_prefix("Unknown: ")?.into())
                }
            }
        })
    }

    /// 🚫️ Whether the step tells the user that something did not happen.
    pub fn is_complaint(&self) -> bool {
        matches!(self, Self::Refused(_) | Self::Unknown(_) | Self::Ambiguous(_) | Self::Nothing | Self::NotYet | Self::NoTool)
    }

    /// 🗣️ The words shown to the user, naming the subject of a refusal that is a document object with `name`.
    pub fn words_naming(&self, labels: &CadLabels, terminology: Terminology, locale: Locale, name: impl Fn(&str) -> Option<String>) -> String {
        let Self::Refused(refusal) = self else { return self.words(labels, terminology, locale) };
        if !names_object(refusal.reason) {
            return self.words(labels, terminology, locale);
        }
        let subject = refusal.subject.as_deref().and_then(&name).unwrap_or_else(|| labels.this_object.as_str().into());
        let named = CommitRefusal { reason: refusal.reason, subject: Some(subject) };
        format!("{}: {}", labels.step_rejected.as_str(), named.text(terminology, locale))
    }

    /// 🗣️ The words shown to the user.
    pub fn words(&self, labels: &CadLabels, terminology: Terminology, locale: Locale) -> String {
        match self {
            Self::Ambiguous(events) => {
                let candidates = events.iter().map(|event| value_title(event, terminology, locale)).collect::<Vec<_>>().join(", ");
                format!("{}: {candidates}", labels.step_ambiguous.as_str())
            }
            Self::Idle => labels.step_idle.as_str().into(),
            Self::Moved => labels.step_moved.as_str().into(),
            Self::Copied => labels.step_copied.as_str().into(),
            Self::Rotated => labels.step_rotated.as_str().into(),
            Self::Scaled => labels.step_scaled.as_str().into(),
            Self::Nothing => labels.step_nothing.as_str().into(),
            Self::Committed(0) => labels.step_done.as_str().into(),
            Self::Annotated => labels.step_annotated.as_str().into(),
            Self::PlaneSet => labels.step_plane_set.as_str().into(),
            Self::NotYet => labels.step_not_yet.as_str().into(),
            Self::NoTool => labels.step_no_tool.as_str().into(),
            Self::Committed(1) => format!("1 {}", labels.step_committed_one.as_str()),
            Self::Committed(count) => format!("{count} {}", labels.step_committed.as_str()),
            Self::Measured(quantity, value) => {
                let name = match quantity {
                    Quantity::Distance => labels.step_distance.as_str(),
                    Quantity::Area => labels.step_area.as_str(),
                    Quantity::Volume => labels.step_volume.as_str(),
                    Quantity::Angle => labels.step_angle.as_str(),
                };
                let number = if *quantity == Quantity::Angle { format!("{:.2}°", value.to_degrees()) } else { format!("{value:.4}") };
                format!("{name}: {}", if locale == Locale::De { number.replace('.', ",") } else { number })
            }
            Self::Refused(refusal) if names_object(refusal.reason) => self.words_naming(labels, terminology, locale, |_| None),
            Self::Refused(refusal) => format!("{}: {}", labels.step_rejected.as_str(), refusal.text(terminology, locale)),
            Self::Unknown(input) => format!("{}: {input}", labels.step_unknown.as_str()),
        }
    }
}

/// 🪪️ Whether the subject of `reason` is a document object's id, which the user is never shown.
fn names_object(reason: RefusalReason) -> bool {
    use RefusalReason::{MeshCannotMirror, MeshCannotShear, NoKernelSolid, NotACutter, NotInDocument, NotPlaneSurface, NotSolid, OpeningOverlaps, OpeningReachesMitre, OpeningSplitsHost, VertexNotInDocument};
    matches!(reason, NotInDocument | NotSolid | NoKernelSolid | OpeningOverlaps | OpeningSplitsHost | NotPlaneSurface | NotACutter | MeshCannotMirror | MeshCannotShear | OpeningReachesMitre | VertexNotInDocument)
}
