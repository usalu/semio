//! 📤️ `export-snapshot` command: the block as JSON, ZIP or text, or its first representation as a mesh or picture.

use semio_s_artifact_block_3d_io_write::serializers::artifacts::{gltf::v2_0::any as gltf, json::v_rfc8259::any::json_text, obj::v3_0::any as obj, ply::v1_0::any as ply, png::v1_2::any as png, stl::v_ascii::any as stl, txt::v_utf_8::any::dsl_text, zip::v2_0::any::zip_bytes};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_framework::kernel::Effect;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_plugin_block_exchange::{file_stem, language, mesh_notice, publication, requested_format, Publication, Templates};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "exportSnapshot")]
pub struct ExportSnapshot {
    #[value(default)]
    pub format: String,
}

/// 📤️ The file of one format and how it leaves the editor, with the notice of what it does not hold in the view's language.
pub fn export_publication(snapshot: &Block3dSnapshot, format: &str, locale: &str) -> Result<Publication, Fault> {
    let format = requested_format(format);
    if format == "sbrep" { return crate::export_brep_source::export(snapshot, None, &[], locale); }
    if format == "puzzle-catalog" {
        use semio_s_artifact_block_3d_io_write::puzzle_catalog::{Puzzle3dCatalogTransfer, puzzle3d_catalog_transfer};
        use semio_s_plugin_block_exchange::Language;
        let base = file_stem(&snapshot.object_kind.name);
        return match puzzle3d_catalog_transfer(snapshot) {
            Ok(Puzzle3dCatalogTransfer::Json(json)) => publication(format!("{base}.puzzle-catalog.json"), "json", json.as_bytes(), None),
            Ok(Puzzle3dCatalogTransfer::Zip(zip)) => publication(format!("{base}.puzzle-catalog.zip"), "zip", &zip, None),
            Err(_) => {
                let message = match language(locale) {
                    Some(Language::De) => "Der Puzzle-3D-Katalog enthält ungültige Meshes oder überschreitet die Dateigröße.",
                    Some(Language::En) => "The Puzzle 3D catalog contains invalid meshes or exceeds the file limit.",
                    None => "block3d.puzzle-catalog.unavailable",
                };
                Ok(Publication::Refused(message.into()))
            }
        };
    }
    let filename = format!("{}.{format}", file_stem(&snapshot.object_kind.name));
    let mesh = match format.as_str() {
        "glb" => Some(gltf::serialize_bytes(snapshot)),
        "gltf" => Some(gltf::serialize_document(snapshot)),
        "obj" => Some(obj::serialize_bytes(snapshot)),
        "stl" => Some(stl::serialize_bytes(snapshot)),
        "ply" => Some(ply::serialize_bytes(snapshot)),
        "png" => Some(png::serialize_bytes(snapshot)),
        _ => None,
    };
    let written = match (mesh, format.as_str()) {
        (Some(exported), _) => exported.map(|exported| {
            let notice = language(locale).and_then(|language| mesh_notice(&exported.losses, snapshot.representations.len(), snapshot.vortices.len(), Templates::Vortices, language));
            (exported.bytes, notice)
        }),
        (None, "json") => Ok((json_text(snapshot).into_bytes(), None)),
        (None, "txt") => Ok((dsl_text(snapshot).into_bytes(), None)),
        (None, "zip") => zip_bytes(snapshot).map(|bytes| (bytes, None)).map_err(|error| error.to_string()),
        (None, other) => Err(format!("unknown export format {other}")),
    };
    match written {
        Ok((bytes, notice)) => publication(filename, &format, &bytes, notice),
        Err(message) => Ok(Publication::Refused(format!("{filename}: {message}"))),
    }
}

/// 📤️ The dispatch without a view or a streaming lane: an inline download, else a notice.
pub fn handle(payload: &ExportSnapshot, doc: &ArtifactView<'_, Block3dSnapshot>, cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    if payload.format.eq_ignore_ascii_case("sbrep") {
        return crate::export_brep_source::inline(doc.snapshot, cfg.snapshot.active_representation_id.as_deref(), &[], "");
    }
    Ok(match export_publication(doc.snapshot, &payload.format, "")? {
        Publication::Inline(effects) => Emit { effects, ..Default::default() },
        Publication::Refused(message) => Emit::effect(Effect::Notify { message }),
        Publication::Segmented(_) => Emit::effect(Effect::Notify { message: format!("{}: {}", payload.format, "streamed download requires the editor window") }),
    })
}
