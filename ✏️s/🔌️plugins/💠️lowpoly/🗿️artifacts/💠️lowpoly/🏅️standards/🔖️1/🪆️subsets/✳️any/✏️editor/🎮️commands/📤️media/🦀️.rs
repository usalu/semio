//! 📤️ Lowpoly play app commands — files in and out: `exportMesh` answers a `DownloadMediaExport`, `loadMeshRequest` a `RequestFileOpen` the shell answers with
//! `importMeshFile`, which adds to the scene or replaces it as one undoable edit. The formats live in `🚪️io`; the shell bounds the file, shows progress and cancels.

extern crate semio_framework_value_derive as value_derive;

use semio_plugin::{MediaClass, MediaForm, MediaType};
use semio_ui_locale::LocalizedLabel;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LOWPOLY_DOCUMENT_SCHEMA;

use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use semio_s_artifact_lowpoly_lowpoly_config::{LowpolyConfig, LowpolyConfigMutation};
use semio_s_artifact_lowpoly_lowpoly_io::exchange::{export_file, place_import, read_import, ExportLoss, ExportedFile, ImportLoss, Parsed, IMPORT_EXTENSIONS};
use semio_s_artifact_lowpoly_lowpoly_io::scene::{ExportOptions, SceneError, UpAxis};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_lowpoly_lowpoly_mut_objects::{create_object::CreateObject, delete_group::DeleteGroup, delete_object::DeleteObject};
use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyScratch;
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::{lowpoly_play_labels, LowpolyLabels};
use semio_framework::kernel::Effect;
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, ViewModel};
#[cfg(test)]
use serde::{Deserialize, Serialize};

/// 📦️ The file-open request id the shell echoes back on `importMeshFile`.
pub const LOWPOLY_MESH_FILE_OPEN_REQUEST: u64 = 1_301;
/// 📏️ The largest file the picker or a drop hands over.
pub const LOWPOLY_MESH_FILE_RAW_BYTES: u32 = 8 * 1024 * 1024;
/// 🧮️ The largest payload string: the raw ceiling as a base64 data url.
pub const LOWPOLY_MESH_FILE_BYTES: usize = (LOWPOLY_MESH_FILE_RAW_BYTES as usize).div_ceil(3) * 4 + 256;

/// 📁️ What the file picker accepts for an import.
pub fn mesh_file_accept() -> String {
    IMPORT_EXTENSIONS.join(",")
}

pub fn media_fault(error: SceneError) -> Fault {
    error.problem.fault(error.to_string())
}

/// 📥️ The file the shell opened — raw text, or a `data:…;base64,…` url — as bytes.
pub fn opened_file_bytes(payload: &str) -> Result<Vec<u8>, Fault> {
    let Some(rest) = payload.strip_prefix("data:") else { return Ok(payload.as_bytes().to_vec()) };
    let (header, body) = rest.split_once(',').ok_or_else(|| media_fault(SceneError::unreadable("data url without a payload")))?;
    if header.ends_with(";base64") {
        base64_codec::base64_standard_decode(body.trim().as_bytes()).map_err(|error| media_fault(SceneError::unreadable(error.to_string())))
    } else {
        Ok(body.as_bytes().to_vec())
    }
}

/// 📤️ The download of one exported file: text stays text, everything else travels as base64.
pub fn download_effect(file: ExportedFile) -> Effect {
    let (data, encoding) = match String::from_utf8(file.bytes) {
        Ok(text) => (text, None),
        Err(error) => (base64_codec::base64_standard_encode(error.as_bytes()), Some("base64".to_string())),
    };
    Effect::DownloadMediaExport { filename: file.name, mime_type: file.mime.to_string(), data, encoding }
}

/// 📥️ The edit that imports `name` (new objects beside the existing ones, or in place of them and their groups when
/// `replace`) and what it left out; `seed` is the authoring seed the new ids are minted from.
pub fn import_mutations(snapshot: &LowpolySnapshot, name: &str, bytes: &[u8], replace: bool, seed: &str) -> Result<(Vec<LowpolyMutation>, Vec<ImportLoss>), SceneError> {
    parsed_mutations(snapshot, read_import(name, bytes)?, replace, seed)
}

