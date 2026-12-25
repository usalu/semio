use super::*;

#[semio_framework_async_macros::async_test]
async fn create_layout_viewer_builds_a_definition_for_the_viewer_role() {
    let def = create_layout_viewer();
    assert_eq!(def.role, semio_framework::AppRole::Viewer);
    assert_eq!(def.dialect, LAYOUT_DIALECT.into());
}

#[semio_framework_async_macros::async_test]
async fn viewer_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<LayoutViewer as ArtifactViewer>::DIALECT, LAYOUT_DIALECT);
}

#[test]
fn viewer_page_selection_is_concrete_and_window_scoped() {
    let law: serde_json::Value = serde_json::from_str(include_str!("page-cases.json")).unwrap();
    let mut snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    snapshot.pages[0].id = law["pages"][0]["id"].as_str().unwrap().into();
    let mut second = snapshot.pages[0].clone();
    second.id = law["pages"][1]["id"].as_str().unwrap().into();
    second.name = "Contents".into();
    snapshot.pages.push(second);
    assert_eq!(viewer_page(&snapshot, "p2").map(|page| page.id.as_str()), Some("p2"));
    assert_eq!(viewer_page(&snapshot, "missing").map(|page| page.id.as_str()), Some(snapshot.pages[0].id.as_str()));
    assert!(matches!(viewer_page_command("setActivePage", Some(&semio_framework::dsl_value!({"value":"p2"}))).unwrap(), LayoutViewCommand::SetActivePage { page_id } if page_id == "p2"));
    assert!(viewer_page_command("setActivePage", None).is_err());
    let command = LayoutViewCommand::SetActivePage { page_id: "p2".into() };
    let view = semio_plugin::ViewModel {
        window_id: Some("preview-a".into()),
        window_instances: vec![
            semio_plugin::ViewWindowInstance { id: "preview-a".into(), window_kind_id: preview::WINDOW_KIND_ID.into() },
            semio_plugin::ViewWindowInstance { id: "preview-b".into(), window_kind_id: preview::WINDOW_KIND_ID.into() },
        ],
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let emit = viewer_page_emit(&command, &snapshot, Some(&view), None).unwrap();
    assert_eq!(emit.window_config_mutations.len(), 1);
    assert_eq!(emit.window_config_mutations[0].window_id, "preview-a");
    assert!(emit.artifact_mutations.is_empty() && emit.config_mutations.is_empty() && emit.draft_mutations.is_empty());
    let bad = LayoutViewCommand::SetActivePage { page_id: "missing".into() };
    assert!(viewer_page_emit(&bad, &snapshot, Some(&view), None).is_err());
    assert!(viewer_page_emit(&command, &snapshot, None, None).is_err());
    let stale = semio_plugin::ViewModel { window_id: Some("gone".into()), ..view.clone() };
    assert!(viewer_page_emit(&command, &snapshot, Some(&stale), None).is_err());
    let bytes = protocol::OpBinary::encode_op(&command).unwrap();
    assert_eq!(<LayoutViewCommand as protocol::OpBinary>::decode_op(&bytes).unwrap(), command);
}

#[semio_framework_async_macros::async_test]
async fn viewer_page_command_publishes_only_the_addressed_window() {
    use semio_plugin::{artifact_app_laws, ActionMeta, App, PluginApp};
    let mut scope = artifact_app_laws::OriginalFixtureScope::admit();
    let manifest = || App { definition: create_layout_viewer(), examples: Vec::new() };
    let mut app = Box::new(artifact_app_laws::new_app_with_registry::<ViewerApp<LayoutViewer>>(manifest, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity()).await);
    app.bind_instance_id(91).await;
    let mut reopened = Box::new(artifact_app_laws::new_app_with_registry::<ViewerApp<LayoutViewer>>(manifest, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity()).await);
    reopened.bind_instance_id(92).await;
    let view = semio_plugin::ViewModel {
        window_id: Some("preview-a".into()),
        window_instances: vec![
            semio_plugin::ViewWindowInstance { id: "preview-a".into(), window_kind_id: preview::WINDOW_KIND_ID.into() },
            semio_plugin::ViewWindowInstance { id: "preview-b".into(), window_kind_id: preview::WINDOW_KIND_ID.into() },
        ],
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let before = app.document_pack().await.expect("viewer document");
    let page = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document().pages[0].id.clone();
    let args = semio_framework_value::DslValue::object([("value".to_owned(), semio_framework_value::DslValue::String(page))]);
    let meta = ActionMeta { instance_id: 91, view_state: Some(view.clone().into()), ..artifact_app_laws::meta(protocol::LOCAL_ACTOR_ID) };
    artifact_app_laws::dispatch_fixture_action(&mut *app, VIEW_PAGE_TOOL, Some(args), &meta, &mut artifact_app_laws::fixture_identity(), scope.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).await.expect("viewer page dispatch");
    let receipt = artifact_app_laws::settle_registered_typed_operation(&mut *app, 91, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), scope.cx()).await.expect("viewer page settlement");
    assert!(receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::WindowConfig));
    assert!(!receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
    let camera_view = semio_plugin::ViewModel { window_id: Some("preview-b".into()), ..view };
    let camera_args = semio_framework::dsl_value!({ "camera": { "x": -21.0, "y": 5.0, "zoom": 0.75 } });
    let camera_meta = ActionMeta { instance_id: 91, view_state: Some(camera_view.into()), ..artifact_app_laws::meta(protocol::LOCAL_ACTOR_ID) };
    artifact_app_laws::dispatch_fixture_action(&mut *app, VIEW_CAMERA_TOOL, Some(camera_args), &camera_meta, &mut artifact_app_laws::fixture_identity(), scope.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).await.expect("viewer camera dispatch");
    let camera_receipt = artifact_app_laws::settle_registered_typed_operation(&mut *app, 91, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), scope.cx()).await.expect("viewer camera settlement");
    assert!(camera_receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::WindowConfig));
    assert!(!camera_receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact));
    let after = app.document_pack().await.expect("viewer document after navigation");
    assert_eq!(before.pack, after.pack);
    assert_eq!(before.spr, after.spr);
    let windows = app.window_config_packs().await.expect("viewer window config");
    assert_eq!(windows.len(), 2);
    let mut ids = windows.iter().map(|pack| pack.window_id.as_str()).collect::<Vec<_>>();
    ids.sort_unstable();
    assert_eq!(ids, ["preview-a", "preview-b"]);
    for pack in windows {
        semio_plugin::restore_fixture_window_config(&mut *reopened, pack, scope.cx()).await.expect("viewer page and camera restore");
    }
    artifact_app_laws::close_registered_fixture_app(&mut *reopened, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original reopened viewer close");
    artifact_app_laws::close_registered_fixture_app(&mut *app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original viewer close");
    scope.retire();
}

#[test]
fn viewer_camera_is_typed_validated_and_window_addressed() {
    let law:serde_json::Value=serde_json::from_str(include_str!("camera-cases.json")).unwrap();
    let snapshot=semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let view=semio_plugin::ViewModel {
        window_id:Some("preview-a".into()),
        window_instances:vec![
            semio_plugin::ViewWindowInstance{id:"preview-a".into(),window_kind_id:preview::WINDOW_KIND_ID.into()},
            semio_plugin::ViewWindowInstance{id:"preview-b".into(),window_kind_id:preview::WINDOW_KIND_ID.into()},
        ],
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native)
    };
    for row in law["cases"].as_array().unwrap() {
        let c=&row["camera"];
        let camera=semio_s_artifact_layout_layout_model::LayoutCamera{x:c["x"].as_f64().unwrap(),y:c["y"].as_f64().unwrap(),zoom:c["zoom"].as_f64().unwrap()};
        let command=LayoutViewCommand::SetCamera{camera};
        let target=semio_plugin::ViewModel{window_id:Some(row["window"].as_str().unwrap().into()),..view.clone()};
        let emit=viewer_page_emit(&command,&snapshot,Some(&target),None).unwrap();
        assert_eq!(emit.window_config_mutations.len(),1);
        assert_eq!(emit.window_config_mutations[0].window_id,target.window_id.unwrap());
        assert!(emit.artifact_mutations.is_empty());
        let bytes=protocol::OpBinary::encode_op(&command).unwrap();
        assert_eq!(<LayoutViewCommand as protocol::OpBinary>::decode_op(&bytes).unwrap(),command);
    }
    for row in law["invalid"].as_array().unwrap() {
        let camera=semio_s_artifact_layout_layout_model::LayoutCamera{x:row["x"].as_f64().unwrap(),y:row["y"].as_f64().unwrap(),zoom:row["zoom"].as_f64().unwrap()};
        assert!(viewer_page_emit(&LayoutViewCommand::SetCamera{camera},&snapshot,Some(&view),None).is_err());
    }
    let nonfinite=semio_s_artifact_layout_layout_model::LayoutCamera{x:f64::NAN,y:0.0,zoom:1.0};
    assert!(viewer_page_emit(&LayoutViewCommand::SetCamera{camera:nonfinite},&snapshot,Some(&view),None).is_err());
}

#[test]
fn camera_action_decodes_the_canvas_payload() {
    let args = semio_framework::dsl_value!({ "surfaceId": "layout.view.preview", "camera": { "x": 12.0, "y": -8.0, "zoom": 2.0 } });
    let command = viewer_page_command("setCamera", Some(&args)).unwrap();
    assert!(matches!(command, LayoutViewCommand::SetCamera { camera } if (camera.x, camera.y, camera.zoom) == (12.0, -8.0, 2.0)));
}

#[test]
fn viewer_font_installation_reports_missing_package_assets() {
    let error = install_viewer_text_fonts(|_| None).unwrap_err();
    assert!(matches!(error, semio_s_artifact_layout_layout_engine::scene::text_fonts::TextFontsInstallError::PackageAssetMissing { .. }));
}

#[path = "🖼️drawing.rs"]
mod drawing;

#[cfg(test)]
#[path = "../🚧️declared-action-law/🦀️.rs"]
mod declared_action_law;
