//! 📦️ Shooting play app commands — asset activation, bulk field patches, creation, model import, replacement and removal.

use crate::editor::shooting::config::{ShootingConfig, ShootingConfigMutation};
use crate::editor::shooting::terminology::{shooting_play_labels, ShootingLabels};
use crate::editor::shooting::ui_helpers_and_io::{drop_asset_picks, frame_active_model, next_fit_revision, ShootingDispatchCtx};
use crate::mutations::change_asset_url::ChangeAssetUrl;
use crate::mutations::create_asset::CreateAsset;
use crate::mutations::delete_asset::DeleteAsset as DeleteAssetMutation;
use crate::mutations::rename_asset::RenameAsset;
use crate::mutations::set_active_asset::SetActiveAsset as SetActiveAssetMutation;
use crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
use crate::{ShootingAsset, ShootingSnapshot};
use semio_framework_pack_json::json;
use semio_framework_pack_json::Value;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};

pub use semio_s_artifact_shooting_mesh_interchange as interchange;
use interchange::{import_model, model_stem, ModelFault, ModelFormat};

/// 📦️ The largest model file the asset picker takes: one node of a byte file addresses it.
pub const SHOOTING_ASSET_FILE_BYTES: u32 = 128 * 1_024 * 1_024;

/// 🧵️ The largest model file that travels in the document as a data URL, the largest one an operation still syncs. The browser
/// keeps a larger file beside the document and names it by a `semio-blob:` URL.
pub const SHOOTING_ASSET_INLINE_BYTES: u32 = ((store::os_store::one_item::ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES - SHOOTING_ASSET_URL_PREFIX.len()) / 4 * 3) as u32;

/// 🏷️ What the data URL of a model starts with.
const SHOOTING_ASSET_URL_PREFIX: &str = "data:model/gltf-binary;base64,";

/// 🫙️ Whether `url` names a model file kept in this browser instead of holding it.
pub fn model_is_kept_beside(url: &str) -> bool {
    url.starts_with("semio-blob:")
}

/// 🧊️ What the picker offers and a drop onto a Shooting window takes.
pub const SHOOTING_ASSET_FILE_TYPES: [&str; 10] = [".glb", "model/gltf-binary", ".gltf", "model/gltf+json", ".obj", "model/obj", ".stl", "model/stl", ".ply", "model/ply"];

/// 📡️ Whether an edit that writes `url` over `previous` still syncs: an operation carries both, the old one for undo.
pub fn model_reaches_peers(previous: &str, url: &str) -> bool {
    !model_is_kept_beside(url) && previous.len() + url.len() <= store::os_store::one_item::ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES
}

/// 📣️ Says that a stored model stays on this device, silent when it syncs.
fn unsynced_model_notice(previous: &str, url: &str, name: &str, ctx: &ShootingDispatchCtx) -> Vec<Effect> {
    let view = ctx.view.as_deref().filter(|_| !model_reaches_peers(previous, url));
    view.map(|view| {
        let labels = shooting_play_labels(view);
        let notice = if model_is_kept_beside(url) { &labels.model_kept_in_browser } else { &labels.model_too_large_to_sync };
        Effect::Notify { message: notice.fill(&[("name", name)]).into_string() }
    })
    .into_iter()
    .collect()
}

/// 🚫️ Says why a model file is not stored and changes nothing; a headless batch gets a fault.
fn refused_model(fault: &ModelFault, name: &str, ctx: &ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
    let Some(view) = ctx.view.as_deref() else {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("shooting.asset.model-refused"), format!("{name}: {fault:?}")));
    };
    Ok(Emit::effect(Effect::Notify { message: model_refusal(shooting_play_labels(view), fault, name) }))
}

/// 🗣️ The words of one refused model file.
pub fn model_refusal(labels: &ShootingLabels, fault: &ModelFault, name: &str) -> String {
    let named = [("name", name)];
    match fault {
        ModelFault::Unsupported => labels.model_unsupported.fill(&named),
        ModelFault::Malformed(None) => labels.model_damaged.fill(&named),
        ModelFault::Malformed(Some(line)) => labels.model_damaged_at_line.fill(&[("name", name), ("line", &line.to_string())]),
        ModelFault::External(file) => labels.model_needs_file.fill(&[("name", name), ("file", file)]),
        ModelFault::Empty => labels.model_without_geometry.fill(&named),
        ModelFault::TooLarge => labels.model_too_large_to_store.fill(&[("name", name), ("limit", &(SHOOTING_ASSET_FILE_BYTES / (1_024 * 1_024)).to_string())]),
    }
    .into_string()
}

