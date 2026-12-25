//! 📚️ Example `🏛️architectural` for artifact `stdio.dwg` — a real, non-trivial fixture (AC1024,
//! ~145KB) for ticket 26/08/10/ARTIFACT-SYSTEM-OVERHAUL-REAL-CODECS-RUNTIME-REUSE-EVOLUTION.
//! The DWG codec projects the real fixture into standard logical drawing and metadata concepts.

use semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::decode_dwg;
use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use store::snapshot::ArtifactDsl;

pub const ID: &str = "architectural";
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Architectural Example", "Architekturbeispiel")
}
pub const ICON: &str = "file";
pub const DOCUMENT_BYTES: &[u8] = include_bytes!("../../🖼️assets/🏛️architectural/🏛️architectural.dwg");

/// 📸️ The decoded architectural drawing.
pub fn snapshot() -> DwgSnapshot {
    decode_dwg(DOCUMENT_BYTES).expect("the committed architectural drawing decodes")
}

pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), snapshot().print_dsl(), ICON)
}
