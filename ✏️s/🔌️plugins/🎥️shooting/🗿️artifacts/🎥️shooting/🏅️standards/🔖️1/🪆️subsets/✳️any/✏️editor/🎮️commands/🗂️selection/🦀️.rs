//! 🗂️ Shooting play app commands — the viewport transform-utility surface plus the gallery/document-tree
//! shot selection. CONFIG-only: they mutate `ShootingConfig` and never emit document operations.
//!
//! 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: `set_selection`/`set_selection_method`/
//! `world_select`/`set_hover`/`world_pick` are DELETED — asset selection/hover dissolved into the
//! framework-owned `"assets"` interaction domain (`assets_interaction_definition`, `crate::editor::shooting`'s
//! `🔖️Manifest` region): the framework auto-injects `interactionSelect`/`interactionHover`/
//! `clearSelection`/`selectAll`/`setSelectionMode`/`setInteractionGranularity`, and the world-3d scene
//! surface dispatches those directly (client-side hit-testing against the mesh instance ids already in
//! the scene payload — see `🎭️modes/✏️edit/🪟️windows/🎥️scene`'s doc comments), so `worldPick`/`worldSelect`/
//! `setHover` have no Rust command counterpart any more. `set_shot_selection` replaces `set_selection`'s
//! shot half — see `ShootingConfig::selected_shot_ids`'s doc comment for why shot selection stayed a
//! plain config field instead of joining the interaction domain.

use crate::editor::shooting::config::{ShootingConfig, ShootingConfigMutation};
use crate::editor::shooting::ui_helpers_and_io::{next_fit_revision, ShootingDispatchCtx};
use crate::standards::v1::subsets::any::schema::mutations::ShootingMutation;
use crate::ShootingSnapshot;
use crate::editor::shooting::commands::asset::{duplicate_assets, remove_assets};
use crate::editor::shooting::commands::shot::{delete_shots, duplicate_shots};
use crate::editor::shooting::modes::edit::windows::scene::SHOOTING_PLAY_WINDOW_SCENE;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️SetShotSelection
pub mod set_shot_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
    #[dsl(keyword = "set-shot-selection")]
    pub struct SetShotSelection {
        pub shot_ids: Vec<String>,
    }

    pub fn handle(payload: &SetShotSelection, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        Ok(Emit::config(vec![ShootingConfigMutation::SetShotSelection(crate::editor::shooting::config::SetShotSelection { shot_ids: payload.shot_ids.clone() })]))
    }
}
//#endregion 🔖️SetShotSelection

//#region 🔖️FocusedSelection
/// 🎯️ Whether the scene window, where assets are picked, has the focus.
fn scene_focused(ctx: &ShootingDispatchCtx) -> bool {
    ctx.view.as_deref().is_some_and(|view| {
        view.focused_window_id.as_deref().is_some_and(|focused| {
            let kind = view.window_instances.iter().find(|window| window.id == focused).map_or(focused, |window| window.window_kind_id.as_str());
            kind == SHOOTING_PLAY_WINDOW_SCENE
        })
    })
}

pub mod remove_selection {
    use super::*;

    /// ⌫️ Removes the picked assets while the scene has the focus, else the selected or active shots. A focused scene
    /// without picked assets removes only shots selected on purpose.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "remove-selection")]
    pub struct RemoveSelection {}

    pub fn handle(_payload: &RemoveSelection, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let scene = scene_focused(ctx);
        if scene && !ctx.selected_asset_ids.is_empty() {
            return Ok(remove_assets(doc.snapshot, &ctx.selected_asset_ids, cfg.snapshot.fit_revision));
        }
        if scene && cfg.snapshot.selected_shot_ids.is_empty() {
            return Ok(Emit::default());
        }
        delete_shots::handle(&delete_shots::DeleteShots { shot_ids: Vec::new() }, doc, cfg, ctx)
    }
}

pub mod duplicate_selection {
    use super::*;

    /// 📑️ Copies the picked assets while the scene has the focus, else the selected or active shots.
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "duplicate-selection")]
    pub struct DuplicateSelection {}

    pub fn handle(_payload: &DuplicateSelection, doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let scene = scene_focused(ctx);
        if scene && !ctx.selected_asset_ids.is_empty() {
            return Ok(duplicate_assets(doc.snapshot, &ctx.selected_asset_ids));
        }
        if scene && cfg.snapshot.selected_shot_ids.is_empty() {
            return Ok(Emit::default());
        }
        duplicate_shots::handle(&duplicate_shots::DuplicateShots { shot_ids: Vec::new() }, doc, cfg, ctx)
    }
}
//#endregion 🔖️FocusedSelection

//#region 🔖️WorldPointerDown
pub mod world_pointer_down {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "world-pointer-down")]
    pub struct WorldPointerDown {}

    pub fn handle(_payload: &WorldPointerDown, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️WorldPointerDown

//#region 🔖️WorldPointerMove
pub mod world_pointer_move {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "world-pointer-move")]
    pub struct WorldPointerMove {}

    pub fn handle(_payload: &WorldPointerMove, _doc: &ArtifactView<'_, ShootingSnapshot>, _cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        Ok(Emit::default())
    }
}
//#endregion 🔖️WorldPointerMove

//#region 🔖️SetCenterModel
pub mod set_center_model {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
    #[dsl(keyword = "center-model")]
    pub struct SetCenterModel {
        pub pressed: Option<bool>,
    }

    pub fn handle(payload: &SetCenterModel, _doc: &ArtifactView<'_, ShootingSnapshot>, cfg: &ConfigView<'_, ShootingConfig>, _ctx: &mut ShootingDispatchCtx) -> Result<Emit<ShootingMutation, ShootingConfigMutation>, Fault> {
        let config = cfg.snapshot;
        let next = payload.pressed.unwrap_or(!config.center_model);
        let mut config_mutations = vec![ShootingConfigMutation::SetCenterModel(crate::editor::shooting::config::SetCenterModel { value: next })];
        if next && !config.center_model {
            config_mutations.push(ShootingConfigMutation::SetFitRevision(crate::editor::shooting::config::SetFitRevision { value: next_fit_revision(config.fit_revision) }));
        }
        Ok(Emit::config(config_mutations))
    }
}
//#endregion 🔖️SetCenterModel

//#region 🧪️Tests

//#endregion 🧪️Tests