/// 📏️ STL states no unit or up axis, so the reading is said.
fn assumed_units_notice(format: Option<ModelFormat>, name: &str, ctx: &ShootingDispatchCtx) -> Option<Effect> {
    let view = ctx.view.as_deref().filter(|_| format == Some(ModelFormat::Stl));
    view.map(|view| Effect::Notify { message: shooting_play_labels(view).model_read_as_millimetres.fill(&[("name", name)]).into_string() })
}

/// 🩹️ Builds the single-field `ShootingMutation` for a `patchAsset`/`patchAssets` field write,
/// addressed at `id`.
fn asset_mutation_for_field(id: String, field: &str, value: &Value) -> Option<ShootingMutation> {
    match field {
        "name" => value.as_str().map(|v| ShootingMutation::RenameAsset(RenameAsset { id, new_name: v.into() })),
        "url" => value.as_str().map(|v| ShootingMutation::ChangeAssetUrl(ChangeAssetUrl { id, new_url: v.into() })),
        _ => None,
    }
}

/// 🔎️ The asset a command names, the active one when it names none.
fn addressed_asset<'a>(snapshot: &'a ShootingSnapshot, asset_id: &str) -> Option<&'a ShootingAsset> {
    if asset_id.is_empty() { crate::active_asset(snapshot) } else { snapshot.assets.iter().find(|asset| asset.id == asset_id) }
}

//#region 🔖️SetActiveAsset
pub mod set_active_asset {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
    #[dsl(keyword = "active-asset")]
    pub struct SetActiveAsset {
        pub asset_id: Option<String>,
    }

    /// 👆️ Makes an asset the one drawn and framed, and drops the picks. Choosing the active one again records no edit.
    pub fn handle(payload: &SetActiveAsset, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let Some(id) = payload.asset_id.as_deref().filter(|id| !id.is_empty()) else { return Ok(Emit::default()) };
        let inactive = crate::active_asset(doc.snapshot).is_none_or(|asset| asset.id != id);
        Ok(Emit {
            artifact_mutations: inactive.then(|| ShootingMutation::SetActiveAsset(SetActiveAssetMutation { asset_id: Some(id.into()) })).into_iter().collect(),
            config_mutations: frame_active_model(cfg.snapshot),
            effects: (!ctx.selected_asset_ids.is_empty()).then(drop_asset_picks).into_iter().collect(),
            ..Default::default()
        })
    }
}
//#endregion 🔖️SetActiveAsset

//#region 🔖️PatchAssets
pub mod patch_assets {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "patch-assets")]
    pub struct PatchAssets {
        pub asset_ids: Vec<String>,
        pub field: String,
        pub value: String,
    }

    pub fn handle(payload: &PatchAssets, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        if payload.asset_ids.is_empty() {
            return Ok(Emit::default());
        }
        if let Some((scale,_)) = crate::mutations::set_asset_transform_axis::axis(&payload.field) {
            let Ok(value)=payload.value.trim().parse::<f64>() else {return Ok(Emit::default())};
            if !value.is_finite() || (scale && value<=0.0) {return Ok(Emit::default())}
            let mutations=payload.asset_ids.iter().map(|id|ShootingMutation::SetAssetTransformAxis(crate::mutations::set_asset_transform_axis::SetAssetTransformAxis{id:id.clone(),axis:payload.field.clone(),value,restore_implicit:false})).collect();
            return Ok(Emit::mutations(mutations));
        }
        let value = json!(payload.value);
        let mutations: Vec<ShootingMutation> = payload.asset_ids.iter().cloned().filter_map(|id| asset_mutation_for_field(id, &payload.field, &value)).collect();
        if mutations.is_empty() {
            Ok(Emit::default())
        } else {
            Ok(Emit::mutations(mutations))
        }
    }
}
//#endregion 🔖️PatchAssets

//#region 🔖️AddAsset
pub mod add_asset {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-asset")]
    pub struct AddAsset {}

    /// 📂️ Adds an asset by choosing a model, with the same validation as every other import.
    pub fn handle(_payload: &AddAsset, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        import_asset_request::handle(&import_asset_request::ImportAssetRequest {}, doc, cfg, ctx)
    }
}
//#endregion 🔖️AddAsset

//#region 🔖️ImportAsset
pub mod import_asset {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-asset")]
    pub struct ImportAsset {
        pub payload: String,
        pub name: Option<String>,
    }

