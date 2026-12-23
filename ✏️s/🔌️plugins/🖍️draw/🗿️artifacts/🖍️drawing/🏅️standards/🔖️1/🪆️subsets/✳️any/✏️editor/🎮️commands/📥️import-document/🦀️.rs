//! 📥️ Document import: an arg-less dispatch asks the host for a drawing file, a dispatch carrying its content replaces the drawing through the retained admission job.
use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{ArtifactView,ConfigView,Effect,Emit,Fault,NoConfig,NoConfigMutation,RequestId};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;

#[derive(Clone,Debug,Default,PartialEq,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
#[dsl(keyword="import-document")]
pub struct ImportDocument{#[value(default)] pub payload:String,#[value(default)] pub name:Option<String>}
/// 📏️ The largest file an import reads.
pub const MAX_SOURCE_BYTES:usize=16_777_216;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const MAX_PAYLOAD_BYTES:usize=MAX_SOURCE_BYTES.div_ceil(3)*4+256;
/// 🗂️ The file name extensions the picker and a drop accept.
pub const IMPORT_EXTENSIONS:[&str;6]=[".svg",".dxf",".dwg",".pdf",".txt",".json"];
/// 📂️ The host file request that comes back as an `importDocument` dispatch carrying the picked file.
pub fn request_effect()->Effect{Effect::RequestFileOpen{max_file_bytes:Some(MAX_SOURCE_BYTES as u32),req:RequestId(0x5356_4749),accept:IMPORT_EXTENSIONS.join(","),read_as:Some("dataUrl".into()),import_action:"importDocument".into(),multiple:false,args:None}}
pub fn request()->Emit<DrawingMutation,NoConfigMutation>{Emit::effect(request_effect())}
pub fn validate(input:&ImportDocument)->Result<(),Fault>{if input.payload.len()>MAX_PAYLOAD_BYTES||input.name.as_ref().is_some_and(|name|name.len()>1024){return Err(Fault::from("drawing.import.size"));}Ok(())}
/// 📄️ The file the shell opened, raw text or a `data:…;base64,…` url, as bytes.
pub fn opened_file_bytes(payload:&str)->Result<Vec<u8>,Fault>{
    let Some(rest)=payload.strip_prefix("data:") else{return Ok(payload.as_bytes().to_vec())};
    let (header,body)=rest.split_once(',').ok_or_else(||Fault::from("drawing.import.unreadable"))?;
    let bytes=if header.ends_with(";base64"){base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|_|Fault::from("drawing.import.unreadable"))?}else{body.as_bytes().to_vec()};
    if bytes.len()>MAX_SOURCE_BYTES{return Err(Fault::from("drawing.import.size"));}
    Ok(bytes)
}
pub fn handle(_payload:&ImportDocument,_doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,_session:&mut DrawingSession)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault>{Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Document import requires its retained admission job"))}