/// 📥️ [`import_mutations`] of an already read file.
pub fn parsed_mutations(snapshot: &LowpolySnapshot, parsed: Parsed, replace: bool, seed: &str) -> Result<(Vec<LowpolyMutation>, Vec<ImportLoss>), SceneError> {
    let (removed, existing): (&[_], &[_]) = if replace { (snapshot.objects.as_slice(), &[]) } else { (&[], snapshot.objects.as_slice()) };
    let imported = place_import(parsed, existing, seed)?;
    let emptied = if replace { snapshot.groups.as_slice() } else { &[] };
    let mut mutations: Vec<LowpolyMutation> = emptied.iter().rev().map(|group| LowpolyMutation::DeleteGroup(DeleteGroup { id: group.id.clone() })).collect();
    mutations.extend(removed.iter().rev().map(|object| LowpolyMutation::DeleteObject(DeleteObject { id: object.id.clone() })));
    mutations.extend(imported.objects.into_iter().enumerate().map(|(offset, object)| LowpolyMutation::CreateObject(CreateObject { index: existing.len() + offset, object })));
    Ok((mutations, imported.losses))
}

fn export_loss_label(labels: &LowpolyLabels, loss: ExportLoss) -> &str {
    match loss {
        ExportLoss::Picture => labels.loss_picture.as_str(),
        ExportLoss::Faces => labels.faces.as_str(),
        ExportLoss::NGons => labels.loss_ngons.as_str(),
        ExportLoss::Names => labels.loss_names.as_str(),
        ExportLoss::Transforms => labels.loss_transforms.as_str(),
        ExportLoss::Uvs => labels.loss_uvs.as_str(),
        ExportLoss::Colors => labels.loss_colors.as_str(),
        ExportLoss::Paint => labels.loss_paint.as_str(),
        ExportLoss::PaintLayers => labels.paint_layers.as_str(),
        ExportLoss::Textures => labels.loss_textures.as_str(),
        ExportLoss::Smoothing => labels.loss_smoothing.as_str(),
        ExportLoss::Options => labels.loss_options.as_str(),
    }
}

/// 📣️ The notice naming what an exported file does not hold; a headless run has no presentation context.
pub fn export_notice(file: &ExportedFile, view: Option<&ViewModel>) -> Option<Effect> {
    let view = view.filter(|_| !file.losses.is_empty())?;
    let labels = lowpoly_play_labels(view);
    let list = file.losses.iter().map(|loss| export_loss_label(labels, *loss)).collect::<Vec<_>>().join(", ");
    Some(Effect::Notify { message: labels.export_losses.fill(&[("name", &file.name), ("losses", &list)]).into_string() })
}

/// 📣️ The notice naming what an import left out or merged.
pub fn import_notice(name: &str, losses: &[ImportLoss], view: Option<&ViewModel>) -> Option<Effect> {
    let view = view.filter(|_| !losses.is_empty())?;
    let labels = lowpoly_play_labels(view);
    let list = losses
        .iter()
        .map(|loss| match loss {
            ImportLoss::Skipped { kinds, count } => labels.import_skipped.fill(&[("count", &count.to_string()), ("kinds", kinds)]).into_string(),
            ImportLoss::DroppedFaces(count) => labels.import_dropped_faces.fill(&[("count", &count.to_string())]).into_string(),
            ImportLoss::MergedParts(count) => labels.import_merged_parts.fill(&[("count", &count.to_string())]).into_string(),
        })
        .collect::<Vec<_>>()
        .join(" ");
    Some(Effect::Notify { message: format!("{name}: {list}") })
}

