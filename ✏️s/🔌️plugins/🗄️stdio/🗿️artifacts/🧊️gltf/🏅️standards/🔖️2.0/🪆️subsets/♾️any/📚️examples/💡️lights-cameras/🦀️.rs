//! 📚️ Example `lights-cameras` for stdio.gltf: a generated glTF 2.0 binary (`🖼️assets/🧊️lights-cameras.glb`), produced by the ticket generator and accepted by three.js, @gltf-transform/core and gltf-validator.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

/// 🏷️ Stable example id for the navbar picker / `setActiveExample`.
pub const ID: &str = "lights-cameras";

/// 🗣️ Localized picker label.
pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Lights and cameras", "Lichter und Kameras")
}

/// 🖼️ Icon id.
pub const ICON: &str = "cube";

/// 🧊️ The generated `.glb` bytes, embedded at build time.
pub const BYTES: &[u8] = include_bytes!("🖼️assets/🧊️lights-cameras.glb");

/// 🧬️ Decodes [`BYTES`] through the real `.glb` container codec.
pub fn decoded_snapshot() -> semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot {
    semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::decode_glb(BYTES).unwrap_or_else(|error| panic!("{ID} example decodes: {error}"))
}

/// 📄️ Full-fidelity JSON serialization of the decoded snapshot, produced on demand.
fn document_json() -> String {
    semio_framework_pack_json::to_json_string(&decoded_snapshot())
}

/// 📚️ Canonical example source for `App::example_source`, deferred until something asks for the document.
pub fn source() -> ExampleSource {
    ExampleSource::deferred(ID, label(), ICON, ".glb", BYTES, document_json)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
