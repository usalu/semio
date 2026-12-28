//! 🧯️ Original extension causes project directly to the existing Fault wire under caller authority.
use semio_framework_diagnostic::{Fault, FaultCause, FaultOrigin, FaultParams, FaultScope, FaultSource, Severity, TextSpan};
use semio_framework_dsl_record::native_encoding::{add_projection_work_bound, ordinal_projection_work_bound, FieldProjectionSource, FieldProjectionView as V, TextReadView};
use semio_framework_job::{close_original_effect_step, StepContext, OriginalTurnFailure};
use semio_os_kernel::record::{BorrowedProjectedPackCursor, BorrowedProjectedPackFailure};
use semio_framework_value::{Number, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind};
use semio_framework_value::retirement::controlled::ControlledRetirement;

#[doc(hidden)]
#[derive(semio_framework_value::RetireOwned)]
pub enum ExtensionInvocationCause{Fault(Fault),Value(ValueError),Turn(OriginalTurnFailure),Inference(crate::artifact_inference::ArtifactInferenceGatewayRefusal)}

/// 🫴️ An immutable view preserves the defining full cause projection without moving its original owner.
#[derive(Clone,Copy)]
pub(crate) enum OriginalCauseLoan<'a>{Fault(&'a Fault),Value(&'a ValueError),Turn(&'a OriginalTurnFailure),Inference(&'a crate::artifact_inference::ArtifactInferenceGatewayRefusal)}
#[doc(hidden)]
pub enum Node<'a>{Root(OriginalCauseLoan<'a>),Scope(&'a FaultScope),Progress(RetainedCloneProgress),Span(&'a TextSpan),Source(FaultSource),Causes(&'a [FaultCause],[Option<&'a ValueError>;3]),Cause(&'a FaultCause),ReceiptCauses([Option<&'a ValueError>;3]),ReceiptCause(&'a ValueError),Params(&'a FaultParams),Text(&'a str),Bool(bool),UInt(u64),Empty}
#[doc(hidden)]
pub fn invalid()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"original invocation diagnostic ordinal changed")}
fn fault_loan<'a>(cause:OriginalCauseLoan<'a>)->Option<(&'a Fault,[Option<&'a ValueError>;3])>{match cause{OriginalCauseLoan::Fault(fault)=>Some((fault,[None,None,None])),OriginalCauseLoan::Turn(error)=>error.primary_fault().map(|fault|(fault,[error.receipt_refusal.as_ref(),error.context_refusal.as_ref(),error.work_refusal.as_ref()])),_=>None}}
#[derive(Clone,Copy)]
enum DomainLoan<'a>{SourceClose(&'a semio_framework_job::OriginalSourceCloseFailure),Source(&'a dyn FieldProjectionSource),Receiving(&'a semio_framework_job::OriginalReceivingPrimary),Retirement(&'a semio_framework_value::OriginalRetirementFailure),RetirementReceiving(&'a semio_framework_job::OriginalRetirementReceivingPrimary)}
impl<'a> DomainLoan<'a>{
 fn projection_view(self,path:&[usize])->Result<V<'a>,ValueError>{match self{Self::SourceClose(error)=>semio_framework_job::project_original_source_close_failure(error,path),Self::Source(source)=>source.projection_view(path),Self::Receiving(error)=>semio_framework_job::project_original_receiving_primary(error,path),Self::Retirement(error)=>semio_framework_job::project_original_retirement_failure(error,path),Self::RetirementReceiving(error)=>semio_framework_job::project_original_retirement_receiving(error,path)}}
 fn projection_key(self,path:&[usize],index:usize)->Result<&'a str,ValueError>{match self{Self::SourceClose(error)=>semio_framework_job::key_original_source_close_failure(error,path,index),Self::Source(source)=>source.projection_key(path,index),Self::Receiving(error)=>semio_framework_job::key_original_receiving_primary(error,path,index),Self::Retirement(error)=>semio_framework_job::key_original_retirement_failure(error,path,index),Self::RetirementReceiving(error)=>semio_framework_job::key_original_retirement_receiving(error,path,index)}}
}
fn domain_loan<'a>(cause:OriginalCauseLoan<'a>)->Option<DomainLoan<'a>>{
 if let Some((fault,_))=fault_loan(cause){return fault.domain.as_ref().map(|domain|DomainLoan::Source(domain as &dyn FieldProjectionSource))}
 match cause{OriginalCauseLoan::Turn(error)=>if let Some(original)=error.primary_source_close(){Some(DomainLoan::SourceClose(original))}else if let semio_framework_job::OriginalTurnPrimary::Retirement(original)=&error.primary{Some(DomainLoan::Retirement(original))}else if let semio_framework_job::OriginalTurnPrimary::RetirementReceiving(original)=&error.primary{Some(DomainLoan::RetirementReceiving(original))}else if let Some(receiving)=error.primary_receiving(){Some(DomainLoan::Receiving(receiving))}else{error.primary_domain().map(|domain|DomainLoan::Source(domain.projection()))},OriginalCauseLoan::Inference(error)=>match &error.primary{crate::artifact_inference::ArtifactInferenceGatewayFailure::Execution(original)=>Some(DomainLoan::Source(original)),_=>None},_=>None}
}
#[doc(hidden)]
pub fn extras(cause:OriginalCauseLoan<'_>)->[(bool,&'static str);5]{
 if let Some((fault,secondary))=fault_loan(cause){return [(fault.source.is_some(),"source"),(fault.span.is_some(),"span"),(!fault.causes.is_empty()||secondary.iter().any(Option::is_some),"causes"),(fault.params.as_deref().is_some_and(|params|!params.0.is_empty()),"params"),(fault.domain.is_some(),"domain")]}
 match cause{OriginalCauseLoan::Turn(error)=>[(domain_loan(cause).is_some(),"domain"),(error.receipt_refusal.is_some()||error.context_refusal.is_some()||error.work_refusal.is_some(),"causes"),(false,""),(false,""),(false,"")],OriginalCauseLoan::Inference(error)=>[(error.primary.fault_source().is_some(),"source"),(error.receipt_refusal.is_some(),"causes"),(domain_loan(cause).is_some(),"domain"),(false,""),(false,"")],_=>[(false,"");5]}
}
fn root_fields(cause:OriginalCauseLoan<'_>)->usize{7+extras(cause).into_iter().filter(|(present,_)|*present).count()}
#[doc(hidden)]
pub fn root_key(cause:OriginalCauseLoan<'_>,index:usize)->Result<&'static str,ValueError>{if index<6{return Ok(["origin","code","severity","message","scope","retainedProgress"][index])}let extras=extras(cause);let count=extras.iter().filter(|(present,_)|*present).count();if index==6+count{return Ok("retryable")}extras.into_iter().filter(|(present,_)|*present).nth(index-6).map(|(_,key)|key).ok_or_else(invalid)}
fn domain_path<'a>(cause:OriginalCauseLoan<'a>,path:&[usize])->Option<DomainLoan<'a>>{let first=path.first()?;(root_key(cause,*first).ok()==Some("domain")).then(||domain_loan(cause)).flatten()}
impl<'a> Node<'a>{
 fn fault_child(fault:&'a Fault,secondary:[Option<&'a ValueError>;3],key:&str)->Result<Self,ValueError>{Ok(match key{"origin"=>Self::Text(match fault.origin{FaultOrigin::Edge=>"edge",FaultOrigin::Renderer=>"renderer",FaultOrigin::Os=>"os",FaultOrigin::Module=>"module",FaultOrigin::Plugin=>"plugin",FaultOrigin::App=>"app",FaultOrigin::Extension=>"extension",FaultOrigin::Framework=>"framework"}),"code"=>Self::Text(&fault.code.0),"severity"=>Self::Text(match fault.severity{Severity::Info=>"info",Severity::Warning=>"warning",Severity::Error=>"error",Severity::Fatal=>"fatal"}),"message"=>Self::Text(&fault.message),"scope"=>Self::Scope(&fault.scope),"retainedProgress"=>Self::Progress(fault.retained_progress),"source"=>Self::Source(fault.source.ok_or_else(invalid)?),"span"=>Self::Span(fault.span.as_ref().ok_or_else(invalid)?),"causes"=>Self::Causes(&fault.causes,secondary),"params"=>Self::Params(fault.params.as_deref().ok_or_else(invalid)?),"retryable"=>Self::Bool(fault.retryable),_=>return Err(invalid())})}

 pub fn child(self,index:usize)->Result<Self,ValueError>{Ok(match self{
  Self::Root(cause)=>if let Some((fault,secondary))=fault_loan(cause){if root_key(cause,index)?=="retainedProgress"{Self::Progress(match cause{OriginalCauseLoan::Turn(error)=>error.retained_progress(),_=>fault.retained_progress()})}else{Self::fault_child(fault,secondary,root_key(cause,index)?)?}}else{match cause{
   OriginalCauseLoan::Inference(error)=>{let(code,message,progress)=error.primary.fault_wire_fields();match root_key(cause,index)?{"origin"=>Self::Text("plugin"),"code"=>Self::Text(code),"severity"=>Self::Text("error"),"message"=>Self::Text(message),"scope"=>Self::Empty,"retainedProgress"=>Self::Progress(progress),"source"=>Self::Source(error.primary.fault_source().ok_or_else(invalid)?),"causes"=>Self::ReceiptCauses([error.receipt_refusal.as_ref(),None,None]),"retryable"=>Self::Bool(false),_=>return Err(invalid())}},
   OriginalCauseLoan::Turn(error)=>{let(code,message)=if let Some(primary)=error.primary_value(){(primary.kind.as_str(),primary.message.as_ref())}else if let Some(primary)=error.primary_domain(){(primary.code(),primary.message())}else if let Some(original)=error.primary_source_close(){("original.sourceClose",original.message())}else if let Some(receiving)=error.primary_receiving(){("original.receiving",receiving.primary.as_ref().or(receiving.quote_refusal.as_ref()).or(receiving.allocation_refusal.as_ref()).map_or("Original receiving receipt refused",|cause|cause.message.as_ref()))}else if let semio_framework_job::OriginalTurnPrimary::Retirement(original)=&error.primary{("original.retirement",original.primary().or(original.work_refusal()).or(original.receipt_refusal()).map_or("Original retirement refused",|cause|cause.message.as_ref()))}else if let semio_framework_job::OriginalTurnPrimary::RetirementReceiving(original)=&error.primary{("original.retirementReceiving",original.retirement.primary().or(original.retirement.work_refusal()).or(original.retirement.receipt_refusal()).map_or("Original retirement refused",|cause|cause.message.as_ref()))}else{return Err(invalid())};match root_key(cause,index)?{"origin"=>Self::Text("framework"),"code"=>Self::Text(code),"severity"=>Self::Text("error"),"message"=>Self::Text(message),"scope"=>Self::Empty,"retainedProgress"=>Self::Progress(error.retained_progress()),"causes"=>Self::ReceiptCauses([error.receipt_refusal.as_ref(),error.context_refusal.as_ref(),error.work_refusal.as_ref()]),"retryable"=>Self::Bool(false),_=>return Err(invalid())}},
   OriginalCauseLoan::Value(error)=>match root_key(cause,index)?{"origin"=>Self::Text("framework"),"code"=>Self::Text(error.kind.as_str()),"severity"=>Self::Text("error"),"message"=>Self::Text(&error.message),"scope"=>Self::Empty,"retainedProgress"=>Self::Progress(error.retained_progress()),"retryable"=>Self::Bool(false),_=>return Err(invalid())},
   OriginalCauseLoan::Fault(_)=>return Err(invalid())}},
  Self::Scope(scope)=>{let mut present=0;let mut selected=None;for value in [&scope.plugin_id,&scope.app_id,&scope.instance_id,&scope.module,&scope.body_key]{if let Some(value)=value{if present==index{selected=Some(value.as_str());break}present+=1}}Self::Text(selected.ok_or_else(invalid)?)},
  Self::Progress(progress)=>Self::UInt(*[progress.copied_items,progress.copied_bytes,progress.retained_capacity_bytes,progress.released_bytes].get(index).ok_or_else(invalid)? as u64),
  Self::Source(source)=>Self::UInt([source.offset,source.byte.map(u64::from),source.depth].into_iter().flatten().nth(index).ok_or_else(invalid)?),
  Self::Span(span)=>Self::UInt(u64::from(*[span.line,span.column,span.length].get(index).ok_or_else(invalid)?)),
  Self::Causes(causes,secondary)=>if let Some(cause)=causes.get(index){Self::Cause(cause)}else{Self::ReceiptCause(secondary.into_iter().flatten().nth(index-causes.len()).ok_or_else(invalid)?)},
  Self::Cause(cause)=>{if index==0{Self::Text(&cause.message)}else if cause.code.is_some()&&index==1{Self::Text(&cause.code.as_ref().unwrap().0)}else if index==1+usize::from(cause.code.is_some()){Self::Progress(cause.retained_progress.ok_or_else(invalid)?)}else{return Err(invalid())}},
  Self::ReceiptCauses(errors)=>Self::ReceiptCause(errors.into_iter().flatten().nth(index).ok_or_else(invalid)?),Self::ReceiptCause(error)=>match index{0=>Self::Text(&error.message),1=>Self::Text(error.kind.as_str()),2=>Self::Progress(error.retained_progress()),_=>return Err(invalid())},
  Self::Params(params)=>Self::Text(&params.0.get(index).ok_or_else(invalid)?.1),_=>return Err(invalid())
 })}
 pub fn view(self)->V<'a>{match self{Self::Root(cause)=>V::IntrinsicObject(root_fields(cause)),Self::Scope(scope)=>V::IntrinsicObject([&scope.plugin_id,&scope.app_id,&scope.instance_id,&scope.module,&scope.body_key].into_iter().filter(|value|value.is_some()).count()),Self::Progress(_)=>V::IntrinsicObject(4),Self::Span(_)=>V::IntrinsicObject(3),Self::Source(source)=>V::IntrinsicObject(usize::from(source.offset.is_some())+usize::from(source.byte.is_some())+usize::from(source.depth.is_some())),Self::Causes(causes,secondary)=>V::IntrinsicArray(causes.len()+secondary.into_iter().flatten().count()),Self::Cause(cause)=>V::IntrinsicObject(1+usize::from(cause.code.is_some())+usize::from(cause.retained_progress.is_some())),Self::ReceiptCauses(errors)=>V::IntrinsicArray(errors.into_iter().flatten().count()),Self::ReceiptCause(_)=>V::IntrinsicObject(3),Self::Params(params)=>V::IntrinsicObject(params.0.len()),Self::Text(text)=>V::IntrinsicText(text),Self::Bool(value)=>V::IntrinsicBool(value),Self::UInt(value)=>V::IntrinsicNumber(Number::UInt(value)),Self::Empty=>V::IntrinsicObject(0)}}
 pub fn key(self,index:usize)->Result<&'a str,ValueError>{match self{Self::Root(cause)=>root_key(cause,index),Self::Scope(scope)=>{let mut present=0;for(value,key)in[(&scope.plugin_id,"pluginId"),(&scope.app_id,"appId"),(&scope.instance_id,"instanceId"),(&scope.module,"module"),(&scope.body_key,"bodyKey")]{if value.is_some(){if present==index{return Ok(key)}present+=1}}Err(invalid())},Self::Progress(_)=>["copiedItems","copiedBytes","retainedCapacityBytes","releasedBytes"].get(index).copied().ok_or_else(invalid),Self::Source(source)=>[("offset",source.offset.is_some()),("byte",source.byte.is_some()),("depth",source.depth.is_some())].into_iter().filter(|(_,present)|*present).nth(index).map(|(key,_)|key).ok_or_else(invalid),Self::Span(_)=>["line","column","length"].get(index).copied().ok_or_else(invalid),Self::Cause(cause)=>match index{0=>Ok("message"),1 if cause.code.is_some()=>Ok("code"),index if index==1+usize::from(cause.code.is_some())&&cause.retained_progress.is_some()=>Ok("retainedProgress"),_=>Err(invalid())},Self::ReceiptCause(_)=>["message","code","retainedProgress"].get(index).copied().ok_or_else(invalid),Self::Params(params)=>params.0.get(index).map(|entry|entry.0.as_str()).ok_or_else(invalid),_=>Err(invalid())}}
}
impl<'a> OriginalCauseLoan<'a>{
 pub fn node(self,path:&[usize])->Result<Node<'a>,ValueError>{let mut node=Node::Root(self);for &index in path{node=node.child(index)?}Ok(node)}
 fn view_at(self,path:&[usize])->Result<V<'a>,ValueError>{if let Some(domain)=domain_path(self,path){return domain.projection_view(&path[1..])}Ok(self.node(path)?.view())}
 pub fn key_at(self,path:&[usize],index:usize)->Result<&'a str,ValueError>{if let Some(domain)=domain_path(self,path){return domain.projection_key(&path[1..],index)}self.node(path)?.key(index)}
}
const CAUSE_ROUTE_WORK:u64=32;
const CAUSE_FIELD_WORK:u64=16;
const DOMAIN_FIELD_WORK:u64=24;

