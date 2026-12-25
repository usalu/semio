//! 🔤️ On-canvas text editing: open (double click, Enter), input, commit, cancel and a character style on the selection. A
//! command sees the committed document; each input replaces the typing run's one `edit-story`.

use crate::canvas::page_or_first;
use crate::modes::edit::windows::blueprint::config::LayoutWindowConfig;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_layout_layout_engine::scene::display_list_and_hit_testing::hit_test_page_frames;
use semio_s_artifact_layout_layout_engine::text_edit::{carries_at, emphasized, field_text, list_end, story_text, styled_runs, toggled_emphasis, EmphasisChange, PendingFace, TextEditSession};
pub use semio_s_artifact_layout_layout_engine::scene::paragraph::{PAGE_COUNT, PAGE_NUMBER};
pub use semio_s_artifact_layout_layout_engine::text_edit::TextEmphasis;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::story_splice::splice;
use semio_s_artifact_layout_layout_model::{Frame, TextStory};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_mutations_content::{create_paragraph_style::CreateParagraphStyle, create_character_style::CreateCharacterStyle, update_character_style::UpdateCharacterStyle};
use semio_s_artifact_layout_layout_mutations_content_2::{edit_story::EditStory, set_story_runs::SetStoryRuns};

/// 🖱️ A double click on the canvas, in surface pixels.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "canvas-double-click")]
pub struct CanvasDoubleClick {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// ⏎️ Opens the selected text frame.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "edit-text")]
pub struct EditText {}

/// ⌨️ The field's whole value after one typed change.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "text-edit-input")]
pub struct TextEditInput {
    pub id: String,
    pub value: String,
    #[value(default)]
    pub refused: bool,
    #[value(default)]
    pub selection: Vec<u32>,
    #[value(default)]
    pub revision: u32,
}

/// ✅️ The field closed and keeps what was typed.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "text-edit-commit")]
pub struct TextEditCommit {
    pub id: String,
    #[value(default)]
    pub selection: Vec<u32>,
}

/// 🚪️ The field closed without a value.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "text-edit-cancel")]
pub struct TextEditCancel {
    pub id: String,
}

/// 🎨️ Sets the last selection of the text in a character style; without one, clears it.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "style-text-selection")]
pub struct StyleTextSelection {
    #[value(default)]
    pub style_id: Option<String>,
}

/// 🅱️ Switches bold on the selection of the text, or for what is typed next; an open field sends its own.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "toggle-bold")]
pub struct ToggleBold {
    #[value(default)]
    pub id: Option<String>,
    #[value(default)]
    pub value: Option<String>,
    #[value(default)]
    pub selection: Vec<u32>,
}

/// 🔠️ Switches italic on the selection of the text, or for what is typed next; an open field sends its own.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "toggle-italic")]
pub struct ToggleItalic {
    #[value(default)]
    pub id: Option<String>,
    #[value(default)]
    pub value: Option<String>,
    #[value(default)]
    pub selection: Vec<u32>,
}

/// #️⃣ Inserts the number of the page a frame stands on; an open field sends its own.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "insert-page-number")]
pub struct InsertPageNumber {
    #[value(default)]
    pub id: Option<String>,
    #[value(default)]
    pub value: Option<String>,
    #[value(default)]
    pub selection: Vec<u32>,
}

/// 🔢️ Inserts the number of pages of the document; an open field sends its own.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "insert-page-count")]
pub struct InsertPageCount {
    #[value(default)]
    pub id: Option<String>,
    #[value(default)]
    pub value: Option<String>,
    #[value(default)]
    pub selection: Vec<u32>,
}

/// 🔤️ A session over the text frame `frame_id`; `None` for any other, locked or hidden frame.
fn session(doc: &LayoutSnapshot, frame_id: &str, id: &str, label: &str) -> Option<TextEditSession> {
    let frame = doc.pages.iter().flat_map(|page| &page.frames).find(|frame| frame.id() == frame_id)?;
    let Frame::Text { story_id, .. } = frame else { return None };
    let story = doc.stories.iter().find(|story| story.id == *story_id)?;
    (!frame.locked() && frame.visible()).then(|| TextEditSession::new(id.into(), frame_id, &story.id, label.into(), &story.content))
}

/// 🎯️ The frame under the double click.
pub fn hit(payload: &CanvasDoubleClick, doc: &LayoutSnapshot, config: &LayoutWindowConfig, page_id: &str) -> Option<String> {
    let page = page_or_first(doc, page_id)?;
    let camera = semio_framework_canvas::camera::Camera { x: config.camera.x, y: config.camera.y, zoom: config.camera.zoom.max(0.0001) };
    let viewport = semio_framework_canvas::camera::Viewport { width: payload.width.max(1.0) as u32, height: payload.height.max(1.0) as u32, dpr: 1.0 };
    let world = semio_framework_canvas::camera::screen_to_world(&camera, &viewport, semio_framework_canvas::Point::new(payload.x, payload.y));
    hit_test_page_frames(doc, page, world.x as f32, world.y as f32)
}

/// 🖱️ Opens the text frame under the double click.
pub fn open_at(payload: &CanvasDoubleClick, doc: &LayoutSnapshot, config: &LayoutWindowConfig, page_id: &str, id: &str, label: &str) -> Option<TextEditSession> {
    session(doc, &hit(payload, doc, config, page_id)?, id, label)
}

/// ⏎️ Opens the one selected text frame.
pub fn open_selected(doc: &LayoutSnapshot, selected: &[String], id: &str, label: &str) -> Option<TextEditSession> {
    let [frame_id] = selected else { return None };
    session(doc, frame_id, id, label)
}

fn open_session(source: &str, id: &str) -> Option<TextEditSession> {
    TextEditSession::read(source).filter(|edit| edit.open && edit.id == id)
}

/// ⌨️ The run's mutations for one input and the session after it: the `edit-story`, and the face pending at the caret over
/// what was typed under it. `None` for a stale or refused input.
pub fn input(payload: &TextEditInput, doc: &LayoutSnapshot, source: &str, new_id: impl FnMut(usize) -> String) -> Option<(Vec<LayoutMutation>, TextEditSession)> {
    let mut edit = open_session(source, &payload.id).filter(|_| !payload.refused)?;
    let story = doc.stories.iter().find(|story| story.id == edit.story_id)?;
    let before = edit.value.clone();
    let caret = edit.caret_byte();
    let mut new_id = new_id;
    let change = edit.typed(&story.content, &payload.value, payload.revision, &payload.selection);
    edit.follow_pending(&before);
    if let Some(end) = list_end(doc, story, &change, caret, new_id(0)) {
        story.content.clone_into(&mut edit.value);
        story.content.clone_into(&mut edit.base);
        (edit.revision, edit.pending) = (payload.revision.wrapping_add(1), None);
        let kept = LayoutMutation::EditStory(EditStory { id: story.id.clone(), offset: 0, delete: 0, insert: String::new() });
        let created = end.created.map(|style| LayoutMutation::CreateParagraphStyle(CreateParagraphStyle { style, index: None }));
        let mutations = std::iter::once(kept).chain(created).chain([LayoutMutation::SetStoryRuns(SetStoryRuns { id: story.id.clone(), runs: end.runs })]).collect();
        return Some((mutations, edit));
    }
    let mut mutations = vec![LayoutMutation::EditStory(EditStory { id: story.id.clone(), offset: change.offset, delete: change.delete, insert: change.insert.clone() })];
    if let Some(pending) = edit.pending.filter(|pending| pending.to > pending.from) {
        if let Some(next) = splice(story, change.offset, change.delete, &change.insert).filter(|next| next.content == edit.value) {
            let wanted: Vec<_> = [(TextEmphasis::Bold, pending.bold), (TextEmphasis::Italic, pending.italic)].into_iter().filter_map(|(emphasis, on)| Some((emphasis, on?))).collect();
            let styled = emphasized(doc, &next, u64::from(pending.from), u64::from(pending.to), &wanted, new_id);
            if styled.runs != next.style_runs {
                mutations.extend(emphasis_mutations(&next.id, styled));
            }
        }
    }
    Some((mutations, edit))
}

/// ✅️ The closed session, remembering its selection.
pub fn close(source: &str, id: &str, selection: Option<&[u32]>) -> Option<TextEditSession> {
    let mut edit = open_session(source, id)?;
    edit.open = false;
    if let Some(selection) = selection {
        edit.select_shown(&field_text(&edit.value), selection);
    }
    Some(edit)
}

/// 🔦️ The story and the bytes of the remembered selection; `None` without one or once the story moved on.
fn remembered_selection<'a>(doc: &'a LayoutSnapshot, source: &str) -> Option<(&'a TextStory, u64, u64)> {
    let edit = TextEditSession::read(source)?;
    let story = doc.stories.iter().find(|story| story.id == edit.story_id && story.content == edit.value)?;
    let (from, to) = edit.selected_bytes()?;
    Some((story, from as u64, to as u64))
}

