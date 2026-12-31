use crate::editor::note::commands::ink_apply_events;
use crate::editor::note::dispatch_ctx::NoteDispatchCtx;
use crate::editor::note::support::NOTE_INTERACTION_BLOCKS;
use crate::op::NoteMutation;
use crate::standards::v1::subsets::any::io::text::snapshot::empty_note_snapshot;
use semio_s_artifact_note_note_schema::NoteSnapshot;
use semio_plugin::ActionKind;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::DslValue;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::HierarchyProvider;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::UtilityCategory;
#[allow(unused_imports)]
use crate::editor::note::command_enum::args_bridge;
#[allow(unused_imports)]
use crate::editor::note::support::{note_canvas_input, note_blocks_topology, NOTE_INTERACTION_GRANULARITY};
#[allow(unused_imports)]
use crate::editor::note::modes::edit;
#[allow(unused_imports)]
use crate::editor::note::modes::edit::windows::{composite, navigator};
#[allow(unused_imports)]
use crate::editor::note::panels::{catalogue as catalogue_panel, document as document_panel, inspection as inspection_panel};
#[allow(unused_imports)]
use crate::editor::note::presence::{NotePresence, NotePresenceMutation};
#[allow(unused_imports)]
use crate::editor::note::terminology::note_play_labels;
#[allow(unused_imports)]
use crate::NOTE_DOCUMENT_SCHEMA;
#[allow(unused_imports)]
use semio_plugin::app::InteractionView;
#[allow(unused_imports)]
use semio_plugin::ActionArgDef;
#[allow(unused_imports)]
use semio_plugin::ActionArgOption;
#[allow(unused_imports)]
use semio_plugin::ActionDefinition;
#[allow(unused_imports)]
use semio_plugin::AppDefinition;
#[allow(unused_imports)]
use semio_plugin::ArtifactEditor;
#[allow(unused_imports)]
use semio_framework_artifact_reference::Dialect;
#[allow(unused_imports)]
use semio_plugin::DraftView;
#[allow(unused_imports)]
use semio_plugin::Editor;
#[allow(unused_imports)]
use semio_plugin::GranularityDefinition;
#[allow(unused_imports)]
use semio_plugin::HoverSpec;
#[allow(unused_imports)]
use semio_plugin::InteractionDefinition;
#[allow(unused_imports)]
use semio_plugin::InteractionRef;
#[allow(unused_imports)]
use semio_plugin::InteractionTopology;
#[allow(unused_imports)]
use semio_ui_locale::Label;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::MergeMode;
#[allow(unused_imports)]
use semio_plugin::NoDraft;
#[allow(unused_imports)]
use semio_plugin::NoDraftMutation;
#[allow(unused_imports)]
use semio_plugin::SelectionMethod;
#[allow(unused_imports)]
use semio_plugin::SelectionMode;
#[allow(unused_imports)]
use semio_plugin::SelectionSpec;
#[allow(unused_imports)]
use semio_plugin::WindowEngagement;
#[allow(unused_imports)]
use semio_plugin::WindowMeasure;
#[allow(unused_imports)]
use std::collections::HashMap;
#[allow(unused_imports)]
use semio_framework_2d_compute::EngineHandles;
pub(crate) mod context {
    use crate::editor::note::*;
use crate::editor::note::commands::ink_apply_events;
use crate::editor::note::dispatch_ctx::NoteDispatchCtx;
use crate::editor::note::support::NOTE_INTERACTION_BLOCKS;
use crate::op::NoteMutation;
use crate::standards::v1::subsets::any::io::text::snapshot::empty_note_snapshot;
use semio_plugin::ActionKind;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::DslValue;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::HierarchyProvider;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::UtilityCategory;
    use crate::editor::note::command_enum::NoteCommand;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry};
    use semio_plugin::{ActionMeta, App, EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};

    pub type NoteApp = VcsArtifactApp<EditorApp<NotePlayApp>>;

    /// 🧪️ SDK gap (contract §2.4/§7.4 handoff): `context::new_app_with_registry`'s signature is still
    /// `fn(manifest: fn() -> App)`, not yet updated for the `AppDefinition`-returning `create_note_app`
    /// convention — this tiny local wrapper adapts it back into the `App { definition, examples }`
    /// shape that fn still expects (mirrors trinity/jack's `trinity_jack_manifest_for_tests`, the
    /// first real W2 packet to hit this exact gap).
    pub fn note_manifest_for_tests() -> App {
        App { definition: create_note_app(), examples: Vec::new() }
    }

    semio_plugin::history_edit_acceptance_law!("note", NotePlayApp, note_manifest_for_tests, "../..");

    /// 🧪️ An app instance bound to instance 1. The registry-LESS `artifact_app_laws::new_app` is
    /// unusable for this app: `VcsArtifactApp::with_registry_on_bus` joins
    /// `NotePlayApp::bounded_first_step_tool_proofs()` against the registry's `Migrated` tool ids, and
    /// with an empty `AppActionRegistry` that join is empty — construction panics with
    /// `interactive-job.catalog-authority` … `generated_migrated=false`. A registry-less wrapper could
    /// not dispatch anything anyway (`admit_command_wire_with_proof` refuses every verb with no
    /// manifest declaration), so this delegates to the manifest-backed constructor.
    pub async fn note_app() -> OwnedNoteApp {
        note_app_with_registry_id(1).await
    }

    /// 🧪️ An app wired to the real manifest registry — enforces View/Shell kind discipline.
    pub async fn note_app_with_registry() -> OwnedNoteApp {
        note_app_with_registry_id(1).await
    }

    /// 🪪️ A registry-backed app with an exact runtime identity for parallel ownership laws.
    pub async fn note_app_with_registry_id(instance_id: u32) -> OwnedNoteApp {
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = new_app_with_registry::<EditorApp<NotePlayApp>>(note_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        app.bind_instance_id(instance_id).await;
        OwnedNoteApp(app, scope)
    }

    /// 🔚 A mounted app that RETIRES ITSELF. A live `ArtifactStore` asserts in `Drop`
    /// (`artifact store reached Drop without its exact terminal-empty shallow-shell witness`) unless
    /// it walked its bounded close loop first, so the fixture owns the close instead of asking every
    /// law to remember a trailing `close(&mut app)` — which is what makes a law that fails an
    /// assertion report ITS failure instead of a close panic. Skipped while unwinding, where the
    /// original panic is the report worth keeping. Derefs to the bare app for every read and dispatch.
    /// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
    /// scope pays the caller's terminal retirement after the paid app close.
    pub struct OwnedNoteApp(pub NoteApp, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);

    impl OwnedNoteApp {
        /// 🔚 Walks the bounded close protocol; idempotent (a terminal-empty app returns at once).
        pub fn close(&mut self) {
            semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
        }
    }

    impl std::ops::Deref for OwnedNoteApp {
        type Target = NoteApp;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl std::ops::DerefMut for OwnedNoteApp {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    impl Drop for OwnedNoteApp {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                self.close();
            }
        }
    }

    pub fn composite_view(id: &str) -> ViewModel {
        ViewModel {
            window_instances: vec![
                ViewWindowInstance { id: id.into(), window_kind_id: NOTE_PLAY_WINDOW_COMPOSITE.into() },
                ViewWindowInstance { id: NOTE_PLAY_WINDOW_NAVIGATOR.into(), window_kind_id: NOTE_PLAY_WINDOW_NAVIGATOR.into() },
            ],
            ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
        }
        .for_window_instance(id)
        .expect("Note composite test window roster")
    }

    fn action_meta(actor: &str, instance_id: u32, view_state: ViewModel) -> ActionMeta {
        ActionMeta { instance_id, view_state: Some(view_state), ..meta(actor) }
    }

    /// 📬️ Advances and consumes one host turn at a time, including the mandatory completion
    /// witness counted by `has_pending_typed_operations` between the event and UI scope channels.
    async fn settle(app: &mut OwnedNoteApp, receiver: u32, result: Result<InvocationResult, Fault>) -> Result<InvocationResult, Fault> {
        let mut result = result?;
        for _ in 0..1_048_576 {
            if !app.has_pending_typed_operations() {
                return Ok(result);
            }
            PluginApp::maintenance_step(&mut app.0, app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).map_err(|failure| Fault::from(format!("{failure:?}")))?;
            app.0.advance_typed_operation_publication(&mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map_err(|failure| Fault::from(format!("{failure:?}")))?;
            if let Some(page) = app.take_typed_operation_result_page(receiver) {
                if page.lane == semio_plugin::app::TypedOperationResultLane::Fault {
                    return Err(Fault::from(String::from_utf8_lossy(page.bytes()).into_owned()));
                }
                app.acknowledge_typed_operation_result(page.token)?;
            }
            result.requested_effects.extend(app.take_typed_operation_effect());
            result.events.extend(app.take_typed_operation_event());
            let _ = app.take_typed_operation_completion().await?;
            if let Some(scope) = app.take_typed_operation_ui_scope() {
                result.ui_scope = scope;
            }
        }
        Err(Fault::from("Note test operation did not settle"))
    }

    pub async fn dispatch(app: &mut OwnedNoteApp, command: NoteCommand) -> InvocationResult {
        dispatch_with_view(app, command, composite_view(NOTE_PLAY_WINDOW_COMPOSITE)).await
    }

    pub async fn dispatch_with_view(app: &mut OwnedNoteApp, command: NoteCommand, view_state: ViewModel) -> InvocationResult {
        dispatch_with_view_for_instance(app, command, 1, view_state).await
    }

    pub async fn dispatch_with_view_for_instance(app: &mut OwnedNoteApp, command: NoteCommand, instance_id: u32, view_state: ViewModel) -> InvocationResult {
        let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &action_meta("local", instance_id, view_state), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
        settle(app, instance_id, result).await.expect("dispatch")
    }

    pub async fn render(app: &mut OwnedNoteApp, body_key: &str) -> String {
        render_with_view(app, body_key, &composite_view(NOTE_PLAY_WINDOW_COMPOSITE)).await
    }

    pub async fn render_with_view(app: &mut OwnedNoteApp, body_key: &str, view_state: &ViewModel) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, view_state, app.1.cx()).await.expect("render json")
    }

    /// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: picking is now the framework's
    /// injected `interactionSelect` verb, dispatched against the "blocks" domain declared on this app —
    /// requires `note_app_with_registry()` (a bare `note_app()` has no declared interaction domains to
    /// select against). `ids` are raw block ids, converted to the row-id-prefixed `InteractionTarget`
    /// id the document panel tree/`interaction_topology` both use (see `note_blocks_topology`'s doc
    /// comment).
    pub async fn select_blocks(app: &mut OwnedNoteApp, ids: &[&str]) {
        let target_list: Vec<serde_json::Value> = ids.iter().map(|id| serde_json::json!({ "granularity": "block", "id": format!("note-play-block:{id}") })).collect();
        let targets = serde_json::to_string(&target_list).expect("targets json");
        let args = Some(semio_plugin::dsl_value!({ "domainId": NOTE_INTERACTION_BLOCKS, "targets": targets, "merge": "replace" }));
        let result = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "interactionSelect", args, &action_meta("test", 1, composite_view(NOTE_PLAY_WINDOW_COMPOSITE)), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.map_err(|failure| Fault::from(format!("{failure:?}")));
        settle(app, 1, result).await.expect("interactionSelect");
    }

    pub async fn close_app(app: &mut OwnedNoteApp) {
        app.close();
    }
}

