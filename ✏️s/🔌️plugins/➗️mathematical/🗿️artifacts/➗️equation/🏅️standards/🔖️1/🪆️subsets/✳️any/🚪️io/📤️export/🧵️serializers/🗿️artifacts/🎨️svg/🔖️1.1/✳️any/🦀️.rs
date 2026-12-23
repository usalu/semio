//! 📤️ The equation drawn as SVG.

use crate::exchange::drawing::drawing;
use semio_framework::io_schema::IoOutcome;
use semio_s_artifact_stdio_semio_drawing_svg_export::svg_from_drawing;
use crate::leaf;
use semio_framework::io_schema::{IoFidelity, IoPayload, IoResult};
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_s_artifact_mathematical_equation_snapshot::{equation_carrier_snapshot, EquationSnapshot};

pub const SVG_DIALECT: Dialect = Dialect { artifact_kind: "s.stdio.svg", standard: StandardId("1.1"), subset: SubsetId::ANY };

pub struct EquationIntoSvg;

impl Serializer<EquationSnapshot> for EquationIntoSvg {
    const INTO: Dialect = SVG_DIALECT;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &EquationSnapshot, _: &ArchiveChildren, _control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let (picture, losses) = drawing(&equation_carrier_snapshot(from));
        let svg = svg_from_drawing(&picture).map_err(|error| leaf::refusal("EquationIntoSvg", error.into_value_error().map_or_else(|transport| transport.to_string(), |value| value.to_string())))?;
        Ok(IoOutcome { value: IoPayload::Binary(pack::snapshot::ArtifactPack::encode_pack(&svg.value)), diagnostics: leaf::diagnostics(&losses) })
    }
}
