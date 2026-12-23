//! 📤️ The readable document as a web page.

use crate::exchange::Format;
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::io::text::snapshot::parse_html_document;
use semio_s_artifact_stdio_html_snapshot::standards::v5::subsets::any::schema::snapshot::HtmlSnapshot;
use crate::leaf;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_mathematical_equation_snapshot::EquationSnapshot;

pub const HTML_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.html", standard: StandardId("5"), subset: SubsetId::ANY };

pub struct EquationIntoHtml;

impl Serializer<EquationSnapshot> for EquationIntoHtml {
    const INTO: Dialect = HTML_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &EquationSnapshot, _: &ArchiveChildren, _control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        leaf::written("EquationIntoHtml", from, Format::Html, |bytes| String::from_utf8(bytes).map_err(|error| error.to_string()).and_then(|text| parse_html_document(&text).map_err(|error| error.to_string())).map(|html| IoPayload::Binary(<HtmlSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&html))))
    }
}
