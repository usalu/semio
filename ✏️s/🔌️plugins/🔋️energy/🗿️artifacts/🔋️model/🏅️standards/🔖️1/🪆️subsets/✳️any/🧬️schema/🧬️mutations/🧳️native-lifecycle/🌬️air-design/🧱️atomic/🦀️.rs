//! 🧱️ Atomic original central-air change and exact inverse preparation.
use super::*;
use crate::{construction::{OwnedRecordForm,RowBirthPreparation,RowBirthSpec},custody::{Held,Sourced},leaf::RowFieldPreparation,reference::{ReferenceCollection,ReferenceLookup},retained::native_child,row::{AirDesignScan,AirDesignScanPath,AirDesignScanResult,RowBranchPath,RowBranchPreparation},scalar::birth};
use semio_framework_value::{RetirementDemand,retirement::RetireOwned,retained_clone::{RetainedOwnedProjection,StagedSourceAdmission},shared_issuance::SealedShared};
use crate::snapshot::state::{StateAirSystemDesign,fields::RetainedEntityLookup};
use crate::row::air_design::validation::{AirDesignEquality,AirDesignValidation};

/// 🧭️ A configure leaf identifies its original loop, row and typed birth authorities.
pub trait AtomicAirDesignPath:AirDesignScanPath+RowBranchPath<Row=StateAirSystemDesign>+AirDesignValidationPath<Payload=<Self as AirDesignScanPath>::Payload> {
 type Birth:RowBirthSpec<Payload=<Self as AirDesignScanPath>::Payload,Row=Self::Row,Context=()>;
 type Recreation:RowBirthSpec<Payload=Self::Row,Row=<Self as AirDesignScanPath>::Payload,Context=usize>;
 fn loop_key(payload:RetainedCloneRef<'_,<Self as AirDesignScanPath>::Payload>)->RetainedCloneRef<'_,u32>;
}
type Payload<P>=<P as AirDesignScanPath>::Payload;
type Created<P>=SealedShared<<P as RowBranchPath>::Row>;

/// 🧳️ One unpublished branch, its real original row and the exact semantic inverse stay separately closeable.
pub struct AtomicAirDesignPreparation<P:AtomicAirDesignPath> where Payload<P>:RetireOwned+Send+Sync+'static {
 input:Bound,original:Bound,scan:Option<Box<AirDesignScan<P>>>,loop_lookup:Option<Box<ReferenceLookup>>,lookup:Option<Box<RetainedEntityLookup<StateAirSystemDesign>>>,
 old_row:Option<Box<RetainedOwnedProjection<StateAirSystemDesign>>>,previous:Held<Payload<P>>,recreation:Option<Box<RowBirthPreparation<P::Recreation,OwnedRecordForm>>>,
 validator:Option<Box<RetainedAirDesignValidation<P>>>,old_validation:AirDesignValidation,equality:AirDesignEquality,
 birth:Option<Box<RowBirthPreparation<P::Birth>>>,row:Held<Created<P>>,source:Sourced<Created<P>>,row_admission:Held<StagedSourceAdmission<Created<P>,Created<P>>>,publication:Option<Box<RowBranchPreparation<P>>>,decision:Held<crate::diff::original::EnergyModelDiff>,
 rank:Option<usize>,old_id:Option<u32>,outcome:Option<RowOutcome>,body:Option<usize>,phase:u8,inverse:u8,closing:bool,flight:Flight,
}

