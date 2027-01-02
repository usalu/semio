
impl OriginalShardEvent {
 /// 🎟️ Borrows the exact issued source token.
 pub fn issued_input(&self)->Option<&RetainedTurnInput>{self.input.issued_input()}
 /// ⛽️ Reports the original actor work already settled.
 pub fn work_units_spent(&self)->u64{self.input.work_units_spent()}
 /// 🚫️ Borrows the original refused guest return.
 pub fn refused_receipt(&self)->Option<&semio_framework_actor::OriginalActorGuestReturn>{self.input.refused_receipt()}
 /// 🔖️ Reads the retained guest phase.
 pub fn phase(&self)->ActorGuestPhase{self.input.phase()}
 /// 🧷️ Checks out the original guest input under the bounded policy.
 pub fn checkout_guest(&mut self,policy:RetainedCloneGrant)->Result<Option<RetainedTurnInput>,ValueError>{self.input.checkout_guest(policy)}
 /// 📏️ Reads the policy for the exact checked-out input.
 pub fn guest_policy(&self,input:RetainedTurnInput)->Result<RetainedCloneGrant,ValueError>{self.input.guest_policy(input)}
 /// 🎭️ Borrows the original Event only for its checked-out guest.
 pub fn original_mut_for_guest(&mut self,input:RetainedTurnInput)->Result<&mut Event,ValueError>{self.input.original_mut_for_guest(input)}
 /// 🧾️ Settles the exact checked-out guest receipt.
 pub fn receive_dispatched(&mut self,input:RetainedTurnInput,spent:RetainedCloneProgress,work:u64)->Result<(),ValueError>{self.input.receive_guest_spent(input,spent,work,ActorGuestPhase::Dispatched)}
 /// ↩️ Returns the original actor turn once its guest is settled.
 pub fn return_actor_turn(&mut self)->Result<RetainedTurnReceipt,ValueError>{self.input.return_actor_turn()}
 /// 🏭️ Admits the resident actor Event through its original identity.
 pub async fn admit_actor(&mut self,identity:&mut crate::identity::OriginalShardIdentity,runtime:&semio_plugin_host_guest_runtime::GuestRuntimes,instance:&mut semio_plugin_host_guest_runtime::GuestInstance,budget:semio_framework::kernel::Budget,policy:RetainedCloneGrant)->Result<Option<crate::identity::OriginalShardActorAdmission>,ValueError>{identity.admit_actor_original(runtime,instance,&mut self.input,budget,policy).await}
 /// 🧳️ Retains the exact owners of a refused local range copy.
 #[cfg(any(test,feature="testkit"))]
 pub fn retain_copy_failure(&mut self,copy:Option<range_source::OriginRangeCopy>,receipt:Option<range_source::OriginRangeCopyReceipt>,packet:super::ShardOutcome){self.range_copy=copy;self.range_copy_receipt=receipt;*self.range_packet=Some(packet)}
 /// 🧾️ Retains the exact receipt and packet after rejected settlement.
 #[cfg(any(test,feature="testkit"))]
 pub fn retain_copy_receipt_failure(&mut self,receipt:Option<range_source::OriginRangeCopyReceipt>,packet:super::ShardOutcome){self.range_copy_receipt=receipt;*self.range_packet=Some(packet)}
 /// 📦️ Retains the exact wire and packet after refused publication.
 #[cfg(any(test,feature="testkit"))]
 pub fn retain_wire_failure(&mut self,wire:Vec<u8>,packet:super::ShardOutcome){*self.range_wire=Some(wire);*self.range_packet=Some(packet)}
}
