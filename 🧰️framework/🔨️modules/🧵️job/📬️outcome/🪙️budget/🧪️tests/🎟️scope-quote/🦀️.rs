//! 🎟️ A loaned scope that already holds the quoted item and copy body keeps its claim: the quote clamps work, capacity and release to the stock on hand instead of billing a top-up row inside the callback.
use semio_framework_job_return_budget::{OriginalReturnEscrowAmounts as Amounts,OriginalReturnOrigin,OriginalReturnScopePlan};
use semio_framework_value_control_contract::{OriginalSourceTurnIdentity,RetainedCloneGrant,RetainedCloneProgress};
#[derive(Clone,Copy)]
struct Origin;
impl OriginalReturnOrigin for Origin{
 fn same_origin(&self,_:&Self)->bool{true}
 fn recipient(&self)->usize{0}
 fn source_identity(&self)->usize{0}
 fn source_turn(&self)->Option<OriginalSourceTurnIdentity>{None}
 fn granted(&self)->RetainedCloneGrant{Default::default()}
 fn fuel(&self)->u64{0}
 fn spent(&self)->RetainedCloneProgress{Default::default()}
 fn work(&self)->u128{0}
 fn succeeded(self,_:RetainedCloneGrant,_:u64)->Self{self}
}
fn grant(items:usize,copy:usize,capacity:usize,release:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:items,maximum_copy_bytes:copy,maximum_capacity_bytes:capacity,maximum_release_bytes:release,maximum_depth:8}}
fn held(items:u64,copy:u64,work:u64,release:u64,capacity:u64)->Amounts{Amounts{items,copy_bytes:copy,work,release_bytes:release,capacity_bytes:capacity}}
fn plan_with_floor(existing:Amounts,quantum:RetainedCloneGrant,quantum_work:u64,loaned:bool,floor:RetainedCloneGrant)->Option<OriginalReturnScopePlan>{
 OriginalReturnScopePlan::quote::<Origin>(grant(64,1<<20,1<<16,1<<16),quantum,10_000,quantum_work,existing,loaned,0,false,false,false,RetainedCloneProgress::default(),0,floor).unwrap()
}
fn plan(existing:Amounts,quantum:RetainedCloneGrant,quantum_work:u64,loaned:bool)->Option<OriginalReturnScopePlan>{plan_with_floor(existing,quantum,quantum_work,loaned,RetainedCloneGrant::default())}
#[test]
fn a_loaned_scope_clamps_work_capacity_and_release_to_its_stock_instead_of_topping_up(){
 let existing=held(50,100_000,4_967,1_900,2_000);
 let plan=plan(existing,grant(1,100,2_048,2_048),5_000,true).expect("the held scope serves the quote");
 assert!(plan.ready);
 assert_eq!((plan.setup,plan.setup_work),(RetainedCloneProgress::default(),0),"no top-up row is billed");
 assert_eq!(plan.wanted,existing);
 assert_eq!((plan.quantum.maximum_capacity_bytes,plan.quantum.maximum_release_bytes),(2_000,1_900));
 assert!(plan.quantum_work<5_000&&plan.quantum_work<=existing.work);
}
#[test]
fn a_loaned_scope_whose_stock_covers_the_quote_runs_it_whole() {
 let existing=held(50,100_000,9_000,4_096,4_096);
 let plan=plan(existing,grant(1,100,2_048,2_048),5_000,true).expect("the held scope serves the quote");
 assert_eq!((plan.setup,plan.setup_work),(RetainedCloneProgress::default(),0));
 assert_eq!((plan.quantum.maximum_capacity_bytes,plan.quantum.maximum_release_bytes,plan.quantum_work),(2_048,2_048,5_000));
}
#[test]
fn an_unclaimed_scope_still_pays_its_setup() {
 let plan=plan(Amounts::default(),grant(1,100,2_048,2_048),5_000,false).expect("fresh stock funds the first claim");
 assert_eq!(plan.setup.copied_items,2);
 assert!(plan.setup_work>0);
}
#[test]
fn a_loaned_scope_never_clamps_a_quote_below_its_indivisible_floor() {
 let existing=held(50,100_000,9_000,4_096,3_000);
 let floor=RetainedCloneGrant{maximum_capacity_bytes:28_672,..Default::default()};
 let plan=plan_with_floor(existing,grant(1,100,28_672,2_048),5_000,true,floor).expect("fresh stock tops the held scope up to the floor");
 assert!(plan.ready&&plan.quantum.maximum_capacity_bytes>=28_672,"the floor survives the quote: {}",plan.quantum.maximum_capacity_bytes);
 assert!(plan.wanted.capacity_bytes>existing.capacity_bytes,"the capacity shortfall is billed as a top-up, not served short");
}
fn exact_plan(existing:Amounts,quantum:RetainedCloneGrant,quantum_work:u64)->Option<OriginalReturnScopePlan>{
 OriginalReturnScopePlan::quote_with::<Origin>(grant(64,1<<20,1<<16,1<<16),quantum,10_000,quantum_work,existing,true,0,false,false,false,RetainedCloneProgress::default(),0,RetainedCloneGrant::default(),true).unwrap()
}
#[test]
fn an_exact_quote_tops_up_a_held_scope_whose_work_cannot_cover_it_instead_of_serving_a_shrunken_grant() {
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 let amount=|key:&str|law[key].as_u64().unwrap();
 let existing=held(50,100_000,amount("heldWork"),4_096,4_096);
 let clamped=plan(existing,grant(1,100,2_048,2_048),amount("quotedWork"),true).expect("the clamped quote serves the held credit");
 assert_eq!(clamped.quantum_work,amount("nonExactWork"),"a clamped quote serves the one unit of work on hand, which funds no action that needs more");
 assert!(clamped.quantum_work<amount("childWork")+amount("handoffWork"));
 let exact=exact_plan(existing,grant(1,100,2_048,2_048),amount("quotedWork")).expect("fresh stock tops the held scope up to the whole quote");
 assert!(exact.ready&&exact.quantum_work==amount("exactWork"),"the exact quote keeps its whole work: {}",exact.quantum_work);
 assert!(exact.wanted.work>existing.work&&exact.setup_work>0,"the work shortfall is billed as a top-up");
 let limited=OriginalReturnScopePlan::quote_with::<Origin>(grant(64,1<<20,1<<16,1<<16),grant(1,100,2_048,2_048),amount("limitedFreshWork"),amount("quotedWork"),existing,true,0,false,false,false,RetainedCloneProgress::default(),0,RetainedCloneGrant::default(),true).unwrap();
 assert!(limited.is_none(),"the full exact quote cannot fit when this turn cannot fund its top-up");
}
#[test]
fn an_exact_quote_a_held_scope_covers_runs_whole_without_a_top_up() {
 let existing=held(50,100_000,9_000,4_096,4_096);
 let exact=exact_plan(existing,grant(1,100,2_048,2_048),5_000).expect("the held scope covers the exact quote");
 assert_eq!((exact.setup,exact.setup_work,exact.wanted),(RetainedCloneProgress::default(),0,existing));
 assert_eq!((exact.quantum.maximum_capacity_bytes,exact.quantum.maximum_release_bytes,exact.quantum_work),(2_048,2_048,5_000));
}

