//! 📦️ Variable stock uses the same Source-owned escrow row and nominal claim authority.
use super::*;
type A=OriginalReturnEscrowAmounts;
/// 🎟️ A real Source row owns this non-cloneable stock until every effect and observation returns.
pub struct OriginalReturnStockClaim<I:OriginalReturnOrigin>{credit:OriginalReturnClaimCredit<I>,pending:bool}
impl<I:OriginalReturnOrigin> OriginalReturnStockClaim<I>{
 pub fn terminal_is_empty(&self)->bool{self.credit.terminal_is_empty()&&!self.pending}
 pub fn serial(&self)->u64{self.credit.serial}
 pub fn source(&self)->usize{self.credit.source}
}
impl<I:OriginalReturnOrigin> Drop for OriginalReturnStockClaim<I>{fn drop(&mut self){semio_framework_trace::assert_terminal_or_failed(self.terminal_is_empty(),"original stock claim retains its Source effects")}}
/// 🧾️ Applied stock remains unobserved until its actual receiving Source accepts this original witness.
pub struct OriginalReturnStockWitness<I:OriginalReturnOrigin>{source:usize,serial:u64,budget:usize,progress:P,work:u64,done:bool,received:bool,_origin:std::marker::PhantomData<fn()->I>}
impl<I:OriginalReturnOrigin> OriginalReturnStockWitness<I>{pub fn progress(&self)->P{self.progress}pub fn work(&self)->u64{self.work}pub fn terminal_is_empty(&self)->bool{self.received}}
impl<I:OriginalReturnOrigin> Drop for OriginalReturnStockWitness<I>{fn drop(&mut self){semio_framework_trace::assert_terminal_or_failed(self.received,"original stock witness requires its actual Source observer")}}
fn add(a:A,b:A)->Result<A,ValueError>{Ok(A{items:a.items.checked_add(b.items).ok_or_else(bad)?,copy_bytes:a.copy_bytes.checked_add(b.copy_bytes).ok_or_else(bad)?,work:a.work.checked_add(b.work).ok_or_else(bad)?,release_bytes:a.release_bytes.checked_add(b.release_bytes).ok_or_else(bad)?,capacity_bytes:a.capacity_bytes.checked_add(b.capacity_bytes).ok_or_else(bad)?})}
fn sub(a:A,b:A)->Result<A,ValueError>{Ok(A{items:a.items.checked_sub(b.items).ok_or_else(bad)?,copy_bytes:a.copy_bytes.checked_sub(b.copy_bytes).ok_or_else(bad)?,work:a.work.checked_sub(b.work).ok_or_else(bad)?,release_bytes:a.release_bytes.checked_sub(b.release_bytes).ok_or_else(bad)?,capacity_bytes:a.capacity_bytes.checked_sub(b.capacity_bytes).ok_or_else(bad)?})}
fn bad()->ValueError{refused("original stock claim changed Source, order or held currencies")}
fn native(value:u64)->Result<usize,ValueError>{usize::try_from(value).map_err(|_|bad())}
fn progress(a:A)->Result<P,ValueError>{Ok(P{copied_items:native(a.items)?,copied_bytes:native(a.copy_bytes)?,retained_capacity_bytes:native(a.capacity_bytes)?,released_bytes:native(a.release_bytes)?})}
/// 📏️ Quotes the actual row, token placement and all five held-counter updates.
pub fn original_return_stock_claim_copy_bytes<I:OriginalReturnOrigin>()->usize{std::mem::size_of::<OriginalReturnEscrowRow>()+std::mem::size_of::<Option<OriginalReturnStockClaim<I>>>()+3*std::mem::size_of::<u64>()+2*std::mem::size_of::<u8>()+4*std::mem::size_of::<usize>()}

