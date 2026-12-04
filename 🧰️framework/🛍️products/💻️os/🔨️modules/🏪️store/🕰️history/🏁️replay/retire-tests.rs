//! 🩹️ LAW: a selected original birth (failure spare or child) runs on its own turn before the general close effect, so closing a ticket never refuses "selected original birth must run before the general retirement effect".
use super::{born,retire_controlled,retire_ticket_controlled,OriginalReplayResident,OriginalConstructionDemand,RetainedCloneProgress};
use semio_framework_job::{Generation,OperationId,OriginalJobFixtureCaller,RetainedCloneGrant};
use semio_framework_value::{close_factory_ticket_controlled,retirement::controlled::ControlledRetirement};
use semio_framework_value_testing_allocator as _;

struct BirthPending(bool);

impl semio_framework_value::ErasedSnapshotRetirement for BirthPending {
    fn requires_original_birth(&self) -> bool { self.0 }
    fn close_original_birth_step(&mut self, _: &mut semio_framework_value::OriginalRetirementCloseLoan<'_>, _: RetainedCloneGrant) -> semio_framework_value::OriginalRetirementPoll {
        assert!(self.0);
        self.0 = false;
        semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome {
            result: Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())),
            work: 0,
        })
    }
    fn terminal_is_empty(&self) -> bool { !self.0 }
    fn next_copy_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(0) }
    fn next_capacity_byte_demand(&self, _: usize) -> Result<usize, semio_framework_value::ValueError> { Ok(0) }
    fn next_release_byte_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(0) }
    fn next_depth_demand(&self) -> Result<usize, semio_framework_value::ValueError> { Ok(1) }
}

type Ticket=ControlledRetirement<String>;

fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:4096}}
fn turn_grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:1<<16,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64}}
fn ticket()->Option<Box<Ticket>>{Some(Box::new(ControlledRetirement::new("λ".repeat(2048)).expect("ticket payload")))}

/// 🎟️ A replay's already-selected nested ticket receives its own original birth before the general close effect.
#[test]
fn selected_nested_retirement_child_is_born_before_general_close() {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(8803), Generation(2), stock(), || Some(1), u64::MAX, 1 << 20);
    let mut decoder = caller.admitted_decoder();
    caller.establish_decoder_receipt(&mut decoder, turn_grant());
    let mut child = BirthPending(true);
    let denied = RetainedCloneGrant { maximum_items: 0, ..turn_grant() };
    assert!(!caller.turn_with_decoder(denied, &mut decoder, |cx| born(cx, Some(&mut child))).unwrap());
    assert!(child.0);
    assert!(caller.turn_with_decoder(turn_grant(), &mut decoder, |cx| born(cx, Some(&mut child))).unwrap());
    assert!(!child.0);
    caller.close_decoder(&mut decoder, turn_grant());
    caller.retire(stock());
}

/// 🧪️ Drives `ticket` through `retire_ticket_controlled` and returns the number of turns that advanced it; the first turn only runs the birth.
#[test]
fn a_ticket_runs_its_selected_birth_on_its_own_turn_then_closes_without_refusal(){
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(8801),Generation(2),stock(),||Some(1),u64::MAX,1<<20);
 let mut decoder=caller.admitted_decoder();caller.establish_decoder_receipt(&mut decoder,turn_grant());let mut ticket=ticket();
 let none=RetainedCloneGrant{maximum_items:0,..turn_grant()};
 assert!(!caller.turn_with_decoder(none,&mut decoder,|cx|retire_ticket_controlled(cx,&mut ticket)).expect("an unfunded turn is not a refusal"),"an unfunded turn advances nothing");
 assert!(ticket.is_some());
 assert!(caller.turn_with_decoder(turn_grant(),&mut decoder,|cx|retire_ticket_controlled(cx,&mut ticket)).expect("the birth turn"),"the first funded turn runs the selected birth");
 assert!(ticket.as_ref().is_some_and(|t|!semio_framework_value::ErasedSnapshotRetirement::terminal_is_empty(&**t)),"the birth turn leaves the ticket open");
 let mut turns=1;
 while ticket.is_some(){assert!(turns<4096,"the ticket closes within bounded turns");caller.turn_with_decoder(turn_grant(),&mut decoder,|cx|retire_ticket_controlled(cx,&mut ticket)).expect("a later turn closes without the skipped-birth refusal");turns+=1;}
 assert!(turns>1);
 caller.close_decoder(&mut decoder,turn_grant());caller.retire(stock());
}

