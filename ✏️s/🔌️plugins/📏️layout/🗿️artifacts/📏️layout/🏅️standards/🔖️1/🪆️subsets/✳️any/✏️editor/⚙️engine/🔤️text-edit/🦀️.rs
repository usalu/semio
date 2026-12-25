//! 🔤️ The on-canvas text edit of one story: the window's session, the rebase of typing onto other edits, style ranges and the
//! overlay published with the caret stops of the glyphs the canvas paints.
use crate::scene::paragraph::{paragraph_style_at, LayoutGlyphPlace, PAGE_COUNT, PAGE_NUMBER};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{CharacterStyle, Frame, ParagraphStyle, TextStory, TextStyleRun};
use semio_ui_scene::{text_overlay_lines, TextOverlay, TextOverlayActions, TextOverlayAlign, TextOverlayChord, TextOverlayCluster, TextOverlayEscape, TextOverlayStyle, TextSplice};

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
    /// ⏭️ The face switched at a caret, for the text typed there next.
    #[value(default)]
    pub pending: Option<PendingFace>,
    /// 🪞️ Stamps of the values the field has moved past, oldest first: a canvas painting one of them is late, not edited.
    #[value(default)]
    pub echoes: Vec<u32>,
}

/// ⏭️ Bold or italic chosen with nothing selected, and the bytes `from..to` of the field's value typed under it so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct PendingFace {
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub from: u32,
    pub to: u32,
}

/// 🪞️ How many past values of the field a session recognises.
pub const TEXT_EDIT_ECHOES: usize = 64;

/// 🏷️ The reserved page characters and the readable token the text field shows for each.
const FIELD_TOKENS: [(char, &str); 2] = [(PAGE_NUMBER, "⟨#⟩"), (PAGE_COUNT, "⟨##⟩")];

fn field_token(scalar: char) -> Option<&'static str> {
    FIELD_TOKENS.iter().find(|(field, _)| *field == scalar).map(|(_, token)| *token)
}

/// 👓️ A story as its text field shows it.
pub fn field_text(content: &str) -> String {
    content.chars().fold(String::with_capacity(content.len()), |mut shown, scalar| {
        match field_token(scalar) {
            Some(token) => shown.push_str(token),
            None => shown.push(scalar),
        }
        shown
    })
}

/// 📥️ The story a field value stands for.
pub fn story_text(value: &str) -> String {
    FIELD_TOKENS.iter().fold(value.to_owned(), |story, (field, token)| story.replace(token, field.encode_utf8(&mut [0; 4])))
}

/// 📏️ The byte of the field's value at which byte `at` of the story stands.
fn field_byte(content: &str, at: usize) -> usize {
    content.char_indices().take_while(|(start, _)| *start < at).filter_map(|(_, scalar)| field_token(scalar).map(|token| token.len() - scalar.len_utf8())).sum::<usize>() + at
}

/// 🔢️ The story's UTF-16 offset at `units` of the field's value; one inside a token is the offset behind its field.
pub fn story_units(value: &str, units: u32) -> u32 {
    let (mut shown, mut story, mut rest) = (0, 0, value);
    while shown < units {
        let Some(scalar) = rest.chars().next() else { break };
        let (bytes, width, stored) = match FIELD_TOKENS.iter().find(|(_, token)| rest.starts_with(token)) {
            Some((field, token)) => (token.len(), token.encode_utf16().count(), field.len_utf16()),
            None => (scalar.len_utf8(), scalar.len_utf16(), scalar.len_utf16()),
        };
        (shown, story, rest) = (shown + width as u32, story + stored as u32, &rest[bytes..]);
    }
    story
}

