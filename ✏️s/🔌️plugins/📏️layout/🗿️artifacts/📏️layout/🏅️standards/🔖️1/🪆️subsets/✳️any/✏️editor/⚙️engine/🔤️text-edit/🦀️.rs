//! 🔤️ The on-canvas text edit of one story: the window's session, the rebase of typing onto other edits, style ranges and the
//! overlay published with the caret stops of the glyphs the canvas paints.
use crate::scene::paragraph::LayoutGlyphPlace;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, TextStyleRun};
use semio_ui_scene::{text_overlay_lines, TextOverlay, TextOverlayActions, TextOverlayAlign, TextOverlayCluster, TextOverlayEscape, TextOverlayStyle, TextSplice};

/// 📏️ The longest story the field holds, in UTF-8 bytes.
pub const TEXT_EDIT_BYTES: u32 = 64 * 1024;

/// 📝️ What one window edits: the story, the committed text its field's last value was typed against (`base`), that value and
/// the last reported selection in UTF-16 units. `open` is false once the field closed and only the selection is remembered.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct TextEditSession {
    pub id: String,
    pub frame_id: String,
    pub story_id: String,
    pub label: String,
    pub base: String,
    pub value: String,
    pub revision: u32,
    pub selection: Vec<u32>,
    pub open: bool,
}

/// ✂️ One `edit-story` in Unicode scalars.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryEdit {
    pub offset: usize,
    pub delete: usize,
    pub insert: String,
}

/// #️⃣ A non-zero stamp of a text.
fn stamp(text: &str) -> u32 {
    text.bytes().fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)) | 1
}

/// 📐️ How many scalars two texts do not share at their ends.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let prefix = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let suffix = a[prefix..].iter().rev().zip(b[prefix..].iter().rev()).take_while(|(x, y)| x == y).count();
    a.len() + b.len() - 2 * (prefix + suffix)
}

/// 🔁️ The one edit turning `from` into `to`; an empty edit when they are equal, so a run keeps a leaf to replace.
pub fn story_edit(from: &str, to: &str) -> StoryEdit {
    TextSplice::from_edit(from, to, 0).map_or_else(|| StoryEdit { offset: 0, delete: 0, insert: String::new() }, |splice| StoryEdit { offset: splice.start as usize, delete: splice.deleted.chars().count(), insert: splice.insert })
}

impl TextEditSession {
    pub fn new(id: String, frame_id: &str, story_id: &str, label: String, content: &str) -> Self {
        Self { id, frame_id: frame_id.into(), story_id: story_id.into(), label, base: content.into(), value: content.into(), revision: 0, selection: vec![0, content.encode_utf16().count() as u32], open: true }
    }

