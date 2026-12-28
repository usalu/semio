//! 🦀️ Lowpoly command catalog case — Rust subject adapter. Ticket
//! `26/08/29/LOWPOLY-END-TO-END-COMMANDS-IO-AND-MUTATIONS`.
//!
//! The public lowpoly editor shim re-exports the framework view and emission types a generated Rust
//! subject host needs to invoke a command handler without linking `semio_plugin` itself.
//! Alongside the catalog-shape checks, this adapter dispatches `patchObject` and asserts its emitted
//! document mutation directly.

use semio_repo_test_host::{Adapter, Context, Outcome};

#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{Context, Outcome};
    use semio_s_artifact_lowpoly_lowpoly_mutations::LowpolyMutation;
    use semio_s_artifact_lowpoly_lowpoly_model::{snapshot::LowpolyObject, snapshot::LowpolySnapshot};
    use semio_s_artifact_lowpoly_lowpoly_commands::{add_primitive, camera, chrome, engagement, document, mesh_edit, patch_object, paint, selection, sun, transform, utility, uv};
    use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
    use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::session::LowpolyScratch;
    use semio_s_artifact_lowpoly_lowpoly_editor::{ArtifactView, ConfigView, HistoryView, LowpolyCommand};

    /// 🧾️ One representative value per group, mirroring the crate's own `every_command()` test
    /// helper's example payloads exactly (`✏️editor/🦀️.rs`'s `#[cfg(test)] mod tests`), so a
    /// drift between the two is a drift this case would also have to be told about by hand.
    fn representative(group: &str) -> Option<LowpolyCommand> {
        match group {
            "patch-object" => Some(LowpolyCommand::PatchObject(patch_object::PatchObject { object_id: "obj-1".into(), field: "name".into(), value_json: Some("\"Renamed\"".into()) })),
            "add-primitive" => Some(LowpolyCommand::AddPrimitive(add_primitive::AddPrimitive { kind: Some("box".into()) })),
            "sun" => Some(LowpolyCommand::SetSunAzimuth(sun::set_sun_azimuth::SetSunAzimuth { value: 45.0 })),
            "camera" => Some(LowpolyCommand::SetCamera(camera::set_camera::SetCamera { position: Some([1.0, 2.0, 3.0]), target: Some([0.0, 0.0, 0.0]), fov: Some(45.0), plane: None })),
            "chrome" => Some(LowpolyCommand::ToggleShowEdges(chrome::toggle_show_edges::ToggleShowEdges {})),
            "engagement" => Some(LowpolyCommand::EngagementInput(engagement::engagement_input::EngagementInput { value: "ext".into() })),
            "document" => Some(LowpolyCommand::ReplaceSnapshotJson(fixture::replace_snapshot_json::ReplaceSnapshotJson { json: "{}".into() })),
            "mesh-edit" => Some(LowpolyCommand::ToggleSmooth(mesh_edit::toggle_smooth::ToggleSmooth {})),
            "paint" => Some(LowpolyCommand::AddPaintLayer(paint::add_paint_layer::AddPaintLayer { object_id: None, name: Some("Detail".into()) })),
            "selection" => Some(LowpolyCommand::SetActiveObject(selection::set_active_object::SetActiveObject { object_id: "obj-1".into() })),
            "utility" => Some(LowpolyCommand::SetUtilityParam(utility::set_utility_param::SetUtilityParam { key: "brushSize".into(), value_json: "20".into() })),
            "transform" => Some(LowpolyCommand::TranslateSelection(transform::translate_selection::TranslateSelection { dx: 1.0, dy: 0.0, dz: 0.0, mode: None, ids: None })),
            "uv" => Some(LowpolyCommand::UnwrapActive(uv::unwrap_active::UnwrapActive {})),
            _ => None,
        }
    }

    pub fn command_shape(ctx: &Context) -> Result<Outcome, String> {
        let spec = ctx.doc_json()?;
        let group = spec.str("group");
        let expected_id = spec.str("commandId");
        let command = representative(&group).ok_or_else(|| format!("no representative payload registered for group {group:?}"))?;
        let actual_id = command.command_id();
        if actual_id != expected_id {
            return Err(format!("group {group:?}: command_id() returned {actual_id:?}, the feature declared {expected_id:?}"));
        }
        let matches = LowpolyCommand::TOOL_JOB_IDS.iter().filter(|id| **id == expected_id).count();
        if matches != 1 {
            return Err(format!("group {group:?}: LowpolyCommand::TOOL_JOB_IDS contains {expected_id:?} {matches} time(s), expected exactly once"));
        }
        let projection = semio_repo_test_host::parse_json(&format!("{{\"group\":\"{group}\",\"commandId\":\"{actual_id}\"}}"))?;
        Ok(Outcome::with_raw(actual_id.as_bytes().to_vec(), projection))
    }

    pub fn catalog_size(_ctx: &Context) -> Result<Outcome, String> {
        let ids = LowpolyCommand::TOOL_JOB_IDS;
        if ids.len() != 48 {
            return Err(format!("LowpolyCommand::TOOL_JOB_IDS has {} entries, expected exactly 48", ids.len()));
        }
        let mut sorted: Vec<&&str> = ids.iter().collect();
        sorted.sort_unstable();
        sorted.dedup();
        if sorted.len() != ids.len() {
            return Err(format!("LowpolyCommand::TOOL_JOB_IDS has {} entries but only {} are unique", ids.len(), sorted.len()));
        }
        let projection = semio_repo_test_host::parse_json(&format!("{{\"count\":{}}}", ids.len()))?;
        Ok(Outcome::with_raw(format!("{}", ids.len()).into_bytes(), projection))
    }

    pub fn patch_object_dispatch(_ctx: &Context) -> Result<Outcome, String> {
        let mut snapshot = LowpolySnapshot::default();
        snapshot.objects.push(LowpolyObject { texture_size: None, mesh_state:None,
            id: "obj-1".into(),
            name: "Original".into(),
            transform: Default::default(),
            smooth_shading: false,
            mesh: None,
            paint_layers: Vec::new(),
        });
        let history = HistoryView::empty();
        let document = ArtifactView::new(&snapshot, &history);
        let config = LowpolyConfig::default();
        let config_view = ConfigView { snapshot: &config, window: None };
        let mut scratch = LowpolyScratch::default();
        let emit = patch_object::handle(
            &patch_object::PatchObject { object_id: "obj-1".into(), field: "name".into(), value_json: Some("\"Renamed\"".into()) },
            &document,
            &config_view,
            &mut scratch,
        )
        .map_err(|fault| format!("patchObject handler failed: {fault:?}"))?;
        if !emit.config_mutations.is_empty() {
            return Err(format!("patchObject emitted {} config mutation(s), expected none", emit.config_mutations.len()));
        }
        let [LowpolyMutation::RenameObject(mutation)] = emit.artifact_mutations.as_slice() else {
            return Err(format!("patchObject emitted {:?}, expected one RenameObject mutation", emit.artifact_mutations));
        };
        if mutation.id != "obj-1" || mutation.new_name != "Renamed" {
            return Err(format!("patchObject emitted RenameObject {{ id: {:?}, new_name: {:?} }}, expected obj-1 -> Renamed", mutation.id, mutation.new_name));
        }
        let projection = semio_repo_test_host::parse_json(r#"{"artifactMutations":1,"configMutations":0,"objectId":"obj-1","newName":"Renamed"}"#)?;
        Ok(Outcome::with_raw(b"RenameObject:obj-1:Renamed".to_vec(), projection))
    }
}

//#region 🔖️Registration
/// 🧭️ Registration is by full expanded scenario id (`command-<group>`, from the feature's own
/// `Examples` table's `id` column) plus the standalone `catalog-size` scenario.
pub fn adapter() -> Adapter {
    let mut built = Adapter::new("rust");
    for group in ["patch-object", "add-primitive", "sun", "camera", "chrome", "engagement", "fixture", "mesh-edit", "paint", "selection", "utility", "transform", "uv"] {
        #[cfg(feature = "sut")]
        {
            built = built.subject(&format!("command-{group}"), subject::command_shape);
        }
    }
    #[cfg(feature = "sut")]
    {
        built = built.subject("catalog-size", subject::catalog_size);
        built = built.subject("patch-object-dispatch", subject::patch_object_dispatch);
    }
    built
}
//#endregion 🔖️Registration
