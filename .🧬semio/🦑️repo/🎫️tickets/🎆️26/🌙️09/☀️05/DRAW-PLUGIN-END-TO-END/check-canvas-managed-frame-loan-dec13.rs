mod semio_ui_wgpu_engine_surface {#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum UiFrameStep{Ready}}
mod semio_framework_value {
 pub struct ValueError;
 impl ValueError{pub fn invariant(_:&str)->Self{Self}}
}
mod semio_framework_job {
 #[derive(Clone,Copy,Default)]pub struct RetainedCloneGrant{pub maximum_items:usize,pub maximum_copy_bytes:usize,pub maximum_capacity_bytes:usize,pub maximum_release_bytes:usize,pub maximum_depth:usize}
 #[derive(Clone,Copy,Default)]pub struct RetainedCloneProgress{pub copied_items:usize,pub copied_bytes:usize}
 #[derive(Debug)]pub struct OriginalTurnFailure;
 impl From<crate::semio_framework_value::ValueError> for OriginalTurnFailure{fn from(_:crate::semio_framework_value::ValueError)->Self{Self}}
 pub struct StepContext<'a>{pub grant:RetainedCloneGrant,pub used:usize,pub mode:u8,pub marker:std::marker::PhantomData<&'a ()>}
 impl StepContext<'_>{
  pub fn retained_grant(&self)->RetainedCloneGrant{self.grant}
  pub fn charge_retained_item(&mut self,bytes:usize,_:usize,_:usize)->Result<bool,OriginalTurnFailure>{if self.grant.maximum_items==0||self.grant.maximum_copy_bytes<bytes{return Ok(false)}self.grant.maximum_items-=1;self.grant.maximum_copy_bytes-=bytes;self.used+=1;Ok(true)}
  pub fn consume_retained(&mut self,p:RetainedCloneProgress)->Result<(),OriginalTurnFailure>{if self.mode==4||p.copied_items>self.grant.maximum_items||p.copied_bytes>self.grant.maximum_copy_bytes{return Err(OriginalTurnFailure)}self.grant.maximum_items-=p.copied_items;self.grant.maximum_copy_bytes-=p.copied_bytes;self.used+=p.copied_items;Ok(())}
  pub fn with_retained_loan<T>(&mut self,grant:RetainedCloneGrant,f:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->Result<T,OriginalTurnFailure>{let mut child=StepContext{grant,used:0,mode:self.mode,marker:std::marker::PhantomData};let result=f(&mut child);self.grant.maximum_items-=child.used;self.grant.maximum_copy_bytes-=grant.maximum_copy_bytes-child.grant.maximum_copy_bytes;self.used+=child.used;if self.mode==3{panic!("loan interrupted")}else if self.mode==2{Err(OriginalTurnFailure)}else{result}}
  pub fn lend_same_source_decoder_turn<T:Copy>(&mut self,_:&mut (),_:RetainedCloneGrant,_:&mut Option<()>,_:&mut Option<()>,f:impl FnOnce(&mut StepContext<'_>)->Result<T,OriginalTurnFailure>)->Result<(Result<T,OriginalTurnFailure>,(),()),OriginalTurnFailure>{let result=f(self);if self.mode==1{Err(OriginalTurnFailure)}else{Ok((result,(),()))}}
 }
}
use semio_framework_job::{OriginalTurnFailure,RetainedCloneGrant,RetainedCloneProgress,StepContext};
use semio_ui_wgpu_engine_surface::UiFrameStep;
struct DecoderOwner{decoder:(),scope:Option<()>,receipt:Option<()>,inner:Option<OriginalTurnFailure>,outer:Option<OriginalTurnFailure>,producer:Option<OriginalTurnFailure>,frame:Option<OriginalTurnFailure>,admitted:bool}
impl DecoderOwner{
 fn is_admitted(&self)->bool{self.admitted}fn admit_on_step(&mut self,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{self.admitted=true;Ok(true)}
 fn failure_slot_mut(&mut self)->&mut Option<OriginalTurnFailure>{&mut self.inner}fn frame_receipt_slot_mut(&mut self)->&mut Option<OriginalTurnFailure>{&mut self.frame}
 fn has_refusals(&self)->bool{self.inner.is_some()||self.outer.is_some()||self.producer.is_some()||self.frame.is_some()||self.scope.is_some()||self.receipt.is_some()}
 fn turn_parts_mut(&mut self)->Option<(&mut (),&mut Option<()>,&mut Option<()>,&mut Option<OriginalTurnFailure>,&mut Option<OriginalTurnFailure>,&mut Option<OriginalTurnFailure>)>{if self.has_refusals(){None}else{Some((&mut self.decoder,&mut self.scope,&mut self.receipt,&mut self.inner,&mut self.outer,&mut self.producer))}}
}
#[derive(PartialEq,Eq,Debug)]enum UiDocumentFramePhase{Paint,Fault}
struct Cursor{native_decoder:DecoderOwner,native_frame_receipt:Option<RetainedCloneProgress>,native_frame_paint:Option<UiFrameStep>,native_frame_receipt_attempted:bool,native_favor_frame:bool,phase:UiDocumentFramePhase,producer:Option<()>}
struct FrameworkSceneHost<'a,'b>{candidate_document_generation:Option<u64>,candidate_window_generation:Option<u64>,original_step:&'a mut StepContext<'b>,producer:&'a mut Option<()>,producer_failure:Option<&'a mut Option<OriginalTurnFailure>>,managed_enabled:bool,frame_effects:Option<&'a mut ()>,input:&'a mut (),theme:&'a (),scroll_offsets:&'a mut (),collapsed_sections:&'a mut (),open_selects:&'a mut (),chrome_labels:(),window_id:&'a str,driver_drag:(),document_generation:u64,window_generation:u64,world3d_states:&'a mut (),world_resources:&'a mut ()}
struct Engine{calls:usize}
impl Engine{fn surface_generation(&self,_:&str)->Option<u64>{Some(1)}fn frame_into_step(&mut self,_:&str,_:(),_:(),_:&mut (),_:Option<&()>,host:Option<&mut FrameworkSceneHost<'_, '_>>,_:&mut (),grant:RetainedCloneGrant)->(UiFrameStep,RetainedCloneProgress){self.calls+=1;let host=host.unwrap();assert!(host.producer.is_some()&&host.producer_failure.is_some());assert!(host.original_step.charge_retained_item(1,0,0).unwrap());assert!(grant.maximum_items>0);(UiFrameStep::Ready,RetainedCloneProgress{copied_items:1,copied_bytes:1})}}
struct Ctx<'a>{atlas:&'a mut (),icons:Option<&'a ()>,draw:&'a mut (),input:&'a mut (),theme:&'a (),scroll_offsets:&'a mut (),collapsed_sections:&'a mut (),open_selects:&'a mut ()}
struct Hosts<'a>{chrome_labels:(),world3d_states:&'a mut (),world_resources:&'a mut ()}
fn managed_canvas_paint_loan_enabled()->bool{true}
fn new_cursor()->Cursor{Cursor{native_decoder:DecoderOwner{decoder:(),scope:None,receipt:None,inner:None,outer:None,producer:None,frame:None,admitted:false},native_frame_receipt:None,native_frame_paint:None,native_frame_receipt_attempted:false,native_favor_frame:false,phase:UiDocumentFramePhase::Paint,producer:Some(())}}
fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:100,maximum_copy_bytes:10000,maximum_capacity_bytes:10000,maximum_release_bytes:10000,maximum_depth:8}}
// EXACT_HELPERS
// EXACT_BRANCH
#[test]fn managed_transaction_posts_frame_receipt_and_keeps_failures(){
 for mode in [0,1,2,4]{let mut cursor=new_cursor();let mut step=StepContext{grant:stock(),used:0,mode,marker:std::marker::PhantomData};let mut engine=Engine{calls:0};let mut atlas=();let mut draw=();let mut input=();let theme=();let mut scroll=();let mut collapse=();let mut open=();let mut ctx=Ctx{atlas:&mut atlas,icons:None,draw:&mut draw,input:&mut input,theme:&theme,scroll_offsets:&mut scroll,collapsed_sections:&mut collapse,open_selects:&mut open};let result=run(&mut cursor,&mut step,&mut engine,&mut ctx);assert_eq!(engine.calls,1);assert!(cursor.native_frame_receipt.is_none()&&!cursor.native_frame_receipt_attempted&&cursor.native_frame_paint.is_none());if mode==0{assert!(result);assert_eq!(cursor.phase,UiDocumentFramePhase::Paint)}else{assert!(!result);assert_eq!(cursor.phase,UiDocumentFramePhase::Fault);assert!(cursor.native_decoder.has_refusals())}assert!(step.used>=3);assert!(step.grant.maximum_items<=stock().maximum_items-3);}
}
#[test]fn managed_transaction_keeps_paint_and_receipt_if_enclosing_loan_panics(){let mut cursor=new_cursor();let mut step=StepContext{grant:stock(),used:0,mode:3,marker:std::marker::PhantomData};let mut engine=Engine{calls:0};let mut atlas=();let mut draw=();let mut input=();let theme=();let mut scroll=();let mut collapse=();let mut open=();let mut ctx=Ctx{atlas:&mut atlas,icons:None,draw:&mut draw,input:&mut input,theme:&theme,scroll_offsets:&mut scroll,collapsed_sections:&mut collapse,open_selects:&mut open};assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(||run(&mut cursor,&mut step,&mut engine,&mut ctx))).is_err());assert!(cursor.native_frame_receipt.is_some()&&cursor.native_frame_paint.is_some()&&!cursor.native_frame_receipt_attempted);}
#[test]fn managed_transaction_denies_short_grant_before_paint(){let mut cursor=new_cursor();let mut grant=stock();grant.maximum_items=3;let mut step=StepContext{grant,used:0,mode:0,marker:std::marker::PhantomData};let mut engine=Engine{calls:0};let mut atlas=();let mut draw=();let mut input=();let theme=();let mut scroll=();let mut collapse=();let mut open=();let mut ctx=Ctx{atlas:&mut atlas,icons:None,draw:&mut draw,input:&mut input,theme:&theme,scroll_offsets:&mut scroll,collapsed_sections:&mut collapse,open_selects:&mut open};assert!(!run(&mut cursor,&mut step,&mut engine,&mut ctx));assert_eq!(engine.calls,0);assert!(cursor.native_frame_receipt.is_none()&&cursor.native_frame_paint.is_none());}