fn costed_cause_source<T>(
    effect:&mut RetainedAllocationEffect<'_>,
    work:u64,
    project:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<Option<T>,ValueError>,
)->Result<Option<T>,ValueError>{
    if effect.remaining_work_units()?<add_projection_work_bound(CAUSE_ROUTE_WORK,Ok(work))?{return Ok(None)}
    let grant=effect.grant();
    let before=effect.performed_work();
    let value=project(&mut effect.reborrow(grant,work)?)?;
    if value.is_none()&&effect.performed_work()!=before{
        return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"pending original diagnostic domain consumed Work"));
    }
    if value.is_some()&&!effect.performed(CAUSE_ROUTE_WORK)?{
        return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original diagnostic projection routing lost its Work"));
    }
    Ok(value)
}

impl<'a> OriginalCauseLoan<'a>{
    fn projection_demand(self,path:&[usize],index:Option<usize>)->Result<u64,ValueError>{
        match domain_path(self,path){
            Some(DomainLoan::Source(source))=>add_projection_work_bound(CAUSE_ROUTE_WORK,match index{
                Some(index)=>source.projection_key_work_demand(&path[1..],index),
                None=>source.projection_work_demand(&path[1..]),
            }),
            Some(_)=>add_projection_work_bound(CAUSE_ROUTE_WORK,ordinal_projection_work_bound(path.len()-1,DOMAIN_FIELD_WORK)),
            None=>add_projection_work_bound(CAUSE_ROUTE_WORK,ordinal_projection_work_bound(path.len(),CAUSE_FIELD_WORK)),
        }
    }