/// 📏️ Prices actual escrow/claim/witness control changes separately from the caller's physical body.
pub fn original_return_stock_settlement_copy_bytes<I:OriginalReturnOrigin>(done:bool,local:bool)->usize{2*std::mem::size_of::<A>()+2*std::mem::size_of::<u64>()+4*std::mem::size_of::<usize>()+3*std::mem::size_of::<bool>()+std::mem::size_of::<Option<OriginalReturnStockWitness<I>>>()+if done{3*std::mem::size_of::<bool>()+2*std::mem::size_of::<u8>()+if local{std::mem::size_of::<u32>()}else{0}}else{0}}
/// 📏️ Quotes the same row held amount, revision and five Source-held counters.
pub fn original_return_stock_top_up_copy_bytes()->usize{std::mem::size_of::<A>()+2*std::mem::size_of::<u64>()+std::mem::size_of::<u8>()+3*std::mem::size_of::<usize>()}
impl<I:OriginalReturnOrigin> OriginalReturnBudget<I>{
 fn stock_identity(&self,claim:&OriginalReturnStockClaim<I>)->Result<OriginalReturnEscrowIdentity,ValueError>{let origin=self.origin.ok_or_else(bad)?;if origin.recipient_identity()!=self as*const Self as usize||claim.credit.source!=origin.source_identity(){return Err(bad())}let row=self.table.as_ref().and_then(|table|table.row_at(claim.credit.slot,claim.credit.serial)).ok_or_else(bad)?;if row.identity.source!=origin.source_identity()as u64||row.identity.recipient!=origin.recipient_identity()as u64{return Err(bad())}Ok(row.identity)}
 /// 🪙️ Mints only against the same admitted budget and actual preborn destination.
 pub fn claim_stock(&mut self,destination:usize,extent:usize,epoch:u64,held:A)->Result<Option<OriginalReturnStockClaim<I>>,ValueError>{
  let origin=self.origin.ok_or_else(bad)?;if held==A::default()||origin.recipient_identity()!=self as*const Self as usize||destination==0||self.delivery==OriginalReturnDelivery::CoreWireSnapshot&&epoch==0{return Err(bad())}
  let(g,fuel)=self.remaining()?;let p=progress(held)?;let copy=original_return_stock_claim_copy_bytes::<I>();
  if g.maximum_items<p.copied_items.checked_add(1).ok_or_else(bad)?||g.maximum_copy_bytes<p.copied_bytes.checked_add(copy).ok_or_else(bad)?||g.maximum_capacity_bytes<p.retained_capacity_bytes||g.maximum_release_bytes<p.released_bytes||g.maximum_depth==0||fuel<held.work.checked_add(1).ok_or_else(bad)?{return Err(bad())}
  let serial=self.serial.checked_add(1).ok_or_else(bad)?;let claims=self.claims.checked_add(1).ok_or_else(bad)?;let items=self.held_items.checked_add(p.copied_items).ok_or_else(bad)?;let copies=self.held_copy_bytes.checked_add(p.copied_bytes).ok_or_else(bad)?;let capacity=self.held_capacity_bytes.checked_add(p.retained_capacity_bytes).ok_or_else(bad)?;let release=self.held_release_bytes.checked_add(p.released_bytes).ok_or_else(bad)?;let work=self.held_fuel.checked_add(held.work).ok_or_else(bad)?;
  let identity=OriginalReturnEscrowIdentity{source:origin.source_identity()as u64,source_birth:self.birth,recipient:origin.recipient_identity()as u64,destination:destination as u64,extent:extent as u64,serial,origin_epoch:epoch};
  let Some(slot)=self.table.as_mut().ok_or_else(bad)?.reserve(identity,held)?else{return Ok(None)};
  self.serial=serial;self.claims=claims;self.held_items=items;self.held_copy_bytes=copies;self.held_capacity_bytes=capacity;self.held_release_bytes=release;self.held_fuel=work;
  Ok(Some(OriginalReturnStockClaim{credit:OriginalReturnClaimCredit{data:OriginalReturnClaimState{source:origin.source_identity(),serial,slot,local:self.delivery==OriginalReturnDelivery::LocalWitness,capture:false,receive:false,capture_observed:false,receive_observed:false,live:true},_origin:std::marker::PhantomData},pending:false}))
 }
 /// 📈️ Grows this exact live loan from genuinely unheld Source stock, never another tranche.
 pub fn top_up_stock(&mut self,claim:&OriginalReturnStockClaim<I>,destination:usize,extent:usize,additional:A)->Result<(),ValueError>{
  if claim.pending||!claim.credit.live||additional==A::default(){return Err(bad())}self.qualify_stock_destination(claim,destination,extent)?;let identity=self.stock_identity(claim)?;let(g,fuel)=self.remaining()?;let p=progress(additional)?;if g.maximum_items<p.copied_items.checked_add(1).ok_or_else(bad)?||g.maximum_copy_bytes<p.copied_bytes.checked_add(original_return_stock_top_up_copy_bytes()).ok_or_else(bad)?||g.maximum_capacity_bytes<p.retained_capacity_bytes||g.maximum_release_bytes<p.released_bytes||g.maximum_depth==0||fuel<additional.work.checked_add(1).ok_or_else(bad)?{return Err(bad())}
  let items=self.held_items.checked_add(p.copied_items).ok_or_else(bad)?;let copy=self.held_copy_bytes.checked_add(p.copied_bytes).ok_or_else(bad)?;let capacity=self.held_capacity_bytes.checked_add(p.retained_capacity_bytes).ok_or_else(bad)?;let release=self.held_release_bytes.checked_add(p.released_bytes).ok_or_else(bad)?;let work=self.held_fuel.checked_add(additional.work).ok_or_else(bad)?;self.table.as_mut().ok_or_else(bad)?.top_up(identity,additional)?;self.held_items=items;self.held_copy_bytes=copy;self.held_capacity_bytes=capacity;self.held_release_bytes=release;self.held_fuel=work;Ok(())
 }
 /// 📍️ Rebinds this exact live claim to the carrier that now holds it; only the claim's own current destination may move.
 pub fn rebind_stock_destination(&mut self,claim:&OriginalReturnStockClaim<I>,from:usize,to:usize,extent:usize)->Result<(),ValueError>{if claim.pending||!claim.credit.live{return Err(bad())}let identity=self.stock_identity(claim)?;if identity.destination!=from as u64{return Err(bad())}self.table.as_mut().ok_or_else(bad)?.rebind(identity,to as u64,extent as u64)?;Ok(())}
 /// 🧷️ Qualifies a concrete live destination without treating its address as authority.
 pub fn qualify_stock_destination(&self,claim:&OriginalReturnStockClaim<I>,destination:usize,extent:usize)->Result<(),ValueError>{let identity=self.stock_identity(claim)?;if identity.destination!=destination as u64||identity.extent!=extent as u64{return Err(bad())}Ok(())}
 /// 🔍️ Borrows actual remaining row stock without issuing another loan.
 pub fn stock_remaining(&self,claim:&OriginalReturnStockClaim<I>)->Result<A,ValueError>{self.stock_identity(claim)?;let row=self.table.as_ref().unwrap().row_at(claim.credit.slot,claim.credit.serial).unwrap();sub(row.held,add(row.redeemed,row.released)?)}
 /// 📊️ Borrows actual cumulative row receipts without creating a new settlement authority.
 pub fn stock_receipts(&self,claim:&OriginalReturnStockClaim<I>)->Result<(A,A,A),ValueError>{self.stock_identity(claim)?;let row=self.table.as_ref().unwrap().row_at(claim.credit.slot,claim.credit.serial).unwrap();Ok((row.held,row.redeemed,row.released))}
 /// 🧮️ Cumulative actual and unused receipts cannot debit the same work twice.
 pub fn settle_stock(&mut self,claim:&mut OriginalReturnStockClaim<I>,actual:A,unused:A)->Result<Option<OriginalReturnStockWitness<I>>,ValueError>{
  if claim.pending||!claim.credit.live{return Err(bad())}let identity=self.stock_identity(claim)?;let row=*self.table.as_ref().unwrap().row_at(claim.credit.slot,claim.credit.serial).unwrap();let delta=sub(actual,row.redeemed)?;let released=sub(unused,row.released)?;let moved=add(delta,released)?;sub(row.held,add(actual,unused)?)?;if moved==A::default(){return Ok(None)}
  let p=progress(delta)?;let moved_p=progress(moved)?;let spent=self.spent.checked_add(p)?;let work=self.work.checked_add(u128::from(delta.work)).ok_or_else(bad)?;let held_items=self.held_items.checked_sub(moved_p.copied_items).ok_or_else(bad)?;let held_copy=self.held_copy_bytes.checked_sub(moved_p.copied_bytes).ok_or_else(bad)?;let held_capacity=self.held_capacity_bytes.checked_sub(moved_p.retained_capacity_bytes).ok_or_else(bad)?;let held_release=self.held_release_bytes.checked_sub(moved_p.released_bytes).ok_or_else(bad)?;let held_fuel=self.held_fuel.checked_sub(moved.work).ok_or_else(bad)?;
  let mut proposal=self.snapshot();proposal.spent=spent;proposal.work=work;proposal.held_items=usize::from(held_items);proposal.held_copy_bytes=held_copy;proposal.held_capacity_bytes=held_capacity;proposal.held_release_bytes=held_release;proposal.held_fuel=held_fuel;if !proposal.conserved(){return Err(bad())}
  self.table.as_mut().unwrap().redeem(identity,delta,released)?;let done=self.table.as_ref().unwrap().row_at(claim.credit.slot,claim.credit.serial).unwrap().tombstone;
  self.spent=spent;self.work=work;self.held_items=held_items;self.held_copy_bytes=held_copy;self.held_capacity_bytes=held_capacity;self.held_release_bytes=held_release;self.held_fuel=held_fuel;claim.pending=true;
  if done{self.claims-=1;claim.credit.data.live=false;claim.credit.data.capture_observed=true;claim.credit.data.receive_observed=true;}
  Ok(Some(OriginalReturnStockWitness{source:claim.credit.source,serial:claim.credit.serial,budget:self as*const Self as usize,progress:p,work:delta.work,done,received:false,_origin:std::marker::PhantomData}))
 }
 /// 👁️ Confirms only the actual same-Source observer after its held effects were accepted; a settled row is acknowledged here when delivery is local or its host never hands published headers back (`local_acknowledgement`), so its slot becomes reclaimable.
 pub fn acknowledge_stock(&mut self,claim:&mut OriginalReturnStockClaim<I>,witness:&mut OriginalReturnStockWitness<I>)->Result<(),ValueError>{self.qualify_stock_observation(claim,witness)?;if witness.done&&(claim.credit.local||self.local_acknowledgement){let identity=self.stock_identity(claim)?;self.table.as_mut().unwrap().mark_local_received(identity)?}witness.received=true;claim.pending=false;Ok(())}
 pub fn qualify_stock_observation(&self,claim:&OriginalReturnStockClaim<I>,witness:&OriginalReturnStockWitness<I>)->Result<(),ValueError>{self.stock_identity(claim)?;if !claim.pending||witness.received||witness.budget!=self as*const Self as usize||witness.source!=claim.credit.source||witness.serial!=claim.credit.serial{return Err(bad())}Ok(())}
}