use crate::editor::note::*;
use crate::editor::note::command_enum::NoteCommand;
use crate::editor::note::commands::{add_block, delete_block, delete_selection, duplicate_block, duplicate_selection, move_block, patch_blocks};
use crate::editor::note::commands::{engagement_input, engagement_submit, navigator_engagement_input};
use crate::editor::note::commands::save_download;
use crate::editor::note::commands::{nudge_selection, nudge_selection_down, nudge_selection_down_fast, nudge_selection_left, nudge_selection_left_fast, nudge_selection_right, nudge_selection_right_fast, nudge_selection_up, nudge_selection_up_fast};
use crate::editor::note::commands::{set_active_example, load_document_json};
use crate::editor::note::commands::{set_camera, set_camera_zoom};
use crate::editor::note::commands::{set_eraser_radius, set_pencil_width};
use crate::editor::note::commands::{set_grid_opacity, set_grid_spacing, set_grid_subdivisions, set_grid_visible};
use crate::editor::note::commands::{set_snap_enabled, set_snap_grid_spacing};
use crate::editor::note::unit_tests::context::note_app;
use crate::editor::note::window;
use semio_plugin::{artifact_app_laws, ActionKind as Kind, PluginApp};

//#region 🔖️CommandSurface
/// 🏷️ Every declared manifest action id must be reachable as exactly one command row, and every
/// row's wire keyword must be distinct — the cross-cutting invariant `app_commands!` is there to
/// hold.
#[semio_framework_async_macros::async_test]
async fn command_ids_are_unique_across_every_row() {
    let ids: Vec<&str> = every_command().iter().map(|command| NotePlayApp::command_id(command)).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    assert_eq!(ids.len(), 33, "every NoteCommand row must be covered by every_command()");
}

