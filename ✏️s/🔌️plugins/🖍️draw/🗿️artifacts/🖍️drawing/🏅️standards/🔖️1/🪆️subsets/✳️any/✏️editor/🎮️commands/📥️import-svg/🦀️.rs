//! 📥️ SVG import: an arg-less dispatch asks the host for an `.svg` file, a dispatch carrying its text replaces the drawing through the retained admission job.
use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{ArtifactView,ConfigView,Effect,Emit,Fault,NoConfig,NoConfigMutation,RequestId};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;

#[derive(Clone,Debug,Default,PartialEq,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
#[dsl(keyword="import-svg")]
pub struct ImportSvg{#[value(default)] pub payload:String,#[value(default)] pub name:Option<String>}
pub const MAX_SOURCE_BYTES:usize=16_777_216;
/// 📂️ The host file request that comes back as an `importSvg` dispatch carrying the picked file's text.
pub fn request_effect()->Effect{Effect::RequestFileOpen{max_file_bytes:None,req:RequestId(0x5356_4749),accept:"image/svg+xml,.svg".into(),read_as:Some("text".into()),import_action:"importSvg".into(),multiple:false,args:None}}
pub fn request()->Emit<DrawingMutation,NoConfigMutation>{Emit::effect(request_effect())}
pub fn validate(input:&ImportSvg)->Result<(),Fault>{if input.payload.len()>MAX_SOURCE_BYTES||input.name.as_ref().is_some_and(|name|name.len()>1024){return Err(Fault::from("drawing.import.svg-size"));}Ok(())}
pub fn handle(_payload:&ImportSvg,_doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,_session:&mut DrawingSession)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault>{Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "SVG import requires its retained admission job"))}
