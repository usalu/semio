//! 📤️ `export-snapshot` command: the block as JSON, ZIP or text, or its first representation as a mesh or picture.

use semio_s_artifact_block_5d_io_write::serializers::artifacts::{gltf::v2_0::any as gltf, json::v_rfc8259::any::json_text, obj::v3_0::any as obj, ply::v1_0::any as ply, png::v1_2::any as png, stl::v_ascii::any as stl, txt::v_utf_8::any::dsl_text, zip::v2_0::any::archive_of};
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_zip;
use crate::config::{Block5dConfig, Block5dConfigMutation};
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
pub fn export_publication(snapshot: &Block5dSnapshot, format: &str, locale: &str) -> Result<Publication, Fault> {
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
                use semio_s_plugin_block_exchange::Language;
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
            let notice = language(locale).and_then(|language| mesh_notice(&exported.losses, snapshot.representations.len(), snapshot.grips.len(), Templates::Grips, language));
            (exported.bytes, notice)
        }),
        (None, "json") => Ok((json_text(snapshot).into_bytes(), None)),
        (None, "txt") => Ok((dsl_text(snapshot).into_bytes(), None)),
        (None, "zip") => encode_zip(&archive_of(snapshot)).map(|bytes| (bytes, None)).map_err(|error| error.to_string()),
        (None, other) => Err(format!("unknown export format {other}")),
    };
    match written {
        Ok((bytes, notice)) => publication(filename, &format, &bytes, notice),
        Err(message) => Ok(Publication::Refused(format!("{filename}: {message}"))),
    }
}

/// 📤️ The dispatch without a view or a streaming lane: an inline download, else a notice.
pub fn handle(payload: &ExportSnapshot, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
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
        assert_eq!(parse(data, JsonMemberPolicy::Reject).unwrap(), law["wire"]);

        block.representations[1].mesh_url = Some("x".repeat(16 * 1024));
        for (locale, term) in [("en", "Puzzle geometry catalog"), ("de", "Puzzle-Geometriekatalog")] {
            let Publication::Refused(message) = export_publication(&block, "puzzle-catalog", locale).unwrap() else { panic!("oversized catalog must produce a notice"); };
            assert!(message.contains(term));
            assert!(message.contains("encoded-budget-exceeded"));
        }
    }
}
