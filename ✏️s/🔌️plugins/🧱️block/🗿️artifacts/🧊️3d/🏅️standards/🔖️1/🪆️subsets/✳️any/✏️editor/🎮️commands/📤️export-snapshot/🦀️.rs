//! 📤️ `export-snapshot` command: the block as JSON, ZIP or text, or the shown representations as a mesh or picture.

use semio_s_artifact_block_3d_io_write::serializers::artifacts::{json::v_rfc8259::any::json_text, txt::v_utf_8::any::dsl_text, zip::v2_0::any::zip_bytes};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_editor_config::{block3d_window_view, Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_editor_modes::world::{arrangement_offset, visible_representations};
use semio_framework::kernel::Effect;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_plugin_block_exchange::{file_stem, language, mesh_export::{mesh_parts_at_revision, shown_meshes, ShownMesh, MESH_FILE_FORMATS, MESH_PARTS_FORMAT}, mesh_notice, mesh_reference::is_stored_mesh, publication, requested_format, Language, Publication, Templates};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "exportSnapshot")]
pub struct ExportSnapshot {
    #[value(default)]
    pub format: String,
    #[value(default)]
    pub retained_zip_transport: Option<String>,
}

/// 👁️ Every representation with a mesh, at the origin of its own.
fn every_mesh(snapshot: &Block3dSnapshot) -> Vec<ShownMesh<'_>> {
    shown_meshes(&snapshot.representations.iter().map(|representation| (representation, [0.0; 3])).collect::<Vec<_>>(), &[], None)
}

/// 👁️ What one window shows a mesh export of: the selected surfaces, else the active representation, else all it shows.
pub fn window_meshes<'a>(snapshot: &'a Block3dSnapshot, config: &Block3dConfig, window_id: &str, selected: &[String]) -> Vec<ShownMesh<'a>> {
    let view = block3d_window_view(config, window_id);
    let visible: Vec<_> = visible_representations(snapshot, &view).into_iter().enumerate().map(|(index, representation)| (representation, arrangement_offset(&view.arrangement, index, view.spacing))).collect();
    shown_meshes(&visible, selected, config.active_representation_id.as_deref())
}

/// 📤️ [`export_shown`] of a window that hides nothing, with no selection and no active representation.
pub fn export_publication(snapshot: &Block3dSnapshot, format: &str, locale: &str) -> Result<Publication, Fault> {
    export_shown(snapshot, &every_mesh(snapshot), format, locale)
}

/// 📤️ The file of one format and how it leaves the editor, with the notice of what it does not hold in the view's language.
/// A mesh format holds `shown`.
pub fn export_shown(snapshot: &Block3dSnapshot, shown: &[ShownMesh<'_>], format: &str, locale: &str) -> Result<Publication, Fault> {
    export_shown_at_revision(snapshot, shown, format, locale, None)
}

pub fn export_shown_at_revision(snapshot: &Block3dSnapshot, shown: &[ShownMesh<'_>], format: &str, locale: &str, revision: Option<[u8; 32]>) -> Result<Publication, Fault> {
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
    if MESH_FILE_FORMATS.contains(&format.as_str()) {
        let language = language(locale);
        return match mesh_parts_at_revision(shown, &format, revision) {
            Ok(parts) => {
                let others = snapshot.representations.len().saturating_sub(shown.len());
                let notice = language.and_then(|language| mesh_notice(&[], others, snapshot.vortices.len(), Templates::Vortices, language));
                publication(filename, MESH_PARTS_FORMAT, parts.as_bytes(), notice)
            }
            Err(refusal) => Ok(Publication::Refused(language.map_or_else(|| refusal.code().to_string(), |language| refusal.message(language)))),
        };
    }
    let left_out = snapshot.representations.iter().any(|representation| representation.mesh_url.as_deref().is_some_and(is_stored_mesh));
    let left_out = language(locale).filter(|_| left_out).map(|language| match language {
        Language::En => "This file does not contain the stored mesh files; download the document to keep them.".to_string(),
        Language::De => "Diese Datei enthält die gespeicherten Netzdateien nicht; lade das Dokument herunter, um sie zu behalten.".to_string(),
    });
    let written = match format.as_str() {
        "json" => Ok((json_text(snapshot).into_bytes(), left_out)),
        "txt" => Ok((dsl_text(snapshot).into_bytes(), left_out)),
        "zip" => zip_bytes(snapshot).map(|bytes| (bytes, left_out)).map_err(|_| match language(locale) {
            Some(Language::En) => "The block could not be written as a ZIP archive; it may be too large.".to_string(),
            Some(Language::De) => "Der Block konnte nicht als ZIP-Archiv geschrieben werden; er ist möglicherweise zu groß.".to_string(),
            None => "block3d.export.zip-refused".to_string(),
        }),
        other => Err(format!("unknown export format {other}")),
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
    if requested_format(&payload.format) == "puzzle-catalog" && payload.retained_zip_transport.is_some() { return Err(Fault::from("retained-catalog-requires-retained-work")); }
    Ok(match export_shown(doc.snapshot, &window_meshes(doc.snapshot, cfg.snapshot, "", &[]), &payload.format, "")? {
        Publication::Inline(effects) => Emit { effects, ..Default::default() },
        Publication::Refused(message) => Emit::effect(Effect::Notify { message }),
        Publication::Segmented(_) => Emit::effect(Effect::Notify { message: format!("{}: block3d.export.download-requires-window", payload.format) }),
    })
}