    pub fn read(source: &str) -> Option<Self> {
        (!source.is_empty()).then(|| semio_framework_pack_json::from_json_str(source, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()).flatten()
    }

    pub fn write(&self) -> String {
        semio_framework_pack_json::to_json_string(self)
    }

    /// 🔁️ The revision the overlay publishes over `content`: the adopted one while the field and the story agree, else a
    /// stamp of the story that makes the field take it over.
    pub fn published_revision(&self, content: &str) -> u32 {
        if content == self.value { self.revision } else { stamp(content) }
    }

    /// ⌨️ The field's `value` typed at `revision`, over the `committed` story: the edit the typing run now stands for. When
    /// another author moved the story and the field did not adopt it yet, the last change is rebased onto it.
    pub fn input(&mut self, committed: &str, value: &str, revision: u32) -> StoryEdit {
        let target = if revision != self.revision || committed == self.base || committed == self.value {
            value.to_owned()
        } else {
            let typed_against = if distance(committed, &self.value) < distance(committed, &self.base) { &self.value } else { &self.base };
            TextSplice::from_edit(typed_against, value, semio_ui_scene::TEXT_SPLICE_CONTEXT_SCALARS).map_or_else(|| committed.to_owned(), |splice| splice.splice_into(committed, 0).text)
        };
        (self.revision, self.value) = (revision, value.to_owned());
        committed.clone_into(&mut self.base);
        story_edit(committed, &target)
    }

    /// 🔦️ The selected bytes of the field's value, `None` for a caret.
    pub fn selected_bytes(&self) -> Option<(usize, usize)> {
        let [anchor, head] = self.selection[..] else { return None };
        let byte = |units: u32| {
            let mut seen = 0;
            self.value.char_indices().find(|(_, scalar)| {
                let before = seen;
                seen += scalar.len_utf16() as u32;
                before >= units
            }).map_or(self.value.len(), |(at, _)| at)
        };
        let (from, to) = (byte(anchor.min(head)), byte(anchor.max(head)));
        (from < to).then_some((from, to))
    }
}

/// 🎨️ `runs` with the bytes `from..to` set in `character_style_id`, or cleared of any character style without one.
pub fn styled_runs(runs: &[TextStyleRun], from: u64, to: u64, character_style_id: Option<&str>) -> Vec<TextStyleRun> {
    let mut styled = Vec::new();
    for run in runs {
        if run.end <= from || run.start >= to || run.character_style_id.is_none() {
            styled.push(run.clone());
            continue;
        }
        if run.start < from {
            styled.push(TextStyleRun { end: from, ..run.clone() });
        }
        if run.paragraph_style_id.is_some() {
            styled.push(TextStyleRun { start: run.start.max(from), end: run.end.min(to), character_style_id: None, ..run.clone() });
        }
        if run.end > to {
            styled.push(TextStyleRun { start: to, ..run.clone() });
        }
    }
    if let Some(id) = character_style_id {
        styled.push(TextStyleRun { start: from, end: to, paragraph_style_id: None, character_style_id: Some(id.to_owned()) });
    }
    styled
}

const PLACE_FIELDS: usize = 12;

/// 📍️ The glyph places of the edited story, gathered while the canvas paints them.
#[derive(semio_framework_value::RetireOwned)]
pub struct TextEditStops {
    session: String,
    story: usize,
    places: Vec<f64>,
}

impl TextEditStops {
    /// 🎬️ Gathers for an open session whose story and frame still exist.
    pub fn open(snapshot: &LayoutSnapshot, session: &str) -> Option<Self> {
        let edit = TextEditSession::read(session).filter(|edit| edit.open)?;
        let story = snapshot.stories.iter().position(|story| story.id == edit.story_id)?;
        Some(Self { session: session.to_owned(), story, places: Vec::new() })
    }

    /// 🔎️ Whether the glyphs of the story at `story` are wanted.
    pub fn wants(&self, story: usize) -> bool {
        self.story == story
    }

    /// ➕️ One painted glyph of the text run `piece`; `left` is the edge of the column it stands in.
    pub fn push(&mut self, piece: usize, place: &LayoutGlyphPlace, left: f64) {
        self.places.extend([piece as f64, place.line as f64, place.range.start as f64, place.range.end as f64, place.left, place.baseline, place.advance, place.size, f64::from(place.rotation), f64::from(place.center[0]), f64::from(place.center[1]), left]);
    }

