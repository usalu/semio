//! 📥️ `importPdf`: the chosen pages of a PDF join the drawing, one group each. A dispatch without bytes asks the host for a file; dropped, pasted and picked files arrive as a data URL.
use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{ArtifactView,ConfigView,Effect,Emit,Fault,NoConfig,NoConfigMutation,RequestId};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;

/// 📏️ Largest file: the ordinary PDF source ceiling `stdio.pdf` declares for its own reader.
pub const MAXIMUM_FILE_BYTES:usize=16_777_216;
/// 🔤️ Its data URL: four characters per three bytes plus the media type.
pub const MAX_SOURCE_BYTES:usize=22_369_624+128;
pub const MAX_PAGE:usize=1_000_000;
/// 🔤️ Longest typed page range.
pub const MAX_PAGES_TEXT:usize=256;
/// 📚️ Most files one gesture hands over.
pub const MAX_FILES:usize=8;

#[path="🖼️pictures/🦀️.rs"]
pub mod pictures;
#[path="➕️additions/🦀️.rs"]
pub mod additions;

#[derive(Clone,Debug,Default,PartialEq,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
#[dsl(keyword="import-pdf")]
pub struct ImportPdf{#[value(default)] pub payload:String,#[value(default)] pub name:Option<String>,/** 📄️ Pages to import such as "1-3, 5" or "all", the first when absent. */ #[value(default)] pub pages:Option<String>,#[value(default)] pub parent_id:Option<String>,#[value(default)] pub insert_index:Option<usize>,/** 📍️ World point the page is centred on, as where a file was dropped. */ #[value(default)] pub x:Option<f64>,#[value(default)] pub y:Option<f64>}

/// 📎️ One file of a gesture.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct PdfFile<'a>{pub payload:&'a str,pub name:Option<&'a str>}
/// 🔌️ The files of one dispatch, in drop order: the only place that knows how the arguments carry them.
pub fn files(input:&ImportPdf)->Vec<PdfFile<'_>>{vec![PdfFile{payload:&input.payload,name:input.name.as_deref()}]}

/// 📂️ The host file request that comes back as an `action` dispatch carrying the picked file as a data URL beside `args`.
pub fn file_request(action:&str,args:Vec<(String,semio_framework_value::DslValue)>)->Effect{
    let args=(!args.is_empty()).then(||semio_framework_value::DslValue::object(args));
    Effect::RequestFileOpen{max_file_bytes:Some(MAXIMUM_FILE_BYTES as u32),req:RequestId(0x5044_4649),accept:"application/pdf,.pdf".into(),read_as:Some("dataUrl".into()),import_action:action.into(),multiple:false,args}
}
pub fn request_effect(input:&ImportPdf)->Effect{
    use semio_framework_value::ToValue;
    let mut args=Vec::new();
    if let Some(value)=&input.pages{args.push(("pages".into(),value.to_value()));}
    if let Some(value)=&input.parent_id{args.push(("parentId".into(),value.to_value()));}
    if let Some(value)=input.insert_index{args.push(("insertIndex".into(),value.to_value()));}
    if let Some(value)=input.x{args.push(("x".into(),value.to_value()));}
    if let Some(value)=input.y{args.push(("y".into(),value.to_value()));}
    file_request("importPdf",args)
}
pub fn request()->Emit<DrawingMutation,NoConfigMutation>{Emit::effect(request_effect(&ImportPdf::default()))}
/// 🔎️ The base64 body of a data URL; the media type the host names is not trusted.
pub fn body(payload:&str)->Option<&str>{payload.strip_prefix("data:")?.split_once(";base64,").map(|(_,body)|body)}
pub fn validate_file(payload:&str,name:Option<&str>,page:Option<usize>)->bool{
    payload.len()<=MAX_SOURCE_BYTES&&name.is_none_or(|name|name.len()<=1024)&&page.is_none_or(|page|page>=1&&page<=MAX_PAGE)&&(payload.is_empty()||body(payload).is_some())
}
pub fn validate(input:&ImportPdf)->Result<(),Fault>{
    let short=|id:&Option<String>|id.as_ref().is_none_or(|id|!id.is_empty()&&id.len()<=1024);
    if !validate_file(&input.payload,input.name.as_deref(),None)||input.pages.as_ref().is_some_and(|pages|pages.len()>MAX_PAGES_TEXT)||files(input).len()>MAX_FILES||!short(&input.parent_id)||input.x.is_some()!=input.y.is_some()||[input.x,input.y].into_iter().flatten().any(|value|!value.is_finite()){return Err(Fault::from("drawing.import.pdf-choose"));}
    Ok(())
}
pub fn handle(_payload:&ImportPdf,_doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,_session:&mut DrawingSession)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault>{Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "PDF import requires its retained admission job"))}
