//! 📥️ A MathML formula.

use crate::exchange::Format;
use semio_s_artifact_stdio_xml::XmlSnapshot;
use crate::leaf;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{Deserializer, IoRunControl};
use semio_s_artifact_mathematical_equation_snapshot::EquationSnapshot;

pub const XML_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.xml", standard: StandardId("1.0"), subset: SubsetId::ANY };

pub struct XmlIntoEquation;

impl Deserializer<EquationSnapshot> for XmlIntoEquation {
    const FROM: Dialect = XML_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn deserialize(payload: &IoPayload, _control: &mut IoRunControl<'_, '_>) -> IoResult<EquationSnapshot> {
        let bytes = leaf::binary("XmlIntoEquation", payload)?;
        let xml = <XmlSnapshot as pack::snapshot::ArtifactPack>::decode_pack(bytes).map_err(|error| leaf::refusal("XmlIntoEquation", error))?;
        let file = xml.export_utf8().map_err(|error| leaf::refusal("XmlIntoEquation", error))?;
        leaf::read("XmlIntoEquation", Format::MathMl, &file)
    }
}
