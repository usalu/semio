//! 🩹️ Typed sparse inversion and field-header ownership exchange never clone untouched rows.
use super::super::ApplyCapability;
#[path="🚚️apply/🦀️.rs"] mod apply;
pub use apply::RetainedRowPatchApply;
#[path="🪆️nest/🦀️.rs"] mod nest;
pub use nest::{NoNest,RetainedNestScan,RetainedPatchNest};
use semio_framework_value::{RetainedAllocationEffect,RetirementDemand,ValueError,retained_clone::{RetainedCloneRef,RetainedCloneGrant,RetainedCloneProgress}};

/// 🧭️ Authored fields copy the immutable event; inverse fields copy the corresponding original row.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RetainedPatchSource{Authored,Inverse}

/// 🧬️ Each sparse patch declares its original inverse fields and validated owned field exchange.
pub trait RetainedRowPatch<R>:Default+RetainedPatchEmpty+semio_framework_value::retirement::RetireOwned+Send+'static{
 type Fields:RetainedRowPatchFields<R,Self>;
 type Nest:RetainedPatchNest<R,Self>;
 const FIELD_COUNT:usize;
 fn exchange_demand(&self,index:usize)->Result<RetirementDemand,ValueError>;
 fn exchange_field(&mut self,row:&mut R,index:usize,capability:ApplyCapability,grant:RetainedCloneGrant)->Result<RetainedCloneProgress,ValueError>;
}
/// 🌱️ The defining patch owner accounts for constructing every original empty field.
pub trait RetainedPatchEmpty:Sized{fn empty_patch_work_demand()->u64;fn empty_patch()->(Self,u64);}
/// 🌱️ Declares an empty patch whose complete fields are all absent options.
#[macro_export]
macro_rules! retained_empty_option_patch{
 ($patch:path {$($field:ident),* $(,)?})=>{
  impl $crate::retained::patch::RetainedPatchEmpty for $patch{
   fn empty_patch_work_demand()->u64{[$(stringify!($field)),*].len() as u64}
   fn empty_patch()->(Self,u64){(Self{$($field: ::core::option::Option::None),*},Self::empty_patch_work_demand())}
  }
 };
}

/// 🪡️ Inverse preparation retains genuine original row/patch sources until typed closure.
pub trait RetainedRowPatchFields<R,P:RetainedRowPatch<R>>:Send+'static{
 fn new_work_demand()->Result<u64,ValueError>;
 fn new(source:RetainedPatchSource)->(Self,u64) where Self:Sized;
 fn demand(&self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>;
 fn advance_work_demand(&self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,body:usize,maximum_work_units:u64)->Result<u64,ValueError>;
 fn advance_reply<'r>(&mut self,patch:RetainedCloneRef<'_,P>,row:RetainedCloneRef<'_,R>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:super::Reply<'r>,recover:bool)->Result<super::Done<'r>,ValueError>;
 fn take(&mut self,grant:RetainedCloneGrant)->Result<(Option<P>,RetainedCloneProgress),ValueError>;
 fn begin_close(&mut self);
 fn close_started(&self)->bool;
 fn begin_close_demand(&self)->RetirementDemand;
 fn begin_close_work_demand(&self)->u64;
 fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->semio_framework_value::RetainedWorkOutcome<RetainedCloneProgress,ValueError>;
 fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>;
 fn close_work_demand(&self,body:usize)->Result<u64,ValueError>;
 fn requires_original_birth(&self)->bool{false}
  fn requires_original_control(&self)->bool{false}
  fn close_original_birth_step(&mut self,_:&mut semio_framework_value::OriginalRetirementCloseLoan<'_>,_:RetainedCloneGrant)->semio_framework_value::OriginalRetirementPoll{semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome{result:Err(ValueError::invariant("sparse fields have no original Birth").into()),work:0})}
  fn close_reply<'r>(&mut self,original:Option<&mut semio_framework_value::OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:super::Reply<'r>,recover:bool)->Result<super::Done<'r>,ValueError>;
 fn terminal_is_empty(&self)->bool;
}

