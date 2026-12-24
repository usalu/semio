//! 🔤️ On-canvas text editing: open (double click, Enter), input, commit, cancel and a character style on the selection. A
//! command sees the committed document; each input replaces the typing run's one `edit-story`.

use crate::canvas::page_or_first;
use crate::modes::edit::windows::blueprint::config::LayoutWindowConfig;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_layout_layout_engine::scene::display_list_and_hit_testing::hit_test_page_frames;
use semio_s_artifact_layout_layout_engine::text_edit::{styled_runs, TextEditSession};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::Frame;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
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

/// 🔤️ A session over the text frame `frame_id`; `None` for any other, locked or hidden frame.
fn session(doc: &LayoutSnapshot, frame_id: &str, id: &str, label: &str) -> Option<TextEditSession> {
    let frame = doc.pages.iter().flat_map(|page| &page.frames).find(|frame| frame.id() == frame_id)?;
    let Frame::Text { story_id, locked, visible, .. } = frame else { return None };
    let story = doc.stories.iter().find(|story| story.id == *story_id)?;
    (!*locked && *visible).then(|| TextEditSession::new(id.into(), frame_id, &story.id, label.into(), &story.content))
}

/// 🖱️ Opens the text frame under the double click.
pub fn open_at(payload: &CanvasDoubleClick, doc: &LayoutSnapshot, config: &LayoutWindowConfig, page_id: &str, id: &str, label: &str) -> Option<TextEditSession> {
    let page = page_or_first(doc, page_id)?;
    let camera = semio_framework_canvas::camera::Camera { x: config.camera.x, y: config.camera.y, zoom: config.camera.zoom.max(0.0001) };
    let viewport = semio_framework_canvas::camera::Viewport { width: payload.width.max(1.0) as u32, height: payload.height.max(1.0) as u32, dpr: 1.0 };
    let world = semio_framework_canvas::camera::screen_to_world(&camera, &viewport, semio_framework_canvas::Point::new(payload.x, payload.y));
    session(doc, &hit_test_page_frames(doc, page, world.x as f32, world.y as f32)?, id, label)
}

/// ⏎️ Opens the one selected text frame.
pub fn open_selected(doc: &LayoutSnapshot, selected: &[String], id: &str, label: &str) -> Option<TextEditSession> {
    let [frame_id] = selected else { return None };
    session(doc, frame_id, id, label)
}

fn open_session(source: &str, id: &str) -> Option<TextEditSession> {
    TextEditSession::read(source).filter(|edit| edit.open && edit.id == id)
}

/// ⌨️ The run's `edit-story` for one input and the session after it; `None` for a stale or refused input.
pub fn input(payload: &TextEditInput, doc: &LayoutSnapshot, source: &str) -> Option<(LayoutMutation, TextEditSession)> {
    let mut edit = open_session(source, &payload.id).filter(|_| !payload.refused)?;
    let story = doc.stories.iter().find(|story| story.id == edit.story_id)?;
    let change = edit.input(&story.content, &payload.value, payload.revision);
    edit.selection.clone_from(&payload.selection);
    Some((LayoutMutation::EditStory(EditStory { id: story.id.clone(), offset: change.offset, delete: change.delete, insert: change.insert }), edit))
}

/// ✅️ The closed session, remembering its selection.
pub fn close(source: &str, id: &str, selection: Option<&[u32]>) -> Option<TextEditSession> {
    let mut edit = open_session(source, id)?;
    edit.open = false;
    if let Some(selection) = selection {
        edit.selection = selection.to_vec();
    }
    Some(edit)
}

/// 🎨️ The `set-story-runs` of the remembered selection; `None` without one or once the story moved on.
pub fn style(payload: &StyleTextSelection, doc: &LayoutSnapshot, source: &str) -> Option<LayoutMutation> {
    let edit = TextEditSession::read(source)?;
    let story = doc.stories.iter().find(|story| story.id == edit.story_id && story.content == edit.value)?;
    let (from, to) = edit.selected_bytes()?;
    let runs = styled_runs(&story.style_runs, from as u64, to as u64, payload.style_id.as_deref());
    Some(LayoutMutation::SetStoryRuns(SetStoryRuns { id: story.id.clone(), runs }))
}