/// 🧩️ The typed value with every token the change touched only partly removed whole, so a field is deleted as one character.
pub fn whole_tokens(before: &str, after: &str) -> String {
    let pieces = |value: &str| story_text(value).matches(['⟨', '#', '⟩']).count();
    if pieces(after) <= pieces(before) {
        return after.to_owned();
    }
    let (at, deleted, inserted) = byte_change(before, after, None);
    let (mut from, mut to) = (at, at + deleted);
    for (_, token) in FIELD_TOKENS {
        for (start, _) in before.match_indices(token) {
            let end = start + token.len();
            if start < to && from < end && !(from <= start && end <= to) || deleted == 0 && start < at && at < end {
                (from, to) = if deleted == 0 { (end, end) } else { (from.min(start), to.max(end)) };
            }
        }
    }
    if (from, to) == (at, at + deleted) {
        return after.to_owned();
    }
    [&before[..from], &after[at..at + inserted], &before[to..]].concat()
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
        Self { id, frame_id: frame_id.into(), story_id: story_id.into(), label, base: content.into(), value: content.into(), revision: 0, selection: vec![0, content.encode_utf16().count() as u32], open: true, pending: None, echoes: Vec::new() }
    }

    pub fn read(source: &str) -> Option<Self> {
        (!source.is_empty()).then(|| semio_framework_pack_json::from_json_str(source, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()).flatten()
    }

    pub fn write(&self) -> String {
        semio_framework_pack_json::to_json_string(self)
    }

    /// 🐢️ Whether `content` is an earlier value of the field itself, painted before the newest typing reached the story.
    pub fn lags(&self, content: &str) -> bool {
        content != self.value && self.echoes.contains(&stamp(content))
    }

    /// 🔁️ The revision the overlay publishes over `content`: the adopted one while the story agrees with the field or lags
    /// behind it, else a stamp of the story that makes the field take it over.
    pub fn published_revision(&self, content: &str) -> u32 {
        if content == self.value || self.lags(content) { self.revision } else { stamp(content) }
    }

    fn remember_value(&mut self) {
        self.echoes.push(stamp(&self.value));
        let excess = self.echoes.len().saturating_sub(TEXT_EDIT_ECHOES);
        self.echoes.drain(..excess);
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
        self.remember_value();
        (self.revision, self.value) = (revision, value.to_owned());
        committed.clone_into(&mut self.base);
        story_edit(committed, &target)
    }

    /// ⌨️ [`Self::input`] of what the field shows: its `value` and `selection` carry tokens for the page fields.
    pub fn typed(&mut self, committed: &str, value: &str, revision: u32, selection: &[u32]) -> StoryEdit {
        let kept = whole_tokens(&field_text(&self.value), value);
        let change = self.input(committed, &story_text(&kept), revision);
        self.select_shown(&kept, selection);
        if kept != value {
            self.revision = stamp(&self.value);
        }
        change
    }

    /// 🖱️ Takes over a selection reported in units of the field's value `shown`.
    pub fn select_shown(&mut self, shown: &str, selection: &[u32]) {
        self.selection = selection.iter().map(|units| story_units(shown, *units)).collect();
    }

    /// #️⃣ Puts `field` in place of the selection, at the caret or at the end of the story; the open field takes the value over.
    pub fn insert_field(&mut self, field: char) -> StoryEdit {
        let end = self.value.len();
        let (from, to) = self.selected_bytes().or_else(|| self.caret_byte().map(|at| (at, at))).unwrap_or((end, end));
        let change = StoryEdit { offset: self.value[..from].chars().count(), delete: self.value[from..to].chars().count(), insert: field.into() };
        self.remember_value();
        self.value.replace_range(from..to, field.encode_utf8(&mut [0; 4]));
        self.value.clone_into(&mut self.base);
        let caret = self.value[..from].encode_utf16().count() as u32 + field.len_utf16() as u32;
        self.selection = vec![caret, caret];
        self.pending = None;
        self.revision = stamp(&self.value);
        change
    }

    /// 🔦️ The selected bytes of the field's value, `None` for a caret.
    pub fn selected_bytes(&self) -> Option<(usize, usize)> {
        let [anchor, head] = self.selection[..] else { return None };
        let (from, to) = (self.byte_at(anchor.min(head)), self.byte_at(anchor.max(head)));
        (from < to).then_some((from, to))
    }

    /// ‸ The byte the caret stands at, `None` while text is selected or nothing was reported.
    pub fn caret_byte(&self) -> Option<usize> {
        let [anchor, head] = self.selection[..] else { return None };
        (anchor == head).then(|| self.byte_at(head))
    }

    fn byte_at(&self, units: u32) -> usize {
        let mut seen = 0;
        self.value.char_indices().find(|(_, scalar)| {
            let before = seen;
            seen += scalar.len_utf16() as u32;
            before >= units
        }).map_or(self.value.len(), |(at, _)| at)
    }

    /// 🧲️ Carries the pending face across the change of the field from `before` to the current value: typing or deleting
    /// inside its bytes keeps it, a change anywhere else drops it.
    pub fn follow_pending(&mut self, before: &str) {
        let Some(pending) = self.pending else { return };
        let (at, deleted, inserted) = byte_change(before, &self.value, self.caret_byte());
        if deleted == 0 && inserted == 0 {
            return;
        }
        let (at, deleted, inserted) = (at as u32, deleted as u32, inserted as u32);
        self.pending = (at >= pending.from && at + deleted <= pending.to).then(|| PendingFace { to: pending.to - deleted + inserted, ..pending });
    }
}

