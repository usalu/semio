//! 📑 `update-text-frame` — sets a text frame's story, thread, and inset.

use semio_s_artifact_layout_layout_diff::{LayoutPagesDelta, PageFramesDelta, PagePatch};
use semio_s_artifact_layout_layout_diff::LayoutPagesModification;
use semio_s_artifact_layout_layout_model::Frame;
use semio_s_artifact_layout_layout_diff::{FramePatch, LayoutDiff};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, dsl::MutationLeaf, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct UpdateTextFrame {
    pub page_id: String,
    pub frame_id: String,
    pub story_id: String,
    pub thread_next: Option<String>,
    pub inset_x: f64,
    pub inset_y: f64,
    pub inset_width: f64,
    pub inset_height: f64,
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub vertical_align: Option<String>,
}

impl<Op> MutationKind<LayoutSnapshot, Op> for UpdateTextFrame where Op: protocol::Mutation<LayoutSnapshot, Diff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::update_text_frame::UpdateTextFrame> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "update", entity: "text-frame", kind: "update-text-frame", record: "UpdatedTextFrame" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Update text frame \"{}\"", self.frame_id), &format!("Textrahmen \"{}\" aktualisieren", self.frame_id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.page_id.clone(), self.frame_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LayoutSnapshot, Op> for UpdateTextFrame where Op: protocol::ColdMutation<LayoutSnapshot, ReferenceDiff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::update_text_frame::UpdateTextFrame> {
    fn diff(&self, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
        diff_update_text_frame(self, base)
    }
    fn inverse(&self, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        inverse_update_text_frame(self, base)?
    
    })
}
}

pub fn diff_update_text_frame(payload: &UpdateTextFrame, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
    let Some(page) = base.pages.iter().find(|page| page.id == payload.page_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Page \"{}\" does not exist.", payload.page_id), [payload.page_id.clone()]);
    };
    let Some(frame) = page.frames.iter().find(|frame| frame.id() == payload.frame_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Frame \"{}\" does not exist on page \"{}\".", payload.frame_id, payload.page_id), [payload.frame_id.clone()]);
    };
    let Frame::Text { story_id, thread_next, inset, vertical_align, .. } = frame else {
        return protocol::MutationOutcome::error("mutation.target-mismatch", format!("Frame \"{}\" is not a text frame.", payload.frame_id), [payload.frame_id.clone()]);
    };
    if !base.stories.iter().any(|story| story.id == payload.story_id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Story \"{}\" does not exist.", payload.story_id), [payload.story_id.clone()]);
    }
    if let Err(message) = semio_s_artifact_layout_layout_model::validation::validate_thread_edge(base, &payload.frame_id, &payload.story_id, payload.thread_next.as_deref()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", message, [payload.frame_id.clone()]);
    }
    if !payload.inset_x.is_finite() || !payload.inset_y.is_finite() || !payload.inset_width.is_finite() || !payload.inset_height.is_finite() || payload.inset_width < 0.0 || payload.inset_height < 0.0 {
        return protocol::MutationOutcome::fatal("mutation.invariant", "Text inset origin must be finite and the inset size must be finite and non-negative.", std::iter::empty::<String>());
    }
    if !semio_s_artifact_layout_layout_model::validation::vertical_align_valid(payload.vertical_align.as_deref()) {
        return protocol::MutationOutcome::fatal("mutation.invariant", semio_s_artifact_layout_layout_model::validation::VERTICAL_ALIGN_RULE, [payload.frame_id.clone()]);
    }
    if story_id == &payload.story_id && thread_next == &payload.thread_next && semio_framework_value::equal_f64(inset.x, payload.inset_x) && semio_framework_value::equal_f64(inset.y, payload.inset_y) && semio_framework_value::equal_f64(inset.width, payload.inset_width) && semio_framework_value::equal_f64(inset.height, payload.inset_height) && vertical_align == &payload.vertical_align {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Text frame is already set to that value.");
    }
    protocol::MutationOutcome::new(LayoutDiff {
        pages: Some(LayoutPagesDelta {
            modified: vec![LayoutPagesModification {
                id: payload.page_id.clone(),
                patch: PagePatch {
                    frames: PageFramesDelta::modification(payload.frame_id.clone(), FramePatch {
                            story_id: Some(payload.story_id.clone()),
                            thread_next: Some(payload.thread_next.clone()),
                            inset_x: Some(payload.inset_x),
                            inset_y: Some(payload.inset_y),
                            inset_width: Some(payload.inset_width),
                            inset_height: Some(payload.inset_height),
                            vertical_align: (vertical_align.is_some() || payload.vertical_align.is_some()).then_some(payload.vertical_align.clone()),
                            ..Default::default()
                        }),
                    ..Default::default()
                },
            }],
            ..Default::default()
        }),
        ..Default::default()
    })
}

pub fn inverse_update_text_frame<Op: From<crate::update_text_frame::UpdateTextFrame>>(payload: &UpdateTextFrame, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if diff_update_text_frame(payload, base).diff() == &LayoutDiff::default() { return Ok(Vec::new()); }
    Ok((|| {
    let Some(page) = base.pages.iter().find(|page| page.id == payload.page_id) else { return Vec::new() };
    let Some(Frame::Text { story_id, thread_next, inset, vertical_align, .. }) = page.frames.iter().find(|frame| frame.id() == payload.frame_id) else { return Vec::new() };
    vec![Op::from(UpdateTextFrame {
        page_id: payload.page_id.clone(),
        frame_id: payload.frame_id.clone(),
        story_id: story_id.clone(),
        thread_next: thread_next.clone(),
        inset_x: inset.x,
        inset_y: inset.y,
        inset_width: inset.width,
        inset_height: inset.height,
        vertical_align: vertical_align.clone(),
    })]

    })())
}


impl PartialEq for UpdateTextFrame {
    fn eq(&self, other: &Self) -> bool {
        self.page_id == other.page_id
            && self.frame_id == other.frame_id
            && self.story_id == other.story_id
            && self.thread_next == other.thread_next
            && semio_framework_value::equal_f64(self.inset_x, other.inset_x)
            && semio_framework_value::equal_f64(self.inset_y, other.inset_y)
            && semio_framework_value::equal_f64(self.inset_width, other.inset_width)
            && semio_framework_value::equal_f64(self.inset_height, other.inset_height)
            && self.vertical_align == other.vertical_align
    }
}
