//! 📚️ The normative IFC declarations, decoded once from the committed `catalog.ifcpack`.
use semio_s_artifact_stdio_ifc_declarations::{embedded_catalog,IfcCatalog};
pub fn build_catalog()->IfcCatalog{embedded_catalog(include_bytes!("catalog.ifcpack"))}
