//! 🌧️ Retained preparation of both original weather fields and their exact inverse.
use crate::{snapshot::{original::EnergyModelSnapshot,portable_weather::PortableWeather,state::fields::RetainedSealedField},diff::original::EnergyModelDiff,row::RowOutcome,leaf::RowFieldPreparation,custody::{self,Cursor,Held,Bound},scalar::{Quote,birth,invalid,scalar,nested,child,add,receipt,bind},retained::{Done,Flight,Reply,conclude,native_child}};
use protocol::{ArtifactLink,RetainedFieldPreparation,retained_mutation_demand_fits};
use semio_framework_value::{RetirementPollExit,RetainedAllocationEffect,ValueError,shared_issuance::SealedShared,retained_clone::{RetainedCloneRef,RetainedCloneProgress,RetainedCloneStep,admit_retained_clone_progress}};
use std::mem::size_of;
use crate::root::equality::RootLinkEquality;

type Link = Option<ArtifactLink>;
type Capture = Option<PortableWeather>;

/// 🌦️ The authored payload exposes the two independently optional retained fields.
pub trait PortableWeatherPath<L:Send+Sync+'static>:Send+Sync+'static{
 const FIELD_WORK:u64;
 fn link(input:RetainedCloneRef<'_,L>)->RetainedCloneRef<'_,Link>;
 fn capture(input:RetainedCloneRef<'_,L>)->RetainedCloneRef<'_,Capture>;
}

/// 🧳️ New and previous weather authorities retain separate funded custody until publication.
pub struct PortableWeatherPreparation<S:PortableWeatherPath<L>,L:Send+Sync+'static>{
 authored:Bound,original:Bound,new_link:RetainedSealedField<Link>,new_capture:RetainedSealedField<Capture>,
 prior_link:Option<Box<RetainedFieldPreparation<Link>>>,prior_capture:Option<Box<RetainedFieldPreparation<Capture>>>,
 sealed_link:Held<SealedShared<Link>>,sealed_capture:Held<SealedShared<Capture>>,inverse_link:Held<Link>,inverse_capture:Held<Capture>,decision:Held<EnergyModelDiff>,
 link_equal:RootLinkEquality,capture_equal:RootLinkEquality,left_chunk:usize,right_chunk:usize,left_offset:usize,right_offset:usize,compared:usize,
 phase:u8,outcome:Option<RowOutcome>,closing:bool,body:Option<usize>,flight:Flight,marker:std::marker::PhantomData<fn()->(S,L)>,
}

impl<S:PortableWeatherPath<L>,L:Send+Sync+'static> PortableWeatherPreparation<S,L>{
 fn verify(&self,p:RetainedCloneRef<'_,L>,o:RetainedCloneRef<'_,EnergyModelSnapshot>)->Result<(),ValueError>{p.check_binding(&self.authored.0)?;o.check_binding(&self.original.0)?;Ok(())}
 fn link(o:RetainedCloneRef<'_,EnergyModelSnapshot>)->RetainedCloneRef<'_,Link>{o.project(0,|s|s.weather_link.get())}
 fn capture(o:RetainedCloneRef<'_,EnergyModelSnapshot>)->RetainedCloneRef<'_,Capture>{o.project(1,|s|s.portable_weather.get())}
 fn begin_close(&mut self){self.closing=true;self.mark_close();}
 fn overhead(&self)->Result<u64,ValueError>{match self.phase{3|5=>S::FIELD_WORK.checked_mul(4).and_then(|n|n.checked_add(1)).ok_or_else(invalid),8|11=>Ok(13),14|15=>{let equal=if self.phase==14{&self.link_equal}else{&self.capture_equal};S::FIELD_WORK.checked_add(5).and_then(|n|n.checked_mul(4)).and_then(|n|equal.selection_work().checked_mul(8).and_then(|v|n.checked_add(v))).and_then(|n|n.checked_add(equal.owner_quote_work())).and_then(|n|n.checked_add(1)).ok_or_else(invalid)},_=>Ok(1)}}
 fn budget(&self,max:u64)->Result<u64,ValueError>{Ok(max.saturating_sub(self.overhead()?))}
 fn child_work(&self,child:u64,max:u64)->Result<u64,ValueError>{if child==0{return Ok(max.saturating_add(1))}self.overhead()?.checked_add(child).ok_or_else(invalid)}
 fn compare_capture(&mut self,p:RetainedCloneRef<'_,L>,o:RetainedCloneRef<'_,EnergyModelSnapshot>){let a=S::capture(p);let b=Self::capture(o);match(a.get(),b.get()){(None,None)=>{self.outcome=Some(RowOutcome::Unchanged);self.phase=99},(Some(_),Some(_))=>self.phase=15,_=>self.phase=3}}
 fn chunks<'a>(&self,p:RetainedCloneRef<'a,L>,o:RetainedCloneRef<'a,EnergyModelSnapshot>)->Result<(&'a str,&'a str,u64),ValueError>{
  let a=S::capture(p).get().as_ref().ok_or_else(invalid)?;let b=Self::capture(o).get().as_ref().ok_or_else(invalid)?;
  let left=a.source.retained_chunks();let right=b.source.retained_chunks();
  let lw=left.get_source_work_demand(self.left_chunk).map_err(|_|invalid())?;let rw=right.get_source_work_demand(self.right_chunk).map_err(|_|invalid())?;
  let l=left.get_source_step(self.left_chunk,lw).result.map_err(|_|invalid())?.ok_or_else(invalid)?;
  let r=right.get_source_step(self.right_chunk,rw).result.map_err(|_|invalid())?.ok_or_else(invalid)?;
  let work=lw.checked_add(rw).and_then(|v|v.checked_mul(4)).and_then(|v|v.checked_add(32)).ok_or_else(invalid)?;Ok((l,r,work))
 }
 fn chunk_quote(&self,p:RetainedCloneRef<'_,L>,o:RetainedCloneRef<'_,EnergyModelSnapshot>,body:usize,max:u64)->Result<Quote,ValueError>{
  let(l,r,fixed)=self.chunks(p,o)?;let n=l.len().saturating_sub(self.left_offset).min(r.len().saturating_sub(self.right_offset));
  if body<128||max<fixed{return Ok((scalar(1),max.saturating_add(1)))}
  let n=n.min((body-128)/2).min(max.saturating_sub(fixed) as usize);if n==0&&self.left_offset<l.len()&&self.right_offset<r.len(){return Ok((scalar(1),max.saturating_add(1)))}
  Ok((scalar(128+2*n),fixed.checked_add(n as u64).ok_or_else(invalid)?))
 }
 semio_s_artifact_energy_model_native_mutations::custody_impl!(new_link,new_capture,prior_link,prior_capture,sealed_link,sealed_capture,inverse_link,inverse_capture,decision,original,authored);
 fn quote(&self,p:RetainedCloneRef<'_,L>,o:RetainedCloneRef<'_,EnergyModelSnapshot>,body:usize,max:u64)->Result<Quote,ValueError>{
  if self.closing||self.phase>=99||self.body.is_some_and(|b|b!=body)||!self.flight.idle(){return Err(invalid())}self.verify(p,o)?;let nb=body.saturating_sub(1);let budget=self.budget(max)?;
  match self.phase{
   0=>Ok((nested(scalar(p.binding_copy_bytes()),1+size_of::<usize>())?,p.binding_work_demand(&self.authored.0)?)),
   1=>Ok((nested(scalar(o.binding_copy_bytes()),1)?,o.binding_work_demand(&self.original.0)?)),
   2=>Ok((scalar(2*size_of::<usize>()+1),64)),
   3=>{let v=S::link(p);Ok((nested(self.new_link.demand(v,nb,budget)?,1)?,self.child_work(self.new_link.advance_work_demand(v,nb,budget)?,max)?))},
   4=>Ok((nested(self.new_link.take_demand()?,2*size_of::<Option<SealedShared<Link>>>()+1)?,1)),
   5=>{let v=S::capture(p);Ok((nested(self.new_capture.demand(v,nb,budget)?,1)?,self.child_work(self.new_capture.advance_work_demand(v,nb,budget)?,max)?))},
   6=>Ok((nested(self.new_capture.take_demand()?,2*size_of::<Option<SealedShared<Capture>>>()+1)?,1)),
   7=>Ok((birth::<RetainedFieldPreparation<Link>>(),1)),
   8=>{let s=self.prior_link.as_ref().ok_or_else(invalid)?;let v=Self::link(o);Ok((nested(s.demand(v,nb,budget)?,1)?,self.child_work(s.advance_work_demand(v,nb,budget)?,max)?))},
   9=>Ok((nested(self.prior_link.as_ref().ok_or_else(invalid)?.exchange_demand()?,2*size_of::<Option<Link>>()+1)?,1)),
   10=>Ok((birth::<RetainedFieldPreparation<Capture>>(),1)),
   11=>{let s=self.prior_capture.as_ref().ok_or_else(invalid)?;let v=Self::capture(o);Ok((nested(s.demand(v,nb,budget)?,1)?,self.child_work(s.advance_work_demand(v,nb,budget)?,max)?))},
   12=>Ok((nested(self.prior_capture.as_ref().ok_or_else(invalid)?.exchange_demand()?,2*size_of::<Option<Capture>>()+1)?,1)),
   13=>Ok((scalar(2*size_of::<EnergyModelDiff>()+2*size_of::<Option<SealedShared<Link>>>()+2*size_of::<Option<SealedShared<Capture>>>()+1),14)),
   14=>{let l=S::link(p);let r=Self::link(o);let l=l.get().as_ref().ok_or_else(invalid)?;let r=r.get().as_ref().ok_or_else(invalid)?;Ok((nested(self.link_equal.demand(l,r,nb,budget)?,1)?,self.child_work(self.link_equal.work_demand(l,r,nb,budget)?,max)?))},
   15=>{let l=S::capture(p);let r=Self::capture(o);let l=&l.get().as_ref().ok_or_else(invalid)?.link;let r=&r.get().as_ref().ok_or_else(invalid)?.link;Ok((nested(self.capture_equal.demand(l,r,nb,budget)?,1)?,self.child_work(self.capture_equal.work_demand(l,r,nb,budget)?,max)?))},
   16=>self.chunk_quote(p,o,body,max),
   _=>Err(invalid()),
  }
 }
 fn advance_reply<'r>(&mut self,p:RetainedCloneRef<'_,L>,o:RetainedCloneRef<'_,EnergyModelSnapshot>,body:usize,max:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{
  let g=effect.grant();let base=effect.performed_work();let mut work:u128=0;
  let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
   let mut units=0;if !recover{if !self.flight.idle(){return Err(invalid().into())}let(d,u)=self.quote(p,o,body,max)?;if u>max||effect.remaining_work_units()?<u||!retained_mutation_demand_fits(d,g){return Ok(RetainedCloneStep::Progress(Default::default()))}units=u;}
   self.body=Some(body);let nb=body.saturating_sub(1);let budget=self.budget(max)?;let progress=match self.phase{
    0=>{let extra=1+size_of::<usize>();let v=add(bind(p,&mut self.authored,&mut effect.nested(child(g,extra)),&mut work)?,extra)?;self.phase=1;v},
    1=>{let v=add(bind(o,&mut self.original,&mut effect.nested(child(g,1)),&mut work)?,1)?;self.phase=2;v},
    2=>{let link=S::link(p);let capture=S::capture(p);let old=Self::link(o);let old_capture=Self::capture(o);let valid=link.get().as_ref().is_none_or(super::root::valid_link)&&capture.get().as_ref().is_none_or(PortableWeather::is_capture_eligible)&&old.get().as_ref().is_none_or(super::root::valid_link)&&old_capture.get().as_ref().is_none_or(PortableWeather::is_capture_eligible);if !valid{self.outcome=Some(RowOutcome::Invalid);self.phase=99}else{match(link.get(),old.get()){(None,None)=>self.compare_capture(p,o),(Some(_),Some(_))=>self.phase=14,_=>self.phase=3}}receipt(scalar(1))},
    3=>{let v=S::link(p);let step=protocol::retained_routed!(self.flight,effect,recover,1,body,max,None,work,|r|self.new_link.advance_reply(v,nb,budget,&mut effect.nested(child(g,1)),r,false),self.new_link.advance_reply(v,nb,budget,&mut effect.nested(child(g,1)),r,true));let v=add(step?.progress(),1)?;if self.new_link.ready(){self.phase=4}v},
    4=>{let extra=2*size_of::<Option<SealedShared<Link>>>()+1;let(v,q)=self.new_link.take(&mut effect.nested(child(g,extra)))?.ok_or_else(invalid)?;self.sealed_link.set(v);self.phase=5;add(q,extra)?},
    5=>{let v=S::capture(p);let step=protocol::retained_routed!(self.flight,effect,recover,2,body,max,None,work,|r|self.new_capture.advance_reply(v,nb,budget,&mut effect.nested(child(g,1)),r,false),self.new_capture.advance_reply(v,nb,budget,&mut effect.nested(child(g,1)),r,true));let v=add(step?.progress(),1)?;if self.new_capture.ready(){self.phase=6}v},
    6=>{let extra=2*size_of::<Option<SealedShared<Capture>>>()+1;let(v,q)=self.new_capture.take(&mut effect.nested(child(g,extra)))?.ok_or_else(invalid)?;self.sealed_capture.set(v);self.phase=7;add(q,extra)?},
    7=>{self.prior_link=Some(Box::default());self.phase=8;receipt(birth::<RetainedFieldPreparation<Link>>())},
    8=>{let v=Self::link(o);let stage=self.prior_link.as_mut().ok_or_else(invalid)?;let step=protocol::retained_routed!(self.flight,effect,recover,3,body,max,None,work,|r|stage.advance_into(v,nb,budget,&mut effect.nested(child(g,1)),r),stage.recover_advance_into(v,nb,budget,&mut effect.nested(child(g,1)),r));let q=add(step?.progress(),1)?;if stage.value().is_some(){self.phase=9}q},
    9=>{let extra=2*size_of::<Option<Link>>()+1;let Self{prior_link,inverse_link,..}=self;let stage=prior_link.as_deref_mut().ok_or_else(invalid)?;let step=native_child(effect,&mut work,|e,r|stage.take_into(inverse_link.slot(),&mut e.nested(child(g,extra)),r))??;self.phase=10;add(step.progress(),extra)?},
    10=>{self.prior_capture=Some(Box::default());self.phase=11;receipt(birth::<RetainedFieldPreparation<Capture>>())},
    11=>{let v=Self::capture(o);let stage=self.prior_capture.as_mut().ok_or_else(invalid)?;let step=protocol::retained_routed!(self.flight,effect,recover,4,body,max,None,work,|r|stage.advance_into(v,nb,budget,&mut effect.nested(child(g,1)),r),stage.recover_advance_into(v,nb,budget,&mut effect.nested(child(g,1)),r));let q=add(step?.progress(),1)?;if stage.value().is_some(){self.phase=12}q},
    12=>{let extra=2*size_of::<Option<Capture>>()+1;let Self{prior_capture,inverse_capture,..}=self;let stage=prior_capture.as_deref_mut().ok_or_else(invalid)?;let step=native_child(effect,&mut work,|e,r|stage.take_into(inverse_capture.slot(),&mut e.nested(child(g,extra)),r))??;self.phase=13;add(step.progress(),extra)?},
    13=>{let mut diff=EnergyModelDiff::default();diff.weather_link=Some(self.sealed_link.take().ok_or_else(invalid)?);diff.portable_weather=Some(self.sealed_capture.take().ok_or_else(invalid)?);self.decision.set(diff);self.outcome=Some(RowOutcome::Changed);self.phase=99;receipt(scalar(1))},
    14=>{let l=S::link(p);let r=Self::link(o);let l=l.get().as_ref().ok_or_else(invalid)?;let r=r.get().as_ref().ok_or_else(invalid)?;let step=self.link_equal.advance(l,r,nb,budget,effect,&mut work)?;let q=add(step.progress(),1)?;if let Some(equal)=self.link_equal.result(){if equal{self.compare_capture(p,o)}else{self.phase=3}}q},
    15=>{let l=S::capture(p);let r=Self::capture(o);let l=l.get().as_ref().ok_or_else(invalid)?;let r=r.get().as_ref().ok_or_else(invalid)?;let step=self.capture_equal.advance(&l.link,&r.link,nb,budget,effect,&mut work)?;let q=add(step.progress(),1)?;if let Some(equal)=self.capture_equal.result(){if !equal||l.source.len()!=r.source.len(){self.phase=3}else if l.source.is_empty(){self.outcome=Some(RowOutcome::Unchanged);self.phase=99}else{self.phase=16}}q},
    16=>{let(l,r,fixed)=self.chunks(p,o)?;let n=l.len().saturating_sub(self.left_offset).min(r.len().saturating_sub(self.right_offset)).min((body-128)/2).min(max.saturating_sub(fixed) as usize);let equal=l.as_bytes()[self.left_offset..self.left_offset+n]==r.as_bytes()[self.right_offset..self.right_offset+n];self.left_offset+=n;self.right_offset+=n;self.compared+=n;if !equal{self.phase=3}else{if self.left_offset==l.len(){self.left_chunk+=1;self.left_offset=0}if self.right_offset==r.len(){self.right_chunk+=1;self.right_offset=0}let a=S::capture(p);let a=a.get().as_ref().ok_or_else(invalid)?;if self.compared==a.source.len(){self.outcome=Some(RowOutcome::Unchanged);self.phase=99}}receipt(scalar(128+2*n))},
    _=>return Err(invalid().into()),
   };
   admit_retained_clone_progress(g,progress,"original Energy portable weather mutation")?;work=work.max(u128::from(units)).max(u128::from(effect.performed_work().saturating_sub(base)));
   Ok(if self.phase==99{RetainedCloneStep::Complete(progress)}else{RetainedCloneStep::Progress(progress)})
  })();conclude(effect,base,result,work,|step|step.progress(),reply)
 }
}
semio_s_artifact_energy_model_native_mutations::std_cursor!([S:PortableWeatherPath<L>,L:Send+Sync+'static] PortableWeatherPreparation<S,L>,[],|s|s.begin_close());

impl<S:PortableWeatherPath<L>,L:Send+Sync+'static> RowFieldPreparation for PortableWeatherPreparation<S,L>{
 type Input=L;type Inverse=(Link,Capture);
 fn new()->Self{Self{authored:Default::default(),original:Default::default(),new_link:Default::default(),new_capture:Default::default(),prior_link:None,prior_capture:None,sealed_link:Default::default(),sealed_capture:Default::default(),inverse_link:Default::default(),inverse_capture:Default::default(),decision:Default::default(),link_equal:RootLinkEquality::new(),capture_equal:RootLinkEquality::new(),left_chunk:0,right_chunk:0,left_offset:0,right_offset:0,compared:0,phase:0,outcome:None,closing:false,body:None,flight:Default::default(),marker:Default::default()}}
 fn check(&self,p:RetainedCloneRef<'_,L>,key:Option<RetainedCloneRef<'_,u32>>,o:RetainedCloneRef<'_,EnergyModelSnapshot>)->Result<(),ValueError>{if key.is_some(){return Err(invalid())}self.verify(p,o)}
 fn quote(&self,p:RetainedCloneRef<'_,L>,_:Option<RetainedCloneRef<'_,u32>>,o:RetainedCloneRef<'_,EnergyModelSnapshot>,b:usize,m:u64)->Result<Quote,ValueError>{Self::quote(self,p,o,b,m)}
 fn advance_reply<'r>(&mut self,p:RetainedCloneRef<'_,L>,_:Option<RetainedCloneRef<'_,u32>>,o:RetainedCloneRef<'_,EnergyModelSnapshot>,b:usize,m:u64,e:&mut RetainedAllocationEffect<'_>,r:Reply<'r>,recover:bool)->Result<Done<'r>,ValueError>{Self::advance_reply(self,p,o,b,m,e,r,recover)}
 fn ready(&self)->bool{!self.closing&&self.phase==99}fn outcome(&self)->Option<RowOutcome>{self.outcome}
 fn take_quote(&self)->Result<Quote,ValueError>{if !self.ready()||self.decision.is_none(){return Err(invalid())}Ok((scalar(2*size_of::<Option<EnergyModelDiff>>()+1),1))}
 fn take(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(EnergyModelDiff,RetainedCloneProgress)>,ValueError>{let(d,_)=self.take_quote()?;if effect.remaining_work_units()?<1||!retained_mutation_demand_fits(d,effect.grant()){return Ok(None)}if !effect.performed(1)?{return Err(invalid())}self.phase=100;Ok(Some((self.decision.take().ok_or_else(invalid)?,receipt(d))))}
 fn inverse_quote(&self,_:usize,_:u64)->Result<Quote,ValueError>{if !self.inverse_ready(){return Err(invalid())}Ok((scalar(1),1))}
 fn inverse_ready(&self)->bool{!self.closing&&self.phase==100&&self.inverse_link.is_some()&&self.inverse_capture.is_some()}
 fn take_inverse_quote(&self)->Result<Quote,ValueError>{if !self.inverse_ready(){return Err(invalid())}Ok((scalar(2*size_of::<Option<Link>>()+2*size_of::<Option<Capture>>()+1),1))}
 fn take_inverse(&mut self,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<(Self::Inverse,RetainedCloneProgress)>,ValueError>{let(d,_)=self.take_inverse_quote()?;if !retained_mutation_demand_fits(d,effect.grant()){return Ok(None)}self.phase=101;Ok(Some(((self.inverse_link.take().ok_or_else(invalid)?,self.inverse_capture.take().ok_or_else(invalid)?),receipt(d))))}
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
