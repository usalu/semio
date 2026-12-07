//! 🏭️ The stdio IFC2X3 provider of the BIM IFC interchange contract: the one crate that links the IFC2X3 base codec and its entity catalog for `s.bim.model`, composed only where IFC2X3 bytes are executed (the application subset and the IFC tests).
//! 📎 https://standards.buildingsmart.org/IFC/RELEASE/IFC2x3/TC1/HTML/

use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::io::export::ifc::codec::{compose_ifc2x3, Ifc2x3Documents};
use semio_s_artifact_stdio_contract::part21::Part21Document;
use semio_s_artifact_stdio_ifc_2x3_base::standards::v2x3::subsets::base::io::{decode_ifc2x3, encode_ifc2x3};
use semio_s_artifact_stdio_ifc_2x3_base_model::standards::v2x3::subsets::base::schema::snapshot::{Ifc2x3Snapshot, STDIO_IFC2X3_DOCUMENT_SCHEMA};

/// 🏭️ The IFC2X3 documents of the stdio `s.stdio.ifc@2x3` codec.
pub struct StdioIfc2x3;

impl Ifc2x3Documents for StdioIfc2x3 {
    fn encode(&self, document: Part21Document) -> Result<Vec<u8>, String> {
        encode_ifc2x3(&Ifc2x3Snapshot { schema: STDIO_IFC2X3_DOCUMENT_SCHEMA.into(), document, edm_preamble: None })
    }

    fn decode(&self, bytes: &[u8]) -> Result<Part21Document, String> {
        decode_ifc2x3(bytes).map(|snapshot| snapshot.document)
    }
}

/// 🧩️ Composes [`StdioIfc2x3`] as the IFC2X3 provider of the BIM interchange contract; repeated calls are no-ops.
pub fn compose() {
    compose_ifc2x3(&StdioIfc2x3);
}