/// ⚖️ LAW: text and binary are two projections of the same command, for every single row.
#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_through_text_and_binary() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}

/// 🧾️ One representative value per row, in declaration (= binary ordinal) order.
pub(crate) fn every_command() -> Vec<NoteCommand> {
    vec![
        NoteCommand::SetGridVisible(set_grid_visible::SetGridVisible { value: Some(true) }),
        NoteCommand::SetGridSpacing(set_grid_spacing::SetGridSpacing { value: 16.0 }),
        NoteCommand::SetGridSubdivisions(set_grid_subdivisions::SetGridSubdivisions { value: 8.0 }),
        NoteCommand::SetGridOpacity(set_grid_opacity::SetGridOpacity { value: 0.6 }),
        NoteCommand::SetSnapEnabled(set_snap_enabled::SetSnapEnabled { value: Some(false) }),
        NoteCommand::SetSnapGridSpacing(set_snap_grid_spacing::SetSnapGridSpacing { value: 4.0 }),
        NoteCommand::SetPencilWidth(set_pencil_width::SetPencilWidth { value: 5.0 }),
        NoteCommand::SetEraserRadius(set_eraser_radius::SetEraserRadius { value: 20.0 }),
        NoteCommand::AddBlock(add_block::AddBlock { kind: "text".into(), x: 10.0, y: 20.0 }),
        NoteCommand::MoveBlock(move_block::MoveBlock { block_id: "b1".into(), target_row_id: "note-play-block:b2".into(), drop_position: "after".into() }),
        NoteCommand::DeleteBlock(delete_block::DeleteBlock { block_id: "b1".into() }),
        NoteCommand::DeleteSelection(delete_selection::DeleteSelection {}),
        NoteCommand::DuplicateBlock(duplicate_block::DuplicateBlock { block_id: "b1".into() }),
        NoteCommand::DuplicateSelection(duplicate_selection::DuplicateSelection {}),
        NoteCommand::PatchBlocks(patch_blocks::PatchBlocks { block_ids: vec!["b1".into()], field: "name".into(), value: "Renamed".into() }),
        NoteCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "semio".into() }),
        NoteCommand::LoadDocumentJson(load_document_json::LoadDocumentJson { json: "{\"schema\":\"note.document\"}".into() }),
        NoteCommand::InkApplyEvents(ink_apply_events::InkApplyEvents { events_json: "[]".into(), phase: Some("commit".into()), reason: None, gesture_json: None, select_ids: None }),
        NoteCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: Some("Renamed".into()) }),
        NoteCommand::NudgeSelection(nudge_selection::NudgeSelection { dx: 1.0, dy: -1.0 }),
        NoteCommand::NudgeSelectionUp(nudge_selection_up::NudgeSelectionUp {}),
        NoteCommand::NudgeSelectionDown(nudge_selection_down::NudgeSelectionDown {}),
        NoteCommand::NudgeSelectionLeft(nudge_selection_left::NudgeSelectionLeft {}),
        NoteCommand::NudgeSelectionRight(nudge_selection_right::NudgeSelectionRight {}),
        NoteCommand::NudgeSelectionUpFast(nudge_selection_up_fast::NudgeSelectionUpFast {}),
        NoteCommand::NudgeSelectionDownFast(nudge_selection_down_fast::NudgeSelectionDownFast {}),
        NoteCommand::NudgeSelectionLeftFast(nudge_selection_left_fast::NudgeSelectionLeftFast {}),
        NoteCommand::NudgeSelectionRightFast(nudge_selection_right_fast::NudgeSelectionRightFast {}),
        NoteCommand::SetCamera(set_camera::SetCamera { camera: crate::NoteCamera { x: 9.0, y: 9.0, zoom: 2.0 } }),
        NoteCommand::SetCameraZoom(set_camera_zoom::SetCameraZoom { value: 1.5 }),
        NoteCommand::EngagementInput(engagement_input::EngagementInput { value: "Renaming…".into() }),
        NoteCommand::NavigatorEngagementInput(navigator_engagement_input::NavigatorEngagementInput {}),
        NoteCommand::SaveDownload(save_download::SaveDownload {}),
    ]
}

/// 🎞️ Pins the exact hex for rows whose `Option` fields make `None`/`Some` distinct wire cases —
/// copied from the pre-migration `🧪️wire-baseline-before.txt` dump.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_pre_migration_bytes() {
    semio_os_store_test_support::assert_op_text_binary_equivalence(&NoteCommand::SetGridVisible(set_grid_visible::SetGridVisible { value: None }));
    semio_os_store_test_support::assert_op_text_binary_equivalence(&NoteCommand::SetSnapEnabled(set_snap_enabled::SetSnapEnabled { value: None }));
    semio_os_store_test_support::assert_op_text_binary_equivalence(&NoteCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: None }));
    semio_os_store_test_support::assert_op_text_binary_equivalence(&NoteCommand::InkApplyEvents(ink_apply_events::InkApplyEvents { events_json: "[]".into(), phase: Some("stream".into()), reason: None, gesture_json: Some("{\"kind\":\"drag\",\"ids\":[\"b1\"],\"dx\":1,\"dy\":2}".into()), select_ids: None }));
}
//#endregion 🔖️CommandSurface

//#region 🔖️ActionBridge
/// 🎯️ Every command row, spelled the way the shell sends it (camelCase keys, bare payload object),
/// must round-trip — the boundary that was missing entirely before ticket
/// 26/09/17/NOTE-PLUGIN-END-TO-END (every shell action was refused as "not framework-reserved").
#[semio_framework_async_macros::async_test]
async fn command_from_action_round_trips_every_command_id() {
    for command in every_command() {
        let id = command.command_id();
        let payload = match semio_framework_value::ToValue::to_value(&command) {
            semio_framework_value::DslValue::Object(entries) if entries.len() == 1 => entries[0].1.clone(),
            other => other,
        };
        let bridged = NotePlayApp::command_from_action(id, Some((camel_case_keys(&payload)).clone()), None).unwrap_or_else(|error| panic!("action {id} failed to bridge: {}", error.message));
        assert_eq!(bridged, command, "payload drifted through the bridge for action {id}");
    }
    assert!(NotePlayApp::command_from_action("nonsense", None, None).is_err());
}

