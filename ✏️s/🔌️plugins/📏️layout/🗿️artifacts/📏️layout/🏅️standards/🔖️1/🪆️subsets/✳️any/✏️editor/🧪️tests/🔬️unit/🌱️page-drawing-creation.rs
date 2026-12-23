//! 🌱️ A page without a Drawing gains one through the shell's command path: refused while it holds one, undone, redone and
//! created anew after a clear.

use super::*;
use semio_framework::manifest::{CommandAddress, CommandOwnerAddress};
use semio_plugin::artifact_app_laws::{close_registered_fixture_app_within, dispatch_fixture_command, fixture_identity, new_app_with_registry_and_members, settle_framework_reserved_admission, settle_registered_typed_operation, OriginalFixtureScope};
use semio_s_artifact_layout_layout_editor::unit_tests::context::{window_meta, INSTANCE, WINDOW};
use semio_s_artifact_layout_layout_host::LayoutDrawingMembers;

#[semio_framework_async_macros::async_test]
async fn a_page_gains_one_drawing_that_undoes_redoes_and_is_created_anew_after_a_clear() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("page-drawing-creation.json")).unwrap();
    for (locale, language) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
        let labels = layout_labels(&semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native));
        assert_eq!(labels.create_page_drawing.as_str(), fixture["labels"][language].as_str().unwrap());
    }
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut identity = fixture_identity();
    let mut scope = OriginalFixtureScope::admit();
    let mut app = new_app_with_registry_and_members::<semio_plugin::EditorApp<LayoutPlayApp>, LayoutDrawingMembers>(layout_history_manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut identity).await;
    app.bind_instance_id(INSTANCE).await;
    let page = app.snapshot().expect("projection").pages[0].id.clone();
    let mut children = std::collections::BTreeMap::<String, String>::new();
    for step in fixture["steps"].as_array().unwrap() {
        let command = step["command"].as_str().unwrap();
        let history = matches!(command, "undo" | "redo");
        let address = CommandAddress { owner: CommandOwnerAddress::App { plugin_id: if history { "framework".into() } else { String::new() }, app_id: semio_s_artifact_layout_layout_editor_commands::LAYOUT_PLAY_APP_ID.into() }, command_id: command.into() };
        let args = (!history).then(|| DslValue::from(&serde_json::json!({ "pageId": page })));
        let outcome = match dispatch_fixture_command(&mut app, &address, args, Some("edit"), &window_meta(WINDOW), &mut identity, scope.cx(), policy.close).await {
            Ok(admitted) => {
                settle_framework_reserved_admission(&mut app, admitted, scope.cx()).await.expect("reserved work settles");
                settle_registered_typed_operation(&mut app, INSTANCE, policy, &mut identity, scope.cx()).await.map(|_| ()).map_err(|fault| format!("{fault:?}"))
            }
            Err(fault) => Err(format!("{fault:?}")),
        };
        match step["refused"].as_str() {
            Some(token) => assert!(outcome.as_ref().is_err_and(|fault| fault.contains(token)), "{step}: {outcome:?}"),
            None => assert!(outcome.is_ok(), "{step}: {outcome:?}"),
        }
        let drawing = app.snapshot().expect("projection").pages[0].background_drawing.as_ref().map(|member| member.handle.child_id.clone());
        match step["drawing"].as_str() {
            Some(name) => {
                let child = drawing.unwrap_or_else(|| panic!("{step}: the page has a Drawing"));
                assert_eq!(children.entry(name.to_owned()).or_insert_with(|| child.clone()), &child, "{step}");
            }
            None => assert_eq!(drawing, None, "{step}"),
        }
    }
    assert_ne!(children["first"], children["second"]);
    close_registered_fixture_app_within(&mut app, policy, scope.cx(), 20_000).expect("the app closes");
    scope.retire();
}
