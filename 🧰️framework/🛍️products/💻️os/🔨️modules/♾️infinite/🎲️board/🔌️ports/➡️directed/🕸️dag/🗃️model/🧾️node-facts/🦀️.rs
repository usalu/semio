//! 🧾️ Node facts of the DAG model: the ephemeral, presentation-only data a host knows about a node beyond its persisted record — translated names, category, current values, errors, controls and cluster contents. Every field is absent by default. See [`super`].

use super::*;
use std::collections::BTreeMap;

/// 🔌️ What the host knows about one port.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DagPortFacts {
    pub name: Option<String>,
    pub full_name: Option<String>,
    pub short: Option<String>,
    pub value: Option<String>,
    pub value_is_typed_text: bool,
    pub item_count: Option<u64>,
    pub type_label: Option<String>,
    pub cardinality: Option<String>,
    pub default: Option<String>,
}

/// 🎛️ The editing control an input node carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DagControlKind {
    Slider,
    Toggle,
    Text,
    Choice,
    Colour,
    Date,
    Button,
}

impl DagControlKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Slider => "slider",
            Self::Toggle => "switch",
            Self::Text => "text",
            Self::Choice => "choice",
            Self::Colour => "colour",
            Self::Date => "date",
            Self::Button => "button",
        }
    }
}

/// 🎚️ A control and the text of its current value.
#[derive(Clone, Debug, PartialEq)]
pub struct DagControlFact {
    pub kind: DagControlKind,
    pub value: String,
}

/// 🚨️ The failure of a node: the whole message and a short form for narrow nodes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DagErrorFact {
    pub message: String,
    pub short: String,
    /// 📌️ Shown from the Normal level on, not only in detail.
    pub persistent: bool,
}

/// 🌐️ The words the engine itself writes into a node.
const WORDS: &str = include_str!("../🌐️translations/🔣️.json");

/// 🧩️ The failure of a node whose extension is not installed, in `locale`; `None` for a language without words.
pub fn dag_extension_missing_error(locale: &str, extension: &str) -> Option<DagErrorFact> {
    let words = semio_framework_pack_json::parse(WORDS, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    let short = words.get("extensionMissing")?.get(locale)?.as_str()?.to_string();
    Some(DagErrorFact { message: format!("{short}: {extension}"), short, persistent: true })
}

/// 🔁️ The word a node that runs its body over a list or in rounds carries in `locale`; empty for a language without words,
/// so the node stays marked.
pub fn dag_function_mode_word(locale: &str, mode: &str) -> String {
    let words = semio_framework_pack_json::parse(WORDS, semio_framework_pack_json::JsonMemberPolicy::Reject).ok();
    words.as_ref().and_then(|words| words.get("mode")?.get(mode)?.get(locale)?.as_str()).unwrap_or_default().to_string()
}

/// 🏷️ The word for a widget `kind` that names no operator, in `locale`; `None` for an unknown kind or a language without words.
pub fn dag_widget_kind_word(locale: &str, kind: &str) -> Option<String> {
    let words = semio_framework_pack_json::parse(WORDS, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    Some(words.get("kind")?.get(kind)?.get(locale)?.as_str()?.to_string())
}

/// 🧩️ The inside of a cluster as unit rectangles (`x`, `y`, `w`, `h` in `0..=1`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DagClusterPicture {
    pub nodes: Vec<[f64; 4]>,
}

/// 🧾️ Everything a host may add to one node.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DagNodeFacts {
    pub title: Option<String>,
    pub full_title: Option<String>,
    pub short_title: Option<String>,
    pub category: Option<String>,
    pub summary: Option<String>,
    pub error: Option<DagErrorFact>,
    /// 📣️ What the last evaluation adjusted, in the language of the node.
    pub notice: Option<String>,
    pub control: Option<DagControlFact>,
    pub inputs: BTreeMap<String, DagPortFacts>,
    pub outputs: BTreeMap<String, DagPortFacts>,
    pub cluster: Option<DagClusterPicture>,
    pub mode: Option<String>,
    /// 🔷️ The widget kind, when the node kind does not say it.
    pub shape: Option<DagNodeShape>,
}

impl DagNodeFacts {
    pub fn input(&self, port: &str) -> Option<&DagPortFacts> {
        self.inputs.get(port)
    }

    pub fn output(&self, port: &str) -> Option<&DagPortFacts> {
        self.outputs.get(port)
    }
}

/// 🌈️ The sRGB colour of `hue` degrees whose relative luminance is `luminance`.
fn color_of_luminance(hue: f64, luminance: f64) -> [u8; 3] {
    let channel = |offset: f64| (1.0 - ((((hue / 60.0 + offset) % 6.0) - 3.0).abs() - 1.0).clamp(0.0, 1.0) * 0.75).clamp(0.0, 1.0);
    let base = [channel(0.0), channel(4.0), channel(2.0)];
    let encoded = |linear: f64| if linear <= 0.003_130_8 { linear * 12.92 } else { 1.055 * linear.powf(1.0 / 2.4) - 0.055 };
    let weight = 0.2126 * base[0] + 0.7152 * base[1] + 0.0722 * base[2];
    let scale = luminance / weight;
    let linear = if scale <= 1.0 { base.map(|value| value * scale) } else { let white = (luminance - weight) / (1.0 - weight); base.map(|value| value + (1.0 - value) * white) };
    linear.map(|value| (encoded(value.clamp(0.0, 1.0)) * 255.0).round() as u8)
}

/// 🎨️ Colour of a category, the same in both themes: its luminance gives at least 3:1 contrast against white and against near black.
pub fn dag_category_color(category: Option<&str>) -> canvas::Color {
    let hues = ui_styling::metrics::dag::CATEGORY_HUES;
    let index = category.map_or(0, |name| name.bytes().fold(0usize, |hash, byte| hash.wrapping_mul(31).wrapping_add(usize::from(byte))) % hues.len());
    let [r, g, b] = color_of_luminance(hues[index], ui_styling::metrics::dag::CATEGORY_LUMINANCE);
    canvas::Color::from_rgba8(r, g, b, 255)
}