//#region 🔖️ExportMesh
pub mod export_mesh {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "export-mesh")]
    pub struct ExportMesh {
        pub format: String,
        #[value(default)]
        pub selection_only: Option<bool>,
        #[value(default)]
        pub scale: Option<f32>,
        #[value(default)]
        pub up_axis: Option<String>,
        #[value(default)]
        pub triangulate: Option<bool>,
        #[value(default)]
        pub apply_transforms: Option<bool>,
    }

    /// 🎛️ The export options the arguments ask for; a selection export takes the selected objects, else the object holding the selected components.
    pub fn options(payload: &ExportMesh, selected: &[String], holder: Option<&str>) -> Result<ExportOptions, SceneError> {
        let selection = match payload.selection_only {
            Some(true) => {
                let ids: Vec<String> = if selected.is_empty() { holder.map(str::to_string).into_iter().collect() } else { selected.to_vec() };
                if ids.is_empty() {
                    return Err(SceneError::new(LowpolyFaultKind::MediaEmpty, "nothing is selected"));
                }
                Some(ids)
            }
            _ => None,
        };
        let up_axis = match payload.up_axis.as_deref() {
            Some("z") => UpAxis::Z,
            _ => UpAxis::Y,
        };
        Ok(ExportOptions { selection, scale: payload.scale.unwrap_or(1.0), up_axis, triangulate: payload.triangulate.unwrap_or(false), apply_transforms: payload.apply_transforms.unwrap_or(false) })
    }

    pub fn handle(payload: &ExportMesh, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        handle_in_view(payload, doc, cfg, ctx, None)
    }

    /// 📤️ The download, and in a window the notice of what the format does not hold.
    pub fn handle_in_view(payload: &ExportMesh, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, ctx: &mut LowpolyScratch, view: Option<&ViewModel>) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let format = payload.format.trim().to_ascii_lowercase();
        let snapshot = if matches!(format.as_str(), "json" | "txt") { std::borrow::Cow::Borrowed(doc.snapshot) } else { semio_s_artifact_lowpoly_lowpoly_view::visible_snapshot(doc.snapshot, cfg.snapshot) };
        export_drawn(payload, &snapshot, ctx, view)
    }

    fn export_drawn(payload: &ExportMesh, drawn: &LowpolySnapshot, ctx: &mut LowpolyScratch, view: Option<&ViewModel>) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let options = options(payload, ctx.selected_object_ids(), ctx.selection_object_id()).map_err(media_fault)?;
        let file = export_file(drawn, payload.format.trim().to_ascii_lowercase().as_str(), &options).map_err(media_fault)?;
        let notice = export_notice(&file, view);
        let mut emit = Emit::effect(download_effect(file));
        emit.effects.extend(notice);
        Ok(emit)
    }
}
//#endregion 🔖️ExportMesh

//#region 🔖️LoadMeshRequest
pub mod load_mesh_request {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "load-mesh-request")]
    pub struct LoadMeshRequest {
        #[value(default)]
        pub mode: Option<String>,
    }

    pub fn handle(payload: &LoadMeshRequest, _doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let mode = payload.mode.clone().unwrap_or_else(|| "add".into());
        Ok(Emit::effect(Effect::RequestFileOpen {
            max_file_bytes: Some(LOWPOLY_MESH_FILE_RAW_BYTES),
            req: semio_plugin::RequestId(LOWPOLY_MESH_FILE_OPEN_REQUEST),
            accept: mesh_file_accept(),
            read_as: Some("dataUrl".into()),
            import_action: "importMeshFile".into(),
            multiple: false,
            args: Some(DslValue::object([("mode".to_string(), DslValue::String(mode))])),
        }))
    }
}
//#endregion 🔖️LoadMeshRequest

//#region 🔖️ImportMeshFile
pub mod import_mesh_file {
    use super::*;

    #[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
    #[cfg_attr(test, derive(Serialize, Deserialize))]
    #[dsl(keyword = "import-mesh-file")]
    pub struct ImportMeshFile {
        pub name: String,
        pub payload: String,
        #[value(default)]
        pub mode: Option<String>,
    }

