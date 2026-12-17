mod semio_renderer_wgpu_ui_engine {
 pub mod scene_interaction {pub use crate::producer::CanvasMountedProducerLimits;pub use crate::CanvasMountedPainterSettings;}
 pub mod retained_document_consumer {pub use crate::retained_document_consumer::UiDocumentProducerRetirement;}
}
struct ShellChromeChildCursor {
 phase:u16,window:Option<String>,fault:bool,document:UiDocumentFrameCursor,
 canvas_limits:Option<CanvasMountedProducerLimits>,canvas_pending:Option<Box<dyn UiDocumentProducerRetirement>>,canvas_admission_fault:bool,
}
#[derive(Default)] struct FakeDecoder {failure:Option<OriginalTurnFailure>}
impl FakeDecoder {fn failure_slot_mut(&mut self)->&mut Option<OriginalTurnFailure>{&mut self.failure}}
impl UiDocumentFrameCursor {
 fn phase_name(&self)->&'static str{"ingress"}
 fn retirement_is_empty(&self)->bool{self.producer.is_none()}
 fn frame_decoder_mut(&mut self)->&mut FakeDecoder{&mut self.decoder}
 fn close_original_step(&mut self,_:&mut StepContext<'_>)->Result<semio_framework_job::InteractiveJobCloseStep,OriginalTurnFailure>{assert!(self.producer.is_none());Ok(semio_framework_job::InteractiveJobCloseStep::Complete{progress:Default::default()})}
}

#[test]
fn shell_admission_owns_pending_through_paid_cancel(){
 let mut job=caller();let mut child=ShellChromeChildCursor{phase:3,window:Some("window".to_owned()),fault:false,document:Default::default(),canvas_limits:None,canvas_pending:None,canvas_admission_fault:false};let mut incoming=Some(limits());
 job.turn(STOCK,|cx|{assert!(!child.request_canvas_producer_original_step(&mut incoming,cx)?);Ok(())}).unwrap();assert!(incoming.is_some());
 child.phase=4;job.turn(STOCK,|cx|{assert!(child.request_canvas_producer_original_step(&mut incoming,cx)?);Ok(())}).unwrap();assert!(!child.document_owners_empty());assert!(incoming.is_none());
 for _ in 0..100 {job.turn(STOCK,|cx|{child.document.install_canvas_producer_original_step(&mut child.canvas_limits,&mut child.canvas_pending,cx)?;Ok(())}).unwrap();if child.canvas_pending.is_some(){break}}
 assert!(child.canvas_pending.is_some()&&!child.document_owners_empty());
 let mut denied=STOCK;denied.maximum_items=0;
 job.turn(denied,|cx|cx.with_original_retirement(|cx|{child.close_document_owners_original_step(cx)?;Ok(())})).unwrap();assert!(child.canvas_pending.is_some());
 for _ in 0..1000{if child.document_owners_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{child.close_document_owners_original_step(cx)?;Ok(())})).unwrap()}
 assert!(child.document_owners_empty());job.retire(STOCK);
}

#[test]
fn shell_admission_actual_phase_branch_installs_and_rejects_stale_window(){
 let mut job=caller();let mut child=ShellChromeChildCursor{phase:4,window:Some("window".to_owned()),fault:false,document:Default::default(),canvas_limits:None,canvas_pending:None,canvas_admission_fault:false};let mut incoming=Some(limits());
 job.turn(STOCK,|cx|{assert!(child.request_canvas_producer_original_step(&mut incoming,cx)?);Ok(())}).unwrap();
 for _ in 0..100 {job.turn(STOCK,|cx|{let _=shell_phase_branch(&mut child,"window".to_owned(),cx);Ok(())}).unwrap();if child.document.producer.is_some(){break}}
 assert!(child.document.producer.is_some()&&!child.canvas_admission_fault);
 job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{assert!(cx.charge_retirement_retained_item(std::mem::size_of::<Option<Box<dyn UiDocumentProducerRetirement>>>(),0,0)?);child.canvas_pending=child.document.producer.take();Ok(())})).unwrap();
 for _ in 0..100 {if child.document_owners_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{child.close_document_owners_original_step(cx)?;Ok(())})).unwrap()}
 let mut incoming=Some(limits());job.turn(STOCK,|cx|{assert!(child.request_canvas_producer_original_step(&mut incoming,cx)?);Ok(())}).unwrap();
 job.turn(STOCK,|cx|{assert!(!shell_phase_branch(&mut child,"other".to_owned(),cx));Ok(())}).unwrap();assert!(child.canvas_admission_fault&&child.canvas_limits.is_some());
 for _ in 0..100 {if child.document_owners_empty(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{child.close_document_owners_original_step(cx)?;Ok(())})).unwrap()}assert!(child.document_owners_empty());job.retire(STOCK);
}