/// 🎯️ LAW: an exact quote is the caller's whole need but never wider than the grant the turn was issued: a quote above it ends in a typed refusal that names the axis and keeps no progress, from a covering held credit as from a top-up, because the semantic receipt of the callback is settled against that original grant; it is never a silent wait and never served above the original.
#[test]
fn an_exact_quote_above_the_original_grant_ends_in_a_typed_refusal_instead_of_being_served_or_waited_on() {
 let original=grant(64,1<<20,1<<16,1<<16);
 let refuse=|existing:Amounts,quote:RetainedCloneGrant|OriginalReturnScopePlan::quote_with::<Origin>(original,quote,10_000,5_000,existing,true,0,false,false,false,RetainedCloneProgress::default(),0,RetainedCloneGrant::default(),true);
 for (axis,quote) in [("items",grant(65,100,2_048,2_048)),("copy bytes",grant(1,(1<<20)+1,2_048,2_048)),("capacity bytes",grant(1,100,(1<<16)+1,2_048)),("release bytes",grant(1,100,2_048,(1<<16)+1)),("depth",RetainedCloneGrant{maximum_depth:9,..grant(1,100,2_048,2_048)})] {
  for existing in [held(500,4<<20,100_000,1<<20,1<<20),held(2,300,1,0,0)] {
   let Err(refusal)=refuse(existing,quote) else{panic!("an exact quote above the original {axis} is refused: {quote:?}")};
   assert!(refusal.to_string().contains(axis)&&refusal.to_string().contains("above issued"),"the refusal names the axis: {refusal}");
   assert_eq!(refusal.retained_progress(),RetainedCloneProgress::default(),"a refused quote keeps no progress");
  }
 }
 let served=refuse(held(500,4<<20,100_000,1<<20,1<<20),original).expect("a quote that fits the original is quoted").expect("a quote exactly the original grant is served");
 assert_eq!(served.quantum,original.restricted_by(served.quantum),"the served grant stays inside the original");
}

