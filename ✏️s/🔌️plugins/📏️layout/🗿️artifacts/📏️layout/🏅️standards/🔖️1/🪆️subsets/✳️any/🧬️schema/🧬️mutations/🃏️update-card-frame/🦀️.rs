//! 🃏️ `update-card-frame` — sets a card frame's content and link. An absent field stays; an empty `linkId` unlinks.

use semio_s_artifact_layout_layout_diff::{LayoutPagesDelta, PageFramesDelta, PagePatch};
use semio_s_artifact_layout_layout_diff::LayoutPagesModification;
use semio_s_artifact_layout_layout_model::Frame;
use semio_s_artifact_layout_layout_diff::{FramePatch, LayoutDiff};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, dsl::MutationLeaf, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct UpdateCardFrame {
    pub page_id: String,
    pub frame_id: String,
    pub content: Option<String>,
    pub link_id: Option<String>,
}

impl<Op> MutationKind<LayoutSnapshot, Op> for UpdateCardFrame where Op: protocol::Mutation<LayoutSnapshot, Diff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::update_card_frame::UpdateCardFrame> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "update", entity: "card-frame", kind: "update-card-frame", record: "UpdatedCardFrame" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Update card frame \"{}\"", self.frame_id), &format!("Kartenrahmen \"{}\" aktualisieren", self.frame_id))
    }
    fn target(&self) -> Vec<String> {
        vec![self.page_id.clone(), self.frame_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<LayoutSnapshot, Op> for UpdateCardFrame where Op: protocol::ColdMutation<LayoutSnapshot, ReferenceDiff = semio_s_artifact_layout_layout_diff::LayoutDiff> + From<crate::update_card_frame::UpdateCardFrame> {
    fn diff(&self, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
        diff_update_card_frame(self, base)
    }
    fn inverse(&self, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        inverse_update_card_frame(self, base)
    }
}

pub fn diff_update_card_frame(payload: &UpdateCardFrame, base: &LayoutSnapshot) -> protocol::MutationOutcome<LayoutDiff> {
    let Some(page) = base.pages.iter().find(|page| page.id == payload.page_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Page \"{}\" does not exist.", payload.page_id), [payload.page_id.clone()]);
    };
    let Some(frame) = page.frames.iter().find(|frame| frame.id() == payload.frame_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Frame \"{}\" does not exist on page \"{}\".", payload.frame_id, payload.page_id), [payload.frame_id.clone()]);
    };
    let Frame::Card { card_kind, content, link_id, .. } = frame else {
        return protocol::MutationOutcome::error("mutation.target-mismatch", format!("Frame \"{}\" is not a card frame.", payload.frame_id), [payload.frame_id.clone()]);
    };
    if let Some(next) = &payload.content {
        if let Err(message) = semio_s_artifact_layout_layout_model::validation::validate_card(card_kind, next) {
            return protocol::MutationOutcome::fatal("mutation.invariant", message, [payload.frame_id.clone()]);
        }
    }
    let next_link = payload.link_id.as_ref().map(|id| (!id.is_empty()).then(|| id.clone()));
    if let Some(Some(id)) = &next_link {
        if !base.links.iter().any(|link| &link.id == id) {
            return protocol::MutationOutcome::error("mutation.target-missing", format!("Link \"{id}\" does not exist."), [id.clone()]);
        }
    }
    if payload.content.as_ref().is_none_or(|next| next == content) && next_link.as_ref().is_none_or(|next| next == link_id) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Card frame is already set to that value.");
    }
    protocol::MutationOutcome::new(LayoutDiff {
        pages: Some(LayoutPagesDelta {
            modified: vec![LayoutPagesModification {
                id: payload.page_id.clone(),
                patch: PagePatch {
                    frames: PageFramesDelta::modification(payload.frame_id.clone(), FramePatch { content: payload.content.clone(), link_id: next_link, ..Default::default() }),
                    ..Default::default()
                },
            }],
            ..Default::default()
        }),
        ..Default::default()
    })
}

pub fn inverse_update_card_frame<Op: From<crate::update_card_frame::UpdateCardFrame>>(payload: &UpdateCardFrame, base: &LayoutSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    if diff_update_card_frame(payload, base).diff() == &LayoutDiff::default() {
        return Ok(Vec::new());
    }
    let frame = base.pages.iter().find(|page| page.id == payload.page_id).and_then(|page| page.frames.iter().find(|frame| frame.id() == payload.frame_id));
    let Some(Frame::Card { content, link_id, .. }) = frame else { return Ok(Vec::new()) };
    Ok(vec![Op::from(UpdateCardFrame { page_id: payload.page_id.clone(), frame_id: payload.frame_id.clone(), content: Some(content.clone()), link_id: Some(link_id.clone().unwrap_or_default()) })])
}