/// 🐫️ The shell's spelling of the payload keys.
fn camel_case_keys(value: &semio_framework_value::DslValue) -> semio_framework_value::DslValue {
    match value {
        semio_framework_value::DslValue::Object(entries) => semio_framework_value::DslValue::Object(
            entries
                .iter()
                .map(|(key, value)| {
                    let mut camel = String::new();
                    let mut upper = false;
                    for ch in key.chars() {
                        if ch == '_' {
                            upper = true;
                        } else if upper {
                            camel.push(ch.to_ascii_uppercase());
                            upper = false;
                        } else {
                            camel.push(ch);
                        }
                    }
                    (camel, value.clone())
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

/// 🧱️ The host's control contracts (JSON integers, text `value`s, panel quick-add rows, the ink canvas
/// gesture payload, flat camera poses, shell window keys) reach the same rows.
#[semio_framework_async_macros::async_test]
async fn command_from_action_bridges_host_control_contracts() {
    let args = |json: serde_json::Value| semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&json.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture JSON"));
    assert_eq!(
        NotePlayApp::command_from_action("addBlock", Some((args(serde_json::json!({ "kind": "math" }))).clone()), None).expect("panel quick-add"),
        NoteCommand::AddBlock(add_block::AddBlock { kind: "math".into(), x: 0.0, y: 0.0 })
    );
    assert_eq!(
        NotePlayApp::command_from_action("addBlock", Some((args(serde_json::json!({ "kind": "text", "x": 12, "y": "24.5", "windowId": "note-composite" }))).clone()), None).expect("palette form"),
        NoteCommand::AddBlock(add_block::AddBlock { kind: "text".into(), x: 12.0, y: 24.5 })
    );
    assert_eq!(
        NotePlayApp::command_from_action("inkApplyEvents", Some((args(serde_json::json!({ "eventsJson": "[{\"operation\":\"removeBlock\",\"blockId\":\"b1\"}]", "selectIds": ["b1"] }))).clone()), None).expect("one-shot ink canvas gesture"),
        NoteCommand::InkApplyEvents(ink_apply_events::InkApplyEvents { events_json: "[{\"operation\":\"removeBlock\",\"blockId\":\"b1\"}]".into(), phase: None, reason: None, gesture_json: None, select_ids: Some(vec!["b1".into()]) })
    );
    assert_eq!(
        NotePlayApp::command_from_action("inkApplyEvents", Some((args(serde_json::json!({ "phase": "abort", "reason": "captureLost" }))).clone()), None).expect("ink gesture abort"),
        NoteCommand::InkApplyEvents(ink_apply_events::InkApplyEvents { events_json: "[]".into(), phase: Some("abort".into()), reason: Some("captureLost".into()), gesture_json: None, select_ids: None })
    );
    assert_eq!(
        NotePlayApp::command_from_action("inkApplyEvents", Some((args(serde_json::json!({ "phase": "stream", "gestureJson": "{\"kind\":\"drag\",\"ids\":[\"b1\"],\"dx\":4,\"dy\":0}" }))).clone()), None).expect("ink drag tick"),
        NoteCommand::InkApplyEvents(ink_apply_events::InkApplyEvents { events_json: "[]".into(), phase: Some("stream".into()), reason: None, gesture_json: Some("{\"kind\":\"drag\",\"ids\":[\"b1\"],\"dx\":4,\"dy\":0}".into()), select_ids: None })
    );
    assert_eq!(
        NotePlayApp::command_from_action("patchBlocks", Some((args(serde_json::json!({ "blockId": "b1", "field": "x", "value": 120 }))).clone()), None).expect("inspector patch"),
        NoteCommand::PatchBlocks(patch_blocks::PatchBlocks { block_ids: vec!["b1".into()], field: "x".into(), value: "120".into() })
    );
    assert_eq!(NotePlayApp::command_from_action("setGridSpacing", Some((args(serde_json::json!({ "value": "24" }))).clone()), None).expect("text slider"), NoteCommand::SetGridSpacing(set_grid_spacing::SetGridSpacing { value: 24.0 }));
    assert_eq!(NotePlayApp::command_from_action("setSnapEnabled", Some((args(serde_json::json!({ "checked": true }))).clone()), None).expect("toggle"), NoteCommand::SetSnapEnabled(set_snap_enabled::SetSnapEnabled { value: Some(true) }));
    assert_eq!(NotePlayApp::command_from_action("setGridVisible", None, None).expect("toggle without value"), NoteCommand::SetGridVisible(set_grid_visible::SetGridVisible { value: None }));
    assert_eq!(
        NotePlayApp::command_from_action("setCamera", Some((args(serde_json::json!({ "x": 1, "y": 2, "zoom": 1.5 }))).clone()), None).expect("flat camera"),
        NoteCommand::SetCamera(set_camera::SetCamera { camera: crate::NoteCamera { x: 1.0, y: 2.0, zoom: 1.5 } })
    );
    assert_eq!(NotePlayApp::command_from_action("engagementSubmit", Some((args(serde_json::json!({ "value": null }))).clone()), None).expect("submit without value"), NoteCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: None }));
    assert_eq!(NotePlayApp::command_from_action("deleteSelection", Some((args(serde_json::json!({ "windowId": "note-composite" }))).clone()), None).expect("keybound verb"), NoteCommand::DeleteSelection(delete_selection::DeleteSelection {}));
    assert!(NotePlayApp::command_from_action("deleteBlock", None, None).is_err(), "a required field must not be defaulted silently");
}
/// 🧾️ LAW (census): every note verb that cannot be built without arguments declares the arguments it reads, so a
/// schema-driven caller (an agent through the semio MCP, a staged rail form) can address it at all — `patchBlocks`,
/// `deleteBlock`, `moveBlock` and `duplicateBlock` declared none, so their MCP input schema was `{}` (G10, session 12).
#[semio_framework_async_macros::async_test]
async fn every_note_verb_that_reads_arguments_declares_them() {
    let definition = create_note_app();
    let undeclared: Vec<&str> = definition
        .actions
        .iter()
        .chain(definition.window_kinds.iter().flat_map(|window| window.actions.iter()))
        .map(|action| (action.id.as_str(), action.args.is_empty()))
        .chain(definition.commands.iter().map(|command| (command.id.as_str(), command.args.is_empty())))
        .filter(|(id, no_args)| *no_args && NotePlayApp::command_from_action(id, None, None).is_err_and(|fault| fault.code.0 == "app.command.invalid-args"))
        .map(|(id, _)| id)
        .collect();
    assert!(undeclared.is_empty(), "verbs that read arguments but declare none: {undeclared:?}");
}
/// 🎯️ LAW: an agent addresses a block by the arguments the block verbs DECLARE — an object keyed only by the declared
/// ids (`blockId`, `targetRowId`, `dropPosition`, `blockIds`, `field`, `value`) decodes to the typed command.
#[semio_framework_async_macros::async_test]
async fn the_block_verbs_decode_from_exactly_their_declared_arguments() {
    let definition = create_note_app();
    let declared = |verb: &str| definition.commands.iter().find(|command| command.id == verb).map(|command| command.args.iter().map(|arg| arg.id.clone()).collect::<Vec<_>>()).unwrap_or_default();
    let args = |json: serde_json::Value| semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&json.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("agent arguments"));
    assert_eq!(declared("deleteBlock"), ["blockId"]);
    assert_eq!(declared("duplicateBlock"), ["blockId"]);
    assert_eq!(declared("moveBlock"), ["blockId", "targetRowId", "dropPosition"]);
    assert_eq!(declared("patchBlocks"), ["blockIds", "field", "value"]);
    assert_eq!(NotePlayApp::command_from_action("deleteBlock", Some((args(serde_json::json!({ "blockId": "b1" }))).clone()), None).expect("delete"), NoteCommand::DeleteBlock(delete_block::DeleteBlock { block_id: "b1".into() }));
    assert_eq!(NotePlayApp::command_from_action("duplicateBlock", Some((args(serde_json::json!({ "blockId": "b1" }))).clone()), None).expect("duplicate"), NoteCommand::DuplicateBlock(duplicate_block::DuplicateBlock { block_id: "b1".into() }));
    assert_eq!(
        NotePlayApp::command_from_action("moveBlock", Some((args(serde_json::json!({ "blockId": "b1", "targetRowId": "row-b2", "dropPosition": "before" }))).clone()), None).expect("move"),
        NoteCommand::MoveBlock(move_block::MoveBlock { block_id: "b1".into(), target_row_id: "row-b2".into(), drop_position: "before".into() })
    );
    assert_eq!(
        NotePlayApp::command_from_action("patchBlocks", Some((args(serde_json::json!({ "blockIds": ["b1", "b2"], "field": "textContent", "value": "Hello" }))).clone()), None).expect("patch"),
        NoteCommand::PatchBlocks(patch_blocks::PatchBlocks { block_ids: vec!["b1".into(), "b2".into()], field: "textContent".into(), value: "Hello".into() })
    );
}

/// 🚫️ LAW: a block verb that cannot move the document is refused by name — an id the note does not hold is
/// `mutation.target-missing`; no ids, an unknown field or a value the field cannot read is `app.command.invalid-args`
/// — and a valid patch still sets the text an agent asked for.
#[semio_framework_async_macros::async_test]
async fn the_block_verbs_refuse_what_they_cannot_apply() {
    use crate::schema::mutations::apply_note_mutation;
    let mut ids = crate::schema::NoteIdOwner::new("block-verb-refusals", 0);
    let block = crate::schema::create_block_by_kind(&mut ids, "text", 0.0, 0.0);
    let target = crate::schema::block_id(&block).to_string();
    let document = NoteSnapshot { blocks: vec![block], ..crate::standards::v1::subsets::any::io::text::snapshot::empty_note_snapshot() };
    let history = semio_plugin::HistoryView::empty();
    let config = semio_plugin::NoConfig::default();
    let doc = semio_plugin::ArtifactView::new(&document, &history);
    let cfg = semio_plugin::ConfigView { snapshot: &config, window: None };
    let mut ctx = crate::editor::note::dispatch_ctx::NoteDispatchCtx { selected_block_ids: Vec::new(), id_owner: crate::schema::NoteIdOwner::new("block-verb-refusals", 1), view_state: None, window_transient: Default::default(), window_transient_owner: None };
    let patch = |ids: &[&str], field: &str, value: &str| patch_blocks::PatchBlocks { block_ids: ids.iter().map(|id| (*id).to_string()).collect(), field: field.into(), value: value.into() };
    let code = |result: Result<Emit<NoteMutation, semio_plugin::NoConfigMutation>, Fault>| result.err().expect("refused").code.0;
    assert_eq!(code(patch_blocks::handle(&patch(&["no-such-block"], "name", "x"), &doc, &cfg, &mut ctx)), "mutation.target-missing");
    assert_eq!(code(patch_blocks::handle(&patch(&[], "name", "x"), &doc, &cfg, &mut ctx)), "app.command.invalid-args");
    assert_eq!(code(patch_blocks::handle(&patch(&[&target], "rotation", "5"), &doc, &cfg, &mut ctx)), "app.command.invalid-args");
    assert_eq!(code(patch_blocks::handle(&patch(&[&target], "x", "left"), &doc, &cfg, &mut ctx)), "app.command.invalid-args");
    assert_eq!(code(patch_blocks::handle(&patch(&[&target], "visible", "maybe"), &doc, &cfg, &mut ctx)), "app.command.invalid-args");
    assert_eq!(code(delete_block::handle(&delete_block::DeleteBlock { block_id: "no-such-block".into() }, &doc, &cfg, &mut ctx)), "mutation.target-missing");
    assert_eq!(code(duplicate_block::handle(&duplicate_block::DuplicateBlock { block_id: "no-such-block".into() }, &doc, &cfg, &mut ctx)), "mutation.target-missing");
    assert_eq!(code(move_block::handle(&move_block::MoveBlock { block_id: "no-such-block".into(), target_row_id: String::new(), drop_position: "inside".into() }, &doc, &cfg, &mut ctx)), "mutation.target-missing");
    let emit = patch_blocks::handle(&patch(&[&target], "textContent", "Hello agent"), &doc, &cfg, &mut ctx).expect("a valid patch applies");
    let next = emit.artifact_mutations.iter().try_fold(document.clone(), |current, mutation| apply_note_mutation(&current, mutation)).expect("apply patch");
    assert!(semio_framework_pack_json::to_json_string(&next).contains("Hello agent"), "the patched text is in the document");
}
//#endregion 🔖️ActionBridge

//#region 🔖️ManifestSanity
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let json = serde_json::to_string(&create_note_app()).expect("app definition json");
    for id in [NOTE_PLAY_WINDOW_COMPOSITE, NOTE_PLAY_WINDOW_NAVIGATOR] {
        assert!(json.contains(id), "window kind {id} missing from the manifest: {json}");
    }
    for body in [NOTE_PLAY_BODY_ARTIFACT, NOTE_PLAY_BODY_CATALOGUE, NOTE_PLAY_BODY_PROPERTIES] {
        assert!(json.contains(body), "panel body {body} missing from the manifest");
    }
    assert!(json.contains("s.note.note"), "artifact kind missing from the manifest");
}

#[semio_framework_async_macros::async_test]
async fn note_tools_and_window_utilities_have_distinct_owners() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/input-ownership.json")).unwrap();
    let ids = |key: &str| law[key].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect::<Vec<_>>();
    let definition = create_note_app();
    let utility_ids: Vec<&str> = definition.utilities.iter().map(|utility| utility.id.as_str()).collect();
    assert_eq!(utility_ids, ids("utilities"));
    let tool_ids: Vec<&str> = definition.tools.iter().map(|tool| tool.id.as_str()).collect();
    assert_eq!(tool_ids, ids("tools"));
    let mode = definition.modes.iter().find(|mode| mode.id == edit::NOTE_PLAY_MODE_EDIT).expect("edit mode");
    assert_eq!(mode.tools.iter().map(|tool| tool.as_str()).collect::<Vec<_>>(), tool_ids);
    let selects: Vec<&str> = definition.utilities.iter().filter(|utility| utility.category == Some(UtilityCategory::Selection)).map(|utility| utility.id.as_str()).collect();
    assert_eq!(selects, ["selectDirect", "selectMarquee"]);
    let composite_window = definition.window_kinds.iter().find(|window| window.id == NOTE_PLAY_WINDOW_COMPOSITE).expect("composite window");
    assert_eq!(composite_window.utilities.iter().map(|utility| utility.as_str()).collect::<Vec<_>>(), utility_ids);
    let nav_window = definition.window_kinds.iter().find(|window| window.id == NOTE_PLAY_WINDOW_NAVIGATOR).expect("navigator window");
    assert!(nav_window.utilities.is_empty());
    let mut view = semio_plugin::ViewModel::new(semio_plugin::Locale::En, semio_ui_locale::Terminology::Native);
    view.focused_window_id = Some("focused-sibling".into());
    view.active_utility_by_window_id.insert("focused-sibling".into(), Some("selectMarquee".into()));
    for row in law["cases"].as_array().unwrap().iter().filter(|row| row["interactive"] == true) {
        let window = row["window"].as_str().unwrap().to_string();
        view.window_id = Some(window.clone());
        view.active_utility_by_window_id.insert(window, row["utility"].as_str().map(str::to_owned));
        view.active_tool_id = row["tool"].as_str().map(str::to_owned);
        assert_eq!(Some(note_canvas_input(&view)), row["expected"].as_str(), "{}", row["name"]);
    }
    let labels = note_play_labels(&view);
    let doc = empty_note_snapshot();
    let measures = composite::tool_measures(&doc, labels);
    assert_eq!(measures.len(), 3);
    for id in ["pencil", "eraserStroke", "eraserPoint"] {
        assert!(matches!(measures[id].as_slice(), [WindowMeasure::Group {active_utility_id: None, ..}]));
    }
    let dispatchable = semio_framework::window_kind_actions(&definition, composite_window);
    assert!(dispatchable.iter().any(|action| action.id == semio_framework::SET_ACTIVE_UTILITY_ACTION_ID && matches!(action.kind, Kind::View)));
}
//#endregion 🔖️ManifestSanity

