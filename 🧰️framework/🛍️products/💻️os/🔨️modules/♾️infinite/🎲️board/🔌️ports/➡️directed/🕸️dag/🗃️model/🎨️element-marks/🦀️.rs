//! 🎨️ Element marks of the DAG model: the seven tones, their colour and colour-free cues, and the resolved marks a host paints. See [`super`].

use super::*;

/// 🚥️ How one marked element stands out, ordered by precedence: the least tone of the marks on one target wins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, semio_framework_value::RetireOwned)]
pub enum DagMarkTone {
    Focused,
    Forbidden,
    Removed,
    Added,
    Matched,
    Kept,
    Muted,
}

/// 🔣️ The corner glyph of a tone, one of the cues that work without colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DagMarkGlyph {
    Target,
    Cross,
    Minus,
    Plus,
    Dot,
    Equals,
    Ring,
}

/// 🖊️ How a tone is drawn: its colour, outline width and dash pattern in screen px, glyph and second outline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DagMarkStyle {
    pub color: canvas::Color,
    pub width: f64,
    pub dash: &'static [f64],
    pub glyph: DagMarkGlyph,
    pub double: bool,
}

/// 🌗️ Below this luminance of the canvas ground the dark mark palette is used.
const DARK_GROUND_LUMINANCE: f64 = 0.2;

impl DagMarkTone {
    /// 🧮️ Every tone in precedence order.
    pub const ALL: [Self; 7] = [Self::Focused, Self::Forbidden, Self::Removed, Self::Added, Self::Matched, Self::Kept, Self::Muted];

    /// 🔤️ The wire code of this tone.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Focused => "focused",
            Self::Forbidden => "forbidden",
            Self::Removed => "removed",
            Self::Added => "added",
            Self::Matched => "matched",
            Self::Kept => "kept",
            Self::Muted => "muted",
        }
    }

    /// 🔎️ The tone a wire code names.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tone| tone.code() == code)
    }

    /// 🖌️ How this tone is drawn on a canvas whose ground is `ground`.
    pub fn style(self, ground: canvas::Color) -> DagMarkStyle {
        let rgba = ground.to_rgba8();
        let linear = |channel: u8| (f64::from(channel) / 255.0).powf(2.2);
        let dark = 0.2126 * linear(rgba.r) + 0.7152 * linear(rgba.g) + 0.0722 * linear(rgba.b) < DARK_GROUND_LUMINANCE;
        let palette = if dark { &ui_styling::MARK_DARK } else { &ui_styling::MARK_LIGHT };
        let (color, width, dash, glyph, double): (_, _, &'static [f64], _, _) = match self {
            Self::Focused => (palette.focused, 2.0, &[], DagMarkGlyph::Target, true),
            Self::Forbidden => (palette.forbidden, 2.5, &[9.0, 3.0, 2.0, 3.0], DagMarkGlyph::Cross, false),
            Self::Removed => (palette.removed, 2.0, &[6.0, 4.0], DagMarkGlyph::Minus, false),
            Self::Added => (palette.added, 3.5, &[], DagMarkGlyph::Plus, false),
            Self::Matched => (palette.matched, 2.5, &[2.0, 3.0], DagMarkGlyph::Dot, false),
            Self::Kept => (palette.kept, 1.5, &[], DagMarkGlyph::Equals, false),
            Self::Muted => (palette.muted, 1.5, &[2.0, 7.0], DagMarkGlyph::Ring, false),
        };
        DagMarkStyle { color: canvas::Color::new(color), width, dash, glyph, double }
    }
}

/// 🏷️ One mark on a node id, an edge id or `"{nodeId}@{portId}"`.
#[derive(Clone, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct DagMark {
    pub target: String,
    pub tone: DagMarkTone,
    pub label: Option<String>,
}

/// 🗂️ The marks of a graph resolved to one per target: the strongest tone, and every distinct label in precedence order.
#[derive(Clone, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct DagMarks(Vec<DagMark>);

impl DagMarks {
    /// 🧲️ Resolves raw marks, several of which may name one target.
    pub fn resolve(mut marks: Vec<DagMark>) -> Self {
        marks.sort_by(|a, b| a.target.cmp(&b.target).then(a.tone.cmp(&b.tone)));
        let mut resolved: Vec<DagMark> = Vec::with_capacity(marks.len());
        for mark in marks {
            match resolved.last_mut().filter(|last| last.target == mark.target) {
                Some(last) => match (&mut last.label, mark.label) {
                    (Some(joined), Some(label)) if !joined.split("; ").any(|part| part == label) => {
                        joined.push_str("; ");
                        joined.push_str(&label);
                    }
                    (empty @ None, label) => *empty = label,
                    _ => {}
                },
                None => resolved.push(mark),
            }
        }
        Self(resolved)
    }

    /// 📥️ The resolved marks of a scene's `marks` array; rows without a target or a known tone are left out.
    pub fn from_json(json: &str) -> Self {
        let value = semio_framework_pack_json::parse(json, semio_framework_pack_json::JsonMemberPolicy::Reject).ok();
        let rows = value.as_ref().and_then(semio_framework_pack_json::Value::as_array).into_iter().flat_map(|rows| rows.iter()).filter_map(|row| {
            let text = |field: &str| row.get(field).and_then(semio_framework_pack_json::Value::as_str).filter(|value| !value.is_empty()).map(str::to_string);
            Some(DagMark { target: text("target")?, tone: DagMarkTone::from_code(&text("tone")?)?, label: text("label") })
        });
        Self::resolve(rows.collect())
    }

    /// 🔎️ The mark of `target`.
    pub fn get(&self, target: &str) -> Option<&DagMark> {
        self.0.binary_search_by(|mark| mark.target.as_str().cmp(target)).ok().map(|index| &self.0[index])
    }

    /// 📋️ Every resolved mark, ordered by target.
    pub fn iter(&self) -> impl Iterator<Item = &DagMark> {
        self.0.iter()
    }

    /// 🫙️ Whether nothing is marked.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