impl<P:AtomicAirDesignPath> AtomicAirDesignPreparation<P> where Payload<P>:RetireOwned+Send+Sync+'static {
 fn begin_close(&mut self){self.closing=true;self.mark_close();}
 semio_s_artifact_energy_model_native_mutations::custody_impl!(publication,row_admission,source,row,birth,validator,recreation,previous,old_row,lookup,scan,loop_lookup,decision,input,original);
 fn old_key<'a>(&self,original:RetainedCloneRef<'a,EnergyModelSnapshot>)->Result<RetainedCloneRef<'a,u32>,ValueError>{let rank=self.rank.ok_or_else(invalid)?;let rows=P::rows(original);if rows.get().get(rank).is_none(){return Err(invalid())}Ok(rows.project(rank,move|rows|&rows.get(rank).expect("admitted original air design").id.0))}
 fn old_key_extra(&self,original:RetainedCloneRef<'_,EnergyModelSnapshot>)->Result<(RetirementDemand,u64),ValueError>{let rank=self.rank.ok_or_else(invalid)?;let rows=P::rows(original);Ok((rows.get().rank_observation_demand(rank)?,rows.get().rank_observation_work_demand(rank)?))}
 fn admission_extra()->usize{2*size_of::<Option<Created<P>>>()+2*size_of::<Option<semio_framework_value::retained_clone::RetainedCloneSource<Created<P>>>>()+2*size_of::<Option<StagedSourceAdmission<Created<P>,Created<P>>>>()+1}
 fn quote_original(&self,input:RetainedCloneRef<'_,Payload<P>>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,body:usize,max:u64)->Result<Quote,ValueError>{
  if self.closing||self.phase>=99||self.body.is_some_and(|held|held!=body)||!self.flight.idle(){return Err(invalid())}input.check_binding(&self.input.0)?;original.check_binding(&self.original.0)?;let nb=body.saturating_sub(1);
  match self.phase{
   0=>Ok((nested(scalar(input.binding_copy_bytes()+if self.body.is_none(){size_of::<usize>()}else{0}),1)?,input.binding_work_demand(&self.input.0)?)),
   1=>Ok((nested(scalar(original.binding_copy_bytes()),1)?,original.binding_work_demand(&self.original.0)?)),
   2=>Ok((birth::<ReferenceLookup>(),1)),
   3=>{let(d,w)=self.loop_lookup.as_ref().ok_or_else(invalid)?.quote(original,P::loop_key(input))?;Ok((nested(d,1)?,w))},
   4=>Ok((Cursor::demand(&self.loop_lookup,body)?,Cursor::work(&self.loop_lookup,body)?)),
   5=>Ok((birth::<AirDesignScan<P>>(),1)),
   6=>{let(d,w)=self.scan.as_ref().ok_or_else(invalid)?.quote(P::rows(original),input)?;Ok((nested(d,1)?,w))},
   7=>Ok((Cursor::demand(&self.scan,body)?,Cursor::work(&self.scan,body)?)),
   8=>Ok((scalar(2*size_of::<usize>()+2),1)),
   9=>Ok((birth::<RetainedEntityLookup<StateAirSystemDesign>>(),1)),
   10=>{let key=self.old_key(original)?;let lookup=self.lookup.as_ref().ok_or_else(invalid)?;let(mut d,w)= (lookup.demand(P::rows(original),key)?,lookup.advance_work_demand(P::rows(original),key)?);let(extra,extra_work)=self.old_key_extra(original)?;d.copy_bytes=d.copy_bytes.checked_add(extra.copy_bytes).ok_or_else(invalid)?;d.depth=d.depth.max(extra.depth);Ok((nested(d,1)?,w.checked_add(extra_work).ok_or_else(invalid)?))},
   11=>{let extra=2*size_of::<RetainedOwnedProjection<StateAirSystemDesign>>()+4*size_of::<usize>()+1;let mut d=nested(self.lookup.as_ref().ok_or_else(invalid)?.take_demand()?,extra)?;d.capacity_bytes=d.capacity_bytes.checked_add(size_of::<RetainedOwnedProjection<StateAirSystemDesign>>()).ok_or_else(invalid)?;Ok((d,1))},
   12=>Ok((Cursor::demand(&self.lookup,body)?,Cursor::work(&self.lookup,body)?)),
   13=>Ok((birth::<RowBirthPreparation<P::Recreation,OwnedRecordForm>>(),1)),
   14=>{let(d,w)=self.recreation.as_ref().ok_or_else(invalid)?.quote(self.old_row.as_ref().ok_or_else(invalid)?.borrow()?,nb,max)?;Ok((nested(d,1)?,w))},
   15=>{let(d,w)=self.recreation.as_ref().ok_or_else(invalid)?.take_quote()?;Ok((nested(d,2*size_of::<Option<Payload<P>>>()+1)?,w))},
   16=>Ok((Cursor::demand(&self.recreation,body)?,Cursor::work(&self.recreation,body)?)),
   17=>{let view=original.get().model.read();Ok((nested(self.old_validation.demand(&view)?,1)?,self.old_validation.work_demand(&view)?.min(max.saturating_add(1))))},
   18=>Ok((nested(self.equality.demand(),1)?,128)),
   19=>Ok((birth::<RetainedAirDesignValidation<P>>(),1)),
   20=>{let(d,w)=self.validator.as_ref().ok_or_else(invalid)?.quote(input,original,nb,max)?;Ok((nested(d,1)?,w))},
   21=>Ok((Cursor::demand(&self.validator,body)?,Cursor::work(&self.validator,body)?)),
   22=>Ok((birth::<RowBirthPreparation<P::Birth>>(),1)),
   23=>{let(d,w)=self.birth.as_ref().ok_or_else(invalid)?.quote(input,nb,max)?;Ok((nested(d,1)?,w))},
   24=>{let(d,w)=self.birth.as_ref().ok_or_else(invalid)?.take_quote()?;Ok((nested(d,2*size_of::<Option<Created<P>>>()+1)?,w))},
   25=>Ok((Cursor::demand(&self.birth,body)?,Cursor::work(&self.birth,body)?)),
   26=>{let extra=Self::admission_extra();match self.row_admission.get(){Some(admission)=>{let d=admission.next_demand()?;Ok((RetirementDemand{copy_bytes:d.copy_bytes+extra,depth:d.depth+1,..d},admission.next_work_demand()?))},None=>Ok((RetirementDemand{copy_bytes:2*size_of::<StagedSourceAdmission<Created<P>,Created<P>>>()+extra,depth:2,..Default::default()},1))}},
   27=>Ok((birth::<RowBranchPreparation<P>>(),1)),
   28=>{let(d,w)=if P::design(input.get()).is_none(){self.publication.as_ref().ok_or_else(invalid)?.quote_remove(original,nb,max)?}else{self.publication.as_ref().ok_or_else(invalid)?.quote(self.source.get().ok_or_else(invalid)?.borrow(),original,nb,max)?};Ok((nested(d,1)?,w))},
   29=>{let(d,w)=self.publication.as_ref().ok_or_else(invalid)?.take_quote()?;Ok((nested(d,2*size_of::<Option<crate::diff::original::EnergyModelDiff>>()+1)?,w))},
   30=>Ok((Cursor::demand(&self.publication,body)?,Cursor::work(&self.publication,body)?)),
   _=>Err(invalid()),
  }
 }
 fn advance_original<'r>(&mut self,input:RetainedCloneRef<'_,Payload<P>>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   let mut units=0u64;let body_birth=if self.body.is_none(){size_of::<usize>()}else{0};
   if !recover{if !self.flight.idle(){return Err(invalid().into())}let(demand,quoted)=self.quote_original(input,original,body,max)?;if quoted>max||effect.remaining_work_units()?<quoted||!retained_mutation_demand_fits(demand,grant){return Ok(RetainedCloneStep::Progress(Default::default()))}units=quoted;}
   self.body=Some(body);let nb=body.saturating_sub(1);
   let progress=match self.phase{
    0=>{let extra=1+body_birth;let p=bind(input,&mut self.input,&mut effect.nested(child(grant,extra)),&mut work)?;self.phase=1;add(p,extra)?},
    1=>{let p=bind(original,&mut self.original,&mut effect.nested(child(grant,1)),&mut work)?;self.phase=2;add(p,1)?},
    2=>{self.loop_lookup=Some(Box::new(ReferenceLookup::new(ReferenceCollection::AirLoops)));self.phase=3;receipt(birth::<ReferenceLookup>())},
    3=>{let lookup=self.loop_lookup.as_mut().ok_or_else(invalid)?;let step=lookup.advance(original,P::loop_key(input),&mut effect.nested(child(grant,1)))?;let p=add(step.progress(),1)?;if let Some(found)=lookup.result(){if !found{self.outcome=Some(RowOutcome::InvalidReference)}lookup.begin_close();self.phase=4;}p},
    4=>{let step=custody::finish(&mut self.flight,&mut self.loop_lookup,body,effect,&mut work,recover)?;if self.loop_lookup.is_none(){self.phase=if self.outcome.is_some(){99}else{5}}step.progress()},
    5=>{self.scan=Some(Box::new(AirDesignScan::<P>::new()));self.phase=6;receipt(birth::<AirDesignScan<P>>())},
    6=>{let scan=self.scan.as_mut().ok_or_else(invalid)?;let step=scan.advance(P::rows(original),input,&mut effect.nested(child(grant,1)),&mut work)?;let p=add(step.progress(),1)?;if let Some(result)=scan.result(){match result{AirDesignScanResult::Found(rank,id)=>{self.rank=Some(rank);self.old_id=Some(id)},AirDesignScanResult::Insert(rank)=>self.rank=Some(rank),AirDesignScanResult::DuplicateLoop|AirDesignScanResult::DuplicateId=>self.outcome=Some(RowOutcome::Duplicate),AirDesignScanResult::InvalidRank=>self.outcome=Some(RowOutcome::Missing)}scan.begin_close();self.phase=7;}p},
    7=>{let step=custody::finish(&mut self.flight,&mut self.scan,body,effect,&mut work,recover)?;if self.scan.is_none(){self.phase=if self.outcome.is_some(){99}else{8}}step.progress()},
    8=>{if !effect.performed(1)?{return Err(invalid().into())}self.phase=if self.old_id.is_some(){9}else if P::design(input.get()).is_none(){self.outcome=Some(RowOutcome::Unchanged);99}else{19};receipt(scalar(1))},
    9=>{self.lookup=Some(Box::new(RetainedEntityLookup::new()));self.phase=10;receipt(birth::<RetainedEntityLookup<StateAirSystemDesign>>())},
    10=>{let key=self.old_key(original)?;let(extra,extra_work)=self.old_key_extra(original)?;if !effect.performed(extra_work)?{return Err(invalid().into())}let lookup=self.lookup.as_mut().ok_or_else(invalid)?;let step=lookup.advance(P::rows(original),key,&mut effect.nested(child(grant,extra.copy_bytes+1)))?;let p=add(step.progress(),extra.copy_bytes+1)?;if lookup.result().is_some(){self.phase=11}p},
    11=>{let lookup=self.lookup.as_mut().ok_or_else(invalid)?;if lookup.result()!=Some(self.rank){return Err(invalid().into())}let extra=2*size_of::<RetainedOwnedProjection<StateAirSystemDesign>>()+4*size_of::<usize>()+1;let bytes=size_of::<RetainedOwnedProjection<StateAirSystemDesign>>();let mut child_grant=child(grant,extra);child_grant.maximum_capacity_bytes=child_grant.maximum_capacity_bytes.saturating_sub(bytes);let(row,p)=lookup.take(&mut effect.nested(child_grant))?.ok_or_else(invalid)?;self.old_row=Some(Box::new(row));lookup.begin_close();self.phase=12;let mut p=add(p,extra)?;p.retained_capacity_bytes+=bytes;p},
    12=>{let step=custody::finish(&mut self.flight,&mut self.lookup,body,effect,&mut work,recover)?;if self.lookup.is_none(){self.phase=13}step.progress()},
    13=>{self.recreation=Some(Box::new(RowBirthPreparation::with_context(self.rank.ok_or_else(invalid)?)));self.phase=14;receipt(birth::<RowBirthPreparation<P::Recreation,OwnedRecordForm>>())},
    14=>{let stage=self.recreation.as_mut().ok_or_else(invalid)?;let row=self.old_row.as_ref().ok_or_else(invalid)?.borrow()?;let step=protocol::retained_routed!(self.flight,effect,recover,1,body,max,None,work,|r|stage.advance_reply(row,nb,max,&mut effect.nested(child(grant,1)),r,false),stage.advance_reply(row,nb,max,&mut effect.nested(child(grant,1)),r,true));let p=add(step?.progress(),1)?;if stage.ready(){self.phase=15}p},
    15=>{let extra=2*size_of::<Option<Payload<P>>>()+1;let(value,p)=self.recreation.as_mut().ok_or_else(invalid)?.take(&mut effect.nested(child(grant,extra)))?.ok_or_else(invalid)?;self.previous.set(value);self.recreation.as_mut().unwrap().begin_close();self.phase=16;add(p,extra)?},
    16=>{let step=custody::finish(&mut self.flight,&mut self.recreation,body,effect,&mut work,recover)?;if self.recreation.is_none(){self.phase=17}step.progress()},
    17=>{let previous=P::design(self.previous.get().ok_or_else(invalid)?).ok_or_else(invalid)?;let view=original.get().model.read();if !effect.performed(units)?{return Err(invalid().into())}match self.old_validation.step(previous,&view,child(grant,1),units){Ok((done,p))=>{if done{self.phase=18}add(p,1)?},Err(_)=>{self.outcome=Some(RowOutcome::Invalid);self.phase=99;receipt(scalar(1))}}},
    18=>{if !effect.performed(units)?{return Err(invalid().into())}match P::design(input.get()){None=>{self.phase=19;receipt(scalar(1))},Some(next)=>{let old=P::design(self.previous.get().ok_or_else(invalid)?).ok_or_else(invalid)?;let p=self.equality.step(old,next,child(grant,1),units);if let Some(equal)=self.equality.result(){if equal{self.outcome=Some(RowOutcome::Unchanged);self.phase=99}else{self.phase=19}}add(p,1)?}}},
    19=>{self.validator=Some(Box::new(RetainedAirDesignValidation::new()));self.phase=20;receipt(birth::<RetainedAirDesignValidation<P>>())},
    20=>{let stage=self.validator.as_mut().ok_or_else(invalid)?;let step=protocol::retained_routed!(self.flight,effect,recover,2,body,max,None,work,|r|stage.advance_reply(input,original,nb,max,&mut effect.nested(child(grant,1)),r,false),stage.advance_reply(input,original,nb,max,&mut effect.nested(child(grant,1)),r,true));let p=add(step?.progress(),1)?;if let Some(result)=stage.result(){self.outcome=result;stage.begin_close();self.phase=21}p},
    21=>{let step=custody::finish(&mut self.flight,&mut self.validator,body,effect,&mut work,recover)?;if self.validator.is_none(){self.phase=if self.outcome.is_some(){99}else if P::design(input.get()).is_some(){22}else{27}}step.progress()},
    22=>{self.birth=Some(Box::new(RowBirthPreparation::new()));self.phase=23;receipt(birth::<RowBirthPreparation<P::Birth>>())},
    23=>{let stage=self.birth.as_mut().ok_or_else(invalid)?;let step=protocol::retained_routed!(self.flight,effect,recover,3,body,max,None,work,|r|stage.advance_reply(input,nb,max,&mut effect.nested(child(grant,1)),r,false),stage.advance_reply(input,nb,max,&mut effect.nested(child(grant,1)),r,true));let p=add(step?.progress(),1)?;if stage.ready(){self.phase=24}p},
    24=>{let extra=2*size_of::<Option<Created<P>>>()+1;let(row,p)=self.birth.as_mut().ok_or_else(invalid)?.take(&mut effect.nested(child(grant,extra)))?.ok_or_else(invalid)?;self.row.set(row);self.birth.as_mut().unwrap().begin_close();self.phase=25;add(p,extra)?},
    25=>{let step=custody::finish(&mut self.flight,&mut self.birth,body,effect,&mut work,recover)?;if self.birth.is_none(){self.phase=26}step.progress()},
    26=>{let extra=Self::admission_extra();let p=if self.row_admission.is_none()&&self.source.get().is_none(){self.row_admission.set(StagedSourceAdmission::owned(self.row.take().ok_or_else(invalid)?));receipt(scalar(extra))}else{let admission=self.row_admission.get_mut().ok_or_else(invalid)?;let turn=if admission.is_projecting(){admission.project_owned(effect)}else{admission.advance(self.source.slot(),effect)};work+=turn.work;let p=add(turn.result?.progress(),extra)?;if admission.terminal_is_empty(){drop(self.row_admission.take())}p};if self.source.get().is_some(){self.phase=27}p},
    27=>{let rank=self.rank.ok_or_else(invalid)?;let stage=if P::design(input.get()).is_none(){RowBranchPreparation::remove(rank)}else if self.old_id.is_some(){RowBranchPreparation::new(rank)}else{RowBranchPreparation::insert(rank)};self.publication=Some(Box::new(stage));self.phase=28;receipt(birth::<RowBranchPreparation<P>>())},
    28=>{let stage=self.publication.as_mut().ok_or_else(invalid)?;let step=if P::design(input.get()).is_none(){protocol::retained_routed!(self.flight,effect,recover,4,body,max,None,work,|r|stage.advance_remove_reply(original,nb,max,&mut effect.nested(child(grant,1)),r,false),stage.advance_remove_reply(original,nb,max,&mut effect.nested(child(grant,1)),r,true))}else{let source=self.source.get().ok_or_else(invalid)?;protocol::retained_routed!(self.flight,effect,recover,4,body,max,None,work,|r|stage.advance_reply(source.borrow(),original,nb,max,&mut effect.nested(child(grant,1)),r,false),stage.advance_reply(source.borrow(),original,nb,max,&mut effect.nested(child(grant,1)),r,true))};let p=add(step?.progress(),1)?;if stage.ready(){self.phase=29}p},
    29=>{let extra=2*size_of::<Option<crate::diff::original::EnergyModelDiff>>()+1;let(diff,p)=self.publication.as_mut().ok_or_else(invalid)?.take(&mut effect.nested(child(grant,extra)))?.ok_or_else(invalid)?;self.decision.set(diff);self.publication.as_mut().unwrap().begin_close();self.phase=30;add(p,extra)?},
    30=>{let step=custody::finish(&mut self.flight,&mut self.publication,body,effect,&mut work,recover)?;if self.publication.is_none(){self.outcome=Some(RowOutcome::Changed);self.phase=99}step.progress()},
    _=>return Err(invalid().into()),
   };
   admit_retained_clone_progress(grant,progress,"original central-air atomic change")?;work=work.max(u128::from(units)).max(u128::from(effect.performed_work().saturating_sub(base)));
   Ok(if self.phase==99{RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
  })();conclude(effect,base,result,work,|step|step.progress(),reply)
 }
}

