//! 📥️ An equation document written as a web page.

use crate::exchange::Format;
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::io::text::snapshot::write_html_document;
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::schema::snapshot::HtmlSnapshot;
use crate::leaf;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_mathematical_equation_snapshot::EquationSnapshot;

pub const HTML_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.html", standard: StandardId("5"), subset: SubsetId::ANY };

pub struct HtmlIntoEquation;

impl Deserializer<EquationSnapshot> for HtmlIntoEquation {
    const FROM: Dialect = HTML_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut IoRunControl<'_, '_>) -> IoResult<EquationSnapshot> {
        let bytes = leaf::binary("HtmlIntoEquation", payload)?;
        let html = <HtmlSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| leaf::refusal("HtmlIntoEquation", error))?;
        leaf::read("HtmlIntoEquation", Format::Html, write_html_document(&html).as_bytes())
    }
}