/// 🎨️ The `set-story-runs` of the remembered selection.
pub fn style(payload: &StyleTextSelection, doc: &LayoutSnapshot, source: &str) -> Option<LayoutMutation> {
    let (story, from, to) = remembered_selection(doc, source)?;
    let runs = styled_runs(&story.style_runs, from, to, payload.style_id.as_deref().filter(|id| !id.is_empty()));
    Some(LayoutMutation::SetStoryRuns(SetStoryRuns { id: story.id.clone(), runs }))
}

/// 🧱️ The mutations of one emphasis change: each missing character style is created and filled, then the story takes its runs.
fn emphasis_mutations(story_id: &str, change: EmphasisChange) -> Vec<LayoutMutation> {
    let styles = change.created.into_iter().flat_map(|style| {
        [
            LayoutMutation::CreateCharacterStyle(CreateCharacterStyle { id: style.id.clone(), name: None, index: None }),
            LayoutMutation::UpdateCharacterStyle(UpdateCharacterStyle { id: style.id, name: style.name, font_family: style.font_family, font_size: style.font_size, font_weight: style.font_weight, italic: style.italic, color: style.color, tracking: style.tracking }),
        ]
    });
    styles.chain([LayoutMutation::SetStoryRuns(SetStoryRuns { id: story_id.to_owned(), runs: change.runs })]).collect()
}