#[test]
fn exact_issued_quote_uses_qualified_scope_stock_without_minting_fresh_stock() {
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 let law=&law["exactScopeAuthority"];
 let n=|key:&str|law[key].as_u64().unwrap() as usize;
 let fresh=grant(64,1<<20,n("freshCapacity"),n("freshRelease"));
 let quoted=grant(1,100,n("capacity"),n("release"));
 for case in law["cases"].as_array().unwrap() {
  let amount=|key:&str|case[key].as_u64().unwrap();
  let label=case["name"].as_str().unwrap();
  let existing=held(50,100_000,9_000,amount("heldRelease"),amount("heldCapacity"));
  let issued=grant(64,1<<20,amount("issuedCapacity") as usize,8192);
  let result=OriginalReturnScopePlan::quote_exact_with_issued::<Origin>(
   fresh,issued,quoted,10_000,5_000,existing,case["loaned"].as_bool().unwrap(),0,false,false,false,
   RetainedCloneProgress::default(),0,quoted,
  );
  match case["outcome"].as_str().unwrap() {
   "held" => {
    let plan=result.unwrap().expect(label);
    assert_eq!((plan.quantum,plan.wanted,plan.setup_work),(quoted,existing,0),"{label}");
   }
   "topup" => {
    let plan=result.unwrap().expect(label);
    assert_eq!(plan.quantum,quoted,"{label}");
    assert_eq!(plan.wanted.capacity_bytes-existing.capacity_bytes,4064,"{label}");
    assert_eq!(plan.wanted.release_bytes-existing.release_bytes,64,"{label}");
    assert!(plan.setup_work>0,"{label}");
   }
   "wait" => assert!(result.unwrap().is_none(),"{label}"),
   "refused" => {
    let Err(error)=result else { panic!("{label}") };
    assert!(error.to_string().contains("capacity bytes"),"{label}");
    assert_eq!(error.retained_progress(),RetainedCloneProgress::default(),"{label}");
   }
   _ => panic!("{label}"),
  }
 }
}

#[test]
fn exact_work_preserves_soft_physical_credit_with_and_without_top_up(){
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let n=|key:&str|law[key].as_u64().unwrap() as usize;let quoted=grant(1,100,n("physicalQuote"),n("physicalQuote"));
 for work in [9_000,law["heldWork"].as_u64().unwrap()]{
  let existing=held(50,100_000,work,n("heldRelease") as u64,n("heldCapacity") as u64);
  let plan=OriginalReturnScopePlan::quote_work_exact::<Origin>(grant(64,1<<20,1<<16,1<<16),quoted,10_000,law["quotedWork"].as_u64().unwrap(),existing,true,0,false,false,false,RetainedCloneProgress::default(),0,RetainedCloneGrant::default()).unwrap().expect("the source funds exact work");
  assert_eq!(plan.quantum_work,law["exactWork"].as_u64().unwrap());
  assert_eq!((plan.quantum.maximum_capacity_bytes,plan.quantum.maximum_release_bytes),(n("expectedCapacity"),n("expectedRelease")));
  assert_eq!((plan.wanted.capacity_bytes,plan.wanted.release_bytes),(existing.capacity_bytes,existing.release_bytes));
  assert_eq!(plan.setup_work>0,work<law["quotedWork"].as_u64().unwrap());
 }
}

/// ⚖️ LAW: a held scope whose quote is the whole turn grant (the publication unit quotes every item and copy byte the phase has once its scope is held) still gets a plan: a soft quote shrinks to what the grant funds after the top-up row and the control rows instead of being refused silently on every turn.
#[test]
fn a_soft_quote_of_the_whole_turn_grant_shrinks_to_what_a_held_scope_can_fund_instead_of_refusing() {
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let n=|key:&str|law[key].as_u64().unwrap();
 let fresh=grant(n("wholeFreshItems") as usize,n("wholeFreshCopy") as usize,16<<20,1<<20);let quoted=grant(n("wholeFreshItems") as usize,n("wholeFreshCopy") as usize,16<<20,1<<20);
 let existing=held(n("wholeHeldItems"),n("wholeHeldCopy"),n("wholeHeldWork"),1<<20,16<<20);let floor=RetainedCloneGrant{maximum_capacity_bytes:16<<20,maximum_release_bytes:1<<20,..Default::default()};
 let soft=OriginalReturnScopePlan::quote_with::<Origin>(fresh,quoted,n("wholeFreshWork"),n("wholeQuotedWork"),existing,true,0,false,false,false,RetainedCloneProgress::default(),0,floor,false).unwrap();
 let work_exact=OriginalReturnScopePlan::quote_work_exact::<Origin>(fresh,quoted,n("wholeFreshWork"),n("wholeQuotedWork"),existing,true,0,false,false,false,RetainedCloneProgress::default(),0,floor).unwrap();
 for (name,plan) in [("soft",soft),("work exact",work_exact)] {
  let plan=plan.unwrap_or_else(||panic!("the {name} quote of the whole grant is planned"));
  assert!(plan.ready,"{name}");
  assert!(plan.quantum.maximum_items>0&&plan.quantum.maximum_items as u64<=n("wholeFundableItems"),"{name}: {}",plan.quantum.maximum_items);
  assert!(plan.quantum.maximum_items as u64+plan.control.copied_items as u64<=plan.wanted.items,"{name}");
  assert!(plan.quantum.maximum_copy_bytes as u64+plan.control.copied_bytes as u64<=plan.wanted.copy_bytes,"{name}");
  assert!(plan.setup.copied_items as u64<=n("wholeSetupItems")&&plan.wanted.items<=n("wholeHeldItems")+n("wholeFreshItems")-plan.setup.copied_items as u64,"{name}");
 }
}