//#region 🔖️Interaction
/// 🕹️ The `blocks` domain is declared `HierarchyProvider::Topology`, transitive on both hover and
/// selection, and scoped to the composite (canvas) window kind.
#[semio_framework_async_macros::async_test]
async fn blocks_interaction_domain_is_declared_topology_and_transitive_on_the_composite_window() {
    let definition = create_note_app();
    let blocks = definition.interactions.iter().find(|interaction| interaction.id == NOTE_INTERACTION_BLOCKS).expect("blocks interaction domain declared");
    assert!(matches!(blocks.hierarchy, HierarchyProvider::Topology));
    assert!(blocks.hover.transitive, "blocks hover must be transitive so a hovered group covers its descendants");
    assert!(blocks.selection.transitive, "blocks selection must be transitive so a selected group covers its descendants");
    let composite_window = definition.window_kinds.iter().find(|window| window.id == NOTE_PLAY_WINDOW_COMPOSITE).expect("composite window kind declared");
    assert!(composite_window.interactions.iter().any(|interaction_ref| interaction_ref.as_str() == NOTE_INTERACTION_BLOCKS), "composite window must reference the blocks interaction domain");
}

/// 🌳️ `interaction_topology` walks the document's own Group nesting into `TopologyNode.parent`
/// links — a top-level block has no parent, every group child's parent is the group's own row id.
#[semio_framework_async_macros::async_test]
async fn interaction_topology_walks_group_nesting_into_parent_links() {
    let document = crate::standards::v1::subsets::any::io::text::snapshot::semio_example_snapshot();
    let config = NoConfig::default();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let cfg = ConfigView { snapshot: &config, window: None };
    let topology = NotePlayApp::interaction_topology(&doc, &cfg).expect("valid retained interaction fixture");
    let blocks = topology.domains.get(NOTE_INTERACTION_BLOCKS).expect("blocks domain present in topology");
    assert!(!blocks.ordered.is_empty(), "the semio example document must produce a non-empty blocks topology");
    assert_eq!(blocks.ordered.len(), crate::schema::flatten_blocks(&document.blocks).len(), "topology must cover every block, nested or not");
}

