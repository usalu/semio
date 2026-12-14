//! ♻️ Exact original History test recipient retirement.
use semio_framework_value::{RetainedCloneGrant, RetirementDemand, admit_owned_retirement, owned_retirement_birth_bytes};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl,OriginalWorkAuthority,OriginalWorkRecipient,OriginalWorkQuote,OriginalWorkQuoteComplete,OriginalWorkPartialCheck,OriginalWorkPartialCheckComplete,OriginalSourceTurnIdentity};
use std::mem::size_of_val;
/// 🔬️ Measures the actual requested and released backing bytes of one operation through the shared trace allocator observation.
pub fn observe_backing<T>(operation:impl FnOnce()->T)->(T,usize,usize){let(value,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(operation);assert!(!heap.overflowed,"requested allocation observation overflow");(value,heap.requested_bytes,heap.released_bytes)}
fn observe<T>(operation:impl FnOnce()->T)->(T,usize,usize){observe_backing(operation)}
fn permits(g:RetainedCloneGrant,d:RetirementDemand)->bool{g.maximum_items>0&&g.maximum_depth>=d.depth&&g.maximum_copy_bytes>=d.copy_bytes&&g.maximum_capacity_bytes>=d.capacity_bytes&&g.maximum_release_bytes>=d.release_bytes}
pub fn close_original<T:semio_framework_value::retirement::RetireOwned>(original:T,control:&mut NativeDecodeControl<'_>,g:RetainedCloneGrant)->(usize,usize){close_original_bounded(original,control,g,100000)}
pub fn close_original_bounded<T:semio_framework_value::retirement::RetireOwned>(original:T,control:&mut NativeDecodeControl<'_>,g:RetainedCloneGrant,maximum_turns:usize)->(usize,usize){let birth=owned_retirement_birth_bytes::<T>();assert!(birth<=g.maximum_capacity_bytes);let mut wallet=NativeWorkWallet::new(1_000_000,4097);let mut slot=Some(original);let funded_birth=RetainedCloneGrant{maximum_copy_bytes:g.maximum_copy_bytes.max(semio_framework_value::retirement::controlled::controlled_retirement_birth_demand(slot.as_ref().unwrap()).unwrap().copy_bytes),..g};let(result,born,released)=observe(||effected(control,&mut wallet,funded_birth,birth,|effect|admit_owned_retirement(&mut slot,effect)));let(mut owner,p)=result.result.unwrap().unwrap();assert!(p.fits(funded_birth));assert_eq!((born,released),(p.retained_capacity_bytes,p.released_bytes));let(mut births,mut releases)=(born,released);for _ in 0..maximum_turns{if owner.terminal_is_empty(){let bytes=size_of_val(owner.as_ref());assert!(bytes<=g.maximum_release_bytes);let(_,born,released)=observe(||drop(owner));assert_eq!((born,released),(0,bytes));return(births,releases+released)}let d=owner.next_demand(g.maximum_copy_bytes).unwrap();assert!(permits(g,d),"close demand {d:?} exceeds grant {g:?}");let step=semio_framework_value_clone_source_testing::drive::drive(g,64,|effect|owner.close_step(g.maximum_copy_bytes,effect)).result.unwrap();assert!(step.progress().fits(g));let(born,released)=(step.progress().retained_capacity_bytes,step.progress().released_bytes);births+=born;releases+=released}panic!("original transition recipient retirement failed to terminate")}

/// 🧪️ Runs one funded effect of the grant inside the wallet's work turn.
fn effected<R>(control:&mut NativeDecodeControl<'_>,wallet:&mut NativeWorkWallet,g:RetainedCloneGrant,quote:usize,run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->R)->R{let demand=RetirementDemand{copy_bytes:g.maximum_copy_bytes,capacity_bytes:quote,release_bytes:g.maximum_release_bytes,depth:g.maximum_depth};native_turn::<_,semio_framework_value::ValueError>(control,wallet,|native|native.with_allocated_effect(demand,64,|_,effect|run(effect))).unwrap().expect("History test effect work quote was not admitted")}

/// 🎟️ One explicit finite native work wallet spans all observations of its owning fixture.
pub struct NativeWorkWallet{budget:WalletBudget,authority:OriginalWorkAuthority<WalletDriver>}
pub struct WalletBudget{remaining:u64,quantum:u64}
pub struct WalletDriver;
impl NativeWorkWallet{
 pub fn new(remaining:u64,quantum:u64)->Self{Self{budget:WalletBudget{remaining,quantum},authority:OriginalWorkAuthority::new(WalletDriver)}}
}
impl OriginalWorkRecipient for WalletDriver{
 type Context<'t,'s>=WalletBudget where 's:'t;
 fn validate_context<'t,'s>(&self,_:&WalletBudget)->Result<(),semio_framework_value::ValueError> where 's:'t{Ok(())}
 fn source_turn<'t,'s>(&self,_:&WalletBudget)->Option<OriginalSourceTurnIdentity> where 's:'t{None}
 fn admits<'r,'t,'s>(&mut self,c:&mut WalletBudget,quote:OriginalWorkQuote<'r>,observed:u64,additional:u64)->OriginalWorkQuoteComplete<'r> where 's:'t{quote.complete(Ok(observed.checked_add(additional).is_some_and(|work|work<=c.remaining.min(c.quantum))))}
 fn settle_partial<'r,'t,'s>(&mut self,_:&mut WalletBudget,check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{check.complete(Ok(()))}
 fn recover_partial<'r,'t,'s>(&mut self,_:&mut WalletBudget,check:OriginalWorkPartialCheck<'r>)->OriginalWorkPartialCheckComplete<'r> where 's:'t{check.pending()}
}
/// 🔬️ Observes only the actual native counter under the same wallet; it makes no claim about nonnative callback work.
pub fn native_turn<T,E:From<semio_framework_value::ValueError>>(control:&mut NativeDecodeControl<'_>,wallet:&mut NativeWorkWallet,operation:impl FnOnce(&mut NativeDecodeControl<'_>)->Result<T,E>)->Result<T,E>{
 let before=control.actual_work();let result=wallet.authority.with_loan(&mut wallet.budget,|loan|control.with_work_recipient(loan,operation));let actual=u64::try_from(control.actual_work()-before).unwrap();assert!(actual<=wallet.budget.remaining.min(wallet.budget.quantum));wallet.budget.remaining-=actual;result.map_err(E::from).and_then(|inner|inner)
}

struct EventPort<F>(F);
impl<F:FnMut(semio_framework_value_native_owned::native_decoding::NativeAllocationEvent)->Result<(),semio_framework_value_native_owned::native_decoding::NativeAllocationRefusal>> semio_framework_value_native_owned::native_decoding::NativeAllocationAuthorityPort for EventPort<F>{
 type Context<'turn,'source>=() where 'source:'turn;
 fn validate_context<'turn,'source>(&self,_:&())->Result<(),semio_framework_value::ValueError> where 'source:'turn{Ok(())}
 fn source_turn<'turn,'source>(&self,_:&())->Option<OriginalSourceTurnIdentity> where 'source:'turn{None}
 fn receive<'reply,'turn,'source>(&mut self,_:&mut (),event:semio_framework_value_native_owned::native_decoding::NativeAllocationEvent,reply:semio_framework_value_native_owned::native_decoding::NativeAllocationReply<'reply>)->Result<semio_framework_value_native_owned::native_decoding::NativeAllocationReplyComplete<'reply>,semio_framework_value::ValueError> where 'source:'turn{Ok(reply.complete((self.0)(event)))}
 fn recover<'reply,'turn,'source>(&mut self,_:&mut (),_:semio_framework_value_native_owned::native_decoding::NativeAllocationEvent,reply:semio_framework_value_native_owned::native_decoding::NativeAllocationReply<'reply>)->Result<semio_framework_value_native_owned::native_decoding::NativeAllocationReplyComplete<'reply>,semio_framework_value::ValueError> where 'source:'turn{Ok(reply.pending())}
}
/// 🛂️ Lends one Send allocation loan of an original port that answers every event through the recording closure.
pub fn with_port<R>(port:impl FnMut(semio_framework_value_native_owned::native_decoding::NativeAllocationEvent)->Result<(),semio_framework_value_native_owned::native_decoding::NativeAllocationRefusal>+Send,operation:impl FnOnce(&mut dyn semio_framework_value_native_owned::native_decoding::NativeSendAllocationLoan)->R)->R{
 let mut authority=semio_framework_value_native_owned::native_decoding::NativeAllocationAuthority::new(EventPort(port));
 let result=authority.with_send_loan(&mut (),operation).expect("fixture allocation port validates");
 assert!(authority.into_port().is_ok(),"fixture allocation port settles every transaction");
 result
}

/// 🎟️ Runs one operation under an effect funded exactly by the grant.
pub fn funded<R>(grant:RetainedCloneGrant,run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->R)->R{semio_framework_value::AuthoringWallet::new(grant,1<<24).run(grant,1<<12,run).ok().flatten().map(|authored|authored.output).expect("History test effect work quote was not admitted")}

/// 🚫️ Runs one operation on an effect that exposes exactly the grant, without the reply handoff widening of [`funded`], so a denied axis stays denied.
pub fn funded_exact<R>(grant:RetainedCloneGrant,run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->R)->R{semio_framework_value::AuthoringWallet::new(grant,1<<24).run(grant,1<<12,run).ok().flatten().map(|authored|authored.output).expect("History test denial work quote was not admitted")}

/// 📣️ Runs one operation on an effect widened by the reply handoff, for owners whose native retirement requires its original producer invocation.
pub fn funded_invoked<R>(grant:RetainedCloneGrant,run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->R)->R{semio_framework_value::AuthoringWallet::new(grant,1<<24).run_invoked(grant,1<<12,run).ok().flatten().map(|authored|authored.output).expect("History test invoked effect work quote was not admitted")}