/// 🎚️ LAW: the live add-worksheet numbers (grant of 64 items, 1 MiB copy, 16 MiB capacity, 1 MiB release, depth 64, work about 25M under fuel 50M, a held scope of 2 items and 211 bytes) are planned whatever stock of work, capacity and release the held scope also carries.
#[test]
fn the_live_whole_grant_quote_under_a_held_scope_is_planned_for_every_held_stock() {
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();let n=|key:&str|law[key].as_u64().unwrap() as usize;let list=|key:&str|law[key].as_array().unwrap().iter().map(|value|value.as_u64().unwrap()).collect::<Vec<_>>();
 let full=RetainedCloneGrant{maximum_items:n("liveGrantItems"),maximum_copy_bytes:n("liveGrantCopy"),maximum_capacity_bytes:n("liveCapacity"),maximum_release_bytes:n("liveRelease"),maximum_depth:n("liveDepth")};
 let floor=RetainedCloneGrant{maximum_capacity_bytes:n("liveCapacity"),maximum_release_bytes:n("liveRelease"),..Default::default()};
 for work in list("liveHeldWorks"){for capacity in list("liveHeldCapacities"){for release in list("liveHeldReleases"){
  let existing=held(n("liveHeldItems") as u64,n("liveHeldCopy") as u64,work,release,capacity);
  let soft=OriginalReturnScopePlan::quote_with::<Origin>(full,full,n("liveFuel") as u64,n("liveQuotedWork") as u64,existing,true,0,false,false,false,RetainedCloneProgress::default(),0,floor,false).unwrap();
  let exact_work=OriginalReturnScopePlan::quote_work_exact::<Origin>(full,full,n("liveFuel") as u64,n("liveQuotedWork") as u64,existing,true,0,false,false,false,RetainedCloneProgress::default(),0,floor).unwrap();
  for (name,plan) in [("soft",soft),("work exact",exact_work)]{
   let plan=plan.unwrap_or_else(||panic!("{name} quote has no plan for held work {work} capacity {capacity} release {release}"));
   assert!(plan.ready,"{name} ready for held work {work} capacity {capacity} release {release}");
   assert!(plan.quantum.maximum_items>0&&plan.quantum_work>0,"{name} {work} {capacity} {release}");
  }
 }}}
}

#[test]
fn the_resident_body_allowance_is_admitted_without_a_top_up() {
 let law:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 let n=|key:&str|law["residentStock"][key].as_u64().unwrap();
 let existing=held(n("items"),n("copy"),n("work"),n("release"),n("capacity"));
 let placement=RetainedCloneProgress{copied_items:2,copied_bytes:64,..Default::default()};
 let body=OriginalReturnScopePlan::resident_allowance::<Origin>(existing,true,placement,n("placementWork")).unwrap();
 assert_eq!((body.items,body.work,body.capacity_bytes,body.release_bytes),(n("bodyItems"),n("bodyWork"),n("capacity"),n("release")));
 let quoted=grant(body.items as usize,body.copy_bytes as usize,body.capacity_bytes as usize,body.release_bytes as usize);
 let plan=OriginalReturnScopePlan::quote_with::<Origin>(quoted,quoted,body.work,body.work,existing,true,0,false,false,true,placement,n("placementWork"),Default::default(),true).unwrap().unwrap();
 assert!(plan.ready);
 assert_eq!(plan.wanted,existing);
 assert_eq!(plan.setup,RetainedCloneProgress::default());
 assert_eq!(body.copy_bytes+plan.control.copied_bytes as u64,existing.copy_bytes);
}