/// 🌱️ An empty document has no blocks to select — an empty topology (every stale `blocks`
/// selection id gets pruned).
#[semio_framework_async_macros::async_test]
async fn interaction_topology_is_empty_for_a_document_with_no_blocks() {
    let document = empty_note_snapshot();
    let config = NoConfig::default();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let cfg = ConfigView { snapshot: &config, window: None };
    let topology = NotePlayApp::interaction_topology(&doc, &cfg).expect("valid retained interaction fixture");
    assert!(topology.domains.get(NOTE_INTERACTION_BLOCKS).expect("blocks domain present in topology").ordered.is_empty());
}

/// 🕹️ Retained verb over the framework-owned selection: `delete-selection` reads the "blocks" selection
/// resolved into `NoteDispatchCtx`. Driven at the handler with that selection because the native app harness
/// hands a migrated verb's tool job an EMPTY `InteractionState` (ticket 26/09/17/NOTE-PLUGIN-END-TO-END,
/// proven with `[TRACE]` instrumentation); the react shell delivers it — the ticket's interact probe picks a
/// tree row and presses Delete.
#[semio_framework_async_macros::async_test]
async fn delete_selection_deletes_the_selected_blocks() {
    use crate::schema::mutations::apply_note_mutation;
    let mut ids = crate::schema::NoteIdOwner::new("delete-selection-test", 0);
    let block = crate::schema::create_block_by_kind(&mut ids, "text", 0.0, 0.0);
    let target = crate::schema::block_id(&block).to_string();
    let document = NoteSnapshot { blocks: vec![block], ..crate::standards::v1::subsets::any::io::text::snapshot::empty_note_snapshot() };
    let history = semio_plugin::HistoryView::empty();
    let mut ctx = crate::editor::note::dispatch_ctx::NoteDispatchCtx { selected_block_ids: vec![target.clone()], id_owner: crate::schema::NoteIdOwner::new("delete-selection-test", 1), view_state: None, window_transient: Default::default(), window_transient_owner: None };
    let emit = delete_selection::handle(&delete_selection::DeleteSelection {}, &semio_plugin::ArtifactView::new(&document, &history), &semio_plugin::ConfigView { snapshot: &semio_plugin::NoConfig::default(), window: None }, &mut ctx).expect("delete selection");
    let next = emit.artifact_mutations.iter().try_fold(document.clone(), |current, mutation| apply_note_mutation(&current, mutation)).expect("apply delete");
    assert!(next.blocks.is_empty(), "the selected block must be deleted");
}