/// ✂️ The one change from `before` to `after` in bytes: where it starts and how much it removes and adds. An insertion that
/// could stand at several places stands where the caret ends it.
fn byte_change(before: &str, after: &str, caret: Option<usize>) -> (usize, usize, usize) {
    if let Some((caret, grown)) = caret.zip(after.len().checked_sub(before.len()).filter(|grown| *grown > 0)) {
        if let Some(at) = caret.checked_sub(grown) {
            if before.as_bytes().get(..at) == after.as_bytes().get(..at) && before.as_bytes().get(at..) == after.as_bytes().get(caret..) {
                return (at, 0, grown);
            }
        }
    }
    let prefix: usize = before.chars().zip(after.chars()).take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum();
    let suffix: usize = before[prefix..].chars().rev().zip(after[prefix..].chars().rev()).take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum();
    (prefix, before.len() - prefix - suffix, after.len() - prefix - suffix)
}

/// 🎨️ `runs` with the bytes `from..to` set in `character_style_id`, or cleared of any character style without one.
pub fn styled_runs(runs: &[TextStyleRun], from: u64, to: u64, character_style_id: Option<&str>) -> Vec<TextStyleRun> {
    restyled_runs(runs, from, to, |_| character_style_id.map(str::to_owned))
}

/// 🧱️ The pieces of `from..to` over which one run rules; as in the shared layout, the last run covering a byte wins.
fn ruled_pieces(runs: &[TextStyleRun], from: u64, to: u64) -> Vec<(u64, u64, Option<&TextStyleRun>)> {
    let mut edges: Vec<u64> = runs.iter().flat_map(|run| [run.start, run.end]).filter(|at| *at > from && *at < to).chain([from, to]).collect();
    edges.sort_unstable();
    edges.dedup();
    edges.windows(2).map(|pair| (pair[0], pair[1], runs.iter().rev().find(|run| run.start <= pair[0] && run.end >= pair[1]))).collect()
}

/// ✂️ `runs` with every piece of `from..to` in the character style `style` picks for its ruling run; paragraph styles stay.
fn restyled_runs(runs: &[TextStyleRun], from: u64, to: u64, mut style: impl FnMut(Option<&TextStyleRun>) -> Option<String>) -> Vec<TextStyleRun> {
    let mut restyled = Vec::new();
    for run in runs {
        if run.end <= from || run.start >= to {
            restyled.push(run.clone());
            continue;
        }
        if run.start < from {
            restyled.push(TextStyleRun { end: from, ..run.clone() });
        }
        if run.end > to {
            restyled.push(TextStyleRun { start: to, ..run.clone() });
        }
    }
    let kept = restyled.len();
    for (start, end, ruling) in ruled_pieces(runs, from, to) {
        let paragraph_style_id = ruling.and_then(|run| run.paragraph_style_id.clone());
        let character_style_id = style(ruling);
        if paragraph_style_id.is_none() && character_style_id.is_none() {
            continue;
        }
        match restyled[kept..].last_mut() {
            Some(last) if last.end == start && last.paragraph_style_id == paragraph_style_id && last.character_style_id == character_style_id => last.end = end,
            _ => restyled.push(TextStyleRun { start, end, paragraph_style_id, character_style_id }),
        }
    }
    restyled
}

/// 🔚️ What Backspace at the start of a listed paragraph writes instead of joining it to the one before: the plain style to
/// create, if no style like it without a list exists, and the story's runs with that paragraph in it.
#[derive(Clone, Debug)]
pub struct ListEnd {
    pub created: Option<ParagraphStyle>,
    pub runs: Vec<TextStyleRun>,
}

