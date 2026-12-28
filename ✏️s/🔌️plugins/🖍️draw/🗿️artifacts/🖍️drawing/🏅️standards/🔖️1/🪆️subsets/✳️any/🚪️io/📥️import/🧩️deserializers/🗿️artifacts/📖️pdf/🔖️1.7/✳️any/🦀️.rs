//! 📥️ Editable PDF import: the first page of a PDF 1.7 document as draw layers.
#[path="📄️document/🦀️.rs"]
pub mod document;

use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_os_kernel::io::io_mechanism::Deserializer;
use {semio_framework_artifact_reference::Dialect,semio_framework::io_schema::IoError,semio_framework::io_schema::IoFidelity,semio_framework::io_schema::IoOutcome,semio_framework::io_schema::IoPayload,semio_framework::io_schema::IoResult};
use {semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
pub const PDF_DIALECT:Dialect=Dialect {artifact_kind:"s.stdio.pdf",standard:StandardId("1.7"),subset:SubsetId::ANY};
pub struct PdfIntoDraw;
impl Deserializer<DrawingSnapshot> for PdfIntoDraw {
    const FROM:Dialect=PDF_DIALECT;
    const FIDELITY:IoFidelity=IoFidelity::Semantic;
    async fn deserialize(payload:&IoPayload, control: &mut semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>)->IoResult<DrawingSnapshot> {
        let error=|message:String|IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,message));
        let IoPayload::Binary(bytes)=payload else {return Err(error("drawing.import.pdf-unreadable".into()));};
        let identity=semio_s_artifact_draw_drawing_io::text::identity::publication::admit_identity(semio_s_artifact_draw_drawing_model::identity::DrawingIdentityKind::Pdf,&[bytes.as_slice()],control.encode().map_err(IoError::from_value_error)?).map_err(IoError::from_value_error)?;
        let refused=|refusal:document::program::PdfRefusal|error(refusal.code().into());
        control.checkpoint().map_err(IoError::from_value_error)?;
        let program=document::stdio::read_pdf_page_program(bytes,None,||control.checkpoint().map_err(|_|document::program::PdfRefusal::Cancelled)).map_err(refused)?;
        let mut job=document::PdfImportJob::new(program,&identity.key().to_string_owner(),Default::default()).map_err(refused)?;
        while !job.advance(64).map_err(refused)?.done {control.checkpoint().map_err(IoError::from_value_error)?;}
        job.take().map(|(snapshot,_)|IoOutcome::clean(snapshot)).map_err(refused)
    }
}