//#endregion 🔖️Interaction

#[test]
fn note_engagement_localizes_and_admits_exactly_one_block() {
    for verb in [semio_plugin::InteractionVerb::Select, semio_plugin::InteractionVerb::ClearSelection, semio_plugin::InteractionVerb::SelectAll] {
        let scope = <NotePlayApp as ArtifactEditor>::interaction_scope(verb, &[NOTE_INTERACTION_BLOCKS]);
        assert!(matches!(scope, Some(semio_plugin::kernel::UiDirtyScope::Partial { engagements: true, .. })));
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️engagement.json")).unwrap();
    let mut document = empty_note_snapshot();
    document.grid_visible = Some(false);
    document.snap_enabled = Some(false);
    let camera = crate::NoteCamera { x: 0.0, y: 0.0, zoom: 1.0 };
    for (locale, key) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
        let view = semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native);
        let labels = note_play_labels(&view);
        for case in fixture["selections"].as_array().unwrap() {
            let rows: Vec<String> = serde_json::from_value(case["rows"].clone()).unwrap();
            let engagement = composite::engagement(&document, &camera, "draft", labels, &rows);
            let input = engagement.input.unwrap();
            assert_eq!(input.disabled, Some(case["disabled"].as_bool().unwrap()));
            assert_eq!(input.placeholder.as_deref(), fixture[key]["placeholder"].as_str());
            assert_eq!(input.value.as_deref(), Some("draft"));
            let status = engagement.status.unwrap();
            assert_eq!(status[0].text, fixture[key]["counts"].as_str().unwrap());
            assert_eq!(status[1].text, fixture[key]["grid"].as_str().unwrap());
        }
    }
}

//#region 🔖️Locale
#[semio_framework_async_macros::async_test]
async fn note_labels_resolve_native_by_default() {
    let mut app = note_app().await;
    let document_json = crate::editor::note::unit_tests::context::render(&mut app, NOTE_PLAY_BODY_ARTIFACT).await;
    assert!(document_json.contains("Add Text"));
    let catalogue_json = crate::editor::note::unit_tests::context::render(&mut app, NOTE_PLAY_BODY_CATALOGUE).await;
    assert!(catalogue_json.contains("Block kinds"));
}
//#endregion 🔖️Locale

//#region 🪟️WindowOwnership
#[semio_framework_async_macros::async_test]
async fn note_empty_config_owner_registry_rejects_nonempty_pack_and_retires_terminal_empty() {
    Box::pin(async {
        use crate::editor::note::unit_tests::context::{close_app, note_app_with_registry_id};
        let mut app = Box::new(note_app_with_registry_id(71_100).await);
        let config = app.config_pack().await.expect("framework NoConfig pack");
        assert!(config.pack.is_empty(), "framework NoConfig must encode no app-owned bytes");
        let foreign = store::os_store::serialization::ArtifactPackFiles { pack: b"foreign-app-config".to_vec(), spr: Vec::new(), ops: String::new() };
        assert!(app.load_config_pack(&foreign).await.is_err(), "framework NoConfig must reject nonempty app bytes");
        assert!(app.config_pack().await.expect("NoConfig after rejection").pack.is_empty());
        close_app(&mut app).await;
    })
    .await;
}

#[semio_framework_async_macros::async_test]
async fn note_empty_config_owner_exact_composite_window_cameras_isolate_and_reload_without_document_or_app_config_changes() {
    Box::pin(async {
        use crate::editor::note::unit_tests::context::{close_app, composite_view, dispatch_with_view_for_instance, note_app_with_registry_id, render_with_view};
        let mut app = Box::new(note_app_with_registry_id(71_101).await);
        let mut reopened = Box::new(note_app_with_registry_id(71_102).await);
        let view_a = composite_view("note-composite-a");
        let view_b = composite_view("note-composite-b");
        let document_before = app.snapshot().expect("document before window configuration");
        let app_config_before = app.config_pack().await.expect("app config before window configuration");

        let result_a = dispatch_with_view_for_instance(&mut app, NoteCommand::SetCamera(set_camera::SetCamera { camera: crate::NoteCamera { x: 12.5, y: -6.5, zoom: 3.5 } }), 71_101, view_a.clone()).await;
        let result_b = dispatch_with_view_for_instance(&mut app, NoteCommand::SetCamera(set_camera::SetCamera { camera: crate::NoteCamera { x: -42.5, y: 7.5, zoom: 1.5 } }), 71_101, view_b.clone()).await;
        assert!(result_a.mutations.is_empty() && result_b.mutations.is_empty());
        assert_eq!(app.snapshot().expect("document after window configuration"), document_before);
        let app_config_after = app.config_pack().await.expect("app config after window configuration");
        assert_eq!((app_config_after.pack, app_config_after.spr), (app_config_before.pack, app_config_before.spr));

        let composite_a = render_with_view(&mut app, NOTE_PLAY_BODY_COMPOSITE, &view_a).await;
        let composite_b = render_with_view(&mut app, NOTE_PLAY_BODY_COMPOSITE, &view_b).await;
        let scene_a = artifact_app_laws::decode_fixture_scene::<semio_plugin::InkCanvasScene>(&composite_a).expect("window a ink canvas scene");
        let scene_b = artifact_app_laws::decode_fixture_scene::<semio_plugin::InkCanvasScene>(&composite_b).expect("window b ink canvas scene");
        let scene_document_a: serde_json::Value = serde_json::from_str(&scene_a.document_json).expect("window a scene document JSON");
        let scene_document_b: serde_json::Value = serde_json::from_str(&scene_b.document_json).expect("window b scene document JSON");
        assert_eq!(scene_document_a["camera"], serde_json::json!({ "x": 12.5, "y": -6.5, "zoom": 3.5 }));
        assert_eq!(scene_document_b["camera"], serde_json::json!({ "x": -42.5, "y": 7.5, "zoom": 1.5 }));
        assert_eq!(app.window_config_generation(&view_a).await.expect("window a generation"), Some(1));
        assert_eq!(app.window_config_generation(&view_b).await.expect("window b generation"), Some(1));

        let packs = app.window_config_packs().await.expect("two exact Note window packs");
        assert_eq!(packs.len(), 2);
        for pack in packs {
            semio_plugin::restore_fixture_window_config(&mut reopened.0, pack, reopened.1.cx()).await.expect("reload exact Note window pack");
        }
        assert_eq!(render_with_view(&mut reopened, NOTE_PLAY_BODY_COMPOSITE, &view_a).await, composite_a);
        assert_eq!(render_with_view(&mut reopened, NOTE_PLAY_BODY_COMPOSITE, &view_b).await, composite_b);
        close_app(&mut reopened).await;
        close_app(&mut app).await;
    })
    .await;
}