    /// 🔤️ The overlay over the story as painted. Upright text of one column is laid out in that column's frame, everything
    /// else carries a frame on every stop.
    pub fn overlay(&self, snapshot: &LayoutSnapshot) -> Option<TextOverlay> {
        let edit = TextEditSession::read(&self.session)?;
        let content = snapshot.stories.get(self.story)?.content.as_str();
        let (bounds, inset) = snapshot.pages.iter().flat_map(|page| &page.frames).find_map(|frame| match frame {
            Frame::Text { id, bounds, inset, .. } if *id == edit.frame_id => Some((bounds, inset)),
            _ => None,
        })?;
        let paragraph = snapshot.paragraph_styles.first();
        let size = paragraph.map_or(12.0, |style| style.font_size);
        let leading = paragraph.map_or(14.4, |style| style.leading);
        let rows: Vec<&[f64]> = self.places.chunks_exact(PLACE_FIELDS).collect();
        let upright = rows.iter().all(|row| row[8] == 0.0 && row[0] == rows[0][0] && row[11] == rows[0][11]) && bounds.rotation == 0.0;
        let height = |glyph: f64| leading.max(glyph * 1.2);
        let top = |row: &[f64]| row[5] - row[7] * 0.8 - (height(row[7]) - row[7]) / 2.0;
        let origin = match rows.first() {
            Some(row) if upright => [row[11], top(row)],
            _ => [bounds.x + inset.x.max(0.0), bounds.y + inset.y.max(0.0)],
        };
        let turned = |radians: f64, [cx, cy]: [f64; 2]| {
            let (sin, cos) = radians.sin_cos();
            [cx - (cos * cx - sin * cy), cy - (sin * cx + cos * cy), cos, sin]
        };
        let clusters: Vec<TextOverlayCluster> = rows
            .iter()
            .filter(|row| content.is_char_boundary(row[2] as usize) && content.is_char_boundary(row[3] as usize) && row[3] as usize <= content.len())
            .map(|row| {
                let shift = if upright { origin } else { [0.0, 0.0] };
                TextOverlayCluster {
                    start: row[2] as usize,
                    end: row[3] as usize,
                    line: (row[0] as usize * 64 + (row[11].abs() as usize % 64), row[1] as usize),
                    x: row[4] - if upright { shift[0] } else { row[11] },
                    advance: row[6],
                    top: top(row) - shift[1],
                    height: height(row[7]),
                    frame: (!upright).then(|| {
                        let [ox, oy, tx, ty] = turned(row[8], [row[9], row[10]]);
                        [ox + row[11] * tx, oy + row[11] * ty, tx, ty]
                    }),
                }
            })
            .collect();
        let home_frame = (!upright).then(|| {
            let [ox, oy, tx, ty] = turned(bounds.rotation, [bounds.x + bounds.width * 0.5, bounds.y + bounds.height * 0.5]);
            [ox + origin[0] * tx, oy + origin[0] * ty, tx, ty]
        });
        let home = TextOverlayCluster { start: 0, end: 0, line: (0, 0), x: 0.0, advance: 0.0, top: if upright { 0.0 } else { origin[1] }, height: height(size), frame: home_frame };
        Some(TextOverlay {
            id: edit.id.clone(),
            value: content.to_owned(),
            transform: if upright { [1.0, 0.0, 0.0, 1.0, origin[0], origin[1]] } else { [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] },
            width: None,
            style: TextOverlayStyle { font_family: paragraph.map_or_else(|| "Layout Sans".to_owned(), |style| style.font_family.clone()), font_size: size, line_height: leading / size.max(1.0), letter_spacing: paragraph.map_or(0.0, |style| style.tracking), color: [0.0, 0.0, 0.0, 1.0], align: TextOverlayAlign::Start, italic: false },
            label: edit.label.clone(),
            escape: TextOverlayEscape::Commit,
            closing: false,
            lines: text_overlay_lines(content, &clusters, home),
            limit: Some(TEXT_EDIT_BYTES),
            live: true,
            revision: edit.published_revision(content),
            actions: TextOverlayActions { input: "textEditInput".into(), commit: "textEditCommit".into(), cancel: "textEditCancel".into() },
        })
    }

    /// 🗂️ The canvas meta layer that carries the overlay.
    pub fn layer(&self, snapshot: &LayoutSnapshot) -> Option<String> {
        let overlay = self.overlay(snapshot)?;
        Some(format!(r#"{{"id":"meta:text-edit","role":"meta","textEdit":{}}}"#, semio_framework_pack_json::to_json_string(&overlay)))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