    /// 🕹️ Same dropped auto-select as `add_asset::handle` above (see its doc comment) — `fit_revision`
    /// still bumps here, that stays a genuinely app-owned config field.
    pub fn handle(payload: &ImportAsset, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let snapshot = doc.snapshot;
        let id = doc.operation()?.entity_id("asset", "picked-model")?;
        let file_name = payload.name.as_deref().unwrap_or_default();
        let resolved_name = Some(model_stem(file_name)).filter(|name| !name.is_empty()).map(str::to_string).unwrap_or_else(|| format!("Asset {}", snapshot.assets.len() + 1));
        let imported = match import_model(file_name, &payload.payload, SHOOTING_ASSET_FILE_BYTES as usize) {
            Ok(imported) => imported,
            Err(fault) => return refused_model(&fault, if file_name.is_empty() { &resolved_name } else { file_name }, ctx),
        };
        let mut effects = unsynced_model_notice("", &imported.url, &resolved_name, ctx);
        effects.extend(assumed_units_notice(imported.format, &resolved_name, ctx));
        effects.extend((!ctx.selected_asset_ids.is_empty()).then(drop_asset_picks));
        let asset = ShootingAsset { id: id.clone(), name: resolved_name, url: imported.url, format: "glb".into(), origin: [0.0, 0.0, 0.0], orientation: Some([0.0, 0.0, 0.0, 1.0]), scale: None };
        Ok(Emit {
            artifact_mutations: vec![ShootingMutation::CreateAsset(CreateAsset { asset, index: Some(snapshot.assets.len()) }), ShootingMutation::SetActiveAsset(SetActiveAssetMutation { asset_id: Some(id) })],
            config_mutations: frame_active_model(cfg.snapshot),
            effects,
            ..Default::default()
        })
    }
}
//#endregion 🔖️ImportAsset

//#region 🔖️ImportAssetRequest
pub mod import_asset_request {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "import-asset-request")]
    pub struct ImportAssetRequest {}

    pub fn handle(_payload: &ImportAssetRequest, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        Ok(Emit::effect(Effect::RequestFileOpen { max_file_bytes: Some(SHOOTING_ASSET_FILE_BYTES), req: semio_plugin::RequestId(108), accept: SHOOTING_ASSET_FILE_TYPES.join(","), read_as: Some("dataUrl".into()), import_action: "importAsset".into(), multiple: false, args: None }))
    }
}
//#endregion 🔖️ImportAssetRequest

//#region 🔖️OpenBrepPicker
pub mod open_brep_picker {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "open-brep-picker")]
    pub struct OpenBrepPicker {
        pub asset_id: Option<String>,
    }

    /// 📂️ The original-media route supplies the retained caller needed to issue this picker.
    pub fn handle(_: &OpenBrepPicker, _: &ArtifactView<'_, ShootingSnapshot>, _: &ConfigView<'_, ShootingConfig>, _: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        Err(Fault::from("shooting-brep-picker-requires-retained-command"))
    }
}
//#endregion 🔖️OpenBrepPicker

//#region 🔖️ReplaceAssetRequest
pub mod replace_asset_request {
    use super::*;

    /// 🔁️ Opens the file picker for a new model of `asset_id` (the active asset when empty).
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "replace-asset-request")]
    pub struct ReplaceAssetRequest {
        pub asset_id: String,
    }

    pub fn handle(payload: &ReplaceAssetRequest, doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let Some(asset) = addressed_asset(doc.snapshot, &payload.asset_id) else { return Ok(Emit::default()) };
        let args = semio_framework_value::DslValue::object([("assetId".into(), semio_framework_value::DslValue::String(asset.id.clone()))]);
        Ok(Emit::effect(Effect::RequestFileOpen { max_file_bytes: Some(SHOOTING_ASSET_FILE_BYTES), req: semio_plugin::RequestId(109), accept: SHOOTING_ASSET_FILE_TYPES.join(","), read_as: Some("dataUrl".into()), import_action: "replaceAsset".into(), multiple: false, args: Some(args) }))
    }
}
//#endregion 🔖️ReplaceAssetRequest

//#region 🔖️ReplaceAsset
pub mod replace_asset {
    use super::*;

    /// ♻️ Swaps the model of an asset. Id, name and placement stay, so shots and their layer mappings keep applying.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "replace-asset")]
    pub struct ReplaceAsset {
        pub asset_id: String,
        pub payload: String,
        pub name: Option<String>,
    }

    pub fn handle(payload: &ReplaceAsset, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let Some(asset) = doc.snapshot.assets.iter().find(|asset| asset.id == payload.asset_id) else { return Ok(Emit::default()) };
        let name = payload.name.as_deref().unwrap_or(&asset.name);
        let imported = match import_model(payload.name.as_deref().unwrap_or_default(), &payload.payload, SHOOTING_ASSET_FILE_BYTES as usize) {
            Ok(imported) => imported,
            Err(fault) => return refused_model(&fault, name, ctx),
        };
        let mut effects = unsynced_model_notice(&asset.url, &imported.url, name, ctx);
        effects.extend(assumed_units_notice(imported.format, name, ctx));
        Ok(Emit {
            artifact_mutations: vec![ShootingMutation::ChangeAssetUrl(ChangeAssetUrl { id: payload.asset_id.clone(), new_url: imported.url })],
            config_mutations: frame_active_model(cfg.snapshot),
            effects,
            ..Default::default()
        })
    }
}
//#endregion 🔖️ReplaceAsset

