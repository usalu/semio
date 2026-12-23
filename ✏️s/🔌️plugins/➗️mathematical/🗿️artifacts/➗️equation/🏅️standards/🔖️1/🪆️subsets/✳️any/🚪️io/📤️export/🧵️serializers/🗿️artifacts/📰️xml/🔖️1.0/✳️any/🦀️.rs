//! 📤️ The expression as MathML.

use crate::exchange::Format;
use semio_s_artifact_stdio_xml::XmlSnapshot;
use crate::leaf;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_mathematical_equation_snapshot::EquationSnapshot;

pub const XML_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xml", standard: StandardId("1.0"), subset: SubsetId::ANY };

pub struct EquationIntoXml;

impl Serializer<EquationSnapshot> for EquationIntoXml {
    const INTO: Dialect = XML_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &EquationSnapshot, _: &ArchiveChildren, _control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        leaf::written("EquationIntoXml", from, Format::MathMl, |bytes| XmlSnapshot::import_utf8(&bytes).map(|xml| IoPayload::Binary(<XmlSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&xml))).map_err(|error| error.to_string()))
    }
}