/// 🔘️ Whether the paragraph starting at byte `at` of `story` is a bulleted or numbered one, and by which style.
fn list_style<'a>(snapshot: &'a LayoutSnapshot, story: &TextStory, at: usize) -> Option<&'a ParagraphStyle> {
    paragraph_style_at(snapshot, story, at).filter(|style| style.list_kind.is_some())
}

/// ⌫️ The end of a list the edit asks for: it removes nothing but the line break before a listed paragraph with text, and the
/// caret did not already stand before that break, which is how forward delete would remove it.
pub fn list_end(snapshot: &LayoutSnapshot, story: &TextStory, change: &StoryEdit, caret_before: Option<usize>, new_id: String) -> Option<ListEnd> {
    if change.delete != 1 || !change.insert.is_empty() {
        return None;
    }
    let (at, scalar) = story.content.char_indices().nth(change.offset)?;
    let start = at + scalar.len_utf8();
    if scalar != '\n' || start >= story.content.len() || caret_before == Some(at) {
        return None;
    }
    let listed = list_style(snapshot, story, start)?;
    let plain = ParagraphStyle { list_kind: None, list_marker: None, ..listed.clone() };
    let held = snapshot.paragraph_styles.iter().find(|style| ParagraphStyle { id: plain.id.clone(), name: plain.name.clone(), ..(*style).clone() } == plain);
    let style_id = held.map_or_else(|| new_id.clone(), |style| style.id.clone());
    let created = held.is_none().then(|| ParagraphStyle { id: new_id, ..plain });
    let end = story.content[start..].find('\n').map_or(story.content.len(), |next| start + next + 1);
    let (from, to) = (start as u64, end as u64);
    let mut runs: Vec<TextStyleRun> = Vec::new();
    for run in &story.style_runs {
        if run.end <= from || run.start >= to {
            runs.push(run.clone());
            continue;
        }
        if run.start < from {
            runs.push(TextStyleRun { end: from, ..run.clone() });
        }
        if run.end > to {
            runs.push(TextStyleRun { start: to, ..run.clone() });
        }
    }
    for (start, end, ruling) in ruled_pieces(&story.style_runs, from, to) {
        runs.push(TextStyleRun { start, end, paragraph_style_id: Some(style_id.clone()), character_style_id: ruling.and_then(|run| run.character_style_id.clone()) });
    }
    Some(ListEnd { created, runs })
}

/// 🅱️ A face variation the on-canvas commands switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextEmphasis {
    Bold,
    Italic,
}

/// 🎚️ What one emphasis switch writes: the character styles it has to create and the story's runs afterwards.
#[derive(Clone, Debug)]
pub struct EmphasisChange {
    pub created: Vec<CharacterStyle>,
    pub runs: Vec<TextStyleRun>,
}

const BOLD_WEIGHT: u32 = 600;

fn same_face(a: &CharacterStyle, b: &CharacterStyle) -> bool {
    a.font_family == b.font_family && a.font_size == b.font_size && a.font_weight == b.font_weight && a.italic.unwrap_or(false) == b.italic.unwrap_or(false) && a.color == b.color && a.tracking == b.tracking
}

fn plain_face() -> CharacterStyle {
    CharacterStyle { id: String::new(), name: None, font_family: None, font_size: None, font_weight: None, italic: None, color: None, tracking: None }
}

fn character<'a>(snapshot: &'a LayoutSnapshot, run: Option<&TextStyleRun>) -> Option<&'a CharacterStyle> {
    let id = run?.character_style_id.as_deref()?;
    snapshot.character_styles.iter().find(|style| style.id == id)
}

/// ⚖️ The weight a run has before its character style: that of its paragraph style, else of the first one.
fn weight_below(snapshot: &LayoutSnapshot, run: Option<&TextStyleRun>) -> u32 {
    run.and_then(|run| run.paragraph_style_id.as_deref()).and_then(|id| snapshot.paragraph_styles.iter().find(|style| style.id == id)).or_else(|| snapshot.paragraph_styles.first()).map_or(400, |style| style.font_weight)
}

