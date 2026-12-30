//! 🌬️ Incrementally finds a loop's existing design and rejects conflicting authored identities.
use super::*;
use crate::snapshot::state::StateAirSystemDesign;
use semio_framework_value_persistent::list::persistent::PersistentListRead;
pub use crate::model::AirSystemDesign as NativeAirSystemDesign;

#[path="../../../🎛️air-system-design/🛠️configure/✅️native-validation/🦀️.rs"]
pub mod validation;

/// 🧭️ The original payload supplies only fixed-size identity and insertion fields.
pub trait AirDesignScanPath:Send+Sync+'static {
 type Payload:Send+Sync+'static;
 fn air_loop_id(payload:&Self::Payload)->u32;
 fn design_id(payload:&Self::Payload)->Option<u32>;
 fn index(payload:&Self::Payload)->Option<usize>;
}

/// 📍️ The matching row rank and insertion rank, or a duplicate or invalid rank.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum AirDesignScanResult { Found(usize,u32), Insert(usize), DuplicateLoop, DuplicateId, InvalidRank }

/// 🔎️ One persistent page cursor observes each genuine row at most once.
pub struct AirDesignScan<P:AirDesignScanPath> {
 reader:PersistentListRead<StateAirSystemDesign>,old_id_reader:PersistentListRead<StateAirSystemDesign>,input:Bound,rank:Option<usize>,old_id:u32,duplicate_id:bool,checking_old_id:bool,result:Option<AirDesignScanResult>,closing:bool,flight:Flight,marker:std::marker::PhantomData<fn()->P>,
}
impl<P:AirDesignScanPath> AirDesignScan<P> {
 pub fn new()->Self{Self{reader:PersistentListRead::new(),old_id_reader:PersistentListRead::new(),input:Default::default(),rank:None,old_id:0,duplicate_id:false,checking_old_id:false,result:None,closing:false,flight:Flight::default(),marker:Default::default()}}
 pub fn result(&self)->Option<AirDesignScanResult>{self.result}
 fn fixed()->usize{2*size_of::<Option<usize>>()+2*size_of::<Option<AirDesignScanResult>>()+2*size_of::<u32>()+2}
 pub fn quote(&self,rows:RetainedCloneRef<'_,PersistentList<StateAirSystemDesign>>,payload:RetainedCloneRef<'_,P::Payload>)->Result<Quote,ValueError>{
  if self.closing||self.result.is_some()||!self.flight.idle(){return Err(invalid())}payload.check_binding(&self.input.0)?;
  if self.input.0.is_none(){return Ok((nested(scalar(payload.binding_copy_bytes()),1)?,payload.binding_work_demand(&self.input.0)?))}
  let reader=if self.checking_old_id{&self.old_id_reader}else{&self.reader};
  Ok((nested(reader.demand(rows)?,Self::fixed())?,reader.advance_work_demand(rows)?))
 }
 pub fn advance(&mut self,rows:RetainedCloneRef<'_,PersistentList<StateAirSystemDesign>>,payload:RetainedCloneRef<'_,P::Payload>,effect:&mut RetainedAllocationEffect<'_>,work:&mut u128)->Result<RetainedCloneStep,ValueError>{
  let(d,u)=self.quote(rows,payload)?;if effect.remaining_work_units()?<u||!retained_mutation_demand_fits(d,effect.grant()){return Ok(RetainedCloneStep::Progress(Default::default()))}
  if self.input.0.is_none(){let progress=bind(payload,&mut self.input,effect,work)?;return Ok(RetainedCloneStep::Progress(add(progress,1)?))}
  let mut observed=None;let reader=if self.checking_old_id{&mut self.old_id_reader}else{&mut self.reader};let step=native_child(effect,work,|e,r|reader.advance_into(rows,&mut observed,e,r))??;let progress=add(step.progress(),Self::fixed())?;
  if let Some((rank,row))=observed{let row=row.get();if self.checking_old_id{if Some(rank)!=self.rank&&row.id.0==self.old_id{self.result=Some(AirDesignScanResult::DuplicateId)}}else{let target=P::air_loop_id(payload.get());if row.air_loop_id.0==target{self.old_id=row.id.0;if self.rank.replace(rank).is_some(){self.result=Some(AirDesignScanResult::DuplicateLoop)}}else if P::design_id(payload.get())==Some(row.id.0){self.duplicate_id=true}}}
  else if matches!(step,RetainedCloneStep::Complete(_)){if self.duplicate_id{self.result=Some(AirDesignScanResult::DuplicateId)}else if self.checking_old_id{self.result=Some(AirDesignScanResult::Found(self.rank.ok_or_else(invalid)?,self.old_id))}else if self.rank.is_some(){self.checking_old_id=true}else{let rank=P::index(payload.get()).unwrap_or(rows.get().len());self.result=Some(if rank>rows.get().len(){AirDesignScanResult::InvalidRank}else{AirDesignScanResult::Insert(rank)})}}
  Ok(if self.result.is_some(){RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
 }
 pub fn begin_close(&mut self){self.closing=true;self.mark_close();}
 custody_impl!(old_id_reader,reader,input);
}
impl<P:AirDesignScanPath> Default for AirDesignScan<P>{fn default()->Self{Self::new()}}
crate::custody::std_cursor!([P:AirDesignScanPath] AirDesignScan<P>,[],|s|s.begin_close());
