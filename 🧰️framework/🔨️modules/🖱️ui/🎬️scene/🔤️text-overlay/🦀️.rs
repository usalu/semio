//! 🔤️ Renderer-neutral in-place text editing over a canvas: where the field sits, how it looks and what it reports.
use semio_framework_value::{FromValue, ToValue};
use serde::{Deserialize, Serialize};

#[path = "📍️caret/🦀️.rs"]
mod caret;
#[path = "📏️lines/🦀️.rs"]
mod lines;
pub use lines::{text_overlay_carry, text_overlay_lines, TextOverlayCluster};
#[path = "✍️field/🦀️.rs"]
mod field;
pub use caret::{text_overlay_caret, text_overlay_caret_segment, text_overlay_distance, text_overlay_line, text_overlay_line_bounds, text_overlay_offset_at, text_overlay_selection, text_overlay_selection_pieces, text_overlay_vertical, TextOverlayCaret};
pub use field::{TextOverlayField, TextOverlayMotion};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub enum TextOverlayAlign {
    #[default]
    Start,
    Center,
    End,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub enum TextOverlayEscape {
    #[default]
    Commit,
    Cancel,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct TextOverlayStyle {
    pub font_family: String,
    pub font_size: f64,
    pub line_height: f64,
    pub letter_spacing: f64,
    pub color: [f64; 4],
    pub align: TextOverlayAlign,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub italic: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub bold: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct TextOverlayActions {
    pub input: String,
    pub commit: String,
    pub cancel: String,
    /// 🎹️ The mod chords the application has a command for; a live field sends it with its value and selection and stays open.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub chords: Vec<TextOverlayChord>,
}

/// 🎹️ One mod chord of a live field: the key pressed with the platform modifier and the action it sends.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct TextOverlayChord {
    pub key: String,
    pub action: String,
}

/// 📍️ One caret position of a laid-out line: the UTF-16 offset in the value and `x`, its arc length along the line. `frame`
/// `[x, y, tx, ty]` places it on a curved baseline: the caret's top end and the unit tangent there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct TextOverlayStop {
    pub offset: u32,
    pub x: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<[f64; 4]>,
}

/// 🧵️ One line as the engine breaks it: its local box and its caret stops in value order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct TextOverlayLine {
    pub top: f64,
    pub height: f64,
    pub stops: Vec<TextOverlayStop>,
}

/// 📝️ One edit session: `transform` maps the field's local frame (x at the text anchor, y at the block top) into world space.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct TextOverlay {
    pub id: String,
    pub value: String,
    pub transform: [f64; 6],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    pub style: TextOverlayStyle,
    pub label: String,
    #[serde(default)]
    #[value(default)]
    pub escape: TextOverlayEscape,
    #[serde(default)]
    #[value(default)]
    pub closing: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<TextOverlayLine>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// ⌨️ Every input is one typed edit of a typing run named by `id`, and events carry the selection.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub live: bool,
    /// 🔁️ A new revision says the application changed `value` itself; the host adopts it and carries its selection across.
    #[serde(default, skip_serializing_if = "text_overlay_unrevised")]
    #[value(default, skip_serializing_if = "text_overlay_unrevised")]
    pub revision: u32,
    pub actions: TextOverlayActions,
}

/// 📤️ What a host sends back; `value` is absent only on cancel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct TextOverlayEvent {
    pub action: String,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub refused: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub typing: Option<String>,
    /// 🔦️ `[anchor, head]` in UTF-16 code units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub selection: Option<[u32; 2]>,
    #[serde(default, skip_serializing_if = "text_overlay_unrevised")]
    #[value(default, skip_serializing_if = "text_overlay_unrevised")]
    pub revision: u32,
}

fn text_overlay_unrevised(revision: &u32) -> bool {
    *revision == 0
}

impl TextOverlay {
    /// 📏️ Whether the field may hold `value`: `limit` counts its UTF-8 bytes.
    pub fn admits(&self, value: &str) -> bool {
        self.limit.is_none_or(|limit| value.len() <= limit as usize)
    }

    /// 📐️ The column-major affine from the field's local CSS pixels to viewport CSS pixels under a centred camera.
    pub fn placement(&self, camera: [f64; 3], viewport: [f64; 2]) -> [f64; 6] {
        let [a, b, c, d, e, f] = self.transform;
        let [x, y, zoom] = camera;
        [zoom * a, zoom * b, zoom * c, zoom * d, zoom * (e - x) + viewport[0] / 2.0, zoom * (f - y) + viewport[1] / 2.0]
    }
}

/// 🧷️ The host-independent lifecycle of one overlay: a session commits exactly once and a closed id never reopens.
#[derive(Clone, Debug, Default)]
pub struct TextOverlaySession {
    open: Option<(TextOverlay, String, String)>,
    closed: Option<String>,
    selection: [u32; 2],
}