#[cfg(test)]
mod tests{
 use super::*;
 #[derive(Clone,Copy)]struct Origin{recipient:usize,source:usize,grant:RetainedCloneGrant,fuel:u64}
 impl OriginalReturnOrigin for Origin{
  fn same_origin(&self,other:&Self)->bool{self.recipient==other.recipient&&self.source==other.source}
  fn recipient(&self)->usize{self.recipient}
  fn source_identity(&self)->usize{self.source}
 fn source_turn(&self)->Option<semio_framework_value_control_contract::OriginalSourceTurnIdentity>{None}
  fn granted(&self)->RetainedCloneGrant{self.grant}
  fn fuel(&self)->u64{self.fuel}
  fn spent(&self)->P{Default::default()}
  fn work(&self)->u128{0}
  fn succeeded(self,grant:RetainedCloneGrant,fuel:u64)->Self{Self{grant,fuel,..self}}
 }
 fn a(row:&serde_json::Value)->A{A{items:row[0].as_u64().unwrap(),copy_bytes:row[1].as_u64().unwrap(),capacity_bytes:row[2].as_u64().unwrap(),release_bytes:row[3].as_u64().unwrap(),work:row[4].as_u64().unwrap()}}
 fn bound(source:&OriginalReturnSource<Origin>,id:usize,stock:A){let mut loan=source.try_borrow().unwrap();let b=loan.get_mut();let g=RetainedCloneGrant{maximum_items:stock.items as usize,maximum_copy_bytes:stock.copy_bytes as usize,maximum_capacity_bytes:stock.capacity_bytes as usize,maximum_release_bytes:stock.release_bytes as usize,maximum_depth:64};b.bind(Origin{recipient:b as*const _ as usize,source:id,grant:g,fuel:stock.work}).unwrap();let turn=OriginalReturnEscrowTable::admit(g,stock.work);let(table,p)=turn.result.unwrap();b.table=table;b.record_retained(p).unwrap();b.record_work(u64::try_from(turn.work).unwrap())}
 fn close(mut source:OriginalReturnSource<Origin>,g:RetainedCloneGrant){for _ in 0..64{if source.terminal_is_empty(){return}let work=source.retirement_work_demand().unwrap();let mut bank=semio_framework_value_testing_effect_bank::EffectBank::new(semio_framework_value_testing_effect_bank::Wallet::new(g,g.maximum_items as u64));bank.run_outcome(g,work,|effect|source.close_step(effect)).result.unwrap();let _=bank.take_admitted();}panic!("actual escrow control must close")}
 #[test]
 fn source_stock_quarantines_all_currencies_and_preserves_exact_observation(){
  let law:serde_json::Value=serde_json::from_str(include_str!("retirement-reserve.json")).unwrap();
  let source=OriginalReturnSource::<Origin>::empty(1);let foreign=OriginalReturnSource::<Origin>::empty(2);let replacement=OriginalReturnSource::<Origin>::empty(3);
  let stock=A{items:256,copy_bytes:32768,capacity_bytes:32768,release_bytes:32768,work:2000};
  let g=RetainedCloneGrant{maximum_items:256,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:32768,maximum_depth:64};
  bound(&source,71,stock);bound(&foreign,72,stock);bound(&replacement,71,stock);
  let mut claim=None;let destination=std::ptr::addr_of!(claim) as usize;let extent=std::mem::size_of_val(&claim);
  {
   let mut root=source.try_borrow().unwrap();let b=root.get_mut();let before=b.remaining().unwrap();
   for axis in law["deniedAxes"].as_array().unwrap(){let mut denied=a(&law["reserve"]);match axis.as_str().unwrap(){"items"=>denied.items=stock.items+1,"copy"=>denied.copy_bytes=stock.copy_bytes+1,"capacity"=>denied.capacity_bytes=stock.capacity_bytes+1,"release"=>denied.release_bytes=stock.release_bytes+1,"work"=>denied.work=stock.work+1,_=>panic!("unknown currency")};assert!(b.claim_stock(destination,extent,0,denied).is_err());assert!(claim.is_none());assert_eq!(b.remaining().unwrap(),before);}
   claim=b.claim_stock(destination,extent,0,a(&law["reserve"])).unwrap();
   assert!(claim.is_some());let reserve=a(&law["reserve"]);let held=progress(reserve).unwrap();let after=b.remaining().unwrap();
   assert_eq!(before.0.maximum_items-after.0.maximum_items,held.copied_items);
   assert_eq!(before.0.maximum_copy_bytes-after.0.maximum_copy_bytes,held.copied_bytes);
   assert_eq!(before.0.maximum_capacity_bytes-after.0.maximum_capacity_bytes,held.retained_capacity_bytes);
   assert_eq!(before.0.maximum_release_bytes-after.0.maximum_release_bytes,held.released_bytes);
   assert_eq!(before.1-after.1,reserve.work);
   b.record_retained(P{copied_items:1,copied_bytes:original_return_stock_claim_copy_bytes::<Origin>(),..Default::default()}).unwrap();b.record_work(1);
   assert!(b.qualify_stock_destination(claim.as_ref().unwrap(),destination+1,extent).is_err());
   assert!(foreign.try_borrow().unwrap().get().stock_remaining(claim.as_ref().unwrap()).is_err());
   assert!(replacement.try_borrow().unwrap().get().stock_remaining(claim.as_ref().unwrap()).is_err());
   let semantic=a(&law["semantic"]);b.record_retained(progress(semantic).unwrap()).unwrap();b.record_work(semantic.work);
   assert_eq!(b.stock_remaining(claim.as_ref().unwrap()).unwrap(),reserve);
   let actual=a(&law["retired"]);let unused=a(&law["unused"]);assert_eq!(add(actual,unused).unwrap(),reserve);
   let mut witness=b.settle_stock(claim.as_mut().unwrap(),actual,unused).unwrap().unwrap();
   assert_eq!(witness.progress(),progress(actual).unwrap());assert_eq!(witness.work(),actual.work);
   assert!(b.settle_stock(claim.as_mut().unwrap(),actual,unused).is_err());
   assert!(foreign.try_borrow().unwrap().get_mut().acknowledge_stock(claim.as_mut().unwrap(),&mut witness).is_err());
   b.acknowledge_stock(claim.as_mut().unwrap(),&mut witness).unwrap();assert!(claim.as_ref().unwrap().terminal_is_empty());
   assert!(b.acknowledge_stock(claim.as_mut().unwrap(),&mut witness).is_err());
  }
  drop(claim);close(source,g);close(foreign,g);close(replacement,g);
 }
 #[test]
 fn imported_scope_keeps_the_same_receipts_and_refuses_foreign_sources(){
  let law:serde_json::Value=serde_json::from_str(include_str!("scope-reentry.json")).unwrap();
  let source=OriginalReturnSource::<Origin>::empty(1);
  let foreign=OriginalReturnSource::<Origin>::empty(2);
  let stock=A{items:64,copy_bytes:32768,capacity_bytes:32768,release_bytes:32768,work:1000};
  let grant=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:32768,maximum_depth:64};
  bound(&source,71,stock);
  bound(&foreign,72,stock);
  let(mut original,mut restored,mut slot)=(None,None,None);
  {
   let mut root=source.try_borrow().unwrap();
   let budget=root.get_mut();
   let(p,work)=budget.admit_scope(&mut original,a(&law["held"]),0).unwrap().unwrap();
   budget.record_retained(p).unwrap();
   budget.record_work(work);
   let loan=original.as_mut().unwrap();
   assert!(!loan.is_imported());
   let serial=loan.serial();
   budget.enter_scope(loan).unwrap();
   budget.finish_scope(loan,a(&law["first"]),false,P::default(),P::default(),0,true).unwrap();
   budget.mark_scope_observed(loan).unwrap();
   assert!(!budget.acknowledge_scope(loan).unwrap());
   budget.transfer_scope_credit(loan,&mut slot).unwrap();
   assert!(loan.terminal_is_empty());
   assert!(foreign.try_borrow().unwrap().get_mut().import_scope_credit(&mut slot,&mut restored).is_err());
   assert!(slot.is_some()&&restored.is_none());
   budget.import_scope_credit(&mut slot,&mut restored).unwrap();
   assert!(slot.is_none());
   let restored=restored.as_mut().unwrap();
   assert_eq!(restored.serial(),serial);
   assert!(restored.is_imported());
   budget.enter_scope(restored).unwrap();
   budget.finish_scope(restored,a(&law["second"]),false,P::default(),P::default(),0,true).unwrap();
   budget.mark_scope_observed(restored).unwrap();
   assert!(!budget.acknowledge_scope(restored).unwrap());
   let remaining=budget.scope_remaining(restored).unwrap();
   assert_eq!(remaining,a(&law["expected"]["remaining"]));
   assert_eq!(sub(a(&law["held"]),remaining).unwrap(),a(&law["expected"]["redeemed"]));
   assert!(budget.retire_scope(restored).unwrap());
  }
  close(source,grant);
  close(foreign,grant);
 }
 #[test]fn balanced_receipts_do_not_prove_output_retirement_or_refund_its_original_credit(){
  let source=OriginalReturnSource::<Origin>::empty(1);let stock=A{items:64,copy_bytes:32768,capacity_bytes:32768,release_bytes:32768,work:1000};bound(&source,71,stock);let g=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:32768,maximum_depth:64};let mut loan=None;let mut native_credit=None;{let mut root=source.try_borrow().unwrap();let b=root.get_mut();let(p,w)=b.admit_scope(&mut loan,A{items:10,copy_bytes:2000,capacity_bytes:100,release_bytes:100,work:600},0).unwrap().unwrap();b.record_retained(p).unwrap();b.record_work(w);b.enter_scope(loan.as_ref().unwrap()).unwrap();b.finish_scope(loan.as_ref().unwrap(),A{capacity_bytes:100,release_bytes:100,..Default::default()},true,Default::default(),Default::default(),0,false).unwrap();b.mark_scope_observed(loan.as_ref().unwrap()).unwrap();assert!(!b.acknowledge_scope(loan.as_mut().unwrap()).unwrap());assert!(b.scope_requires_retirement(loan.as_ref().unwrap()).unwrap());let held=b.snapshot();b.transfer_scope_credit(loan.as_mut().unwrap(),&mut native_credit).unwrap();assert_eq!(b.snapshot().held_fuel,held.held_fuel);assert_eq!(b.snapshot().held_copy_bytes,held.held_copy_bytes);assert!(loan.as_ref().unwrap().terminal_is_empty());let(claimed,actual,_)=b.stock_receipts(native_credit.as_ref().unwrap()).unwrap();let unused=sub(claimed,actual).unwrap();let mut witness=b.settle_stock(native_credit.as_mut().unwrap(),actual,unused).unwrap().unwrap();b.acknowledge_stock(native_credit.as_mut().unwrap(),&mut witness).unwrap();}drop((loan,native_credit));close(source,g);
 }
 #[test]fn financial_item_hold_is_not_truncated_to_the_control_claim_count(){let law:serde_json::Value=serde_json::from_str(include_str!("topup.json")).unwrap();let wide=&law["wideItems"];let source=OriginalReturnSource::<Origin>::empty(1);let stock=A{items:wide["stock"].as_u64().unwrap(),copy_bytes:32768,capacity_bytes:32768,release_bytes:32768,work:1000};bound(&source,71,stock);let g=RetainedCloneGrant{maximum_items:stock.items as usize,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:32768,maximum_depth:64};let mut claim=None;let destination=&mut claim as*mut _ as usize;let extent=std::mem::size_of_val(&claim);{let mut root=source.try_borrow().unwrap();let b=root.get_mut();claim=b.claim_stock(destination,extent,0,A{items:wide["items"].as_u64().unwrap(),..Default::default()}).unwrap();b.top_up_stock(claim.as_ref().unwrap(),destination,extent,A{items:wide["additional"].as_u64().unwrap(),..Default::default()}).unwrap();assert_eq!(b.snapshot().held_items,wide["remaining"].as_u64().unwrap()as usize);let mut witness=b.settle_stock(claim.as_mut().unwrap(),A{items:wide["items"].as_u64().unwrap(),..Default::default()},A{items:wide["additional"].as_u64().unwrap(),..Default::default()}).unwrap().unwrap();b.acknowledge_stock(claim.as_mut().unwrap(),&mut witness).unwrap();}drop(claim);close(source,g);}
 #[test]fn credited_output_settles_the_transferred_scope_credit_once_when_it_retires(){
  let source=OriginalReturnSource::<Origin>::empty(1);let stock=A{items:64,copy_bytes:32768,capacity_bytes:32768,release_bytes:32768,work:1000};bound(&source,71,stock);let g=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:32768,maximum_depth:64};let mut loan=None;
  {let mut root=source.try_borrow().unwrap();let b=root.get_mut();let(p,w)=b.admit_scope(&mut loan,A{items:10,copy_bytes:2000,capacity_bytes:100,release_bytes:100,work:600},0).unwrap().unwrap();b.record_retained(p).unwrap();b.record_work(w);b.enter_scope(loan.as_ref().unwrap()).unwrap();b.finish_scope(loan.as_ref().unwrap(),A{capacity_bytes:100,release_bytes:100,..Default::default()},true,Default::default(),Default::default(),0,false).unwrap();b.mark_scope_observed(loan.as_ref().unwrap()).unwrap();assert!(!b.acknowledge_scope(loan.as_mut().unwrap()).unwrap());
   let mut credited=CreditedOutput::adopt(7u8,b,loan.as_mut().unwrap()).map_err(|(error,_)|error).unwrap();assert!(loan.as_ref().unwrap().terminal_is_empty());assert!(b.snapshot().held_fuel>0);
   assert_eq!(credited.take_output(),Some(7));assert!(!credited.terminal_is_empty());assert!(credited.settle_credit(b).unwrap());assert!(credited.terminal_is_empty());assert_eq!(b.snapshot().held_fuel,0);assert!(credited.settle_credit(b).unwrap());}
  drop(loan);close(source,g);
 }
 #[test]fn closing_credit_returns_unspent_items_to_source_stock_while_retirement_keeps_its_bytes(){
  let source=OriginalReturnSource::<Origin>::empty(1);let stock=A{items:64,copy_bytes:32768,capacity_bytes:32768,release_bytes:32768,work:1000};bound(&source,71,stock);let g=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:32768,maximum_depth:64};let mut loan=None;
  {let mut root=source.try_borrow().unwrap();let b=root.get_mut();let(p,w)=b.admit_scope(&mut loan,A{items:10,copy_bytes:2000,capacity_bytes:100,release_bytes:100,work:600},0).unwrap().unwrap();b.record_retained(p).unwrap();b.record_work(w);b.enter_scope(loan.as_ref().unwrap()).unwrap();b.finish_scope(loan.as_ref().unwrap(),A{capacity_bytes:100,release_bytes:100,..Default::default()},true,Default::default(),Default::default(),0,false).unwrap();b.mark_scope_observed(loan.as_ref().unwrap()).unwrap();assert!(!b.acknowledge_scope(loan.as_mut().unwrap()).unwrap());
   let mut credited=CreditedOutput::adopt(7u8,b,loan.as_mut().unwrap()).map_err(|(error,_)|error).unwrap();credited.take_output();
   let held=b.snapshot().held_items;assert!(held>0);let spendable=b.remaining().unwrap().0.maximum_items;b.record_retained(P{copied_items:spendable,..Default::default()}).unwrap();
   assert_eq!(b.remaining().unwrap().0.maximum_items,0);assert_eq!(b.snapshot().held_items,held);
   let text=b.hold_text();assert!(text.contains(&format!("held={held}/")),"{text}");assert!(text.contains("raw=")&&text.contains("rows=")&&text.contains(&format!("x{held}")),"{text}");
   let capacity=b.snapshot().held_capacity_bytes;credited.narrow_credit(b).unwrap();
   assert_eq!(b.snapshot().held_items,0);assert!(b.remaining().unwrap().0.maximum_items>0);assert_eq!(b.snapshot().held_capacity_bytes,capacity);assert!(b.hold_text().contains("held=0/"),"{}",b.hold_text());
   credited.narrow_credit(b).unwrap();assert!(credited.settle_credit(b).unwrap());assert_eq!(b.snapshot().held_fuel,0);}
  drop(loan);close(source,g);
 }
 #[test]fn idle_decoder_scope_returns_unspent_items_to_source_stock_while_retirement_keeps_its_bytes(){
  let source=OriginalReturnSource::<Origin>::empty(1);let stock=A{items:64,copy_bytes:32768,capacity_bytes:32768,release_bytes:32768,work:1000};bound(&source,71,stock);let g=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:32768,maximum_capacity_bytes:32768,maximum_release_bytes:32768,maximum_depth:64};let mut loan=None;
  {let mut root=source.try_borrow().unwrap();let b=root.get_mut();let(p,w)=b.admit_scope(&mut loan,A{items:30,copy_bytes:2000,capacity_bytes:300,release_bytes:300,work:600},0).unwrap().unwrap();b.record_retained(p).unwrap();b.record_work(w);b.enter_scope(loan.as_ref().unwrap()).unwrap();b.finish_scope(loan.as_ref().unwrap(),A{items:4,capacity_bytes:100,release_bytes:100,..Default::default()},false,P{copied_items:4,retained_capacity_bytes:100,released_bytes:100,..Default::default()},Default::default(),0,false).unwrap();b.mark_scope_observed(loan.as_ref().unwrap()).unwrap();assert!(!b.acknowledge_scope(loan.as_mut().unwrap()).unwrap());
   assert!(b.scope_requires_retirement(loan.as_ref().unwrap()).unwrap());
   let held=b.snapshot().held_items;assert!(held>=26);let spendable=b.remaining().unwrap().0.maximum_items;b.record_retained(P{copied_items:spendable,..Default::default()}).unwrap();
   assert_eq!(b.remaining().unwrap().0.maximum_items,0);assert_eq!(b.snapshot().held_items,held);
   let capacity=b.snapshot().held_capacity_bytes;
   assert!(b.narrow_scope(loan.as_ref().unwrap()).unwrap());let(already,posted,..)=b.scope_observer_state(loan.as_ref().unwrap()).unwrap();assert!(!posted&&already==P::default());assert_eq!(b.scope_observation(loan.as_ref().unwrap()).unwrap().unwrap(),(P::default(),0));b.mark_scope_observed(loan.as_ref().unwrap()).unwrap();assert!(!b.acknowledge_scope(loan.as_mut().unwrap()).unwrap());
   assert_eq!(b.snapshot().held_items,0);assert!(b.remaining().unwrap().0.maximum_items>0);assert_eq!(b.snapshot().held_capacity_bytes,capacity);assert!(!b.narrow_scope(loan.as_ref().unwrap()).unwrap());
   assert!(b.retire_scope(loan.as_mut().unwrap()).unwrap());assert_eq!(b.snapshot().held_fuel,0);assert_eq!(b.snapshot().held_capacity_bytes,0);}
  drop(loan);close(source,g);
 }
 #[test]fn stable_scope_row_survives_pending_callback_and_foreign_budget_refuses_it(){
  let source=OriginalReturnSource::<Origin>::empty(1);let foreign=OriginalReturnSource::<Origin>::empty(2);let stock=A{items:64,copy_bytes:16384,capacity_bytes:16384,release_bytes:16384,work:1000};bound(&source,71,stock);bound(&foreign,72,stock);let g=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:16384,maximum_capacity_bytes:16384,maximum_release_bytes:16384,maximum_depth:64};let mut loan=None;
  {let mut root=source.try_borrow().unwrap();let b=root.get_mut();let(p,w)=b.admit_scope(&mut loan,A{work:200,..Default::default()},0).unwrap().unwrap();b.record_retained(p).unwrap();b.record_work(w);b.enter_scope(loan.as_ref().unwrap()).unwrap();assert!(b.enter_scope(loan.as_ref().unwrap()).is_err());assert!(b.acknowledge_scope(loan.as_mut().unwrap()).is_err());b.finish_scope(loan.as_ref().unwrap(),A{work:100,..Default::default()},false,Default::default(),Default::default(),0,false).unwrap();assert!(b.admit_scope(&mut loan,A{work:200,..Default::default()},0).is_err());assert_eq!(b.scope_observation(loan.as_ref().unwrap()).unwrap().unwrap().1,100);b.mark_scope_observed(loan.as_ref().unwrap()).unwrap();assert!(!b.acknowledge_scope(loan.as_mut().unwrap()).unwrap());}
  assert!(foreign.try_borrow().unwrap().get().scope_remaining(loan.as_ref().unwrap()).is_err());
  {let mut root=source.try_borrow().unwrap();let b=root.get_mut();let serial=b.serial;let(p,w)=b.admit_scope(&mut loan,A{work:200,..Default::default()},0).unwrap().unwrap();b.record_retained(p).unwrap();b.record_work(w);assert_eq!(b.serial,serial);assert_eq!(b.scope_remaining(loan.as_ref().unwrap()).unwrap().work,200);b.enter_scope(loan.as_ref().unwrap()).unwrap();b.finish_scope(loan.as_ref().unwrap(),A{work:150,..Default::default()},true,Default::default(),Default::default(),0,false).unwrap();b.mark_scope_observed(loan.as_ref().unwrap()).unwrap();assert!(b.acknowledge_scope(loan.as_mut().unwrap()).unwrap());assert!(loan.as_ref().unwrap().terminal_is_empty());}drop(loan);close(source,g);close(foreign,g);let(copy,capacity,work)=OriginalReturnEscrowTable::birth_demand();let(items,demand,actual_work)=original_return_scope_setup_demand(true,false).unwrap();assert_eq!((items,demand.copy_bytes,demand.capacity_bytes,demand.release_bytes,actual_work),(1,copy,capacity,capacity,work));assert!(original_return_scope_setup_demand(true,true).is_none());
 }
 #[test]fn live_pool_top_up_keeps_pending_action_and_new_work_in_one_original_row(){
  let source=OriginalReturnSource::<Origin>::empty(1);let foreign=OriginalReturnSource::<Origin>::empty(2);let stock=A{items:64,copy_bytes:16384,capacity_bytes:16384,release_bytes:16384,work:1000};bound(&source,71,stock);bound(&foreign,72,stock);let g=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:16384,maximum_capacity_bytes:16384,maximum_release_bytes:16384,maximum_depth:64};let mut claim=None;let destination=&mut claim as*mut _ as usize;let extent=std::mem::size_of_val(&claim);
  {let mut root=source.try_borrow().unwrap();let b=root.get_mut();claim=b.claim_stock(destination,extent,0,A{work:200,..Default::default()}).unwrap();b.record_retained(P{copied_items:1,copied_bytes:original_return_stock_claim_copy_bytes::<Origin>(),..Default::default()}).unwrap();b.record_work(1);let claim=claim.as_ref().unwrap();let serial=claim.serial();let revision=b.table.as_ref().unwrap().revision();let remaining=b.remaining().unwrap().1;assert!(b.top_up_stock(claim,destination,extent,A{work:remaining,..Default::default()}).is_err());assert_eq!(b.table.as_ref().unwrap().revision(),revision);assert!(b.top_up_stock(claim,destination+1,extent,A{work:100,..Default::default()}).is_err());b.table.as_mut().unwrap().borrow_snapshot(revision).unwrap();assert!(b.top_up_stock(claim,destination,extent,A{work:100,..Default::default()}).is_err());b.table.as_mut().unwrap().abandon_unexposed_snapshot(revision).unwrap();b.top_up_stock(claim,destination,extent,A{work:100,..Default::default()}).unwrap();b.record_retained(P{copied_items:1,copied_bytes:original_return_stock_top_up_copy_bytes(),..Default::default()}).unwrap();b.record_work(1);assert_eq!(claim.serial(),serial);assert_eq!(b.stock_remaining(claim).unwrap().work,300);assert_eq!(b.snapshot().held_fuel,300);}
  assert!(foreign.try_borrow().unwrap().get_mut().top_up_stock(claim.as_ref().unwrap(),destination,extent,A{work:100,..Default::default()}).is_err());let mut witness=source.try_borrow().unwrap().get_mut().settle_stock(claim.as_mut().unwrap(),A{work:100,..Default::default()},A{work:200,..Default::default()}).unwrap().unwrap();{let mut root=source.try_borrow().unwrap();let b=root.get_mut();assert!(b.top_up_stock(claim.as_ref().unwrap(),destination,extent,A{work:1,..Default::default()}).is_err());b.acknowledge_stock(claim.as_mut().unwrap(),&mut witness).unwrap();assert_eq!(b.snapshot().held_fuel,0);assert!(b.top_up_stock(claim.as_ref().unwrap(),destination,extent,A{work:1,..Default::default()}).is_err());}drop((claim,witness));close(source,g);close(foreign,g);
 }
 #[test]fn stock_claim_retains_five_currencies_and_observer_until_genuine_completion(){
  let law:serde_json::Value=serde_json::from_str(include_str!("case.json")).unwrap();let stock=a(&law["stock"]);let source=OriginalReturnSource::<Origin>::empty(1);let foreign=OriginalReturnSource::<Origin>::empty(2);bound(&source,71,stock);bound(&foreign,72,stock);let g=RetainedCloneGrant{maximum_items:64,maximum_copy_bytes:16384,maximum_capacity_bytes:16384,maximum_release_bytes:16384,maximum_depth:64};
  let mut claim=None;let destination=&mut claim as*mut _ as usize;let extent=std::mem::size_of_val(&claim);
  {let mut root=source.try_borrow().unwrap();let b=root.get_mut();claim=b.claim_stock(destination,extent,0,a(&law["held"])).unwrap();b.record_retained(P{copied_items:1,copied_bytes:original_return_stock_claim_copy_bytes::<Origin>(),..Default::default()}).unwrap();b.record_work(1);b.qualify_stock_destination(claim.as_ref().unwrap(),destination,extent).unwrap();assert!(b.qualify_stock_destination(claim.as_ref().unwrap(),destination+1,extent).is_err());assert_eq!(b.snapshot().held_fuel,600);}
  assert!(foreign.try_borrow().unwrap().get().stock_remaining(claim.as_ref().unwrap()).is_err());
  let mut witness=source.try_borrow().unwrap().get_mut().settle_stock(claim.as_mut().unwrap(),a(&law["actual"]),a(&law["unused"])).unwrap().unwrap();
  {let mut root=source.try_borrow().unwrap();let b=root.get_mut();assert_eq!(b.stock_remaining(claim.as_ref().unwrap()).unwrap(),a(&law["remaining"]));assert!(b.settle_stock(claim.as_mut().unwrap(),a(&law["actual"]),a(&law["unused"])).is_err());b.acknowledge_stock(claim.as_mut().unwrap(),&mut witness).unwrap();assert!(b.acknowledge_stock(claim.as_mut().unwrap(),&mut witness).is_err());let revision=b.table.as_ref().unwrap().revision();assert!(b.settle_stock(claim.as_mut().unwrap(),a(&law["actual"]),a(&law["unused"])).unwrap().is_none());assert_eq!(b.table.as_ref().unwrap().revision(),revision);}
  let mut final_witness=source.try_borrow().unwrap().get_mut().settle_stock(claim.as_mut().unwrap(),a(&law["finalActual"]),a(&law["unused"])).unwrap().unwrap();source.try_borrow().unwrap().get_mut().acknowledge_stock(claim.as_mut().unwrap(),&mut final_witness).unwrap();assert!(claim.as_ref().unwrap().terminal_is_empty());assert!(witness.terminal_is_empty()&&final_witness.terminal_is_empty());drop((claim,witness,final_witness));close(source,g);close(foreign,g);
 }
}

#[path="🎟️scope/🦀️.rs"]mod scope;
#[path="preborn.rs"]mod preborn;
pub use preborn::{OriginalStockSlot,OriginalStockSlotBirth};
pub use scope::{ORIGINAL_RETURN_SCOPE_CONTROL_WORK,CreditedOutput,OriginalReturnScopeLoan,original_return_scope_admission_copy_bytes,original_return_scope_completion_copy_bytes,original_return_scope_setup_demand,OriginalReturnScopeCounters,OriginalReturnScopePlan,original_return_scope_quantum,original_return_scope_transfer_copy_bytes};
pub(super) use scope::OriginalReturnScope;