/// #️⃣ Puts a page field into a story in one undo step: at the selection or caret of the addressed field, else of the last
/// edited story, else at the end of the story of the one selected text frame. The session, if any, follows.
pub fn insert_field(field: char, id: Option<&str>, value: Option<&str>, selection: &[u32], selected: &[String], doc: &LayoutSnapshot, source: &str) -> Option<(LayoutMutation, Option<TextEditSession>)> {
    let held = TextEditSession::read(source).filter(|edit| id.is_none_or(|id| edit.open && edit.id == id) && (edit.open || selected.is_empty() || *selected == [edit.frame_id.clone()])).and_then(|mut edit| {
        let shown = value.map_or_else(|| field_text(&edit.value), str::to_owned);
        let typed = story_text(&shown);
        doc.stories.iter().find(|story| story.id == edit.story_id && story.content == typed)?;
        typed.clone_into(&mut edit.value);
        if selection.len() == 2 {
            edit.select_shown(&shown, selection);
        }
        Some(edit)
    });
    let (story_id, change, session) = match held {
        Some(mut edit) => {
            let change = edit.insert_field(field);
            (edit.story_id.clone(), change, Some(edit))
        }
        None => {
            let [frame_id] = selected else { return None };
            let mut edit = session(doc, frame_id, "", "").filter(|_| id.is_none())?;
            edit.selection.clear();
            (edit.story_id.clone(), edit.insert_field(field), None)
        }
    };
    Some((LayoutMutation::EditStory(EditStory { id: story_id, offset: change.offset, delete: change.delete, insert: change.insert }), session))
}

/// 🅱️ One bold or italic switch, in one undo step. A selection is restyled; at a caret of an open field the face is kept for
/// what is typed next. A field sends its id, value and selection, the palette none and takes the remembered ones. `None`
/// without a session, or while the story is not the field's value.
pub fn emphasize(emphasis: TextEmphasis, id: Option<&str>, value: Option<&str>, selection: &[u32], doc: &LayoutSnapshot, source: &str, new_id: impl FnMut(usize) -> String) -> Option<(Vec<LayoutMutation>, TextEditSession)> {
    let mut edit = TextEditSession::read(source).filter(|edit| id.is_none_or(|id| edit.open && edit.id == id))?;
    let shown = value.map_or_else(|| field_text(&edit.value), str::to_owned);
    let typed = story_text(&shown);
    let story = doc.stories.iter().find(|story| story.id == edit.story_id && story.content == typed)?;
    story.content.clone_into(&mut edit.value);
    story.content.clone_into(&mut edit.base);
    if selection.len() == 2 {
        edit.select_shown(&shown, selection);
    }
    if let Some((from, to)) = edit.selected_bytes() {
        edit.pending = None;
        let change = toggled_emphasis(doc, story, from as u64, to as u64, emphasis, new_id);
        return Some((emphasis_mutations(&story.id, change), edit));
    }
    let at = edit.caret_byte().filter(|_| edit.open)? as u32;
    let held = edit.pending.filter(|pending| pending.to == at).unwrap_or_default();
    let mut pending = PendingFace { from: at, to: at, ..held };
    let flag = match emphasis {
        TextEmphasis::Bold => &mut pending.bold,
        TextEmphasis::Italic => &mut pending.italic,
    };
    *flag = Some(!flag.unwrap_or_else(|| carries_at(doc, story, u64::from(at), emphasis)));
    edit.pending = Some(pending);
    Some((Vec::new(), edit))
}