fn carries(snapshot: &LayoutSnapshot, run: Option<&TextStyleRun>, emphasis: TextEmphasis) -> bool {
    match emphasis {
        TextEmphasis::Bold => character(snapshot, run).and_then(|style| style.font_weight).unwrap_or_else(|| weight_below(snapshot, run)) >= BOLD_WEIGHT,
        TextEmphasis::Italic => character(snapshot, run).and_then(|style| style.italic).unwrap_or(false),
    }
}

/// ‸ Whether text typed at byte `at` would carry `emphasis`: it takes the run a splice there extends, that of the byte after
/// the caret, or at the end of the story that of the byte before it.
pub fn carries_at(snapshot: &LayoutSnapshot, story: &TextStory, at: u64, emphasis: TextEmphasis) -> bool {
    let end = story.content.len() as u64;
    let run = story.style_runs.iter().rev().find(|run| run.start <= at && at < run.end || at == end && run.start < at && run.end == at);
    carries(snapshot, run, emphasis)
}

/// 🔀️ Switches `emphasis` over the bytes `from..to` of `story`: off when all of them already carry it, else on.
pub fn toggled_emphasis(snapshot: &LayoutSnapshot, story: &TextStory, from: u64, to: u64, emphasis: TextEmphasis, new_id: impl FnMut(usize) -> String) -> EmphasisChange {
    let on = !ruled_pieces(&story.style_runs, from, to).into_iter().all(|(_, _, run)| carries(snapshot, run, emphasis));
    emphasized(snapshot, story, from, to, &[(emphasis, on)], new_id)
}

