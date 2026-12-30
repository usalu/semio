//! 🏷️ Source-bound paid capture of one typed tool tag.
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_emission::ActionMeta;
use semio_plugin_tool_machine::{ToolTag,OriginalToolTagCapture,OriginalToolTagSource,OriginalToolWindow};
use semio_framework_value::{DslValue,ValueError,ValueRefusalKind,RetainedCloneProgress,RetainedCloneStep};
use semio_framework_job::{StepContext,OriginalTurnFailure,OriginalConstructionAdmission,close_original_retained_step};
use crate::OriginalTypingDispatch;

/// 🪢️ Captures a selected tag using only its caller-owned slots and live source.
pub fn capture_original_tool_tag<A:ArtifactApp>(app:Option<&str>,action:&str,args:Option<&DslValue>,meta:&ActionMeta,cx:&mut StepContext<'_>,output:&mut Option<ToolTag>,ready:&mut bool,typing:&mut OriginalTypingDispatch<A>,capture:&mut Option<Box<OriginalToolTagCapture>>,admission:&mut OriginalConstructionAdmission)->Result<bool,OriginalTurnFailure>{
  if *ready{return Ok(true)}
  let selected=semio_plugin_tool_machine::original_tool_tag_selection(args);
  let Some((value,kind))=selected else{if capture.is_some(){return Ok(false)}if output.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"plain original tool source has occupied tag output").into())}if typing.unit(cx,semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<bool>(),depth:1,..Default::default()})?{*ready=true;}return Ok(*ready)};
  let window=match meta.view_state.as_deref().and_then(|view|view.window_id.as_deref()){Some(window)=>OriginalToolWindow::Window(window),None=>OriginalToolWindow::Global};
  let source=OriginalToolTagSource{window,app:app.ok_or_else(||ValueError::invariant("selected tag has no app identity"))?,action,value,kind};
  if capture.as_ref().is_some_and(|owner|!owner.accepts(source,cx)){return Ok(false)}
  if let Some(owner)=capture.as_mut(){if owner.complete(){if output.is_none(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original captured tag output was removed before source close").into())}if !owner.terminal_is_empty(){cx.with_original_retirement(|same|owner.close_step(same))?;return Ok(false)}let mut d=owner.shell_close_demands();d.copy_bytes+=2*std::mem::size_of::<bool>();let mut done=false;cx.with_original_retirement(|same|close_original_retained_step(same,d,|_|{let result:Result<_,semio_framework_value::ValueError>=(||{capture.take();*ready=true;done=true;Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,released_bytes:d.release_bytes,..Default::default()}))})();semio_framework_value::RetainedWorkOutcome{result,work:1}}))?;return Ok(done)}}
  if capture.is_none(){if output.is_some(){return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original tag capture requires an empty retained output").into())}OriginalToolTagCapture::admit(source,cx,admission,capture)?;return Ok(false)}
  if !capture.as_ref().unwrap().accepts(source,cx){return Ok(false)}
  capture.as_mut().unwrap().advance(source,output,cx)?;Ok(false)
}
