
extern crate self as semio_plugin_decl_app;
extern crate self as semio_framework_value;
use std::marker::PhantomData;
#[derive(Clone,Copy)] enum Input { Action, Media, NaturalPaged, Invalid }
struct Request { tool_id: String, input: Option<Input>, raw_wire: Vec<u8> }
#[derive(Clone,Copy,PartialEq)] enum Body { Custom, Clipboard, Natural, Unknown }
struct EditorApp<T>(PhantomData<T>);
struct Error;
struct ValueError;
enum ValueRefusalKind { UnsupportedOwner }
impl ValueError { fn literal(_:ValueRefusalKind,_:&str)->Error{Error} }
const NATURAL_FILE_PORT: u8=1;
enum ArtifactReservedToolInput { Media { port:u8 } }
mod natural_file_import { pub struct NaturalFileImportWork<T>(pub std::marker::PhantomData<T>); }
mod tool_contract {
 use super::*;
 pub fn admit_reserved_work<A,W>(request:&mut Option<Request>, body:&mut Option<Body>,_:&mut (),_:&mut())->Result<bool,Error>{
  let _=std::marker::PhantomData::<(A,W)>;
  if body.is_some_and(|b|b!=Body::Natural){return Err(Error)}
  if request.is_none() && body.is_none(){return Err(Error)}
  *body=Some(Body::Natural); Ok(true)
 }
}
mod clipboard_work {
 use super::*;
 pub fn admit_editor_clipboard<T>(request:&mut Option<Request>,body:&mut Option<Body>,_:&mut (),_:&mut())->Result<Option<bool>,Error>{
  let _=std::marker::PhantomData::<T>;
  if body.is_some_and(|b|b==Body::Clipboard){return Ok(Some(true))}
  if request.as_ref().is_some_and(|r| matches!(r.input,Some(Input::Action)) && ["copy","cut","paste"].contains(&r.tool_id.as_str())) {
   if body.is_some(){return Err(Error)} *body=Some(Body::Clipboard); return Ok(Some(true))
  }
  Ok(None)
 }
}
struct Harness;
static mut HOOK: u8=0;
impl Harness {
 fn build_reserved_paste_job(request:&mut Option<Request>,body:&mut Option<Body>,_:&mut (),_:&mut())->Result<Option<bool>,Error>{
  let hook=unsafe{HOOK};
  let selected=body.is_some_and(|b|b==Body::Custom)||request.as_ref().is_some_and(|r|r.tool_id=="paste" && matches!(r.input,Some(Input::Action)));
  if !selected{return Ok(None)} if hook==2{return Err(Error)} if hook==0{return Ok(None)} if hook==3{return Ok(Some(false))}
  if body.is_some_and(|b|b!=Body::Custom){return Err(Error)} *body=Some(Body::Custom);Ok(Some(true))
 }
 fn natural_file_codec()->Option<()>{Some(())}
 fn run(request:&mut Option<Request>,body:&mut Option<Body>,construction:&mut (),cx:&mut ())->Result<bool,Error>
{
        if let Some(built) = Self::build_reserved_paste_job(request, body, construction, cx)? {
            return Ok(built);
        }
        if let Some(built) = crate::clipboard_work::admit_editor_clipboard::<Self>(request, body, construction, cx)? {
            return Ok(built);
        }
        if let Some(original)=request.as_ref(){let natural=matches!(&original.input,Some(Input::Media))&&Self::natural_file_codec().is_some();if !natural||!original.raw_wire.is_empty(){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"natural-file import requires its owned declared media and no wire").into())}}
        semio_plugin_decl_app::tool_contract::admit_reserved_work::<EditorApp<Self>,crate::natural_file_import::NaturalFileImportWork<Self>>(request,body,construction,cx)
    }
}
fn main(){
{unsafe{HOOK=1};let mut request=Some(Request{tool_id:"paste".into(),input:Some(Input::Action),raw_wire:vec![]});let mut body=None;let result=Harness::run(&mut request,&mut body,&mut (),&mut ());assert!(matches!(body,Some(Body::Custom)) && result.is_ok(), "fresh-paste-custom");}
{unsafe{HOOK=0};let mut request=Some(Request{tool_id:"paste".into(),input:Some(Input::Action),raw_wire:vec![]});let mut body=None;let result=Harness::run(&mut request,&mut body,&mut (),&mut ());assert!(matches!(body,Some(Body::Clipboard)) && result.is_ok(), "fresh-paste-default");}
{unsafe{HOOK=1};let mut request=None;let mut body=Some(Body::Custom);let result=Harness::run(&mut request,&mut body,&mut (),&mut ());assert!(matches!(body,Some(Body::Custom)) && result.is_ok(), "resumed-paste-custom");}
{unsafe{HOOK=0};let mut request=None;let mut body=Some(Body::Clipboard);let result=Harness::run(&mut request,&mut body,&mut (),&mut ());assert!(matches!(body,Some(Body::Clipboard)) && result.is_ok(), "resumed-paste-default");}
{unsafe{HOOK=0};let mut request=Some(Request{tool_id:"copy".into(),input:Some(Input::Action),raw_wire:vec![]});let mut body=None;let result=Harness::run(&mut request,&mut body,&mut (),&mut ());assert!(matches!(body,Some(Body::Clipboard)) && result.is_ok(), "fresh-copy");}
{unsafe{HOOK=0};let mut request=Some(Request{tool_id:"cut".into(),input:Some(Input::Action),raw_wire:vec![]});let mut body=None;let result=Harness::run(&mut request,&mut body,&mut (),&mut ());assert!(matches!(body,Some(Body::Clipboard)) && result.is_ok(), "fresh-cut");}
{unsafe{HOOK=0};let mut request=Some(Request{tool_id:"natural".into(),input:Some(Input::Media),raw_wire:vec![]});let mut body=None;let result=Harness::run(&mut request,&mut body,&mut (),&mut ());assert!(matches!(body,Some(Body::Natural)) && result.is_ok(), "fresh-natural-media");}
{unsafe{HOOK=0};let mut request=Some(Request{tool_id:"paste".into(),input:Some(Input::Invalid),raw_wire:vec![]});let mut body=None;let result=Harness::run(&mut request,&mut body,&mut (),&mut ());assert!(result.is_err(), "wrong-paste-input");}
{unsafe{HOOK=0};let mut request=None;let mut body=Some(Body::Unknown);let result=Harness::run(&mut request,&mut body,&mut (),&mut ());assert!(result.is_err(), "unknown-body");}
{unsafe{HOOK=0};let mut request=Some(Request{tool_id:"paste".into(),input:Some(Input::Action),raw_wire:vec![]});let mut body=Some(Body::Unknown);let result=Harness::run(&mut request,&mut body,&mut (),&mut ());assert!(result.is_err(), "request-and-foreign-body");}
{unsafe{HOOK=2};let mut request=None;let mut body=Some(Body::Custom);let result=Harness::run(&mut request,&mut body,&mut (),&mut ());assert!(result.is_err(), "custom-retry-fails-closed");}
{unsafe{HOOK=3};let mut request=Some(Request{tool_id:"paste".into(),input:Some(Input::Action),raw_wire:vec![]});let mut body=None;let result=Harness::run(&mut request,&mut body,&mut (),&mut ());assert!(matches!(result,Ok(false)) && request.is_some() && body.is_none(), "fresh-paste-custom-pending");}
println!("extracted glue cases passed");}