impl TextOverlaySession {
    pub fn overlay(&self) -> Option<&TextOverlay> {
        self.open.as_ref().map(|(overlay, ..)| overlay)
    }

    pub fn value(&self) -> Option<&str> {
        self.open.as_ref().map(|(_, value, _)| value.as_str())
    }

    /// 🔦️ `[anchor, head]` of the open field in UTF-16 code units.
    pub fn selection(&self) -> [u32; 2] {
        self.selection
    }

    /// 🔦️ Records the field's selection, which the events of a live overlay carry.
    pub fn select(&mut self, anchor: u32, head: u32) {
        self.selection = [anchor, head];
    }

    fn event(&self, overlay: &TextOverlay, action: String, value: Option<String>, refused: bool) -> TextOverlayEvent {
        TextOverlayEvent { action, id: overlay.id.clone(), value, refused, typing: (overlay.live && !refused).then(|| overlay.id.clone()), selection: overlay.live.then_some(self.selection), revision: overlay.revision }
    }

    /// 🔄️ Adopts the latest published overlay. Echoed values of the open session are ignored so native undo and composition survive.
    pub fn sync(&mut self, published: Option<&TextOverlay>) -> Vec<TextOverlayEvent> {
        let mut events = Vec::new();
        if self.open.as_ref().is_some_and(|(open, ..)| published.is_none_or(|next| next.id != open.id)) {
            events.extend(self.commit());
        }
        let Some(next) = published else {
            self.closed = None;
            return events;
        };
        if self.closed.as_deref() == Some(next.id.as_str()) {
            return events;
        }
        match &mut self.open {
            Some((open, value, sent)) => {
                if open.revision != next.revision {
                    self.selection = self.selection.map(|offset| text_overlay_carry(value, &next.value, offset));
                    value.clone_from(&next.value);
                    sent.clone_from(&next.value);
                }
                *open = next.clone();
            }
            None => {
                let end = next.value.encode_utf16().count() as u32;
                self.selection = [if next.live { end } else { 0 }, end];
                self.open = Some((next.clone(), next.value.clone(), next.value.clone()));
            }
        }
        if next.closing {
            events.extend(self.commit());
        }
        events
    }

    /// ⌨️ Records the field's value, composed text included, so the engine can lay it out as it is typed. A value beyond the
    /// limit is refused as a whole: the session keeps the last one and the host restores it.
    pub fn input(&mut self, value: &str) -> Option<TextOverlayEvent> {
        if !self.overlay()?.admits(value) {
            return self.refuse();
        }
        let (overlay, current, sent) = self.open.as_mut()?;
        value.clone_into(current);
        if current == sent {
            return None;
        }
        sent.clone_from(current);
        let (overlay, current, _) = self.open.as_ref()?;
        Some(self.event(overlay, overlay.actions.input.clone(), Some(current.clone()), false))
    }

    /// 🚫️ Tells the application that typed or pasted text did not fit, with the value that stays.
    pub fn refuse(&mut self) -> Option<TextOverlayEvent> {
        let (overlay, current, _) = self.open.as_ref()?;
        Some(self.event(overlay, overlay.actions.input.clone(), Some(current.clone()), true))
    }

    /// 🎹️ The event of the mod chord `key` while a live field holds it; `None` leaves the key to the field. It names no typing
    /// run, so the application settles the run before it acts, and the session stays open.
    pub fn chord(&mut self, key: &str) -> Option<TextOverlayEvent> {
        let (overlay, value, _) = self.open.as_ref().filter(|(overlay, ..)| overlay.live)?;
        let chord = overlay.actions.chords.iter().find(|chord| chord.key.eq_ignore_ascii_case(key))?;
        Some(TextOverlayEvent { typing: None, ..self.event(overlay, chord.action.clone(), Some(value.clone()), false) })
    }

    pub fn commit(&mut self) -> Option<TextOverlayEvent> {
        let (overlay, value, _) = self.open.take()?;
        self.closed = Some(overlay.id.clone());
        Some(TextOverlayEvent { typing: None, ..self.event(&overlay, overlay.actions.commit.clone(), Some(value), false) })
    }

    pub fn cancel(&mut self) -> Option<TextOverlayEvent> {
        let (overlay, ..) = self.open.take()?;
        self.closed = Some(overlay.id.clone());
        Some(TextOverlayEvent { typing: None, selection: None, ..self.event(&overlay, overlay.actions.cancel.clone(), None, false) })
    }

    pub fn escape(&mut self) -> Option<TextOverlayEvent> {
        match self.open.as_ref()?.0.escape {
            TextOverlayEscape::Commit => self.commit(),
            TextOverlayEscape::Cancel => self.cancel(),
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