/// 🏗️ Declares retained setters beside each technology's sparse row schema without semantic cold adapters.
#[macro_export]
macro_rules! retained_row_patch{
 ($vis:vis $owner:ident for $patch:ty => $row:ty {$($field:ident:$field_ty:ty),+$(,)?})=>{
  $crate::retained_row_patch!(@impl $vis $owner for $patch => $row {$($field:$field_ty),+} [$crate::retained::patch::NoNest] []);
 };
 ($vis:vis $owner:ident for $patch:ty => $row:ty {$($field:ident:$field_ty:ty),+$(,)?} nested{$nested:ident:$delta:ty=>$inner:ty,$store:ty$(,)?})=>{
  $crate::retained_row_patch!(@impl $vis $owner for $patch => $row {$($field:$field_ty),+} [$crate::retained::list_editor::ListNest<$row,$patch,$owner::Nested>] [
   pub struct Nested;
   impl $crate::retained::list_editor::RetainedNestedList<$row,$patch> for Nested{
    type Row=$inner;type Store=$store;type Delta=$delta;
    fn delta(patch:&$patch)->Option<&Self::Delta>{patch.$nested.as_ref()}
    fn rows(row:&$row)->&Self::Store{&row.$nested}
    fn rows_mut(row:&mut $row)->&mut Self::Store{&mut row.$nested}
   }
  ]);
 };
 (@impl $vis:vis $owner:ident for $patch:ty => $row:ty {$($field:ident:$field_ty:ty),+} [$nest:ty] [$($extra:tt)*])=>{
  $vis mod $owner{
   use super::*;
   $($extra)*
   use $crate::retained::{RetainedFieldPreparation,retained_mutation_demand_fits};
    use $crate::retained::patch::{RetainedRowPatch,RetainedRowPatchFields,RetainedPatchSource,RetainedPatchEmpty};
   use $crate::value::{RetainedAllocationEffect,RetirementDemand,RetirementPollExit,ValueError,ValueRefusalKind,retained_clone::{RetainedCloneRef,RetainedCloneBinding,RetainedCloneClose,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep}};
   use $crate::retained::{settle,settle_exit};
   /// 🧳️ Original sparse inverse fields and source aliases remain typed until complete settlement.
   pub struct Fields{
    $($field:Option<Box<RetainedFieldPreparation<$field_ty>>>,)+
    patch_source:RetainedPatchSource,result:std::mem::ManuallyDrop<Option<$patch>>,retirement:RetainedCloneClose,flight:$crate::retained::Flight,phase:usize,payload:Option<RetainedCloneBinding>,row:Option<RetainedCloneBinding>,closing:bool,
   }
   impl RetainedRowPatchFields<$row,$patch> for Fields{
    fn new_work_demand()->Result<u64,ValueError>{<$patch as RetainedPatchEmpty>::empty_patch_work_demand().checked_add(<$patch as RetainedRowPatch<$row>>::FIELD_COUNT as u64+1).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"sparse owner birth work overflow"))}
    fn new(source:RetainedPatchSource)->(Self,u64){let(result,work)=<$patch as RetainedPatchEmpty>::empty_patch();(Self{patch_source:source,$($field:None,)+result:std::mem::ManuallyDrop::new(Some(result)),retirement:Default::default(),flight:Default::default(),phase:0,payload:None,row:None,closing:false},work+<$patch as RetainedRowPatch<$row>>::FIELD_COUNT as u64+1)}
    fn demand(&self,patch:RetainedCloneRef<'_,$patch>,row:RetainedCloneRef<'_,$row>,body:usize,maximum_work_units:u64)->Result<RetirementDemand,ValueError>{
     if self.closing{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"sparse inverse already closing"));}
     if maximum_work_units==0{return Ok(Default::default())}
     if self.payload.is_none(){return Ok(RetirementDemand{copy_bytes:patch.binding_copy_bytes(),depth:1,..Default::default()});}
     if self.row.is_none(){return Ok(RetirementDemand{copy_bytes:row.binding_copy_bytes(),depth:1,..Default::default()});}
     let mut index=0;
     $(if self.phase==index{
      if patch.get().$field.is_none(){return Ok(RetirementDemand{copy_bytes:std::mem::size_of::<usize>(),depth:1,..Default::default()});}
      let Some(field)=self.$field.as_ref()else{return Ok(RetirementDemand{copy_bytes:2*std::mem::size_of::<RetainedFieldPreparation<$field_ty>>()+2*std::mem::size_of::<Option<Box<RetainedFieldPreparation<$field_ty>>>>(),capacity_bytes:std::mem::size_of::<RetainedFieldPreparation<$field_ty>>(),depth:1,..Default::default()});};
      if field.value().is_some(){let mut demand=field.exchange_demand()?;demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<$field_ty>>()).ok_or_else(||ValueError::literal(ValueRefusalKind::WorkLimit,"sparse inverse header extent overflow"))?;return Ok(demand);}
       let source=if self.patch_source==RetainedPatchSource::Authored{patch.project(index,|patch|patch.$field.as_ref().expect("authored schema field"))}else{row.project(index,|row|&row.$field)};return field.demand(source,body,maximum_work_units);
     }index+=1;)+
     let _=index;Ok(RetirementDemand{copy_bytes:std::mem::size_of::<$patch>()*2,depth:1,..Default::default()})
    }
    fn advance_work_demand(&self,patch:RetainedCloneRef<'_,$patch>,row:RetainedCloneRef<'_,$row>,body:usize,maximum_work_units:u64)->Result<u64,ValueError>{
     self.demand(patch,row,body,maximum_work_units)?;
     if maximum_work_units==0{return Ok(0)}
     let binding_work=if self.payload.is_none(){Some(patch.binding_work_demand(&self.payload)?)}else if self.row.is_none(){Some(row.binding_work_demand(&self.row)?)}else{None};
     if let Some(work)=binding_work{return Ok(if work<=maximum_work_units{work}else{0})}
     let mut index=0;$(if self.phase==index{if patch.get().$field.is_none(){return Ok(1)}let Some(field)=self.$field.as_ref()else{let work=u64::try_from(std::mem::size_of::<RetainedFieldPreparation<$field_ty>>()).map_err(|_|ValueError::invariant("sparse field birth work overflow"))?.checked_add(RetainedFieldPreparation::<$field_ty>::embedded_birth_work()?).and_then(|n|n.checked_add(1)).ok_or_else(||ValueError::invariant("sparse field birth work overflow"))?;return Ok(if work<=maximum_work_units{work}else{0})};if field.value().is_some(){return Ok(1)}let source=if self.patch_source==RetainedPatchSource::Authored{patch.project(index,|patch|patch.$field.as_ref().expect("authored schema field"))}else{row.project(index,|row|&row.$field)};return field.advance_work_demand(source,body,maximum_work_units)}index+=1;)+let _=index;Ok(1)
    }
    fn advance_reply<'r>(&mut self,patch:RetainedCloneRef<'_,$patch>,row:RetainedCloneRef<'_,$row>,body:usize,maximum_work_units:u64,effect:&mut RetainedAllocationEffect<'_>,reply:$crate::retained::Reply<'r>,recover:bool)->Result<$crate::retained::Done<'r>,ValueError>{let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
     let demand=if recover{
      if self.closing||self.phase>=<$patch as RetainedRowPatch<$row>>::FIELD_COUNT||self.flight.route().map(usize::from)!=Some(self.phase+1)||!patch.check_binding(&self.payload)?||!row.check_binding(&self.row)?{
       return Err(ValueError::invariant("sparse inverse recovery has no matching field action").into())
      }
      RetirementDemand::default()
     }else{
      if !self.flight.idle(){return Err(ValueError::invariant("sparse inverse requires recovery").into())}
      let selected=self.advance_work_demand(patch,row,body,maximum_work_units)?;
      if selected==0||effect.remaining_work_units()?<selected{return Ok(RetainedCloneStep::Progress(Default::default()))}
      let demand=self.demand(patch,row,body,maximum_work_units)?;
      if !retained_mutation_demand_fits(demand,grant){return Ok(RetainedCloneStep::Progress(Default::default()))}
      demand
     };
     if !recover{let turn=patch.bind(&mut self.payload,effect);work+=turn.work;if let Some(progress)=turn.result?{return Ok(RetainedCloneStep::Progress(progress));}
     let turn=row.bind(&mut self.row,effect);work+=turn.work;if let Some(progress)=turn.result?{return Ok(RetainedCloneStep::Progress(progress));}}
     let mut index=0;
     $(if self.phase==index{
      if !recover&&patch.get().$field.is_none(){work+=1;self.phase+=1;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}));}
      if !recover&&self.$field.is_none(){if effect.actual().is_some(){return Err(ValueError::invariant("sparse field allocation marker occupied").into())}let selected=self.advance_work_demand(patch,row,body,maximum_work_units)?;work+=u128::from(selected);if !effect.performed(selected)?{return Err(ValueError::literal(ValueRefusalKind::WorkLimit,"sparse field birth exceeded original Work").into())}let layout=std::alloc::Layout::new::<RetainedFieldPreparation<$field_ty>>();let pointer=if layout.size()==0{std::ptr::NonNull::<RetainedFieldPreparation<$field_ty>>::dangling().as_ptr()}else{*effect.actual()=Some(0);unsafe{std::alloc::alloc(layout)}.cast::<RetainedFieldPreparation<$field_ty>>()};if pointer.is_null(){return Err(ValueError::literal(ValueRefusalKind::AllocationFailed,"sparse field allocation refused").into())}if layout.size()!=0{*effect.actual()=Some(layout.size())}unsafe{pointer.write(RetainedFieldPreparation::default());self.$field=Some(Box::from_raw(pointer))}return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,retained_capacity_bytes:layout.size(),..Default::default()}));}
      let field=self.$field.as_mut().ok_or_else(||ValueError::invariant("funded sparse field owner is absent"))?;
      if !recover&&field.value().is_some(){
       let child=RetainedCloneGrant{maximum_copy_bytes:grant.maximum_copy_bytes-std::mem::size_of::<Option<$field_ty>>(),..grant};
       let mut value=None;let step=$crate::retained::native_child(effect,&mut work,|e,r|field.take_into(&mut value,&mut e.nested(child),r))??;let mut progress=step.progress();
       let Some(value)=value else{return Ok(RetainedCloneStep::Progress(progress))};self.result.as_mut().expect("untransferred sparse inverse").$field=Some(value);
       progress.copied_bytes+=std::mem::size_of::<Option<$field_ty>>();self.phase+=1;return Ok(RetainedCloneStep::Progress(progress));
      }
       let source=if self.patch_source==RetainedPatchSource::Authored{patch.project(index,|patch|patch.$field.as_ref().expect("authored schema field"))}else{row.project(index,|row|&row.$field)};let step=$crate::retained_routed!(self.flight,effect,recover,(index as u8)+1,body,maximum_work_units,None,work,|r| field.advance_into(source,body,maximum_work_units,&mut effect.nested(grant),r),field.recover_advance_into(source,body,maximum_work_units,&mut effect.nested(grant),r))?;return Ok(RetainedCloneStep::Progress(step.progress()));
     }index+=1;)+
     let _=index;work+=1;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
     })();$crate::retained::conclude(effect,base,result,work,|step|step.progress(),reply)
    }
    fn take(&mut self,grant:RetainedCloneGrant)->Result<(Option<$patch>,RetainedCloneProgress),ValueError>{
     if self.closing||self.phase!=<$patch as RetainedRowPatch<$row>>::FIELD_COUNT{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"sparse inverse not ready for ownership transfer"));}
     let copy_bytes=std::mem::size_of::<$patch>()*2;
     if !retained_mutation_demand_fits(RetirementDemand{copy_bytes,depth:1,..Default::default()},grant){return Ok((None,Default::default()));}
     let value=self.result.take().ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"sparse inverse ownership already transferred"))?;
     Ok((Some(value),RetainedCloneProgress{copied_items:1,copied_bytes:copy_bytes,..Default::default()}))
    }
    fn begin_close(&mut self){self.closing=true;}
    fn close_started(&self)->bool{self.closing}
    fn begin_close_demand(&self)->RetirementDemand{if self.closing{Default::default()}else{RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()}}}
    fn begin_close_work_demand(&self)->u64{u64::from(!self.closing)}
    fn begin_close_paid(&mut self,effect:&mut RetainedAllocationEffect<'_>)->$crate::value::RetainedWorkOutcome<RetainedCloneProgress,ValueError>{let demand=self.begin_close_demand();if self.closing||effect.maximum_work_units()==0||!retained_mutation_demand_fits(demand,effect.grant()){return $crate::value::RetainedWorkOutcome{result:Ok(Default::default()),work:0}}let work=match effect.performed(1){Ok(true)=>1,Ok(false)=>return $crate::value::RetainedWorkOutcome{result:Err(ValueError::literal(ValueRefusalKind::WorkLimit,"sparse inverse close start exceeded its original action")),work:1},Err(error)=>return $crate::value::RetainedWorkOutcome{result:Err(error),work:1}};self.closing=true;$crate::value::RetainedWorkOutcome{result:Ok(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}),work}}
    fn close_demand(&self,body:usize)->Result<RetirementDemand,ValueError>{
     $(if let Some(field)=self.$field.as_ref(){return if field.terminal_is_empty(){Ok(RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<Box<RetainedFieldPreparation<$field_ty>>>>(),release_bytes:std::mem::size_of::<RetainedFieldPreparation<$field_ty>>(),depth:1,..Default::default()})}else if !field.close_started(){Ok(field.begin_close_demand())}else{field.close_demand(body)};})+
     if !self.retirement.is_empty(){return self.retirement.next_owner_demands::<$patch>(false,&None,body);}
     if self.result.is_some(){return Ok(self.retirement.next_owner_demands::<$patch>(true,&None,body)?);}
     let binding=if self.row.is_some(){&self.row}else{&self.payload};
     RetainedCloneBinding::close_demand(binding,body)
    }
    fn close_work_demand(&self,body:usize)->Result<u64,ValueError>{self.close_demand(body)?;$(if let Some(field)=self.$field.as_ref(){return if field.terminal_is_empty(){Ok(1)}else if !field.close_started(){Ok(field.begin_close_work_demand())}else{field.close_work_demand(body)}})+if !self.retirement.is_empty()||self.result.is_some(){return self.retirement.next_owner_work::<$patch>(self.result.is_some(),&None,body)}let binding=if self.row.is_some(){&self.row}else{&self.payload};RetainedCloneBinding::close_work_demand(binding,body)}
    fn requires_original_birth(&self)->bool{if !self.closing||!self.flight.idle(){return false}$(if let Some(field)=self.$field.as_ref(){return !field.terminal_is_empty()&&field.close_started()&&field.requires_original_birth();})+!self.retirement.is_empty()&&self.retirement.requires_original_birth()}
    fn requires_original_control(&self)->bool{if let Some(loaned)=self.flight.loaned(){return loaned}$(if let Some(field)=self.$field.as_ref(){return !field.terminal_is_empty()&&field.close_started()&&field.requires_original_control();})+!self.retirement.is_empty()&&self.retirement.requires_original_control()}
    fn close_original_birth_step(&mut self,original:&mut $crate::value::OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->$crate::value::OriginalRetirementPoll{$(if let Some(field)=self.$field.as_mut(){return field.close_original_birth_step(original,grant);})+self.retirement.step_original_birth(original,grant)}
    fn close_reply<'r>(&mut self,mut original:Option<&mut $crate::value::OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:$crate::retained::Reply<'r>,recover:bool)->Result<$crate::retained::Done<'r>,ValueError>{let grant=effect.grant();let base=effect.performed_work();let mut work:u128=0;let result:Result<RetainedCloneStep,RetirementPollExit>=(||{
     if !self.closing{return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"sparse inverse closure not started").into());}
     let mut route:u8=0;
     if recover{route=self.flight.route().ok_or_else(||ValueError::invariant("sparse inverse close has no original action"))?;}else{
      if !self.flight.idle(){return Err(ValueError::invariant("sparse inverse close requires recovery").into())}
      if !retained_mutation_demand_fits(self.close_demand(body)?,grant){return Ok(RetainedCloneStep::Progress(Default::default()));}
      if self.requires_original_birth(){return Err(ValueError::invariant("sparse inverse Birth must settle before effect").into())}
      if self.requires_original_control()&&original.is_none(){return Err(ValueError::invariant("sparse inverse close requires original controller").into())}
      let mut index:u8=0;
      'pick:{
       $(index+=1;if let Some(field)=self.$field.as_mut(){if field.terminal_is_empty(){work+=1;drop(self.$field.take());return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:2*std::mem::size_of::<Option<Box<RetainedFieldPreparation<$field_ty>>>>(),released_bytes:std::mem::size_of::<RetainedFieldPreparation<$field_ty>>(),..Default::default()}));}if !field.close_started(){let turn=field.begin_close_paid(effect);work+=turn.work;return Ok(RetainedCloneStep::Progress(turn.result?));}route=if field.requires_original_control(){index+100}else{index};break 'pick;})+
       if !self.retirement.is_empty(){route=if self.retirement.requires_original_control(){201}else{200};break 'pick;}
       let turn=self.retirement.begin_granted(&mut self.result,effect);work+=turn.work;if let Some(step)=turn.result?{return Ok(RetainedCloneStep::Progress(step.progress()));}
       let turn=RetirementPollExit::settled(RetainedCloneBinding::close_one(if self.row.is_some(){&mut self.row}else{&mut self.payload},body,effect))?;work+=turn.work;let step=turn.result?;
       return Ok(if self.terminal_is_empty(){RetainedCloneStep::Complete(step.progress())}else{RetainedCloneStep::Progress(step.progress())});
      }
     }
     let loan=if route>=100&&route!=200{original.as_deref_mut()}else{None};
     let missing=||ValueError::invariant("sparse inverse original controller missing");
     let step=$crate::retained_routed!(self.flight,effect,recover,route,body,0,loan,work,|r| 'call:{let mut index:u8=0;
       $(index+=1;if route==index{break 'call self.$field.as_mut().ok_or_else(missing)?.close_into(body,effect,r);}if route==index+100{break 'call self.$field.as_mut().ok_or_else(missing)?.close_original_into(original.as_deref_mut().ok_or_else(missing)?,body,effect,r);})+
       let _=index;match route{200=>self.retirement.step_into(body,effect,r),201=>self.retirement.step_original_into(original.as_deref_mut().ok_or_else(missing)?,body,effect,r),_=>Err(ValueError::invariant("sparse inverse close route changed"))}},
      'call:{let mut index:u8=0;
       $(index+=1;if route==index{break 'call self.$field.as_mut().ok_or_else(missing)?.recover_close_into(body,effect,r);}if route==index+100{break 'call self.$field.as_mut().ok_or_else(missing)?.recover_close_original_into(original.as_deref_mut().ok_or_else(missing)?,body,effect,r);})+
       let _=index;match route{200=>self.retirement.recover_step_into(body,effect,r),201=>self.retirement.recover_step_original_into(original.as_deref_mut().ok_or_else(missing)?,body,effect,r),_=>Err(ValueError::invariant("sparse inverse close route changed"))}})?;
     Ok(RetainedCloneStep::Progress(step.progress()))
     })();$crate::retained::conclude(effect,base,result,work,|step|step.progress(),reply)
    }
    fn terminal_is_empty(&self)->bool{self.result.is_none()&&self.retirement.is_empty()&&self.payload.is_none()&&self.row.is_none()&&self.flight.idle()$(&&self.$field.is_none())+}
   }
   impl Drop for Fields{fn drop(&mut self){let empty=self.terminal_is_empty();assert!(std::thread::panicking()||empty,"sparse inverse requires original field and source closure");if empty{unsafe{std::mem::ManuallyDrop::drop(&mut self.result);}}}}
  }
  impl $crate::retained::patch::RetainedRowPatch<$row> for $patch{
   type Fields=$owner::Fields;
   type Nest=$nest;
   const FIELD_COUNT:usize=[$(stringify!($field)),+].len();
   fn exchange_demand(&self,index:usize)->Result<$crate::value::RetirementDemand,$crate::value::ValueError>{
    let mut field_index=0;
    $(if index==field_index{return Ok($crate::value::RetirementDemand{copy_bytes:if self.$field.is_some(){std::mem::size_of::<$field_ty>()*2}else{std::mem::size_of::<usize>()},depth:1,..Default::default()});}field_index+=1;)+
    let _=field_index;Err($crate::value::ValueError::literal($crate::value::ValueRefusalKind::InvariantViolated,"sparse exchange field index outside declared schema"))
   }
   fn exchange_field(&mut self,row:&mut $row,index:usize,_capability:$crate::ApplyCapability,grant:$crate::value::retained_clone::RetainedCloneGrant)->Result<$crate::value::retained_clone::RetainedCloneProgress,$crate::value::ValueError>{
    let demand=<Self as $crate::retained::patch::RetainedRowPatch<$row>>::exchange_demand(self,index)?;
    if !$crate::retained::retained_mutation_demand_fits(demand,grant){return Ok(Default::default());}
    let mut field_index=0;
    $(if index==field_index{if let Some(value)=self.$field.as_mut(){std::mem::swap(value,&mut row.$field);}return Ok($crate::value::retained_clone::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()});}field_index+=1;)+
    let _=field_index;unreachable!("quoted schema field index")
   }
  }
 }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