/// 🎚️ Sets each emphasis of `wanted` over the bytes `from..to` of `story`. Each piece keeps its other attributes in the first
/// character style that matches, or in a new one named by `new_id`.
pub fn emphasized(snapshot: &LayoutSnapshot, story: &TextStory, from: u64, to: u64, wanted: &[(TextEmphasis, bool)], mut new_id: impl FnMut(usize) -> String) -> EmphasisChange {
    let mut created: Vec<CharacterStyle> = Vec::new();
    let runs = restyled_runs(&story.style_runs, from, to, |run| {
        let held = character(snapshot, run);
        if wanted.iter().all(|(emphasis, on)| carries(snapshot, run, *emphasis) == *on) {
            return held.map(|style| style.id.clone());
        }
        let mut face = held.cloned().unwrap_or_else(plain_face);
        for (emphasis, on) in wanted {
            if carries(snapshot, run, *emphasis) == *on {
                continue;
            }
            match emphasis {
                TextEmphasis::Bold => face.font_weight = if *on { Some(700) } else { (weight_below(snapshot, run) >= BOLD_WEIGHT).then_some(400) },
                TextEmphasis::Italic => face.italic = on.then_some(true),
            }
        }
        if same_face(&face, &plain_face()) {
            return None;
        }
        if let Some(style) = snapshot.character_styles.iter().chain(&created).find(|style| same_face(style, &face)) {
            return Some(style.id.clone());
        }
        (face.id, face.name) = (new_id(created.len()), None);
        created.push(face.clone());
        Some(face.id)
    });
    EmphasisChange { created, runs }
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
        if place.range.is_empty() {
            return;
        }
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
        let shown = field_text(content);
        let mut clusters: Vec<TextOverlayCluster> = rows
            .iter()
            .filter(|row| content.is_char_boundary(row[2] as usize) && content.is_char_boundary(row[3] as usize) && row[3] as usize <= content.len())
            .map(|row| {
                let shift = if upright { origin } else { [0.0, 0.0] };
                TextOverlayCluster {
                    start: field_byte(content, row[2] as usize),
                    end: field_byte(content, row[3] as usize),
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
        clusters.dedup_by(|next, held| {
            let same = next.start == held.start && next.end == held.end && next.line == held.line;
            if same {
                held.advance = next.x + next.advance - held.x;
            }
            same
        });
        let home_frame = (!upright).then(|| {
            let [ox, oy, tx, ty] = turned(bounds.rotation, [bounds.x + bounds.width * 0.5, bounds.y + bounds.height * 0.5]);
            [ox + origin[0] * tx, oy + origin[0] * ty, tx, ty]
        });
        let home = TextOverlayCluster { start: 0, end: 0, line: (0, 0), x: 0.0, advance: 0.0, top: if upright { 0.0 } else { origin[1] }, height: height(size), frame: home_frame };
        Some(TextOverlay {
            id: edit.id.clone(),
            value: if edit.lags(content) { field_text(&edit.value) } else { shown.clone() },
            transform: if upright { [1.0, 0.0, 0.0, 1.0, origin[0], origin[1]] } else { [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] },
            width: None,
            style: TextOverlayStyle { font_family: paragraph.map_or_else(|| "Layout Sans".to_owned(), |style| style.font_family.clone()), font_size: size, line_height: leading / size.max(1.0), letter_spacing: paragraph.map_or(0.0, |style| style.tracking), color: [0.0, 0.0, 0.0, 1.0], align: TextOverlayAlign::Start, italic: false },
            label: edit.label.clone(),
            escape: TextOverlayEscape::Commit,
            closing: false,
            lines: text_overlay_lines(&shown, &clusters, home),
            limit: Some(TEXT_EDIT_BYTES),
            live: true,
            revision: edit.published_revision(content),
            actions: TextOverlayActions { input: "textEditInput".into(), commit: "textEditCommit".into(), cancel: "textEditCancel".into(), chords: [("b", "toggleBold"), ("i", "toggleItalic")].map(|(key, action)| TextOverlayChord { key: key.into(), action: action.into() }).to_vec() },
        })
    }

    /// 🗂️ The canvas meta layer that carries the overlay.
    pub fn layer(&self, snapshot: &LayoutSnapshot) -> Option<String> {
        let overlay = self.overlay(snapshot)?;
        Some(format!(r#"{{"id":"meta:text-edit","role":"meta","textEdit":{}}}"#, semio_framework_pack_json::to_json_string(&overlay)))
    }
}

/// 🖍️ A range of one story marked on the canvas without opening its field: the quads of the glyphs painted so far.
#[derive(semio_framework_value::RetireOwned)]
pub struct TextHighlight {
    story: usize,
    from: usize,
    to: usize,
    quads: Vec<f64>,
}

impl TextHighlight {
    /// 🎬️ Marks the bytes `from..to` of the story `story_id`; `None` for an empty range or a missing story.
    pub fn open(snapshot: &LayoutSnapshot, (story_id, from, to): &(String, usize, usize)) -> Option<Self> {
        let story = snapshot.stories.iter().position(|story| story.id == *story_id)?;
        (from < to).then_some(Self { story, from: *from, to: *to, quads: Vec::new() })
    }

    pub fn wants(&self, story: usize) -> bool {
        self.story == story
    }

    /// ➕️ One painted glyph; its line box, turned with its frame, joins the mark when it draws a marked byte.
    pub fn push(&mut self, place: &LayoutGlyphPlace) {
        if place.range.start >= self.to || place.range.end <= self.from {
            return;
        }
        let (sin, cos) = f64::from(place.rotation).sin_cos();
        let [cx, cy] = place.center.map(f64::from);
        let (left, top) = (place.left, place.baseline - place.size * 0.8);
        for [x, y] in [[left, top], [left + place.advance, top], [left + place.advance, top + place.size], [left, top + place.size]] {
            self.quads.extend([cx + (x - cx) * cos - (y - cy) * sin, cy + (x - cx) * sin + (y - cy) * cos]);
        }
    }

    /// 🗂️ The canvas layer of the mark, `None` while no glyph of the range was painted.
    pub fn layer(&self) -> Option<String> {
        if self.quads.is_empty() {
            return None;
        }
        let quads: Vec<String> = self
            .quads
            .chunks_exact(8)
            .map(|q| format!(r#"{{"kind":"move","to":[{},{}]}},{{"kind":"line","to":[{},{}]}},{{"kind":"line","to":[{},{}]}},{{"kind":"line","to":[{},{}]}},{{"kind":"close"}}"#, q[0], q[1], q[2], q[3], q[4], q[5], q[6], q[7]))
            .collect();
        Some(format!(r#"{{"id":"layout.highlight","kind":"path","fillRule":"nonzero","segments":[{}],"fill":{{"color":[0.98,0.8,0.1,0.35]}}}}"#, quads.join(",")))
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