    /// 📥️ Imports the opened file as one edit; `mode` is `add` (default, what a drop does) or `replace`.
    pub fn handle(payload: &ImportMeshFile, doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, _ctx: &mut LowpolyScratch) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        handle_in_view(payload, doc, None)
    }

    /// 📥️ The import edit, and in a window the notice of what did not survive it.
    pub fn handle_in_view(payload: &ImportMeshFile, doc: &ArtifactView<'_, LowpolySnapshot>, view: Option<&ViewModel>) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation>, Fault> {
        let bytes = opened_file_bytes(&payload.payload)?;
        let seed = doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str());
        let (mutations, losses) = import_mutations(doc.snapshot, &payload.name, &bytes, payload.mode.as_deref() == Some("replace"), seed).map_err(media_fault)?;
        Ok(Emit { artifact_mutations: mutations, effects: import_notice(&payload.name, &losses, view).into_iter().collect(), ..Default::default() })
    }
}
//#endregion 🔖️ImportMeshFile

//#region 🧪️Tests
//#endregion 🧪️Tests


//#region 🔖️Io
/// 🔌️ This app's typed media I/O surface (`AppDefinition.io`) — mirrors the `ArtifactKindSpec` literal
/// `semio_s_artifact_lowpoly_lowpoly_model::snapshot::artifact_kind()` declares for `"s.lowpoly.lowpoly"`, plus the two workflow
/// ports: `mesh:in` (Many, unrequired — accepts upstream mesh producers, e.g. cad via a Brep→Mesh
/// conversion) and `mesh:out` (Many, unrequired). Relocated from the deleted
/// `🗿️artifacts/💠️lowpoly/…/⚙️engine/🦀️.rs` (ticket
/// 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES): behaviour describing this app's own IO
/// surface belongs on the app, not the artifact.
///
/// 🧱️ `mesh:out`'s `kind_id` was `Some("3d.mesh")`, pinned to the now-deleted duplicate interchange
/// kind (ticket `26/08/12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM` — `3d.mesh` is being removed repo-wide,
/// mesh is canonically `s.stdio.semio@v1/mesh`, a subset of a composite artifact kind, never its own
/// standalone `ArtifactKindSpec`). Set to `None` here (matching `mesh:in`'s existing precedent of
/// accepting without a specific kind pin) rather than repointing at a stdio kind id, since choosing
/// the RIGHT replacement wiring for a cross-plugin media port is a design decision beyond this
/// migration's boundary — flagged under `sharedFileRequests` in this wave's report.
pub fn lowpoly_io() -> semio_plugin::AppIo {
    semio_plugin::AppIo {
        artifact_schema: LOWPOLY_DOCUMENT_SCHEMA.into(),
        artifact_media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh },
        ports: vec![
            semio_plugin::MediaPortSpec {
                id: "mesh:in".into(),
                label: LocalizedLabel::native("Mesh", "Netz"),
                direction: semio_plugin::MediaPortDirection::In,
                media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh },
                kind_id: None,
                required: false,
                multiplicity: semio_plugin::PortMultiplicity::Many,
            },
            semio_plugin::MediaPortSpec {
                id: "mesh:out".into(),
                label: LocalizedLabel::native("Mesh", "Netz"),
                direction: semio_plugin::MediaPortDirection::Out,
                media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh },
                kind_id: None,
                required: false,
                multiplicity: semio_plugin::PortMultiplicity::Many,
            },
        ],
        export_formats: vec![],
        import_formats: vec![],
        artifact: semio_plugin::ArtifactPresentation { id: semio_s_artifact_lowpoly_lowpoly_model::snapshot::LOWPOLY_DIALECT.artifact_kind.into(), name: "3D Lowpoly".into(), dimension: "3d".into(), component_kind: "lowpoly".into() },
    }
}
//#endregion 🔖️Io

#[path = "../📄️document/🦀️.rs"]
pub mod document;