/// 🧪️ The effect-shaped close runs only after the birth turn; a refused-birth ordering would invoke it first and fail.
#[test]
fn an_effect_shaped_close_waits_for_its_birth_turn_and_then_runs_once_per_funded_turn(){
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(8802),Generation(2),stock(),||Some(1),u64::MAX,1<<20);
 let mut decoder=caller.admitted_decoder();caller.establish_decoder_receipt(&mut decoder,turn_grant());let mut ticket=ticket();let mut runs=0usize;
 assert!(caller.turn_with_decoder(turn_grant(),&mut decoder,|cx|retire_controlled(cx,|effect,control|{runs+=1;close_factory_ticket_controlled(&mut ticket,effect.grant().maximum_copy_bytes,effect,control)})).expect("the birth turn"));
 assert_eq!(runs,0,"the close effect is not invoked on the birth turn");
 for turns in 0..4096{
  if ticket.is_none(){break}assert!(turns<4095,"the ticket closes within bounded turns");
  caller.turn_with_decoder(turn_grant(),&mut decoder,|cx|retire_controlled(cx,|effect,control|{runs+=1;close_factory_ticket_controlled(&mut ticket,effect.grant().maximum_copy_bytes,effect,control)})).expect("a later turn closes without the skipped-birth refusal");
 }
 assert!(runs>=1&&ticket.is_none());
 caller.close_decoder(&mut decoder,turn_grant());caller.retire(stock());
}

thread_local!{static READS:std::cell::Cell<usize>=const{std::cell::Cell::new(usize::MAX)};static TICK:std::cell::Cell<u64>=const{std::cell::Cell::new(1)};}
fn expiring_clock()->Option<u64>{READS.with(|left|match left.get(){0=>{left.set(usize::MAX);None}n=>{if n!=usize::MAX{left.set(n-1)}Some(TICK.with(|tick|{tick.set(tick.get()+1000);tick.get()}))}})}
fn steady_clock()->Option<u64>{Some(1000)}
const CEILING_REFUSAL:&str="beyond what the turn ceiling can ever issue";

fn construction_demand()->OriginalConstructionDemand{OriginalConstructionDemand{items:1,copy_bytes:0,capacity_bytes:1,release_bytes:0,depth:1}}
fn funded_grant()->RetainedCloneGrant{let(reserve,_)=semio_framework_job::original_construction_reserve::<Box<u8>>(construction_demand(),1).expect("construction quote");RetainedCloneGrant{maximum_items:reserve.items+8,maximum_copy_bytes:reserve.copy_bytes+8192,maximum_capacity_bytes:reserve.capacity_bytes+8192,maximum_release_bytes:8192,maximum_depth:reserve.depth+8}}
fn birth()->Result<(Box<u8>,RetainedCloneProgress),semio_framework_value::ValueError>{Ok((Box::new(7),RetainedCloneProgress{copied_items:1,retained_capacity_bytes:1,..Default::default()}))}

