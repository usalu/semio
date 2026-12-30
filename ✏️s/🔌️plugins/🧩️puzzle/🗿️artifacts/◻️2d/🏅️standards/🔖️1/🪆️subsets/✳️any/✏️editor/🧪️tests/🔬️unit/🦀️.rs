use crate::editor::puzzle2d::snapshot::{PUZZLE2D_BOARD_SNAPSHOT_SCHEMA, PUZZLE2D_GRANULARITY_EDGE, PUZZLE2D_GRANULARITY_HANDLE, PUZZLE2D_GRANULARITY_NODE, PUZZLE2D_INTERACTION_DOMAIN, PUZZLE2D_PLAY_EXAMPLE_CONCRETE_FOREST_ID, PUZZLE2D_PLAY_EXAMPLE_NAKAGIN_ID, Puzzle2dInteractionSnapshot, Puzzle2dScene, puzzle2d_entity_hidden, board_snapshot_nodes, board_snapshot_edges, concrete_forest_example_json, nakagin_example_json, PUZZLE2D_PANES, puzzle2d_node_display_label, puzzle2d_next_node_label, puzzle2d_node_kind_options, PUZZLE2D_NODE_KIND_OPTIONS_MAX, puzzle2d_node_kind_rows, PUZZLE2D_SHIPPED_NODE_KINDS, empty_board_snapshot};
use crate::editor::puzzle2d::commands::set_active_example;
use crate::editor::puzzle2d::config::Puzzle2dConfig;
use crate::editor::puzzle2d::engine::BoardHost;
use crate::editor::puzzle2d::modes::edit::tools::fill;
use crate::editor::puzzle2d::modes::edit::windows::overview::utilities::{area_brush as area_brush_utility, brush as brush_utility, select as select_utility};
use crate::editor::puzzle2d::modes::edit::windows::{detail, overview};
use crate::editor::puzzle2d::panels::settings;
use crate::editor::puzzle2d::snapshot::Puzzle2dPlaySnapshot;
use crate::standards::v1::subsets::any::schema::mutations::Puzzle2dMutation;
use semio_framework::kernel::UiDirtyScope;
use semio_plugin::kernel::Effect;
use semio_plugin::ArtifactEditor;
use semio_framework_pack_json::Value;
#[allow(unused_imports)]
use crate::editor::puzzle2d::snapshot::{puzzle2d_scene_for, puzzle2d_scene_with, PUZZLE2D_GENERIC_TOOL_IDS, PUZZLE2D_RETAINED_TOOL_IDS, PUZZLE2D_ADD_NODE_DIALOG_ID, puzzle2d_active_utility, puzzle2d_addresses_locked_entity, puzzle2d_entity_label, puzzle2d_interaction_definition, puzzle2d_node_kind_arg, puzzle2d_select_scope, puzzle2d_selected_node_ids, puzzle2d_selection_is_locked, puzzle2d_window_and_engagements_scope, puzzle2d_window_only_scope};
#[allow(unused_imports)]
use crate::editor::puzzle2d::engine::board_host::drain_board_events_json;
#[allow(unused_imports)]
use crate::editor::puzzle2d::recorder::{puzzle2d_copy_fragment_from, puzzle2d_cut_operations_from, puzzle2d_paste_operations_on};
#[allow(unused_imports)]
use crate::editor::puzzle2d::config::Puzzle2dConfigMutation;
#[allow(unused_imports)]
use crate::editor::puzzle2d::engine::Point;
#[allow(unused_imports)]
use crate::editor::puzzle2d::modes::edit;
#[allow(unused_imports)]
use crate::editor::puzzle2d::precompute::fill as fill_run;
#[allow(unused_imports)]
use crate::editor::puzzle2d::modes::edit::windows::selection;
#[allow(unused_imports)]
use crate::editor::puzzle2d::panels::{artifact, catalogue, inspection};
#[allow(unused_imports)]
use crate::editor::puzzle2d::presence::{Puzzle2dPresence, Puzzle2dPresenceMutation};
#[allow(unused_imports)]
use crate::editor::puzzle2d::window::{self, Puzzle2dWindowConfig, Puzzle2dWindowTransient};
#[allow(unused_imports)]
use semio_plugin::kernel::{ClipboardError, ClipboardFragment, PastePlacement};
#[allow(unused_imports)]
use semio_plugin::ActionArgDef;
#[allow(unused_imports)]
use semio_plugin::ActionArgOption;
#[allow(unused_imports)]
use semio_plugin::ActionDefinition;
#[allow(unused_imports)]
use semio_plugin::ActionKind;
#[allow(unused_imports)]
use semio_plugin::ActionRef;
#[allow(unused_imports)]
use semio_plugin::AppIo;
#[allow(unused_imports)]
use semio_plugin::ArtifactPresentation;
#[allow(unused_imports)]
use semio_plugin::ArtifactToolFactoryRegistry;
#[allow(unused_imports)]
use semio_plugin::ArtifactToolPublicationContract;
#[allow(unused_imports)]
use semio_plugin::ArtifactToolPublicationLane;
#[allow(unused_imports)]
use semio_plugin::ArtifactView;
#[allow(unused_imports)]
use semio_plugin::ConfigView;
#[allow(unused_imports)]
use semio_framework_artifact_reference::Dialect;
#[allow(unused_imports)]
use semio_plugin::DialogDefinition;
#[allow(unused_imports)]
use semio_plugin::DraftView;
#[allow(unused_imports)]
use semio_plugin::Editor;
#[allow(unused_imports)]
use semio_plugin::EditorApp;
#[allow(unused_imports)]
use semio_plugin::Emit;
#[allow(unused_imports)]
use semio_plugin::Fault;
#[allow(unused_imports)]
use semio_plugin::HierarchyProvider;
#[allow(unused_imports)]
use semio_plugin::InteractionRef;
#[allow(unused_imports)]
use semio_plugin::InteractionTarget;
#[allow(unused_imports)]
use semio_plugin::InteractionVerb;
#[allow(unused_imports)]
use semio_plugin::InteractiveJobClassification;
#[allow(unused_imports)]
use semio_ui_locale::Label;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::MediaClass;
#[allow(unused_imports)]
use semio_plugin::MediaForm;
#[allow(unused_imports)]
use semio_plugin::MediaPortDirection;
#[allow(unused_imports)]
use semio_plugin::MediaPortSpec;
#[allow(unused_imports)]
use semio_plugin::MediaType;
#[allow(unused_imports)]
use semio_plugin::NoDraft;
#[allow(unused_imports)]
use semio_plugin::NoDraftMutation;
#[allow(unused_imports)]
use semio_plugin::PortMultiplicity;
#[allow(unused_imports)]
use semio_plugin::ToolFactoryKey;
#[allow(unused_imports)]
use semio_plugin::ToolJobFactory;
#[allow(unused_imports)]
use semio_plugin::ToolJobFactoryError;
#[allow(unused_imports)]
use semio_plugin::WindowEngagement;
#[allow(unused_imports)]
use semio_plugin::WindowMeasure;
#[allow(unused_imports)]
use semio_plugin::app::InteractionView;
#[allow(unused_imports)]
use semio_framework_pack_json::json;
#[allow(unused_imports)]
use std::collections::{BTreeSet, HashMap, HashSet};
#[allow(unused_imports)]
use semio_framework_2d_compute::EngineHandles;
#[allow(unused_imports)]
use semio_plugin::{ArtifactReservedToolInput, ArtifactReservedToolJob, ArtifactReservedToolJobRequest};
#[allow(unused_imports)]
use crate::editor::puzzle2d::kit::*;
#[allow(unused_imports)]
use crate::editor::puzzle2d::retained::*;
#[allow(unused_imports)]
use crate::editor::puzzle2d::session::*;
use semio_framework_test_fixtures::fixture_text;
#[allow(unused_imports)]
use crate::editor::puzzle2d::snapshot::Puzzle2dCommand;

