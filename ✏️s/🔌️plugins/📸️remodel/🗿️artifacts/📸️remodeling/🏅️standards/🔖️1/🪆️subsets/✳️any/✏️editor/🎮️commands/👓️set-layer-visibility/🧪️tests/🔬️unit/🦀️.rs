use crate::editor::remodeling::unit_tests::context::{app, test_window};
use semio_plugin::artifact_app_laws::{self, meta, settle_registered_typed_operation};
use semio_s_artifact_remodel_remodeling_cmd_view::editor::remodeling::commands::set_layer_visibility::SetLayerVisibility;
use semio_s_artifact_remodel_remodeling_cmd_workflow::editor::remodeling::commands::set_report_table::SetReportTable;
use semio_s_artifact_remodel_remodeling_editor::editor::remodeling::RemodelingCommand;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::{analyze, model};

/// 👁️ Every named layer and table is published; an unknown name is refused with its fault code.
#[semio_framework_async_macros::async_test]
async fn view_verbs_refuse_unknown_names() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("view verb vectors");
    let mut app = app().await;
    for (group, window_kind, code) in [("layers", model::windows::model::REMODELING_PLAY_WINDOW_MAIN, "remodeling.view.unknown-layer"), ("tables", analyze::windows::report::REMODELING_PLAY_WINDOW_REPORT, "remodeling.view.unknown-table")] {
        for (verdict, accepted) in [("accepted", true), ("rejected", false)] {
            for name in vectors[group][verdict].as_array().expect("names") {
                let name = name.as_str().expect("name").to_string();
                let command = match group {
                    "layers" => RemodelingCommand::SetLayerVisibility(SetLayerVisibility { layer: name.clone(), visible: false }),
                    _ => RemodelingCommand::SetReportTable(SetReportTable { table: name.clone() }),
                };
                let under = semio_plugin::ActionMeta { view_state: Some(std::sync::Arc::new(test_window(window_kind))), ..meta("local") };
                let admitted = artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &under, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await;
                let outcome = match admitted {
                    Err(fault) => Err(format!("{fault:?}")),
                    Ok(_) => settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.map(|_| ()).map_err(|fault| format!("{fault:?}")),
                };
                match accepted {
                    true => assert!(outcome.is_ok(), "{group} {name:?}: {outcome:?}"),
                    false => assert!(outcome.as_ref().is_err_and(|fault| fault.contains(code)), "{group} {name:?}: {outcome:?}"),
                }
            }
        }
    }
}
