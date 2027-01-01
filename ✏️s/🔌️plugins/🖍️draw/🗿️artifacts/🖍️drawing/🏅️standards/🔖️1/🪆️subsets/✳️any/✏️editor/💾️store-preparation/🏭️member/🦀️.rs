//! 🏭️ Drawing member opening installs one actual original snapshot receiver and shared retained semantic issuer.
use super::{DrawingSnapshot,DrawingMutation,DrawingArtifactStorePreparationFactory};
pub use semio_s_artifact_draw_drawing_editor_member_wire as wire;
pub use wire::{DrawingMemberWirePreparationFactory,DRAWING_MEMBER_OPERATION_SCHEMA};
use std::sync::Arc;
use store::os_store::document_store_owners::{DocumentStoreOwners,DocumentStoreOwnersAdmissionError,producer::DocumentStoreOwnerProducer,member_producer::MemberStoreProducer,bounded_artifact_store_owners_shared_semantic_source_demands,bounded_artifact_store_owners_with_shared_semantic_preparation};
use semio_framework_value::{ValueError,RetirementDemand,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneBirthDemand}};
/// 🧭️ Stateless selection never substitutes a snapshot or semantic policy for the original caller.
#[derive(Clone,Copy)]pub struct DrawingMemberStoreProducer;
impl DrawingMemberStoreProducer{
 fn wire_birth()->RetainedCloneBirthDemand{RetainedCloneBirthDemand{capacity_bytes:semio_framework_value::factory_arc_birth_bytes::<DrawingMemberWirePreparationFactory>(),depth:1}}
 fn wire_copy()->usize{size_of::<DrawingMemberWirePreparationFactory>()+2*size_of::<Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<DrawingSnapshot,DrawingMutation>>>()+size_of::<Arc<DrawingMemberWirePreparationFactory>>()}
}
impl DocumentStoreOwnerProducer<DrawingSnapshot,DrawingMutation> for DrawingMemberStoreProducer{
 fn source_demands()->Result<RetirementDemand,ValueError>{bounded_artifact_store_owners_shared_semantic_source_demands::<DrawingSnapshot,DrawingMutation,DrawingArtifactStorePreparationFactory>(Self::wire_birth(),Self::wire_copy())}
 fn admit_sources(g:RetainedCloneGrant)->Result<(DocumentStoreOwners<DrawingSnapshot,DrawingMutation>,RetainedCloneProgress),DocumentStoreOwnersAdmissionError<DrawingSnapshot,DrawingMutation>>{
    bounded_artifact_store_owners_with_shared_semantic_preparation(g,Self::wire_birth(),Self::wire_copy(),DrawingArtifactStorePreparationFactory::default).map(|(mut owners,p)|{
        let typed=Arc::clone(owners.one_item_preparation.as_ref().expect("admitted shared Drawing semantic issuer"));
        owners.one_item_wire_preparation=Some(Arc::new(DrawingMemberWirePreparationFactory::new(typed)));
        owners.operation_wire=super::drawing_history_wire(owners.operation_wire);
        (owners,p)
    })
 }
}
/// 🔎️ Verifies the immutable original asset bytes before a member snapshot is published.
#[derive(Default)] pub struct DrawingMemberSnapshotVerifier { index:usize, integrity:semio_s_artifact_draw_drawing_model::picture_pixels::AssetIntegrityCursor }
impl store::os_store::MemberSnapshotVerifier<DrawingSnapshot> for DrawingMemberSnapshotVerifier {
 fn demand(&self,_:&DrawingSnapshot)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:2*size_of::<Self>()+semio_s_artifact_draw_drawing_model::picture_pixels::AssetIntegrityCursor::STEP_BYTES+64,depth:1,..Default::default()})}
 fn advance(&mut self,snapshot:&DrawingSnapshot)->Result<bool,ValueError>{
  let assets=snapshot.assets.retained_entries();let Some((_,asset))=assets.get(self.index) else{return Ok(true)};
  match self.integrity.step(asset){Some(true)=>{self.index+=1;self.integrity=Default::default();Ok(self.index==assets.len())},Some(false)=>Err(ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"drawing member asset content hash mismatch")),None=>Ok(false)}
 }
}
impl MemberStoreProducer<DrawingSnapshot,DrawingMutation> for DrawingMemberStoreProducer{
 type SnapshotOpen=store::os_store::OriginalRecordMemberSnapshotOpen<DrawingSnapshot,DrawingMemberSnapshotVerifier>;
 fn member_store_owners_copy_byte_demand(&self)->Result<usize,ValueError>{Ok(Self::source_demands()?.copy_bytes)}
 fn member_store_owners_birth_demand(&self)->Result<RetainedCloneBirthDemand,ValueError>{let d=Self::source_demands()?;Ok(RetainedCloneBirthDemand{capacity_bytes:d.capacity_bytes,depth:d.depth})}
 fn member_store_owners(&self,g:RetainedCloneGrant)->Result<(DocumentStoreOwners<DrawingSnapshot,DrawingMutation>,RetainedCloneProgress),DocumentStoreOwnersAdmissionError<DrawingSnapshot,DrawingMutation>>{Self::admit_sources(g)}
}

#[cfg(test)]#[path="🧪️.rs"]mod tests;

impl store::os_store::ArtifactCodecOwnerSource<DrawingSnapshot,DrawingMutation> for DrawingMemberStoreProducer{
 fn demand()->Result<RetirementDemand,ValueError>{<Self as DocumentStoreOwnerProducer<DrawingSnapshot,DrawingMutation>>::source_demands()}
 fn admit(g:RetainedCloneGrant)->Result<(DocumentStoreOwners<DrawingSnapshot,DrawingMutation>,RetainedCloneProgress),DocumentStoreOwnersAdmissionError<DrawingSnapshot,DrawingMutation>>{<Self as DocumentStoreOwnerProducer<DrawingSnapshot,DrawingMutation>>::admit_sources(g)}
}
