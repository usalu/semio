//! 📤️ `export-snapshot` command: the block as JSON, ZIP or text, or all its representations as a mesh or picture.

use semio_s_artifact_block_5d_io_write::serializers::artifacts::{json::v_rfc8259::any::json_text, txt::v_utf_8::any::dsl_text, zip::v2_0::any::archive_of};
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_zip;
use crate::config::{Block5dConfig, Block5dConfigMutation};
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

/// 👁️ Every representation with a mesh: the 5d world has no per-window visibility and no active representation.
fn every_mesh(snapshot: &Block5dSnapshot) -> Vec<ShownMesh<'_>> {
    shown_meshes(&snapshot.representations.iter().map(|representation| (representation, [0.0; 3])).collect::<Vec<_>>(), &[], None)
}

/// 📤️ [`export_shown`] of a window that hides nothing, with no selection and no active representation.
pub fn export_publication(snapshot: &Block5dSnapshot, format: &str, locale: &str) -> Result<Publication, Fault> {
    export_shown(snapshot, &every_mesh(snapshot), format, locale)
}

pub fn export_publication_at_revision(snapshot: &Block5dSnapshot, format: &str, locale: &str, revision: [u8; 32]) -> Result<Publication, Fault> {
    export_shown_at_revision(snapshot, &every_mesh(snapshot), format, locale, Some(revision))
}

/// 📤️ The file of one format and how it leaves the editor, with the notice of what it does not hold in the view's language.
/// A mesh format holds `shown`.
pub fn export_shown(snapshot: &Block5dSnapshot, shown: &[ShownMesh<'_>], format: &str, locale: &str) -> Result<Publication, Fault> {
    export_shown_at_revision(snapshot, shown, format, locale, None)
}

pub fn export_shown_at_revision(snapshot: &Block5dSnapshot, shown: &[ShownMesh<'_>], format: &str, locale: &str, revision: Option<[u8; 32]>) -> Result<Publication, Fault> {
    let format = requested_format(format);
    if format == "puzzle-catalog" {
        let filename = format!("{}.puzzle-catalog.json", file_stem(&snapshot.part_kind.name));
        return match semio_s_artifact_block_5d_io_write::puzzle_catalog::puzzle5d_geometry_json(snapshot) {
            Ok(json) => publication(filename, "json", json.as_bytes(), None),
            Err(error) => {
                let error = if error == "encoded-budget-exceeded" {
                    match semio_s_artifact_block_5d_io_write::puzzle_catalog::puzzle5d_geometry_bundle(snapshot) {
                        Ok(archive) => return publication(format!("{}.puzzle-catalog.zip", file_stem(&snapshot.part_kind.name)), "zip", &archive, None),
                        Err(error) => error,
                    }
                } else { error };
                let message = match language(locale) {
                    Some(Language::De) => format!("Der Block kann nicht als Puzzle-Geometriekatalog exportiert werden ({error})."),
                    Some(Language::En) => format!("This block cannot be exported as a Puzzle geometry catalog ({error})."),
                    None => error.into(),
                };
                Ok(Publication::Refused(message))
            }
        };
    }
    let filename = format!("{}.{format}", file_stem(&snapshot.part_kind.name));
    if MESH_FILE_FORMATS.contains(&format.as_str()) {
        let language = language(locale);
        return match mesh_parts_at_revision(shown, &format, revision) {
            Ok(parts) => {
                let others = snapshot.representations.len().saturating_sub(shown.len());
                let notice = language.and_then(|language| mesh_notice(&[], others, snapshot.grips.len(), Templates::Grips, language));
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
        "zip" => encode_zip(&archive_of(snapshot)).map(|bytes| (bytes, left_out)).map_err(|error| error.to_string()),
        other => Err(format!("unknown export format {other}")),
    };
    match written {
        Ok((bytes, notice)) => publication(filename, &format, &bytes, notice),
        Err(message) => Ok(Publication::Refused(format!("{filename}: {message}"))),
    }
}

/// 📤️ The dispatch without a view or a streaming lane: an inline download, else a notice.
pub fn handle(payload: &ExportSnapshot, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    if requested_format(&payload.format) == "puzzle-catalog" && payload.retained_zip_transport.is_some() { return Err(Fault::from("retained-catalog-requires-retained-work")); }
    Ok(match export_publication(doc.snapshot, &payload.format, "")? {
        Publication::Inline(effects) => Emit { effects, ..Default::default() },
        Publication::Refused(message) => Emit::effect(Effect::Notify { message }),
        Publication::Segmented(_) => Emit::effect(Effect::Notify { message: format!("{}: {}", payload.format, "streamed download requires the editor window") }),
    })
}


#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_pack_json::{JsonMemberPolicy, from_json_str, parse};

    #[test]
    fn puzzle_catalog_download_publishes_exact_geometry_or_a_localized_refusal() {
        let law = parse(include_str!("../../../../../../../../../🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"), JsonMemberPolicy::Reject).unwrap();
        let mut block: Block5dSnapshot = from_json_str(&law["source"].to_string(), JsonMemberPolicy::Reject).unwrap();
        let Publication::Inline(effects) = export_publication(&block, "puzzle-catalog", "en").unwrap() else { panic!("expected inline UTF-8 catalog"); };
        let [Effect::DownloadMediaExport { filename, mime_type, data, encoding }] = effects.as_slice() else { panic!("expected a single catalog download"); };
        assert_eq!(filename, law["download"]["filename"].as_str().unwrap());
        assert_eq!(mime_type, law["download"]["mimeType"].as_str().unwrap());
        assert_eq!(encoding.as_deref(), law["download"]["encoding"].as_str());
        assert!(data.len() <= law["download"]["maximumBytes"].as_u64().unwrap() as usize);
        let by_value = |text: &str| serde_json::from_str::<serde_json::Value>(text).unwrap();
        assert_eq!(by_value(data), by_value(&law["wire"].to_string()));

        block.representations[1].mesh_url = Some("x".repeat(16 * 1024));
        for (locale, term) in [("en", "Puzzle geometry catalog"), ("de", "Puzzle-Geometriekatalog")] {
            let Publication::Refused(message) = export_publication(&block, "puzzle-catalog", locale).unwrap() else { panic!("oversized catalog must produce a notice"); };
            assert!(message.contains(term));
            assert!(message.contains("encoded-budget-exceeded"));
        }
    }
}