//#region 🔖️DeleteAsset
pub mod delete_asset {
    use super::*;

    /// 🗑️ Removes an asset. Shots reference no asset and stay valid; when the active asset goes, its neighbour
    /// becomes active first, so undo restores both.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "delete-asset")]
    pub struct DeleteAsset {
        pub asset_id: String,
    }

    pub fn handle(payload: &DeleteAsset, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let ids: Vec<String> = addressed_asset(doc.snapshot, &payload.asset_id).map(|asset| asset.id.clone()).into_iter().collect();
        Ok(remove_assets(doc.snapshot, &ids, cfg.snapshot.fit_revision))
    }
}

/// 🚮️ Removes assets; when the active one goes, its next surviving neighbour becomes active first.
pub fn remove_assets(snapshot: &ShootingSnapshot, ids: &[String], fit_revision: u32) -> Emit<ShootingMutation, ShootingConfigMutation> {
    let doomed: Vec<&str> = snapshot.assets.iter().map(|asset| asset.id.as_str()).filter(|id| ids.iter().any(|doomed| doomed == id)).collect();
    if doomed.is_empty() {
        return Emit::default();
    }
    let mut artifact_mutations = Vec::new();
    if doomed.contains(&snapshot.active_asset_id.as_str()) {
        let position = snapshot.assets.iter().position(|asset| asset.id == snapshot.active_asset_id).unwrap_or(0);
        let survives = |asset: &&ShootingAsset| !doomed.contains(&asset.id.as_str());
        let neighbour = snapshot.assets[position..].iter().find(survives).or_else(|| snapshot.assets[..position].iter().rev().find(survives));
        artifact_mutations.push(ShootingMutation::SetActiveAsset(SetActiveAssetMutation { asset_id: neighbour.map(|asset| asset.id.clone()) }));
    }
    artifact_mutations.extend(doomed.into_iter().map(|id| ShootingMutation::DeleteAsset(DeleteAssetMutation { id: id.to_owned() })));
    Emit { artifact_mutations, config_mutations: vec![ShootingConfigMutation::SetFitRevision(crate::editor::shooting::config::SetFitRevision { value: next_fit_revision(fit_revision) })], ..Default::default() }
}

/// 📑️ Copies assets to the end of the list under new names; the first copy becomes active.
pub(crate) fn duplicate_assets(doc: &ArtifactView<'_, ShootingSnapshot>, ids: &[String]) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
    let snapshot = doc.snapshot;
    let mut names: Vec<String> = snapshot.assets.iter().map(|asset| asset.name.clone()).collect();
    let mut copies: Vec<String> = Vec::new();
    let mut mutations = Vec::new();
    for source in snapshot.assets.iter().filter(|asset| ids.contains(&asset.id)) {
        let name = (2u32..).map(|count| format!("{} ({count})", source.name)).find(|name| !names.contains(name)).unwrap_or_else(|| source.name.clone());
        names.push(name.clone());
        let id = doc.operation()?.entity_id("asset", &source.id)?;
        mutations.push(ShootingMutation::CreateAsset(CreateAsset { asset: ShootingAsset { id: id.clone(), name, ..source.clone() }, index: Some(snapshot.assets.len() + copies.len()) }));
        copies.push(id);
    }
    if let Some(first) = copies.first() {
        mutations.push(ShootingMutation::SetActiveAsset(SetActiveAssetMutation { asset_id: Some(first.clone()) }));
    }
    Ok(Emit::mutations(mutations))
}
//#endregion 🔖️DeleteAsset

//#region 🔖️RegisterSourceLayers
pub mod register_source_layers {
    use super::*;

    /// 🗂️ A scene host's answer to a mesh entry carrying a layer token; it only feeds the local transient.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "register-source-layers")]
    pub struct RegisterSourceLayers {
        pub token: String,
        pub layers: Vec<String>,
        pub truncated: bool,
        /// 📦️ The model's local box as minimum then maximum corner, empty when it has no geometry.
        #[value(default)]
        pub bounds: Vec<f64>,
    }

    pub fn handle(_payload: &RegisterSourceLayers, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️RegisterSourceLayers

//#region 🧪️Tests

//#endregion 🧪️Tests
