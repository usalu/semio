//! 📚️ The normative IFC declarations, decoded once from the committed `catalog.ifcpack`.
use semio_s_artifact_stdio_ifc_declarations::{embedded_catalog,IfcCatalog};
use std::sync::OnceLock;
static CATALOG:OnceLock<IfcCatalog>=OnceLock::new();
/// 📖 Resolve the complete retained catalog once, from the embedded catalog resource.
pub fn catalog()->&'static IfcCatalog{CATALOG.get_or_init(build_catalog)}
/// 🧊 Borrow the catalog only when it already exists, so a retained request never causes cold heap construction.
pub fn cached_catalog()->Option<&'static IfcCatalog>{CATALOG.get()}
fn build_catalog()->IfcCatalog{embedded_catalog(include_bytes!("catalog.ifcpack"))}