/// 🔁️ LAW: a resident whose construction is still in flight after a cut turn keeps the demand it was quoted with and settles under it. `settle` once re-quoted a zero-depth demand, which every turn ceiling refuses ("original construction needs 6 items ... beyond what the turn ceiling can ever issue") and which stalled `revertToCommand` in the browser. The sweep cuts the clock at every deadline check of the constructing turn and requires the quote to survive each cut.
#[test]
fn a_resident_cut_between_its_turns_keeps_the_quote_it_began_with(){
 let demand=construction_demand();let funded=funded_grant();let mut interrupted=0usize;
 for reads in 0..=160usize{
  READS.with(|left|left.set(usize::MAX));
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(8810+reads as u64),Generation(2),stock(),expiring_clock,u64::MAX,1<<20);
  let mut decoder=caller.admitted_decoder();caller.establish_decoder_receipt(&mut decoder,turn_grant());
  let mut resident=OriginalReplayResident::default();let mut slot=None::<Box<u8>>;
  let mut settled=false;let mut refused=false;
  for turn in 0..64usize{
   if turn==1{READS.with(|left|left.set(reads))}
   let result=caller.refreshed_turn_with_decoder(funded,&mut decoder,|cx|if resident.constructing(){resident.settle(cx)}else{resident.built(cx,&mut slot,demand,birth)});
   READS.with(|left|left.set(usize::MAX));
   match result{
    Ok(true)=>{settled=true;break}
    Ok(false)=>{if resident.constructing(){interrupted+=1;assert_eq!(resident.in_flight(),Some(demand),"clock reads {reads}: the in-flight construction must keep its own quote")}}
    Err(failure)=>{let text=format!("{failure:?}");assert!(!text.contains(CEILING_REFUSAL),"clock reads {reads}: settle quoted a construction no turn ceiling can issue: {text}");refused=true;break}
   }
  }
  if refused||!settled||slot.is_none(){std::mem::forget((caller,decoder,resident,slot));continue}
  drop(slot);
  for _ in 0..64{if resident.terminal_is_empty(){break}caller.turn_with_decoder(stock(),&mut decoder,|cx|cx.with_original_retirement(|cx|resident.close_step(cx))).expect("the resident closes");}
  assert!(resident.terminal_is_empty());
  caller.close_decoder(&mut decoder,turn_grant());caller.retire(stock());
 }
 assert!(interrupted>0,"no clock cut left a construction in flight");
}

/// 🔁️ LAW: a turn cut inside the constructor's own native frame leaves the resident `recovering` (frame open, no source, not complete), the one state that re-enters the ceiling check, and the settle that resumes it quotes the demand the construction began with. The cut is a constructor that never returns, the way the browser's deadline abandons the turn; the settle after it must not be refused as "beyond what the turn ceiling can ever issue" (a zero-depth quote). The abandoned frame cannot finish natively (its stock claim died with the turn), so the law pins the quote and the state, not completion.
#[test]
fn a_resident_cut_inside_its_constructor_settles_under_the_quote_it_began_with(){
 let demand=construction_demand();let funded=funded_grant();
 fn abandoned()->Result<(Box<u8>,RetainedCloneProgress),semio_framework_value::ValueError>{panic!("[cut] the turn is abandoned inside the constructor")}
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(8990),Generation(2),stock(),steady_clock,u64::MAX,1<<20);
 let mut decoder=caller.admitted_decoder();caller.establish_decoder_receipt(&mut decoder,turn_grant());
 let mut resident=OriginalReplayResident::default();let mut slot=None::<Box<u8>>;
 assert!(!caller.refreshed_turn_with_decoder(funded,&mut decoder,|cx|resident.built(cx,&mut slot,demand,abandoned)).expect("the binding turn"));
 assert!(!resident.constructing()&&!resident.admission.frame_interrupted());
 let cut=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||caller.refreshed_turn_with_decoder(funded,&mut decoder,|cx|resident.built(cx,&mut slot,demand,abandoned))));
 assert!(cut.is_err(),"the constructor must run on the second turn");
 assert!(resident.constructing()&&resident.admission.frame_interrupted(),"the cut must leave the native frame open before its source settles");
 assert_eq!(resident.in_flight(),Some(demand));
 let resumed=std::panic::catch_unwind(std::panic::AssertUnwindSafe(||caller.refreshed_turn_with_decoder(funded,&mut decoder,|cx|resident.settle(cx)))).expect("settle returns instead of unwinding");
 if let Err(failure)=resumed{let text=format!("{failure:?}");assert!(!text.contains(CEILING_REFUSAL),"settle quoted a construction no turn ceiling can issue: {text}")}
 assert_eq!(resident.in_flight(),Some(demand),"settle keeps the quote it began with");
 std::mem::forget((caller,decoder,resident,slot));
}