    fn funded_view(self,path:&[usize],effect:&mut RetainedAllocationEffect<'_>)->Result<Option<V<'a>>,ValueError>{
        if let Some(DomainLoan::Source(source))=domain_path(self,path){
            let rest=&path[1..];
            return costed_cause_source(effect,source.projection_work_demand(rest)?,|effect|source.projection_view_funded(rest,effect));
        }
        if !effect.performed(self.projection_demand(path,None)?)?{return Ok(None)}
        self.view_at(path).map(Some)
    }

    fn funded_key(self,path:&[usize],index:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<TextReadView<'a>>,ValueError>{
        if let Some(DomainLoan::Source(source))=domain_path(self,path){
            let rest=&path[1..];
            return costed_cause_source(effect,source.projection_key_work_demand(rest,index)?,|effect|source.projection_key_view_funded(rest,index,effect));
        }
        if !effect.performed(self.projection_demand(path,Some(index))?)?{return Ok(None)}
        self.key_at(path,index).map(TextReadView::from_str).map(Some)
    }
}

impl FieldProjectionSource for OriginalCauseLoan<'_>{
 fn projection_identity(&self)->usize{match self{Self::Fault(fault)=>fault.scope.as_ref()as *const FaultScope as usize,Self::Value(error)=>error.message.as_ptr()as usize,Self::Turn(error)=>*error as *const OriginalTurnFailure as usize,Self::Inference(error)=>error.primary.source_identity()}}
 fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{self.view_at(path)}
 fn projection_key(&self,path:&[usize],index:usize)->Result<&str,ValueError>{self.key_at(path,index)}
 fn projection_work_demand(&self,path:&[usize])->Result<u64,ValueError>{self.projection_demand(path,None)}
 fn projection_key_work_demand(&self,path:&[usize],index:usize)->Result<u64,ValueError>{self.projection_demand(path,Some(index))}
 fn projection_view_funded<'a>(&'a self,path:&[usize],effect:&mut RetainedAllocationEffect<'_>)->Result<Option<V<'a>>,ValueError>{(*self).funded_view(path,effect)}
 fn projection_key_view_funded<'a>(&'a self,path:&[usize],index:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<TextReadView<'a>>,ValueError>{(*self).funded_key(path,index,effect)}
}
impl ExtensionInvocationCause{
 pub fn loan(&self)->OriginalCauseLoan<'_>{match self{Self::Fault(original)=>OriginalCauseLoan::Fault(original),Self::Value(original)=>OriginalCauseLoan::Value(original),Self::Turn(original)=>OriginalCauseLoan::Turn(original),Self::Inference(original)=>OriginalCauseLoan::Inference(original)}}
}
impl FieldProjectionSource for ExtensionInvocationCause{
 fn projection_identity(&self)->usize{match self{Self::Turn(original)=>original.primary_domain().map_or_else(||original.primary.message().as_ptr()as usize,|domain|domain.projection().projection_identity()),_=>self.loan().projection_identity()}}
 fn projection_view(&self,path:&[usize])->Result<V<'_>,ValueError>{self.loan().view_at(path)}
 fn projection_key(&self,path:&[usize],index:usize)->Result<&str,ValueError>{self.loan().key_at(path,index)}
 fn projection_work_demand(&self,path:&[usize])->Result<u64,ValueError>{self.loan().projection_demand(path,None)}
 fn projection_key_work_demand(&self,path:&[usize],index:usize)->Result<u64,ValueError>{self.loan().projection_demand(path,Some(index))}
 fn projection_view_funded<'a>(&'a self,path:&[usize],effect:&mut RetainedAllocationEffect<'_>)->Result<Option<V<'a>>,ValueError>{self.loan().funded_view(path,effect)}
 fn projection_key_view_funded<'a>(&'a self,path:&[usize],index:usize,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<TextReadView<'a>>,ValueError>{self.loan().funded_key(path,index,effect)}
}

