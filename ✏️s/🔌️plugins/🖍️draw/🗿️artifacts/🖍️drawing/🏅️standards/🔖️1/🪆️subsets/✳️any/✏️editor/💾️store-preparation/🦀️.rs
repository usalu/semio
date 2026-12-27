//! 💾️ Drawing store preparation: the one item publication preparation factory, bounded by the drawing work items and otherwise the cold mutation preparation of the store.
//! 💾️ Drawing publication and replay use the genuine shared retained decision, preflight, inverse and commit stages.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory as _;

/// 🧮️ Work item bound shared by the bounded drawing commands and the store preparation.
pub const DRAWING_BOUNDED_WORK_ITEMS: usize = semio_s_artifact_draw_drawing_model::limits::EDITABLE_ITEMS;

//#region 📬️StorePreparation
/// 📬️ The drawing document lane: the store's cold preparation behind the drawing work item bound.
#[derive(Default, semio_framework_value::FactoryPayloadRetirement)]
pub struct DrawingArtifactStorePreparationFactory;

type DrawingCold = store::ColdMutationApplyFactory<DrawingSnapshot, DrawingMutation>;
type DrawingPreparationRequest = store::os_store::one_item_publication::ArtifactStoreOneItemPreparationRequest<DrawingSnapshot, DrawingMutation, DrawingMutation>;
type DrawingPreparation = Box<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparation<DrawingSnapshot, DrawingMutation>>;

impl store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<DrawingSnapshot, DrawingMutation> for DrawingArtifactStorePreparationFactory {
    fn begin_batch_digest(&self, edit: &mut Option<Box<protocol::Edit<DrawingMutation>>>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<Option<(Box<dyn store::ArtifactStoreBatchDigest<DrawingMutation>>, semio_framework_value::retained_clone::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        DrawingCold::default().begin_batch_digest(edit, grant)
    }

    fn preflight(&self, mutation: &DrawingMutation, lane: store::os_store::store_schema::HistoryLane) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
        DrawingCold::default().preflight(mutation, lane)
    }

    fn begin_demand(&self, mutation: &DrawingMutation, lane: store::os_store::store_schema::HistoryLane) -> Result<semio_framework_value::retained_clone::RetainedCloneBirthDemand, semio_framework_value::ValueError> {
        DrawingCold::default().begin_demand(mutation, lane)
    }

    fn begin_copy_byte_demand(&self, mutation: &DrawingMutation, lane: store::os_store::store_schema::HistoryLane) -> Result<usize, semio_framework_value::ValueError> {
        DrawingCold::default().begin_copy_byte_demand(mutation, lane)
    }

    fn begin(&self, request: DrawingPreparationRequest, grant: store::os_store::one_item::ArtifactStoreOneItemGrant) -> Result<(DrawingPreparation, semio_framework_value::retained_clone::RetainedCloneProgress), (semio_framework_value::ValueError, DrawingPreparationRequest)> {
        let items = request.base.get().layers.len().saturating_add(request.base.get().assets.len());
        if items > DRAWING_BOUNDED_WORK_ITEMS {
            return Err((semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "drawing preparation exceeds its bounded work items"), request));
        }
        DrawingCold::default().begin(request, grant)
    }
}
impl store::os_store::replay_preparation::ArtifactReplayPreparationFactory<DrawingSnapshot, DrawingMutation> for DrawingArtifactStorePreparationFactory {
    fn preparation_birth_demand(&self) -> semio_framework_value::RetirementDemand {
        store::os_store::replay_preparation::ArtifactReplayPreparationFactory::preparation_birth_demand(&DrawingCold::default())
    }

    fn begin(&self, request: store::os_store::replay_preparation::ArtifactReplayPreparationRequest<DrawingSnapshot, DrawingMutation>, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<(Box<dyn store::os_store::replay_preparation::ArtifactReplayPreparation<DrawingSnapshot, DrawingMutation>>, semio_framework_value::retained_clone::RetainedCloneProgress), (semio_framework_value::ValueError, store::os_store::replay_preparation::ArtifactReplayPreparationRequest<DrawingSnapshot, DrawingMutation>)> {
        store::os_store::replay_preparation::ArtifactReplayPreparationFactory::begin(&DrawingCold::default(), request, grant)
    }
}

/// 📏️ Quotes the document owner catalog whose one drawing issuer serves publication and replay.
pub fn drawing_document_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
    store::os_store::document_store_owners::bounded_artifact_store_owners_shared_semantic_source_demands::<DrawingSnapshot, DrawingMutation, DrawingArtifactStorePreparationFactory>(semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 }, 0)
}

/// 🗃️ Admits the document owner catalog with the drawing issuer installed for publication and replay, so a persisted folder with history restores.
pub fn drawing_document_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<DrawingSnapshot, DrawingMutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<DrawingSnapshot, DrawingMutation>> {
    store::os_store::document_store_owners::bounded_artifact_store_owners_with_shared_semantic_preparation(grant, semio_framework_value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 }, 0, DrawingArtifactStorePreparationFactory::default)
        .map(|(mut owners, progress)| {
            owners.operation_wire = drawing_history_wire(owners.operation_wire);
            (owners, progress)
        })
}

fn drawing_history_wire(wire: store::os_store::ArtifactOperationWire<DrawingMutation>) -> store::os_store::ArtifactOperationWire<DrawingMutation> {
    use store::os_store::{original_edit::with_original_edit_message, whole_document_target, ArtifactPersistedOperation};

    with_original_edit_message(DrawingMutation::install_persisted_receiving(wire).with_original_target(whole_document_target))
}
//#endregion 📬️StorePreparation

#[path="🏭️member/🦀️.rs"]pub mod member;
pub use member::{DrawingMemberStoreProducer,DrawingMemberWirePreparationFactory,DRAWING_MEMBER_OPERATION_SCHEMA};

#[cfg(test)]
#[path="🧪️tests/🔬️large-content/🦀️.rs"]
mod large_content_tests;