include!("🧰️history-acceptance-source-laws-and-camera-helper/🦀️.rs");
#[path="📤️original-emission/🦀️.rs"]
mod original_emission;
include!("🧮️operations-and-command-envelope-laws/🦀️.rs");
include!("🎯️board-event-and-ui-scope-laws/🦀️.rs");
include!("📜️manifest-convergence-and-registry-laws/🦀️.rs");
include!("🧩️engine-parse-and-handle-suggestion-laws/🦀️.rs");
include!("🏷️display-label-inspector-edit-and-window-option-laws/🦀️.rs");
include!("🕹️gumball-region-set-verb-and-snapshot-laws/🦀️.rs");

/// 👥️ Puzzle camera publication uses the same native transport and departure law as FEM.
#[semio_framework_async_macros::async_test]
async fn mounted_camera_and_interaction_presence_reaches_peers_without_document_edits() {
    crate::editor::puzzle2d::testkit::assert_camera_presence_round_trip().await;
}


/// 🎯️ A 2D window resolves its utility before an app-wide tool.
#[test]
fn gesture_scope_resolver_uses_addressed_utility() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/gesture-scope.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        view.window_id = row["window"].as_str().map(str::to_string);
        view.active_tool_id = row["tool"].as_str().map(str::to_string);
        for id in ["left", "right"] { view.active_utility_by_window_id.insert(id.into(), row[id].as_str().map(str::to_string)); }
        assert_eq!(puzzle2d_active_utility(Some(&view)), row["expected"].as_str().unwrap_or(select_utility::UTILITY_ID));
        std::mem::take(&mut view.active_utility_by_window_id).retire_cold();
    }
}