/// 🔁️ LAW: a construction quoted with depth 0 (an empty or default `RetirementDemand`, as several resident actions and the revert route post) is admitted as the depth-1 frame it runs in, never refused with "beyond what the turn ceiling can ever issue" on its very first attempt.
#[test]
fn a_depth_zero_demand_is_quoted_as_the_frame_it_runs_in(){
 let demand=OriginalConstructionDemand{depth:0,..construction_demand()};
 let(quote,_)=semio_framework_job::original_construction_reserve::<Box<u8>>(demand,1).expect("construction quote");
 assert_eq!(quote.depth,1,"the quote owns at least its own frame");
 let funded=funded_grant();
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(8991),Generation(2),stock(),steady_clock,u64::MAX,1<<20);
 let mut decoder=caller.admitted_decoder();caller.establish_decoder_receipt(&mut decoder,turn_grant());
 let mut resident=OriginalReplayResident::default();let mut slot=None::<Box<u8>>;let mut settled=false;
 for _ in 0..16{
  let result=caller.refreshed_turn_with_decoder(funded,&mut decoder,|cx|if resident.constructing(){resident.settle(cx)}else{resident.built(cx,&mut slot,demand,birth)});
  match result{Ok(true)=>{settled=true;break}Ok(false)=>{}Err(failure)=>panic!("a depth-0 demand was refused: {failure:?}")}
 }
 assert!(settled&&slot.is_some());
 drop(slot);
 for _ in 0..64{if resident.terminal_is_empty(){break}caller.turn_with_decoder(stock(),&mut decoder,|cx|cx.with_original_retirement(|cx|resident.close_step(cx))).expect("the resident closes");}
 assert!(resident.terminal_is_empty());
 caller.close_decoder(&mut decoder,turn_grant());caller.retire(stock());
}

/// 🪡️ A resident Report action binds its original source only after its own effect is funded.
#[test]
fn an_in_place_report_turn_preserves_denial_and_original_source(){
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(8992),Generation(2),stock(),steady_clock,u64::MAX,1<<20);
 let mut decoder=caller.admitted_decoder();caller.establish_decoder_receipt(&mut decoder,turn_grant());
 let mut source=semio_os_spr::ReplayReport{from_position:0,worst:None,outcomes:Vec::new()};
 let mut owner=semio_os_store_ledger::original_replay_pending_report::OriginalReplayPendingReport::default();
 let d=owner.demands(&source).unwrap();
 for denied in [RetainedCloneGrant{maximum_items:0,..turn_grant()},RetainedCloneGrant{maximum_copy_bytes:d.copy_bytes-1,..turn_grant()},RetainedCloneGrant{maximum_depth:0,..turn_grant()}]{
  caller.turn_with_decoder(denied,&mut decoder,|cx|super::advance_pending_report(cx,&mut owner,&mut source,30,d)).unwrap();
 }
 caller.turn_with_decoder(turn_grant(),&mut decoder,|cx|super::advance_pending_report(cx,&mut owner,&mut source,31,d)).unwrap();
 assert!(owner.advance(&mut source,30,turn_grant(),|_|Ok(())).is_err());
 for _ in 0..64{if owner.terminal_is_empty(){break}let d=owner.close_demands(4096).unwrap();caller.turn_with_decoder(turn_grant(),&mut decoder,|cx|cx.with_original_retirement(|cx|semio_framework_job::close_original_effect_step(cx,d,|effect|owner.close_step(effect)))).unwrap();}
 assert!(owner.terminal_is_empty());caller.close_decoder(&mut decoder,turn_grant());caller.retire(stock());
}