/// 🎒️ Measurement, output, symbol release and complete typed cause closure use one original wallet.
#[doc(hidden)]
pub struct RetainedExtensionFaultReply{terminal_cancellation:bool,pub cause:Option<ExtensionInvocationCause>,pub closing:Option<ControlledRetirement<ExtensionInvocationCause>>,pub output_close:Option<ControlledRetirement<Vec<u8>>>,pub cancelled:bool,pub cursor:BorrowedProjectedPackCursor,pub bytes:Vec<u8>,pub scratch:[u8;64],pending_length:usize,pub pending_offset:usize,pub measured:usize,pub phase:u8}
impl RetainedExtensionFaultReply{
 pub fn new(cause:ExtensionInvocationCause)->Self{Self{terminal_cancellation:false,cause:Some(cause),closing:None,output_close:None,cancelled:false,cursor:Default::default(),bytes:Vec::new(),scratch:[0;64],pending_length:0,pending_offset:0,measured:0,phase:0}}
 /// 🛑️ The registered terminal cancellation reply keeps its already canceled original caller.
 pub fn new_terminal_cancellation(cause:ExtensionInvocationCause)->Self{let mut reply=Self::new(cause);reply.terminal_cancellation=true;reply}
 pub fn debit(cx:&mut StepContext<'_>,progress:RetainedCloneProgress)->Result<(),OriginalTurnFailure>{cx.consume_retained(progress)?;cx.consume_fuel(1);Ok(())}
 fn close_owner<T:semio_framework_value::retirement::RetireOwned>(owner:&mut ControlledRetirement<T>,grant:semio_framework_value::RetainedCloneGrant,cx:&mut StepContext<'_>)->Result<semio_framework_value::RetainedCloneStep,OriginalTurnFailure>{
  let body=grant.maximum_copy_bytes;
  let Some((poll,performed))=cx.with_original_effect(grant,|_,effect|owner.step(body,effect))?else{return Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default()))};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
  match poll{semio_framework_value::RetainedWorkPoll::Pending{..}=>Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())),semio_framework_value::RetainedWorkPoll::Complete(turn)=>turn.result.map_err(|failure|{cx.consume_fuel(1);OriginalTurnFailure::debit_original(failure,cx)})}
 }
 fn pack_turn<R>(cx:&mut StepContext<'_>,grant:semio_framework_value::RetainedCloneGrant,run:impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<R,BorrowedProjectedPackFailure>)->Result<Option<R>,OriginalTurnFailure>{
  let Some((result,performed))=cx.with_original_effect(grant,|_,effect|run(effect))?else{return Ok(None)};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));
  result.map(Some).map_err(|error|Self::pack_failure(error,cx))
 }
 fn pack_failure(error:BorrowedProjectedPackFailure,cx:&mut StepContext<'_>)->OriginalTurnFailure{cx.consume_fuel(1);OriginalTurnFailure::debit_original(error.reason,cx)}
 fn pack<T>(cx:&mut StepContext<'_>,grant:RetainedCloneGrant,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->Result<T,BorrowedProjectedPackFailure>)->Result<Option<T>,OriginalTurnFailure>{
  let Some((result,performed))=cx.with_original_effect(grant,|_,effect|operation(effect))? else{return Ok(None)};
  cx.consume_fuel(u64::try_from(performed).unwrap_or(u64::MAX));result.map(Some).map_err(|error|Self::pack_failure(error,cx))
 }
 /// 📏️ Quotes only the next actual symbol, output allocation or typed original cause close.
 pub fn demands(&self,copy:usize)->Result<RetirementDemand,ValueError>{Ok(match self.phase{9=>self.cursor.retirement_demands()?,13=>if let Some(closing)=&self.output_close{closing.selected_demand(copy)?}else{RetirementDemand{depth:1,..Default::default()}},0|3=>RetirementDemand{copy_bytes:if self.phase==3&&self.pending_offset<self.pending_length{1}else{self.cursor.next_minimum_copy_bytes()},capacity_bytes:self.cursor.next_capacity_byte_demand()?,depth:self.cursor.next_advance_depth_demand()?,..Default::default()},1|4=>self.cursor.retirement_demands()?,2=>RetirementDemand{capacity_bytes:self.measured,depth:1,..Default::default()},6=>if let Some(closing)=&self.closing{closing.selected_demand(copy)?}else{RetirementDemand{depth:1,..Default::default()}},8=>Default::default(),_=>RetirementDemand{depth:1,..Default::default()}})}
 /// 🛑️ Keeps the original diagnostic, symbols and output backing until their paid cancellation close.
 pub fn begin_close(&mut self){if self.phase==8{return}self.cancelled=true;self.phase=if self.closing.is_some(){6}else{9};}
 /// 📨️ Publishes only exact initialized original fault bytes after every cause and symbol owner closed; one call is exactly one paid unit of caller work.
 pub fn advance(&mut self,cx:&mut StepContext<'_>)->Result<Option<Vec<u8>>,OriginalTurnFailure>{
  let remaining=cx.retained_grant();if cx.should_yield()||(cx.is_cancelled()&&!self.cancelled&&!self.terminal_cancellation)||remaining.maximum_items==0||remaining.maximum_depth==0{return Ok(None)}let grant=semio_framework_value::RetainedCloneGrant{maximum_items:1,..remaining};
  match self.phase{
   0|3=>{
    if self.phase==3&&self.pending_offset<self.pending_length{let count=(self.pending_length-self.pending_offset).min(grant.maximum_copy_bytes);if count==0{return Ok(None)}if self.bytes.capacity()-self.bytes.len()<count{return Err(invalid().into())}self.bytes.extend_from_slice(&self.scratch[self.pending_offset..self.pending_offset+count]);self.pending_offset+=count;Self::debit(cx,RetainedCloneProgress{copied_items:1,copied_bytes:count,..Default::default()})?;return Ok(None)}
    if self.cursor.is_complete(){Self::debit(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;self.phase=if self.phase==0{1}else{4};return Ok(None)}
    let source=self.cause.as_ref().ok_or_else(invalid)?;let cursor=&mut self.cursor;let scratch=&mut self.scratch;let Some(step)=Self::pack(cx,grant,|effect|cursor.advance_intrinsic(source,1,scratch,effect))?else{return Ok(None)};Self::debit(cx,step.progress)?;
    if self.phase==0{self.measured=self.measured.checked_add(step.written_bytes).ok_or_else(invalid)?}else{self.pending_length=step.written_bytes;self.pending_offset=0}Ok(None)
   },
   1|4=>{let cursor=&mut self.cursor;let Some(step)=Self::pack(cx,grant,|effect|cursor.close(effect))?else{return Ok(None)};Self::debit(cx,step.progress)?;if step.complete{self.phase=if self.phase==1{2}else{5}}Ok(None)},
   2=>{if grant.maximum_capacity_bytes<self.measured{return Ok(None)}let before=self.bytes.capacity();self.bytes.try_reserve_exact(self.measured).map_err(|_|ValueError::literal(ValueRefusalKind::AllocationFailed,"original invocation diagnostic output allocation refused"))?;let capacity=self.bytes.capacity()-before;self.cursor=Default::default();self.phase=3;Self::debit(cx,RetainedCloneProgress{copied_items:1,retained_capacity_bytes:capacity,..Default::default()})?;Ok(None)},
   5=>{let source=self.cause.take().ok_or_else(invalid)?;self.closing=Some(ControlledRetirement::new(source).unwrap_or_else(|_|unreachable!("original invocation cause declares typed retirement")));Self::debit(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;self.phase=6;Ok(None)},
   6=>{let closing=self.closing.as_mut().ok_or_else(invalid)?;if closing.terminal_is_empty(){self.closing=None;Self::debit(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;self.phase=if self.cancelled{12}else{7};return Ok(None)}let demand=closing.selected_demand(remaining.maximum_copy_bytes)?;close_original_effect_step(cx,demand,|effect|{let body=effect.grant().maximum_copy_bytes;closing.step(body,effect)})?;Ok(None)},
   9=>{if self.cursor.terminal_is_empty(){Self::debit(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;self.phase=if self.cause.is_some(){5}else{12};return Ok(None)}let cursor=&mut self.cursor;let Some(step)=Self::pack(cx,grant,|effect|cursor.close(effect))?else{return Ok(None)};Self::debit(cx,step.progress)?;Ok(None)},
   12=>{let bytes=std::mem::take(&mut self.bytes);self.output_close=Some(ControlledRetirement::new(bytes).unwrap_or_else(|_|unreachable!("original diagnostic bytes declare typed retirement")));Self::debit(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;self.phase=13;Ok(None)},
   13=>{let closing=self.output_close.as_mut().ok_or_else(invalid)?;if closing.terminal_is_empty(){self.output_close=None;Self::debit(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;self.pending_length=0;self.pending_offset=0;self.phase=8;return Ok(None)}let demand=closing.selected_demand(remaining.maximum_copy_bytes)?;close_original_effect_step(cx,demand,|effect|{let body=effect.grant().maximum_copy_bytes;closing.step(body,effect)})?;Ok(None)},
   7=>{if self.bytes.len()!=self.measured{return Err(invalid().into())}Self::debit(cx,RetainedCloneProgress{copied_items:1,..Default::default()})?;self.phase=8;Ok(Some(std::mem::take(&mut self.bytes)))},_=>Ok(None)
  }
 }
 pub fn terminal_is_empty(&self)->bool{self.phase==8&&self.cause.is_none()&&self.closing.is_none()&&self.output_close.is_none()&&self.cursor.terminal_is_empty()&&self.bytes.capacity()==0}
}


#[cfg(test)]
mod original_retirement_projection_tests{
 use super::*;
 fn field(source:OriginalCauseLoan<'_>,path:&[usize],name:&str)->usize{
  let V::IntrinsicObject(count)=source.view_at(path).unwrap() else{panic!("expected object")};
  (0..count).find(|&index|source.key_at(path,index).unwrap()==name).expect("field")
 }
 #[test]
 fn original_retirement_domain_and_all_outer_refusals_are_borrowed(){
  let nested=semio_framework_value::OriginalRetirementFailure::from_primary(ValueError::new(ValueRefusalKind::WorkLimit,"nested"));
  let nested_pointer=nested.primary().unwrap().message.as_ptr();
  let original=semio_framework_value::OriginalRetirementFailure::from_owned_parts(Some(ValueError::new(ValueRefusalKind::InvalidValue,"inner")),Some(ValueError::new(ValueRefusalKind::WorkLimit,"inner work")),Some(ValueError::new(ValueRefusalKind::OwnershipLimit,"inner receipt")),None,Some(Box::new(nested)),None);
  let failure=OriginalTurnFailure{effects:RetainedCloneProgress::default(),primary:semio_framework_job::OriginalTurnPrimary::Retirement(original),receipt_refusal:Some(ValueError::new(ValueRefusalKind::InvalidValue,"receipt")),context_refusal:Some(ValueError::new(ValueRefusalKind::InvalidValue,"context")),work_refusal:Some(ValueError::new(ValueRefusalKind::WorkLimit,"work"))};
  let loan=OriginalCauseLoan::Turn(&failure);let domain=field(loan,&[],"domain");let causes=field(loan,&[],"causes");
  assert!(matches!(loan.view_at(&[causes]).unwrap(),V::IntrinsicArray(3)));
  let child=field(loan,&[domain],"child");let primary=field(loan,&[domain,child],"primary");let message=field(loan,&[domain,child,primary],"message");
  assert!(loan.projection_work_demand(&[domain,child,primary,message]).unwrap()>0);
  let V::IntrinsicText(text)=loan.view_at(&[domain,child,primary,message]).unwrap()else{panic!("expected original message")};assert_eq!(text.as_ptr(),nested_pointer);
  for name in ["primary","workRefusal","receiptRefusal","retainedProgress"]{field(loan,&[domain],name);}
 }
 #[test]
 fn original_receiving_work_refusal_projects_the_same_owner(){
  let law:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../🔨️modules/🌱️value/🛬️decode/🏭️construction/🧪️tests/🧫️fixtures/effect-frame.json")).unwrap();let work=ValueError::new(ValueRefusalKind::WorkLimit,law["work"].as_str().unwrap());let pointer=work.message.as_ptr();
  let original=semio_framework_job::OriginalReceivingPrimary::from_fields(Some(ValueError::literal(ValueRefusalKind::InvalidValue,"primary")),None,None,Some(work),None,None,None,None,None,RetainedCloneProgress::default());
  let failure=OriginalTurnFailure::from(semio_framework_job::OriginalTurnPrimary::Receiving(original));
  let lifecycle=semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure::from(failure);let failure=OriginalTurnFailure::from(lifecycle);
  let loan=OriginalCauseLoan::Turn(&failure);let domain=field(loan,&[],"domain");let work=field(loan,&[domain],"workRefusal");let message=field(loan,&[domain,work],"message");
  assert!(loan.projection_work_demand(&[domain,work,message]).unwrap()>0);
  let V::IntrinsicText(text)=loan.view_at(&[domain,work,message]).unwrap()else{panic!("expected original work message")};assert_eq!(text.as_ptr(),pointer);
 }
 #[test]
 fn original_combined_domain_lends_both_failures_and_receiving_effects(){
  let receiving_primary=ValueError::new(ValueRefusalKind::InvalidValue,"receiving");let pointer=receiving_primary.message.as_ptr();
  let combined=semio_framework_job::OriginalRetirementReceivingPrimary{retirement:semio_framework_value::OriginalRetirementFailure::from_primary(ValueError::new(ValueRefusalKind::InvalidValue,"retirement")),receiving_primary,receiving_effects:RetainedCloneProgress{copied_items:2,..Default::default()},receiving_receipt_refusal:Some(ValueError::new(ValueRefusalKind::InvalidValue,"receipt")),receiving_context_refusal:Some(ValueError::new(ValueRefusalKind::InvalidValue,"context")),receiving_work_refusal:Some(ValueError::new(ValueRefusalKind::WorkLimit,"work"))};
  let failure=OriginalTurnFailure{effects:RetainedCloneProgress::default(),primary:semio_framework_job::OriginalTurnPrimary::RetirementReceiving(combined),receipt_refusal:None,context_refusal:None,work_refusal:None};
  let loan=OriginalCauseLoan::Turn(&failure);let domain=field(loan,&[],"domain");
  for name in ["retirement","receivingPrimary","receivingEffects","receivingReceiptRefusal","receivingContextRefusal","receivingWorkRefusal"]{field(loan,&[domain],name);}
  let primary=field(loan,&[domain],"receivingPrimary");let message=field(loan,&[domain,primary],"message");
  assert!(loan.projection_work_demand(&[domain,primary,message]).unwrap()>0);
  let V::IntrinsicText(text)=loan.view_at(&[domain,primary,message]).unwrap()else{panic!("expected original receiving message")};assert_eq!(text.as_ptr(),pointer);
 }
}
