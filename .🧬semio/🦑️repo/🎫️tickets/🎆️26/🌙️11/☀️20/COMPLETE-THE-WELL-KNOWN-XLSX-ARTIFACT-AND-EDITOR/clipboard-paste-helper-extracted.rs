
extern crate self as semio_plugin_decl_app;
extern crate self as semio_framework_job;
use std::{any::Any,marker::PhantomData};
trait ArtifactEditor: Sized+'static {}
struct Editor; impl ArtifactEditor for Editor {}
struct EditorApp<E>(PhantomData<E>);
#[derive(Clone,Copy)] enum ArtifactReservedToolInput { Action{}, Media{} }
struct ArtifactReservedToolJobRequest<A> { tool_id:String, input:Option<ArtifactReservedToolInput>, _a:PhantomData<A> }
struct StepContext<'a>(PhantomData<&'a ()>); struct OriginalConstructionAdmission;
#[derive(Debug)] struct OriginalTurnFailure;
mod tool_contract {
 use super::*;
 pub trait ArtifactReservedJob:Any { }
 impl<T:Any> ArtifactReservedJob for T {}
 pub trait ArtifactReservedWork<A>:'static {}
 pub struct ArtifactReservedRequestJob<A,W>(pub PhantomData<(A,W)>);
 pub fn admit_reserved_work<A:'static,W:ArtifactReservedWork<A>>(source:&mut Option<ArtifactReservedToolJobRequest<A>>,body:&mut Option<Box<dyn ArtifactReservedJob+Send>>,_:&mut OriginalConstructionAdmission,_:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if let Some(b)=body.as_ref(){if source.is_some() || !(&**b as &dyn Any).is::<ArtifactReservedRequestJob<A,W>>(){return Err(OriginalTurnFailure)}return Ok(true)}
  if source.is_none(){return Err(OriginalTurnFailure)} Ok(false)
 }
}
struct Paste; struct Clipboard; struct Foreign;
impl tool_contract::ArtifactReservedWork<EditorApp<Editor>> for Paste {}
impl tool_contract::ArtifactReservedWork<EditorApp<Editor>> for Clipboard {}
impl tool_contract::ArtifactReservedWork<EditorApp<Editor>> for Foreign {}
fn admit_clipboard_work<E: ArtifactEditor, W: semio_plugin_decl_app::tool_contract::ArtifactReservedWork<EditorApp<E>>>(source: &mut Option<ArtifactReservedToolJobRequest<EditorApp<E>>>, body: &mut Option<Box<dyn semio_plugin_decl_app::tool_contract::ArtifactReservedJob + Send>>, construction: &mut semio_framework_job::OriginalConstructionAdmission, cx: &mut StepContext<'_>, accepts: impl FnOnce(&str) -> bool) -> Result<Option<bool>, OriginalTurnFailure> {
    use semio_plugin_decl_app::tool_contract::{ArtifactReservedRequestJob, admit_reserved_work};
    let resumed = body.as_ref().is_some_and(|job| (&**job as &dyn std::any::Any).is::<ArtifactReservedRequestJob<EditorApp<E>, W>>());
    let requested = source.as_ref().is_some_and(|request| matches!(request.input, Some(ArtifactReservedToolInput::Action { .. })) && accepts(request.tool_id.as_str()));
    if !resumed && !requested { return Ok(None); }
    admit_reserved_work::<EditorApp<E>, W>(source, body, construction, cx).map(Some)
}
fn request(id:&str,input:ArtifactReservedToolInput)->Option<ArtifactReservedToolJobRequest<EditorApp<Editor>>>{Some(ArtifactReservedToolJobRequest{tool_id:id.into(),input:Some(input),_a:PhantomData})}
fn owner<W:'static+Send>()->Option<Box<dyn tool_contract::ArtifactReservedJob+Send>>{Some(Box::new(tool_contract::ArtifactReservedRequestJob::<EditorApp<Editor>,W>(PhantomData)))}
fn run<W:tool_contract::ArtifactReservedWork<EditorApp<Editor>>>(r:&mut Option<ArtifactReservedToolJobRequest<EditorApp<Editor>>>,b:&mut Option<Box<dyn tool_contract::ArtifactReservedJob+Send>>)->Result<Option<bool>,OriginalTurnFailure>{
 admit_clipboard_work::<Editor,W>(r,b,&mut OriginalConstructionAdmission,&mut StepContext(PhantomData),|id|id=="paste")
}
fn main(){
 assert!(matches!(run::<Paste>(&mut request("paste",ArtifactReservedToolInput::Action{}),&mut None),Ok(Some(false))));
 assert!(matches!(run::<Paste>(&mut None,&mut owner::<Paste>()),Ok(Some(true))));
 assert!(matches!(run::<Paste>(&mut None,&mut owner::<Foreign>()),Ok(None)));
 assert!(matches!(run::<Paste>(&mut request("paste",ArtifactReservedToolInput::Action{}),&mut owner::<Foreign>()),Err(_)));
 assert!(matches!(run::<Paste>(&mut request("copy",ArtifactReservedToolInput::Action{}),&mut None),Ok(None)));
 assert!(matches!(run::<Paste>(&mut request("paste",ArtifactReservedToolInput::Media{}),&mut None),Ok(None)));
 assert!(matches!(run::<Clipboard>(&mut None,&mut owner::<Clipboard>()),Ok(Some(true))));
 println!("actual Any clipboard helper cases passed");
}
