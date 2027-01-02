use super::*;
use semio_plugin::{artifact_app_laws, ActionMeta, App, Board2dScene, EditorApp, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};
use crate::editor::rewriting::{create_rewriting_app, TrinityRewritingCommand, TrinityRewritingPlayApp};
use crate::editor::rewriting::ids::{TRINITY_REWRITING_PLAY_BODY_LHS, TRINITY_REWRITING_PLAY_SURFACE_LHS};

#[semio_framework_async_macros::async_test]
async fn physical_selection_stays_with_its_window() {
    fn manifest() -> App { App { definition: create_rewriting_app(), examples: Vec::new() } }
    async fn render(app: &mut VcsArtifactApp<EditorApp<TrinityRewritingPlayApp>>, view: &ViewModel, cx: &mut semio_plugin::StepContext<'_>) -> Result<Board2dScene, String> {
        let text = artifact_app_laws::render_registered_fixture_app(app, TRINITY_REWRITING_PLAY_BODY_LHS, view, cx).await.map_err(|error| format!("{error:?}"))?;
        artifact_app_laws::decode_fixture_scene(&text).map_err(str::to_string)
    }
    async fn dispatch(app: &mut VcsArtifactApp<EditorApp<TrinityRewritingPlayApp>>, view: &ViewModel, command: &TrinityRewritingCommand, cx: &mut semio_plugin::StepContext<'_>) -> Result<(), String> {
        let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
        let meta = ActionMeta { view_state: Some(view.clone().into()), ..artifact_app_laws::meta("window-selection") };
        artifact_app_laws::dispatch_original_fixture_command(app, command, &meta, policy, &mut artifact_app_laws::fixture_identity(), cx).await.map_err(|error| format!("{error:?}"))?;
        artifact_app_laws::settle_registered_typed_operation(app, 1, policy, &mut artifact_app_laws::fixture_identity(), cx).await.map_err(|error| format!("{error:?}"))?;
        Ok(())
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/physical-selection.json")).unwrap();
    let ids = fixture["windows"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>();
    let view = ViewModel {
        window_instances: ids.iter().map(|id| ViewWindowInstance { id: (*id).into(), window_kind_id: TRINITY_REWRITING_PLAY_WINDOW_LHS.into() }).collect(),
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let left = view.for_window_instance(ids[0]).unwrap();
    let right = view.for_window_instance(ids[1]).unwrap();
    let mut scope = artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = artifact_app_laws::new_app_with_registry::<EditorApp<TrinityRewritingPlayApp>>(manifest, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(1).await;
    let outcome: Result<(), String> = async {
        render(&mut app, &left, scope.cx()).await?;
        render(&mut app, &right, scope.cx()).await?;
        let add = TrinityRewritingCommand::AddRuleNode { kind: String::new(), side: "left".into() };
        artifact_app_laws::dispatch_original_fixture_command(&mut app, &add, &ActionMeta { view_state: Some(left.clone().into()), ..artifact_app_laws::meta("window-selection") }, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), scope.cx()).await.map_err(|error| format!("{error:?}"))?;
        artifact_app_laws::settle_registered_typed_operation(&mut app, 1, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), scope.cx()).await.map_err(|error| format!("{error:?}"))?;
        let node = app.snapshot().map_err(|error| format!("{error:?}"))?.rule.nodes.last().ok_or("missing rule node")?.var.clone();
        let physical = |input: &str| if input == "r1:asocket" { format!("r{}:{node}", node.len()) } else { format!("s{}:{node}", node.len()) };
        for step in fixture["steps"].as_array().unwrap() {
            let window = step["window"].as_str().unwrap();
            let context = view.for_window_instance(window).unwrap();
            let selected = step["ids"].as_array().unwrap().iter().map(|id| physical(id.as_str().unwrap())).collect::<Vec<_>>();
            let events = semio_framework_pack_json::json!([{ "name": "select", "payload": { "ids": selected } }]).to_string();
            let command = TrinityRewritingCommand::ApplyBoardEvents { surface_id: TRINITY_REWRITING_PLAY_SURFACE_LHS.into(), events_json: events, window_id: Some(window.into()) };
            artifact_app_laws::dispatch_original_fixture_command(&mut app, &command, &ActionMeta { view_state: Some(context.into()), ..artifact_app_laws::meta("window-selection") }, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), scope.cx()).await.map_err(|error| format!("{error:?}"))?;
            artifact_app_laws::settle_registered_typed_operation(&mut app, 1, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), scope.cx()).await.map_err(|error| format!("{error:?}"))?;
            for (id, context) in [(ids[0], &left), (ids[1], &right)] {
                let board = render(&mut app, context, scope.cx()).await?;
                let actual: Vec<String> = serde_json::from_str(&board.selection_json).map_err(|error| error.to_string())?;
                let expected = step["expected"][id]["ids"].as_array().unwrap().iter().map(|item| physical(item.as_str().unwrap())).collect::<Vec<_>>();
                if actual != expected { return Err(format!("{id}: expected {expected:?}, got {actual:?}")); }
            }
        }
        let toolbar = &fixture["toolbarDelete"];
        let known = app.snapshot().map_err(|error| format!("{error:?}"))?.rule.nodes.iter().map(|node| node.var.clone()).collect::<std::collections::BTreeSet<_>>();
        dispatch(&mut app, &right, &add, scope.cx()).await?;
        let sibling_node = app.snapshot().map_err(|error| format!("{error:?}"))?.rule.nodes.iter().find(|node| !known.contains(&node.var)).ok_or("missing sibling rule node")?.var.clone();
        let scoped = |id: &str| if id == ids[0] { (&left, &node) } else { (&right, &sibling_node) };
        for window in toolbar["selectionOrder"].as_array().unwrap() {
            let window = window.as_str().unwrap();
            let (context, target) = scoped(window);
            let command = TrinityRewritingCommand::ApplyBoardSelection {
                surface_id: TRINITY_REWRITING_PLAY_SURFACE_LHS.into(), window_id: window.into(), merge: false,
                ids: vec![target.clone()], removed_ids: vec![], anchor_ordinals: vec![],
            };
            dispatch(&mut app, context, &command, scope.cx()).await?;
        }
        let (origin, removed) = scoped(toolbar["deleteFrom"].as_str().unwrap());
        let (_, remaining) = scoped(toolbar["remainingWindow"].as_str().unwrap());
        let command = TrinityRewritingCommand::DeleteElements { side: "left".into(), ids: vec![] };
        dispatch(&mut app, origin, &command, scope.cx()).await?;
        let snapshot = app.snapshot().map_err(|error| format!("{error:?}"))?;
        if snapshot.rule.node(removed).is_some() || snapshot.rule.node(remaining).is_none() {
            return Err("implicit toolbar Delete edited the wrong window selection".into());
        }
        Ok(())
    }.await;
    artifact_app_laws::close_registered_fixture_app(&mut app, semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::content::trinity_mounted_owner_policy(), scope.cx()).expect("caller paid app close");
    outcome.unwrap();
}

