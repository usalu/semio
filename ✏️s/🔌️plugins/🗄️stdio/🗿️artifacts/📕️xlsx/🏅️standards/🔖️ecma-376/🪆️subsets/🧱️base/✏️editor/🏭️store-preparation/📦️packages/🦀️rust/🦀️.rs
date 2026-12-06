//! 🏭 Routes XLSX publication and replay through the authored operation's Store authority.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_framework_value::{RetirementDemand, ValueError, retained_clone::{RetainedCloneBirthDemand, RetainedCloneGrant, RetainedCloneProgress}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use store::os_store::{
    ArtifactStoreBatchDigest, ColdMutationApplyFactory,
    document_store_owners::{self, DocumentStoreOwners, DocumentStoreOwnersAdmissionError},
    one_item::{ArtifactStoreOneItemFootprint, ArtifactStoreOneItemGrant},
    one_item_publication::{ArtifactStoreOneItemPreparation, ArtifactStoreOneItemPreparationFactory, ArtifactStoreOneItemPreparationRequest},
    replay_preparation::{ArtifactReplayPreparation, ArtifactReplayPreparationFactory, ArtifactReplayPreparationRequest},
    store_schema::HistoryLane,
};

#[path = "../../shared-route.rs"]
mod shared_route;
#[path = "../../selection-native.rs"]
mod selection_native;
#[path = "../../request-custody.rs"]
mod request_custody;

store::os_store::concrete_mutation_apply_preparation_factory!(RetainedXlsxPreparation, XlsxSnapshot, XlsxMutation);

type PublicationRequest = ArtifactStoreOneItemPreparationRequest<XlsxSnapshot, XlsxMutation, XlsxMutation>;
type Publication = Box<dyn ArtifactStoreOneItemPreparation<XlsxSnapshot, XlsxMutation>>;
type ReplayRequest = ArtifactReplayPreparationRequest<XlsxSnapshot, XlsxMutation>;
type Replay = Box<dyn ArtifactReplayPreparation<XlsxSnapshot, XlsxMutation>>;
type OwnerAdmission = Result<(DocumentStoreOwners<XlsxSnapshot, XlsxMutation>, RetainedCloneProgress), DocumentStoreOwnersAdmissionError<XlsxSnapshot, XlsxMutation>>;

#[derive(Default, semio_framework_value::FactoryPayloadRetirement)]
struct XlsxStoreSemantics {
    #[factory_owned]
    retained: RetainedXlsxPreparation,
    #[factory_owned]
    cold: ColdMutationApplyFactory<XlsxSnapshot, XlsxMutation>,
}

impl XlsxStoreSemantics {
    fn publication(&self, mutation: &XlsxMutation) -> &dyn ArtifactStoreOneItemPreparationFactory<XlsxSnapshot, XlsxMutation> {
        if mutation.uses_retained_package_preparation() { &self.retained } else { &self.cold }
    }

    fn replay(&self, mutation: &XlsxMutation) -> &dyn ArtifactReplayPreparationFactory<XlsxSnapshot, XlsxMutation> {
        if mutation.uses_retained_package_preparation() { &self.retained } else { &self.cold }
    }
}

impl ArtifactStoreOneItemPreparationFactory<XlsxSnapshot, XlsxMutation> for XlsxStoreSemantics {
    fn begin_batch_digest(
        &self, edit: &mut Option<Box<protocol::Edit<XlsxMutation>>>, grant: RetainedCloneGrant,
    ) -> Result<Option<(Box<dyn ArtifactStoreBatchDigest<XlsxMutation>>, RetainedCloneProgress)>, ValueError> {
        self.retained.begin_batch_digest(edit, grant)
    }

    fn preflight(&self, mutation: &XlsxMutation, lane: HistoryLane) -> Result<ArtifactStoreOneItemFootprint, String> {
        self.publication(mutation).preflight(mutation, lane)
    }

    fn begin_demand(&self, mutation: &XlsxMutation, lane: HistoryLane) -> Result<RetainedCloneBirthDemand, ValueError> {
        self.publication(mutation).begin_demand(mutation, lane)
    }

    fn begin_copy_byte_demand(&self, mutation: &XlsxMutation, lane: HistoryLane) -> Result<usize, ValueError> {
        self.publication(mutation).begin_copy_byte_demand(mutation, lane)
    }

    fn begin(&self, request: PublicationRequest, grant: ArtifactStoreOneItemGrant) -> Result<(Publication, RetainedCloneProgress), (ValueError, PublicationRequest)> {
        self.publication(&request.mutation).begin(request, grant)
    }
}

impl ArtifactReplayPreparationFactory<XlsxSnapshot, XlsxMutation> for XlsxStoreSemantics {
    fn preparation_birth_demand(&self) -> RetirementDemand {
        let retained = self.retained.preparation_birth_demand();
        let cold = self.cold.preparation_birth_demand();
        RetirementDemand {
            copy_bytes: retained.copy_bytes.max(cold.copy_bytes),
            capacity_bytes: retained.capacity_bytes.max(cold.capacity_bytes),
            release_bytes: retained.release_bytes.max(cold.release_bytes),
            depth: retained.depth.max(cold.depth),
        }
    }

    fn preparation_birth_demand_for(&self, input: semio_framework_value::RetainedCloneRef<'_, XlsxMutation>) -> RetirementDemand {
        self.replay(input.get()).preparation_birth_demand_for(input)
    }

    fn begin(&self, request: ReplayRequest, grant: RetainedCloneGrant) -> Result<(Replay, RetainedCloneProgress), (ValueError, ReplayRequest)> {
        let factory = match request.input.borrow() {
            Ok(source) => self.replay(source.get()),
            Err(error) => return Err((error, request)),
        };
        factory.begin(request, grant)
    }
}

const INLINE_FACTORIES: RetainedCloneBirthDemand = RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 };

/// 📏 Prices the publication and replay authority installed by every XLSX profile.
pub fn xlsx_document_store_owners_demand() -> Result<RetirementDemand, ValueError> {
    document_store_owners::bounded_artifact_store_owners_shared_semantic_source_demands::<XlsxSnapshot, XlsxMutation, XlsxStoreSemantics>(INLINE_FACTORIES, 0)
}

/// 🧾 Admits the shared XLSX authority and preserves its typed history wire.
pub fn admit_xlsx_document_store_owners(grant: RetainedCloneGrant) -> OwnerAdmission {
    document_store_owners::bounded_artifact_store_owners_with_shared_semantic_preparation(grant, INLINE_FACTORIES, 0, XlsxStoreSemantics::default)
        .map(|(mut owners, progress)| {
            owners.operation_wire = XlsxMutation::install_original_history_wire(owners.operation_wire);
            (owners, progress)
        })
}

