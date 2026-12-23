//! ✏️ ✏️ Layout play app commands command — `add-frame`.

use crate::config::{LayoutConfigMutation, LayoutConfig};
use crate::cards;
use crate::faults::{KIND_UNKNOWN, LAYER_LOCKED, LINK_REQUIRED, PAGE_UNKNOWN};

use semio_s_artifact_layout_layout_mutations_frames::create_frame::CreateFrame;
use semio_s_artifact_layout_layout_mutations::LayoutMutation;
use semio_s_artifact_layout_layout_model::Frame;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
pub struct AddFrame {
    pub kind: String,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub page_id: Option<String>,
}

pub fn handle(payload: &AddFrame, doc: &ArtifactView<'_, LayoutSnapshot>, _cfg: &ConfigView<'_, LayoutConfig>) -> Result<Emit<LayoutMutation, LayoutConfigMutation>, Fault> {
    let document = doc.snapshot;
    let page = match payload.page_id.as_deref().filter(|id| !id.is_empty()) {
        Some(id) => document.pages.iter().find(|page| page.id == id),
        None => document.pages.first(),
    };
    let page = page.ok_or_else(|| PAGE_UNKNOWN.fault())?;
    let page_id = page.id.clone();
    let index = page.frames.len();
    let frame_id = doc.operation()?.entity_id("frame", "add-frame")?;
    let mut artifact_mutations = Vec::new();
    let layer_id = crate::canvas::owning_layer(page, &mut artifact_mutations).ok_or_else(|| LAYER_LOCKED.fault())?;
    let frame = match payload.kind.as_str() {
        "text" => Frame::Text {
            id: frame_id.clone(),
            layer_id: layer_id.clone(),
            bounds: semio_s_artifact_layout_layout_model::LayoutBounds { x: payload.x.unwrap_or(48.0), y: payload.y.unwrap_or(120.0), width: 200.0, height: 120.0, rotation: 0.0 },
            locked: None,
            visible: None,
            story_id: document.stories.first().map_or_else(|| "story-1".into(), |story| story.id.clone()),
            thread_next: None,
            columns: 1,
            inset: semio_s_artifact_layout_layout_model::LayoutRect { x: 4.0, y: 4.0, width: 192.0, height: 112.0 },
            wrap_mode: "box".into(),
        },
        "image" => Frame::Image {
            id: frame_id.clone(),
            layer_id: layer_id.clone(),
            bounds: semio_s_artifact_layout_layout_model::LayoutBounds { x: payload.x.unwrap_or(48.0), y: payload.y.unwrap_or(280.0), width: 160.0, height: 120.0, rotation: 0.0 },
            locked: None,
            visible: None,
            link_id: document.links.first().ok_or_else(|| LINK_REQUIRED.fault())?.id.clone(),
        },
        "rect" => Frame::Rect {
            id: frame_id.clone(),
            layer_id: layer_id.clone(),
            bounds: semio_s_artifact_layout_layout_model::LayoutBounds { x: payload.x.unwrap_or(48.0), y: payload.y.unwrap_or(48.0), width: 120.0, height: 64.0, rotation: 0.0 },
            locked: None,
            visible: None,
            fill: Some([0.2, 0.24, 0.3, 1.0]),
            stroke: None,
        },
        id => cards::frame(cards::from_catalogue_id(id).ok_or_else(|| KIND_UNKNOWN.fault())?, frame_id.clone(), layer_id.clone(), payload.x.unwrap_or(48.0), payload.y.unwrap_or(48.0), None),
    };
    artifact_mutations.push(LayoutMutation::CreateFrame(CreateFrame { page_id, frame, index: Some(index), layer_id: Some(layer_id) }));
    Ok(Emit {
        artifact_mutations,
        effects: vec![crate::layout_select_effect(std::slice::from_ref(&frame_id), "replace")],
        ..Default::default()
    })
}