/// 🪟️ Escape clears one utility before disarming the app-wide Fill tool.
#[test]
fn gesture_scope_escape_clears_utility_before_fill() {
    use crate::editor::puzzle2d::testkit::{app, close_app, dispatch_in_view, window_view};
    let mut app = app();
    let window = "puzzle2d-abort-owner";
    let mut view = window_view(crate::editor::puzzle2d::config::PUZZLE2D_OVERVIEW_WINDOW_KIND_ID, window);
    view.active_tool_id = Some("fill".into());
    view.active_utility_by_window_id.insert(window.into(), Some("brush".into()));
    view.active_utility_id = Some("brush".into());
    for requested_window in [Some(window), None] {
        let result = dispatch_in_view(&mut app, "engagementAbort", None, requested_window, view.clone()).unwrap();
        assert!(result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { window_id, utility_id } if window_id == window && utility_id.is_empty())));
        assert!(!result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveTool { .. })));
    }
    std::mem::take(&mut view.active_utility_by_window_id).retire_cold();
    let mut view = window_view(crate::editor::puzzle2d::config::PUZZLE2D_OVERVIEW_WINDOW_KIND_ID, window);
    view.active_tool_id = Some("fill".into());
    view.active_utility_by_window_id.insert(window.into(), Some("fill".into()));
    view.active_utility_id = Some("fill".into());
    let collision = dispatch_in_view(&mut app, "engagementAbort", None, Some(window), view.clone()).unwrap();
    assert!(collision.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { window_id, utility_id } if window_id == window && utility_id.is_empty())));
    assert!(!collision.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveTool { .. })));
    let repeat = dispatch_in_view(&mut app, "engagementRepeatLast", None, Some(window), view).unwrap();
    assert!(repeat.requested_effects.is_empty());
    let mut view = window_view(crate::editor::puzzle2d::config::PUZZLE2D_OVERVIEW_WINDOW_KIND_ID, window);
    view.active_tool_id = Some("fill".into());
    let result = dispatch_in_view(&mut app, "engagementAbort", None, Some(window), view).unwrap();
    assert!(result.requested_effects.iter().any(|effect| matches!(effect, Effect::SetActiveTool { tool_id } if tool_id.is_empty())));
    close_app(&mut app);
}
