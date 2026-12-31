//! 📤️ Remodeling play app commands — `export-model`: downloads the document in the chosen format and says what the file
//! does not hold. The formats and their losses live in `🚪️io/🔀️exchange`.

use crate::editor::remodeling::commands::import_model_file::{exchange_fault, notify};
use semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::terminology::remodeling_labels;
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::exchange::{export_file, Omission};
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, NoConfig, NoConfigMutation, ViewModel};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_framework_value_derive::{FromValue, ToValue};

/// 🏘️ The explicitly separate original example download.
pub const ORIGINAL_ASSEMBLY_FORMAT: &str = "authored-two-dwellings-source";
/// 🏷️ English and German descriptions distinguish the source from document edits.
pub const ORIGINAL_ASSEMBLY_EN: &str = "Two-dwelling example · original instanced GLB";
pub const ORIGINAL_ASSEMBLY_DE: &str = "Zweifamilienhaus · Original-GLB mit Instanzen";

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "export-model")]
pub struct ExportModel {
    pub format: String,
}

/// 📤️ Downloads the document in the chosen format and says what the file does not hold.
pub fn handle_viewed(payload: &ExportModel, doc: &ArtifactView<'_, RemodelingSnapshot>, view: Option<&ViewModel>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let format = payload.format.trim().to_ascii_lowercase();
    if format == ORIGINAL_ASSEMBLY_FORMAT {
        let bytes = semio_s_artifact_remodel_remodeling_examples::examples::components::TWO_DWELLINGS_SOURCE_GLB;
        return Ok(Emit::effect(Effect::DownloadMediaExport { filename: "two-dwellings-original-instanced.glb".into(), mime_type: "model/gltf-binary".into(), data: base64_codec::base64_standard_encode(bytes), encoding: Some("base64".into()) }));
    }
    if format == "glb" && doc.snapshot.component_assembly.is_some() {
        let bytes = semio_s_artifact_remodel_remodeling_write::standards::v1::subsets::any::io::export::serializers::artifacts::gltf::v2_0::any::export_component_assembly_glb(doc.snapshot)
            .map_err(|error| exchange_fault(&semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::exchange::ExchangeError::Codec(error), &format, view))?;
        return Ok(Emit::effect(Effect::DownloadMediaExport { filename: "remodeling.glb".into(), mime_type: "model/gltf-binary".into(), data: base64_codec::base64_standard_encode(&bytes), encoding: Some("base64".into()) }));
    }
    let file = export_file(doc.snapshot, &format).map_err(|error| exchange_fault(&error, &format, view))?;
    let labels = view.map(remodeling_labels);
    let notice = labels.filter(|_| !file.omitted.is_empty()).map(|labels| {
        let parts = file.omitted.iter().map(|omission| match omission {
            Omission::Project => labels.omitted_project.as_str(),
            Omission::PointClouds => labels.omitted_point_clouds.as_str(),
            Omission::Faces => labels.omitted_faces.as_str(),
            Omission::Texture => labels.omitted_texture.as_str(),
            Omission::Colours => labels.omitted_colours.as_str(),
            Omission::Geometry => labels.omitted_geometry.as_str(),
        }).collect::<Vec<_>>().join(", ");
        notify(labels.export_omitted.fill(&[("name", &file.name), ("parts", &parts)]).into_string())
    });
    let (data, encoding) = match String::from_utf8(file.bytes) {
        Ok(text) => (text, None),
        Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    let mut emit = Emit::effect(Effect::DownloadMediaExport { filename: file.name, mime_type: file.mime.to_string(), data, encoding });
    emit.effects.extend(notice);
    Ok(emit)
}

/// 📤️ `exportModel` without a presentation context.
pub fn handle(payload: &ExportModel, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    handle_viewed(payload, doc, None)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
