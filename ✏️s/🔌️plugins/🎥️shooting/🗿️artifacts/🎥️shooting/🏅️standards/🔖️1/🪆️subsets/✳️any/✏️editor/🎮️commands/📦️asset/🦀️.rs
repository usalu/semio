//! 📦️ Shooting play app commands — asset activation, bulk field patches, creation, GLB import, replacement and removal.

use crate::editor::shooting::config::{ShootingConfig, ShootingConfigMutation};
use crate::editor::shooting::terminology::shooting_play_labels;
use crate::editor::shooting::ui_helpers_and_io::ShootingDispatchCtx;
use crate::mutations::change_asset_url::ChangeAssetUrl;
use crate::mutations::create_asset::CreateAsset;
use crate::mutations::delete_asset::DeleteAsset as DeleteAssetMutation;
use crate::mutations::rename_asset::RenameAsset;
use crate::mutations::set_active_asset::SetActiveAsset as SetActiveAssetMutation;
use crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
use crate::next_shooting_id;
use crate::{ShootingAsset, ShootingSnapshot};
use semio_framework_pack_json::json;
use semio_framework_pack_json::Value;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📦️ The largest model file the asset picker reads; its data URL stays below [`semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES`].
pub const SHOOTING_ASSET_FILE_BYTES: u32 = 2 * 1_024 * 1_024;

/// 🧊️ What the picker offers and a drop onto a Shooting window takes.
pub const SHOOTING_ASSET_FILE_TYPES: [&str; 2] = [".glb", "model/gltf-binary"];

/// 📡️ Whether an edit that writes `url` over `previous` still syncs: an operation carries both, the old one for undo.
pub fn model_reaches_peers(previous: &str, url: &str) -> bool {
    previous.len() + url.len() <= store::os_store::one_item::ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES
}

/// 📣️ Says that a stored model stays on this device, silent when it syncs.
fn unsynced_model_notice(previous: &str, url: &str, name: &str, ctx: &ShootingDispatchCtx) -> Vec<Effect> {
    let view = ctx.view.as_deref().filter(|_| !model_reaches_peers(previous, url));
    view.map(|view| Effect::Notify { message: shooting_play_labels(view).model_too_large_to_sync.fill(&[("name", name)]).into_string() }).into_iter().collect()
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

    pub fn handle(payload: &SetActiveAsset, _doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        match payload.asset_id.as_deref().filter(|id| !id.is_empty()) {
            Some(id) => Ok(Emit {
                artifact_mutations: vec![ShootingMutation::SetActiveAsset(SetActiveAssetMutation { asset_id: Some(id.into()) })],
                config_mutations: vec![ShootingConfigMutation::SetFitRevision(crate::editor::shooting::config::SetFitRevision { value: cfg.snapshot.fit_revision + 1 })],
                ..Default::default()
            }),
            None => Ok(Emit::default()),
        }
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
    pub struct AddAsset {
        pub format: String,
    }

    /// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: the new asset used to also select
    /// itself here — the `"assets"` domain's selection is framework-owned `InteractionState` now, only
    /// ever mutated by the framework's own injected `interactionSelect` handling, never by an app
    /// command's `Emit::config_mutations` (matches `raster`'s `add-layer` precedent).
    pub fn handle(payload: &AddAsset, doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let snapshot = doc.snapshot;
        let id = next_shooting_id("asset");
        let format = &payload.format;
        let asset =
            ShootingAsset { id: id.clone(), name: format!("Asset {}", snapshot.assets.len() + 1), url: format!("/mesh/placeholder.{format}"), format: format.clone(), origin: [0.0, 0.0, 0.0], orientation: Some([0.0, 0.0, 0.0, 1.0]), scale: None };
        Ok(Emit { artifact_mutations: vec![ShootingMutation::CreateAsset(CreateAsset { asset, index: Some(snapshot.assets.len()) }), ShootingMutation::SetActiveAsset(SetActiveAssetMutation { asset_id: Some(id) })], ..Default::default() })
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
        let id = next_shooting_id("asset");
        let resolved_name = payload.name.as_deref().map(|name| name.trim_end_matches(".glb").to_string()).filter(|name| !name.is_empty()).unwrap_or_else(|| format!("Asset {}", snapshot.assets.len() + 1));
        let effects = unsynced_model_notice("", &payload.payload, &resolved_name, ctx);
        let asset = ShootingAsset { id: id.clone(), name: resolved_name, url: payload.payload.clone(), format: "glb".into(), origin: [0.0, 0.0, 0.0], orientation: Some([0.0, 0.0, 0.0, 1.0]), scale: None };
        Ok(Emit {
            artifact_mutations: vec![ShootingMutation::CreateAsset(CreateAsset { asset, index: Some(snapshot.assets.len()) }), ShootingMutation::SetActiveAsset(SetActiveAssetMutation { asset_id: Some(id) })],
            config_mutations: vec![ShootingConfigMutation::SetFitRevision(crate::editor::shooting::config::SetFitRevision { value: cfg.snapshot.fit_revision + 1 })],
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
        Ok(Emit {
            artifact_mutations: vec![ShootingMutation::ChangeAssetUrl(ChangeAssetUrl { id: payload.asset_id.clone(), new_url: payload.payload.clone() })],
            config_mutations: vec![ShootingConfigMutation::SetFitRevision(crate::editor::shooting::config::SetFitRevision { value: cfg.snapshot.fit_revision + 1 })],
            effects: unsynced_model_notice(&asset.url, &payload.payload, payload.name.as_deref().unwrap_or(&asset.name), ctx),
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
        let snapshot = doc.snapshot;
        let Some(id) = addressed_asset(snapshot, &payload.asset_id).map(|asset| asset.id.clone()) else { return Ok(Emit::default()) };
        let mut artifact_mutations = Vec::new();
        if snapshot.active_asset_id == id {
            let position = snapshot.assets.iter().position(|asset| asset.id == id).unwrap_or(0);
            let neighbour = snapshot.assets.get(position + 1).or_else(|| position.checked_sub(1).and_then(|previous| snapshot.assets.get(previous)));
            artifact_mutations.push(ShootingMutation::SetActiveAsset(SetActiveAssetMutation { asset_id: neighbour.map(|asset| asset.id.clone()) }));
        }
        artifact_mutations.push(ShootingMutation::DeleteAsset(DeleteAssetMutation { id }));
        Ok(Emit { artifact_mutations, config_mutations: vec![ShootingConfigMutation::SetFitRevision(crate::editor::shooting::config::SetFitRevision { value: cfg.snapshot.fit_revision + 1 })], ..Default::default() })
    }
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