#[semio_framework_async_macros::async_test]
async fn note_empty_config_owner_exact_composite_window_transient_isolates_resets_and_cancels_with_registered_app() {
    Box::pin(async {
        use crate::editor::note::unit_tests::context::{close_app, composite_view, dispatch_with_view_for_instance, note_app_with_registry_id};
        let mut app = Box::new(note_app_with_registry_id(71_103).await);
        let view_a = composite_view("note-transient-a");
        let view_b = composite_view("note-transient-b");

        dispatch_with_view_for_instance(&mut app, NoteCommand::EngagementInput(engagement_input::EngagementInput { value: "Alpha".into() }), 71_103, view_a.clone()).await;
        let transient_a = app.window_transient_snapshot(&view_a).expect("window a transient").expect("window a owner");
        let transient_b = app.window_transient_snapshot(&view_b).expect("window b transient").expect("window b owner");
        assert_eq!(transient_a.get::<window::NoteCompositeWindowTransientOwner>().map(|value| value.engagement_input.as_str()), Some("Alpha"));
        assert_eq!(transient_b.get::<window::NoteCompositeWindowTransientOwner>().map(|value| value.engagement_input.as_str()), Some(""));
        drop((transient_a, transient_b));

        let document = app.document_pack().await.expect("document pack before reset");
        semio_plugin::artifact_app_laws::load_document(&mut app.0, &document, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("reload document and reset window transient");
        let reset_a = app.window_transient_snapshot(&view_a).expect("reset window a transient").expect("reset window a owner");
        assert_eq!(reset_a.get::<window::NoteCompositeWindowTransientOwner>().map(|value| value.engagement_input.as_str()), Some(""));
        assert_eq!(app.window_transient_generation(&view_a).expect("reset window a generation"), Some(0));
        drop(reset_a);

        let pending = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &NoteCommand::EngagementInput(engagement_input::EngagementInput { value: "Cancelled".into() }), &semio_plugin::ActionMeta { instance_id: 71_103, view_state: Some(view_a.clone()), ..artifact_app_laws::meta("cancel") }, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())
            .await
            .expect("start retained transient command");
        assert!(pending.mutations.is_empty());
        assert!(app.has_pending_typed_operations(), "retained transient command must remain owned before publication advances");
        semio_plugin::artifact_app_laws::load_document(&mut app.0, &document, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("replacement cancels captured transient publication authority");
        let cancelled = app.window_transient_snapshot(&view_a).expect("cancelled window a transient").expect("cancelled window a owner");
        assert_eq!(cancelled.get::<window::NoteCompositeWindowTransientOwner>().map(|value| value.engagement_input.as_str()), Some(""));
        drop(cancelled);
        close_app(&mut app).await;
    })
    .await;
}
//#endregion 🪟️WindowOwnership

//#region 🔖️CrossCutting
#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trip_through_the_wrapper() {
    let mut app = note_app().await;
    artifact_app_laws::assert_undo_redo_round_trip(&mut app.0, NoteCommand::AddBlock(add_block::AddBlock { kind: "text".into(), x: 0.0, y: 0.0 }), |app| app.snapshot().expect("snapshot").blocks.len(), 0, 1, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

/// 🧪️ The definitional regression proof: two independent instances start from the same document,
/// apply DISJOINT edits, and exchanging operations over a `MemoryBackbone` converges both sides to
/// contain BOTH edits. The REGISTERED pair: note publishes tool proofs, so a registry-less instance
/// faults in the `interactive-job.catalog-authority` proof join before any edit lands.
#[semio_framework_async_macros::async_test]
async fn two_instances_converge_disjoint_edits_via_backbone() {
    artifact_app_laws::assert_two_registered_instances_converge::<semio_plugin::EditorApp<NotePlayApp>, _, _, _>(
        "mem://note-convergence",
        || async { crate::editor::note::unit_tests::context::note_manifest_for_tests() },
        NoteCommand::AddBlock(add_block::AddBlock { kind: "text".into(), x: 0.0, y: 0.0 }),
        NoteCommand::SetGridVisible(set_grid_visible::SetGridVisible { value: Some(false) }),
        |app| {
            let projection = app.snapshot().expect("snapshot");
            (projection.blocks.len(), projection.grid_visible)
        },semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()
    )
    .await;
}

#[semio_framework_async_macros::async_test]
async fn ingest_operations_is_idempotent_for_note() {
    artifact_app_laws::assert_registered_ingest_idempotent::<semio_plugin::EditorApp<NotePlayApp>, f64, _, _>(
        || async { crate::editor::note::unit_tests::context::note_manifest_for_tests() },
        NoteCommand::SetGridSpacing(set_grid_spacing::SetGridSpacing { value: 48.0 }),
        |app| app.snapshot().expect("snapshot").grid_spacing.unwrap_or_default(),semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()
    )
    .await;
}
//#endregion 🔖️CrossCutting

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<NotePlayApp>>(create_note_app).await;
}
