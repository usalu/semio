//! 📂️ `openPdf`: one page of a PDF becomes the whole drawing. Only a person opening a file reaches it; drop and paste insert instead.
use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{ArtifactView,ConfigView,Effect,Emit,Fault,NoConfig,NoConfigMutation};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use crate::import_pdf::{file_request,validate_file};

#[derive(Clone,Debug,Default,PartialEq,semio_framework_value::ToValue,semio_framework_value::FromValue,semio_framework_dsl_record_derive::DslRecord,semio_framework_value::RetireOwned)]
#[dsl(keyword="open-pdf")]
pub struct OpenPdf{#[value(default)] pub payload:String,#[value(default)] pub name:Option<String>,#[value(default)] pub page:Option<usize>}

pub fn request_effect(page:Option<usize>)->Effect{
    use semio_framework_value::ToValue;
    file_request("openPdf",page.map(|page|("page".into(),page.to_value())).into_iter().collect())
}
pub fn validate(input:&OpenPdf)->Result<(),Fault>{
    if !validate_file(&input.payload,input.name.as_deref(),input.page){return Err(Fault::from("drawing.import.pdf-choose"));}
    Ok(())
}
pub fn handle(_payload:&OpenPdf,_doc:&ArtifactView<'_,DrawingSnapshot>,_cfg:&ConfigView<'_,NoConfig>,_session:&mut DrawingSession)->Result<Emit<DrawingMutation,NoConfigMutation>,Fault>{Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Opening a PDF requires its retained admission job"))}
