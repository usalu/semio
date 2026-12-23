//! 🪧️ What the last engagement step left for the HUD: stored as a language-neutral key in the window's state and worded
//! by the window in the viewer's language. A stored value that is no step key is an interaction state's name.

use crate::editor::cad::terminology::CadLabels;
use semio_s_artifact_cad_cad_interaction::{value_title, CommitRefusal, Quantity};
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
    Committed(usize),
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
            Self::Committed(0) => "Committed".into(),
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
            "Committed" => Self::Committed(0),
            _ => {
                if let Some(count) = key.strip_prefix("Committed ").and_then(|rest| rest.strip_suffix(" object(s)")) {
                    Self::Committed(count.parse().ok()?)
                } else if let Some(measure) = key.strip_prefix("Measured ") {
                    let (quantity, value) = measure.split_once(' ')?;
                    let quantity = [Quantity::Distance, Quantity::Area, Quantity::Volume].into_iter().find(|candidate| candidate.key() == quantity)?;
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

    /// 🗣️ The words shown to the user.
    pub fn words(&self, labels: &CadLabels, terminology: Terminology, locale: Locale) -> String {
        match self {
            Self::Ambiguous(events) => {
                let candidates = events.iter().map(|event| value_title(event, terminology, locale)).collect::<Vec<_>>().join(", ");
                format!("{}: {candidates}", if locale == Locale::De { "Mehrdeutig" } else { "Ambiguous" })
            }
            Self::Idle => labels.step_idle.as_str().into(),
            Self::Moved => labels.step_moved.as_str().into(),
            Self::Copied => labels.step_copied.as_str().into(),
            Self::Rotated => labels.step_rotated.as_str().into(),
            Self::Scaled => labels.step_scaled.as_str().into(),
            Self::Nothing => labels.step_nothing.as_str().into(),
            Self::Committed(0) => labels.step_done.as_str().into(),
            Self::Committed(count) => format!("{count} {}", labels.step_committed.as_str()),
            Self::Measured(quantity, value) => {
                let name = match quantity {
                    Quantity::Distance => labels.step_distance.as_str(),
                    Quantity::Area => labels.step_area.as_str(),
                    Quantity::Volume => labels.step_volume.as_str(),
                };
                let number = format!("{value:.4}");
                format!("{name}: {}", if locale == Locale::De { number.replace('.', ",") } else { number })
            }
            Self::Refused(refusal) => format!("{}: {}", labels.step_rejected.as_str(), refusal.text(terminology, locale)),
            Self::Unknown(input) => format!("{}: {input}", labels.step_unknown.as_str()),
        }
    }
}
