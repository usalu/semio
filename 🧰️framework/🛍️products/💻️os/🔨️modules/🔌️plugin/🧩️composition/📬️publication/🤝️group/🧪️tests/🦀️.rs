use super::*;
use store::os_store::one_item_publication::{ArtifactStoreOneItemPublicationPhase, ErasedMemberStoreOneItemPublication};
use semio_framework_value::{RetirementDemand, RetainedAllocationEffect, OriginalRetirementCloseLoan, RetirementPollExit};
struct NativeClose;
impl ErasedMemberStoreOneItemPublication for NativeClose {
 fn as_any_mut(&mut self)->&mut dyn std::any::Any{self}
 fn phase(&self)->ArtifactStoreOneItemPublicationPhase{ArtifactStoreOneItemPublicationPhase::Closing}
 fn progress(&self)->store::os_store::one_item::ArtifactStoreOneItemCheckpoint{Default::default()}
 fn prepared_edit_id(&self)->Option<&str>{None}
 fn prepared_operation_count(&self,_:bool)->Option<usize>{None}
 fn prepared_operation(&self,_:bool,_:usize)->Option<&dyn std::any::Any>{None}
 fn prepared_operation_metadata(&self,_:usize)->Option<&protocol::MutationMeta>{None}
 fn prepared_operation_envelope_actor(&self,_:usize)->Option<&str>{None}
 fn prepared_operation_schema_parts(&self,_:usize)->Option<(&str,&str)>{None}
 fn prepared_operation_wire_source(&self,_:bool,_:usize)->Option<store::ArtifactPreparedOperationSource<'_>>{None}
 fn next_group_byte_demand(&self)->usize{0}
 fn retirement_demands(&self,_:usize)->Result<RetirementDemand,ValueError>{panic!("ordinary close must not be quoted")}
 fn fault(&self)->Option<&str>{None}
 fn preparation_refusal(&self)->Option<&ValueError>{None}
 fn retry(&mut self)->bool{false}
 fn acknowledge(&mut self)->bool{false}
 fn begin_close(&mut self){}
 fn admit_original_origins(&mut self,_:&mut Option<std::collections::VecDeque<protocol::MutationOrigin>>,_:RetainedCloneGrant)->Result<RetainedCloneStep,ValueError>{unreachable!()}
 fn requires_receiving_close(&self)->bool{true}
 fn receiving_close_demand(&self,_:usize)->Result<RetirementDemand,ValueError>{Ok(RetirementDemand{copy_bytes:11,capacity_bytes:13,release_bytes:17,depth:2})}
 fn pending_receiving_recovery(&mut self)->Option<semio_framework_value::native_decoding::construction::NativeRecoveryLoan<'_>>{None}
 fn close_receiving_native(&mut self,_:&mut semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl<'_, '_>,_:usize,_:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,semio_framework_value::OriginalReceivingPrimary>{unreachable!()}
 fn receiving_preparation_refusal(&self)->Option<&semio_framework_value::OriginalReceivingPrimary>{None}
 fn close_original_step(&mut self,_:&mut OriginalRetirementCloseLoan<'_>,_:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,RetirementPollExit>{unreachable!()}
 fn close_step(&mut self,_:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneStep,RetirementPollExit>{unreachable!()}
 fn terminal_is_empty(&self)->bool{false}
}
#[test]
fn native_close_quote_follows_actual_receiver() {
 let mut lane=PrivateOwnedPublicationLane{request:ManuallyDrop::new(None),publication:ManuallyDrop::new(Some(Box::new(NativeClose))),metadata:None,phase:PrivateOwnedPublicationPhase::Closing,grouped:false,origins_assigned:false,native_scope:ManuallyDrop::new(None)};
 let quote=lane.retirement_demands(4096);
 lane.publication.take();lane.phase=PrivateOwnedPublicationPhase::Complete;
 assert_eq!(quote.unwrap(),RetirementDemand{copy_bytes:11,capacity_bytes:13,release_bytes:17,depth:2});
}