semio_s_artifact_energy_model_native_mutations::std_cursor!([P:AtomicAirDesignPath] AtomicAirDesignPreparation<P>,[Payload<P>:RetireOwned+Send+Sync+'static],|s|s.begin_close());
impl<P:AtomicAirDesignPath> RowFieldPreparation for AtomicAirDesignPreparation<P> where Payload<P>:RetireOwned+Send+Sync+'static {
 type Input=Payload<P>;type Inverse=Option<Payload<P>>;
 fn new()->Self{Self{input:Default::default(),original:Default::default(),scan:None,loop_lookup:None,lookup:None,old_row:None,previous:Default::default(),recreation:None,validator:None,old_validation:Default::default(),equality:Default::default(),birth:None,row:Default::default(),source:Default::default(),row_admission:Default::default(),publication:None,decision:Default::default(),rank:None,old_id:None,outcome:None,body:None,phase:0,inverse:0,closing:false,flight:Default::default()}}
 fn check(&self,input:RetainedCloneRef<'_,Self::Input>,_:Option<RetainedCloneRef<'_,u32>>,original:RetainedCloneRef<'_,EnergyModelSnapshot>)->Result<(),ValueError>{input.check_binding(&self.input.0)?;original.check_binding(&self.original.0)?;Ok(())}
 fn quote(&self,input:RetainedCloneRef<'_,Self::Input>,_:Option<RetainedCloneRef<'_,u32>>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,body:usize,max:u64)->Result<Quote,ValueError>{self.quote_original(input,original,body,max)}
 fn advance_reply<'r>(&mut self,input:RetainedCloneRef<'_,Self::Input>,_:Option<RetainedCloneRef<'_,u32>>,original:RetainedCloneRef<'_,EnergyModelSnapshot>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{self.advance_original(input,original,body,max,effect,reply,recover)}
 fn ready(&self)->bool{!self.closing&&self.phase==99}
 fn outcome(&self)->Option<RowOutcome>{self.outcome}
 fn take_quote(&self)->Result<Quote,ValueError>{if !self.ready()||self.decision.is_none(){return Err(invalid())}Ok((scalar(2*size_of::<Option<crate::diff::original::EnergyModelDiff>>()+1),1))}
 fn take(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(crate::diff::original::EnergyModelDiff,RetainedCloneProgress)>,ValueError>{let(d,_)=self.take_quote()?;if effect.remaining_work_units()?<1||!retained_mutation_demand_fits(d,effect.grant()){return Ok(None)}if !effect.performed(1)?{return Err(invalid())}self.phase=100;Ok(Some((self.decision.take().ok_or_else(invalid)?,receipt(d))))}
 fn inverse_quote(&self,_:usize,_:u64)->Result<Quote,ValueError>{if self.closing||self.phase!=100||self.inverse!=0{return Err(invalid())}Ok((scalar(1),1))}
 fn prepare_inverse_reply<'r>(&mut self,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{let quote=if recover{None}else{Some(self.inverse_quote(body,max))};custody::gated(effect,reply,quote,max,|_,_|{self.inverse=1;Ok(RetainedCloneStep::Complete(receipt(scalar(1))))})}
 fn inverse_ready(&self)->bool{!self.closing&&self.inverse==1}
 fn take_inverse_quote(&self)->Result<Quote,ValueError>{if !self.inverse_ready(){return Err(invalid())}Ok((scalar(2*size_of::<Option<Payload<P>>>()+1),1))}
 fn take_inverse(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self::Inverse,RetainedCloneProgress)>,ValueError>{let(d,_)=self.take_inverse_quote()?;if effect.remaining_work_units()?<1||!retained_mutation_demand_fits(d,effect.grant()){return Ok(None)}if !effect.performed(1)?{return Err(invalid())}let value=self.previous.take();if self.old_id.is_some()&&value.is_none(){return Err(invalid())}self.inverse=2;Ok(Some((value,receipt(d))))}
}
