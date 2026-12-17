//! 🧹️ Retires one rejected hydrated candidate without losing an unfunded owner.
use semio_plugin_decl_app::ArtifactApp;
use semio_os_kernel as store;
use semio_framework_value::{RetirementDemand,ValueError,retained_clone::{RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};

/// 📏️ Quotes the next catalog or candidate retirement admission without moving either.
pub fn candidate_retirement_demand<A:ArtifactApp>(candidate:&store::os_store::store_schema::ArtifactEnvelope<A::Snapshot,A::Mutation>,catalog:Option<&store::os_store::document_store_owners::DocumentStoreOwners<A::Snapshot,A::Mutation>>)->Result<RetirementDemand,ValueError>{
    match catalog {Some(owner)=>Ok(owner.uninstalled_envelope_retirement_demands(candidate)),None=>A::document_store_owners_source_demands()}
}
fn admits(grant:RetainedCloneGrant,demand:RetirementDemand)->bool{grant.maximum_items>0&&grant.maximum_copy_bytes>=demand.copy_bytes&&grant.maximum_capacity_bytes>=demand.capacity_bytes&&grant.maximum_release_bytes>=demand.release_bytes&&grant.maximum_depth>=demand.depth}
/// 🎟️ Advances one paid admission and retains both original owners on every refusal.
pub fn candidate_retirement_step<A:ArtifactApp>(candidate:&mut Option<store::os_store::store_schema::ArtifactEnvelope<A::Snapshot,A::Mutation>>,catalog:&mut Option<store::os_store::document_store_owners::DocumentStoreOwners<A::Snapshot,A::Mutation>>,retirement:&mut Option<Box<dyn store::ErasedSnapshotRetirement>>,grant:RetainedCloneGrant)->Result<RetainedCloneStep,(ValueError,RetainedCloneProgress)>{
    let empty=RetainedCloneProgress::default();
    let Some(value)=candidate.as_ref() else{return Ok(RetainedCloneStep::Complete(empty))};
    if retirement.is_some(){return Err((ValueError::invariant("candidate retirement slot already occupied"),empty))}
    let demand=candidate_retirement_demand::<A>(value,catalog.as_ref()).map_err(|error|(error,empty))?;
    if !admits(grant,demand){return Ok(RetainedCloneStep::Progress(empty))}
    if catalog.is_none(){
        return match A::build_document_store_owners(grant){
            None=>Err((ValueError::invariant("archive candidate has no owner catalog"),empty)),
            Some(Ok((owner,progress)))=>{*catalog=Some(owner);Ok(RetainedCloneStep::Progress(progress))},
            Some(Err(refusal))=>{*catalog=refusal.owners;Err((refusal.error,refusal.progress))}
        }
    }
    let owner=catalog.take().expect("catalog was checked");let envelope=candidate.take().expect("candidate was checked");
    match owner.retire_envelope_uninstalled(envelope,grant){
        Ok((owner,progress))=>{*retirement=Some(owner);Ok(RetainedCloneStep::Complete(progress))},
        Err((error,owner,envelope))=>{*catalog=Some(owner);*candidate=Some(envelope);Err((error,empty))}
    }
}