#[test]
fn selection_state_and_mutation_codecs_round_trip() {
    use pack::snapshot::ArtifactPack;
    use protocol::{OpBinary, OpText};
    let state = BoardWindowSelection { ids: vec!["r1:a".into(), "s1:a".into()] };
    let bytes = state.encode_pack_with(&Default::default()).unwrap();
    assert_eq!(BoardWindowSelection::decode_pack_with(&bytes, &Default::default()).unwrap(), state);
    let operation = BoardWindowSelectionMutation::SetSelection(SetSelection { ids: state.ids.clone() });
    assert_eq!(BoardWindowSelectionMutation::parse_op(&operation.print_op()).unwrap(), operation);
    assert_eq!(BoardWindowSelectionMutation::decode_op(&operation.encode_op().unwrap()).unwrap(), operation);
}

#[test]
fn implicit_toolbar_selection_checks_the_mount_and_rule_side() {
    use semio_plugin::ArtifactEditor;
    let view = ViewModel {
        window_instances: vec![
            ViewWindowInstance { id: "left-1".into(), window_kind_id: TRINITY_REWRITING_PLAY_WINDOW_LHS.into() },
            ViewWindowInstance { id: "left-2".into(), window_kind_id: TRINITY_REWRITING_PLAY_WINDOW_LHS.into() },
            ViewWindowInstance { id: "right-1".into(), window_kind_id: TRINITY_REWRITING_PLAY_WINDOW_RHS.into() },
        ],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let left = view.for_window_instance("left-1").unwrap();
    let right = view.for_window_instance("right-1").unwrap();
    let implicit = TrinityRewritingCommand::DeleteElements { side: "left".into(), ids: vec![] };
    assert_eq!(TrinityRewritingPlayApp::retained_window_transient_target(&implicit, Some(&left)).unwrap(), Some(("left-1", TRINITY_REWRITING_PLAY_WINDOW_LHS)));
    assert!(TrinityRewritingPlayApp::retained_window_transient_target(&implicit, Some(&right)).is_err());

    let explicit = TrinityRewritingCommand::DeleteElements { side: "left".into(), ids: vec!["a".into()] };
    assert!(TrinityRewritingPlayApp::retained_window_transient_target(&explicit, Some(&left)).unwrap().is_none());
    let mut stale = left;
    stale.window_instances.retain(|window| window.id != "left-1");
    assert!(TrinityRewritingPlayApp::retained_window_transient_target(&implicit, Some(&stale)).is_err());
}

#[test]
fn addressed_selection_rejects_another_surface() {
    use semio_plugin::ArtifactEditor;
    let view = ViewModel {
        window_instances: vec![ViewWindowInstance { id: "left-1".into(), window_kind_id: TRINITY_REWRITING_PLAY_WINDOW_LHS.into() }],
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let command = TrinityRewritingCommand::ApplyBoardEvents { surface_id: TRINITY_REWRITING_PLAY_SURFACE_LHS.into(), events_json: "[]".into(), window_id: Some("left-1".into()) };
    assert_eq!(TrinityRewritingPlayApp::retained_window_transient_target(&command, Some(&view)).unwrap(), Some(("left-1", TRINITY_REWRITING_PLAY_WINDOW_LHS)));
    let wrong = TrinityRewritingCommand::ApplyBoardEvents { surface_id: "trinity.rewriting.rhs".into(), events_json: "[]".into(), window_id: Some("left-1".into()) };
    assert!(TrinityRewritingPlayApp::retained_window_transient_target(&wrong, Some(&view)).is_err());
}

#[test]
fn addressed_structured_selection_checks_working_and_preview_window_surface_match() {
    use semio_plugin::ArtifactEditor;
    let kind_id = |id: &str| format!("trinity-rewriting-{id}");
    let view = ViewModel {
        window_instances: ["lhs", "rhs", "before", "after"].into_iter().map(|id| ViewWindowInstance { id: id.into(), window_kind_id: kind_id(id) }).collect(),
        ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let rows: Vec<(String, String, String)> = serde_json::from_str(include_str!("structured-board-windows.json")).unwrap();
    let before = view.for_window_instance("before").unwrap();
    let lhs = view.for_window_instance("lhs").unwrap();
    let build = TrinityRewritingCommand::RuleFromSelection { ids: vec![] };
    assert_eq!(TrinityRewritingPlayApp::retained_window_transient_target(&build, Some(&before)).unwrap(), Some(("before", TRINITY_REWRITING_PLAY_WINDOW_BEFORE)));
    assert_eq!(TrinityRewritingPlayApp::retained_window_transient_target(&build, Some(&lhs)).unwrap(), None);
    for (window, surface, expected) in rows {
        let command = TrinityRewritingCommand::ApplyBoardSelection {
            surface_id: format!("trinity.rewriting.{surface}"), window_id: window.clone(), merge: false,
            ids: vec![], removed_ids: vec![], anchor_ordinals: vec![],
        };
        let result = TrinityRewritingPlayApp::retained_window_transient_target(&command, Some(&view));
        match expected.as_str() {
            "refused" => assert!(result.is_err(), "{window}/{surface}"),
            "transient" => assert_eq!(result.unwrap(), Some((window.as_str(), kind_id(&window).as_str()))),
            "preview" => assert_eq!(result.unwrap(), None),
            _ => panic!("unexpected expected outcome"),
        }
    }
}
