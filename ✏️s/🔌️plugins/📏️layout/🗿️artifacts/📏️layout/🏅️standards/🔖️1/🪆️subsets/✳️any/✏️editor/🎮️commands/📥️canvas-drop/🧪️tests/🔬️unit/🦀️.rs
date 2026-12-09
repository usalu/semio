#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::config::LayoutConfig;
#[allow(unused_imports)] use semio_s_artifact_layout_layout_mutations::LayoutMutation;
#[allow(unused_imports)] use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
#[allow(unused_imports)] use semio_framework_value_derive::{FromValue, ToValue};
#[allow(unused_imports)] use semio_s_artifact_layout_layout_editor_commands::canvas_drop::*;
use semio_plugin::HistoryView;

fn operation(document: &str, seed: &str) -> semio_plugin::AppOperationContext {
    semio_plugin::AppOperationContext { app_instance_id: 1, parent_document_id: document.into(), operation_id: 1, generation: 1, canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: seed.into() }
}

#[test]
fn dropping_a_pdf_links_the_native_artifact_on_an_image_frame() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let config = LayoutConfig::default();
    let history = HistoryView::empty();
    let doc = ArtifactView::with_operation(&document, &history, operation("layout-a", "local:clock-17"));
    let cfg = ConfigView { snapshot: &config, window: None };
    let emit = handle(
        &CanvasDrop { surface_id: Some("layout.play.blueprint".into()), kind: "pdf".into(), x: 10.0, y: 10.0, width: 800.0, height: 600.0, artifact_ref: "doc-pdf".into(), proxy_data_url: String::new(), source_document_id: None, source_link_id: None },
        &doc,
        &cfg,
    )
    .expect("drop");
    let LayoutMutation::CreateLink(created) = &emit.artifact_mutations[0] else { panic!("link") };
    assert_eq!(created.link.artifact_kind, "s.stdio.pdf");
    assert_eq!(created.link.artifact_ref, "doc-pdf");
    assert_eq!(created.link.path, "");
    let LayoutMutation::CreateFrame(frame) = &emit.artifact_mutations[1] else { panic!("frame") };
    let semio_s_artifact_layout_layout_model::Frame::Image { link_id, .. } = &frame.frame else { panic!("image frame") };
    assert_eq!(link_id, &created.link.id);
}

#[test]
fn every_placeable_artifact_kind_links_its_native_dialect() {
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let config = LayoutConfig::default();
    let history = HistoryView::empty();
    let doc = ArtifactView::with_operation(&document, &history, operation("layout-a", "local:clock-17"));
    let cfg = ConfigView { snapshot: &config, window: None };
    for (kind, _, artifact_kind) in semio_s_artifact_layout_layout_editor_commands::NATIVE_PLACEMENTS {
        let emit = handle(&CanvasDrop { surface_id: Some("layout.play.blueprint".into()), kind: (*kind).into(), x: 0.0, y: 0.0, width: 100.0, height: 100.0, artifact_ref: format!("ref-{kind}"), proxy_data_url: String::new(), source_document_id: None, source_link_id: None }, &doc, &cfg).expect(kind);
        let LayoutMutation::CreateLink(created) = &emit.artifact_mutations[0] else { panic!("{kind} link") };
        assert_eq!(created.link.artifact_kind, *artifact_kind, "{kind}");
        assert_eq!(created.link.artifact_ref, format!("ref-{kind}"));
    }
}

#[test]
fn a_drop_payload_keeps_the_native_preview_image() {
    use semio_s_artifact_layout_layout_editor::LayoutPlayApp;
    use semio_plugin::ArtifactEditor;
    let drag = r#"{"kind":"png","artifactRef":"shot","proxyDataUrl":"data:image/png;base64,AA=="}"#;
    let args = semio_framework_value::DslValue::Object(vec![
        ("dragData".into(), semio_framework_value::DslValue::String(drag.into())),
        ("x".into(), semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(12.0))),
        ("y".into(), semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(24.0))),
        ("width".into(), semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(800.0))),
        ("height".into(), semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(600.0))),
    ]);
    let command = LayoutPlayApp::command_from_action("canvasDrop", &mut Some(args), &mut None).expect("bridge");
    let semio_s_artifact_layout_layout_editor::LayoutCommand::CanvasDrop(payload) = command else { panic!("drop") };
    assert_eq!(payload.kind, "png");
    assert_eq!(payload.artifact_ref, "shot");
    assert_eq!(payload.proxy_data_url, "data:image/png;base64,AA==");
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let config = LayoutConfig::default();
    let history = HistoryView::empty();
    let doc = ArtifactView::with_operation(&document, &history, operation("layout-a", "local:clock-17"));
    let cfg = ConfigView { snapshot: &config, window: None };
    let emit = handle(&payload, &doc, &cfg).expect("place");
    let LayoutMutation::CreateLink(created) = &emit.artifact_mutations[0] else { panic!("link") };
    assert_eq!(created.link.artifact_kind, "s.stdio.png");
    assert_eq!(created.link.proxy_data_url.as_deref(), Some("data:image/png;base64,AA=="));
    assert_eq!(created.link.state.as_deref(), Some("ready"));
}

#[test]
fn drop_ids_match_independent_operation_identity_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("identity.json")).unwrap();
    let document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    let history = HistoryView::empty();
    let config = LayoutConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let payload = CanvasDrop { surface_id: Some("layout.play.blueprint".into()), kind: "png".into(), x: 0.0, y: 0.0, width: 800.0, height: 600.0, artifact_ref: "asset".into(), proxy_data_url: "data:image/png;base64,AA==".into(), source_document_id: None, source_link_id: None };
    for row in fixture["cases"].as_array().unwrap() {
        let doc = ArtifactView::with_operation(&document, &history, operation(row["document"].as_str().unwrap(), row["seed"].as_str().unwrap()));
        let emit = handle(&payload, &doc, &cfg).unwrap();
        let LayoutMutation::CreateLink(link) = &emit.artifact_mutations[0] else { panic!("link") };
        let LayoutMutation::CreateFrame(frame) = &emit.artifact_mutations[1] else { panic!("frame") };
        let semio_s_artifact_layout_layout_model::Frame::Image { id, link_id, .. } = &frame.frame else { panic!("image frame") };
        assert_eq!(link.link.id, row["link"].as_str().unwrap());
        assert_eq!(id, row["frame"].as_str().unwrap());
        assert_eq!(link_id, &link.link.id);
        assert_eq!(link.link.artifact_ref, "asset");
        assert_eq!(link.link.proxy_data_url.as_deref(), Some("data:image/png;base64,AA=="));
    }
    let no_seed = ArtifactView::with_operation(&document, &history, operation("layout-a", ""));
    assert!(handle(&payload, &no_seed, &cfg).is_err());
    let no_operation = ArtifactView::new(&document, &history);
    assert!(handle(&payload, &no_operation, &cfg).is_err());
}

#[test]
fn catalogue_drop_reuses_exact_link_with_new_operation_frame() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    document.links.push(semio_s_artifact_layout_layout_model::ImageLink { id: "source-link".into(), path: "original.png".into(), hash: "source-hash".into(), width: 16, height: 16, dpi: 72, color_profile: None, state: Some("ready".into()), proxy_data_url: None, artifact_kind: "s.stdio.png".into(), artifact_ref: "asset".into() });
    let history = HistoryView::empty(); let config = LayoutConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let payload = CanvasDrop { surface_id: Some("layout.play.blueprint".into()), kind: "image".into(), x: 0.0, y: 0.0, width: 800.0, height: 600.0, artifact_ref: String::new(), proxy_data_url: String::new(), source_document_id: Some("layout-a".into()), source_link_id: Some("source-link".into()) };
    let doc = ArtifactView::with_operation(&document, &history, operation("layout-a", "local:clock-17"));
    let emit = handle(&payload, &doc, &cfg).unwrap();
    assert_eq!(emit.artifact_mutations.len(), 1);
    let LayoutMutation::CreateFrame(frame) = &emit.artifact_mutations[0] else { panic!("frame") };
    let semio_s_artifact_layout_layout_model::Frame::Image { id, link_id, .. } = &frame.frame else { panic!("image frame") };
    assert_eq!(id, "frame-a67cd1438e91e985"); assert_eq!(link_id, "source-link");
    let foreign = ArtifactView::with_operation(&document, &history, operation("layout-b", "local:clock-17"));
    assert!(handle(&payload, &foreign, &cfg).is_err());
    let missing_operation = ArtifactView::new(&document, &history);
    assert!(handle(&payload, &missing_operation, &cfg).is_err());
    let preview = CanvasDrop { surface_id: Some("layout.play.preview".into()), ..payload };
    assert!(handle(&preview, &missing_operation, &cfg).unwrap().artifact_mutations.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn a_preview_window_cannot_author_a_blueprint_drop() {
    use semio_s_artifact_layout_layout_editor::LayoutCommand;
    use semio_s_artifact_layout_layout_editor::unit_tests::context::{dispatch_in, dispatch_refused_in, layout_app, PREVIEW_WINDOW, WINDOW};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("window-drop.json")).unwrap();
    let mut app = layout_app().await;
    for test in fixture["expected"].as_array().unwrap() {
        let window = match test["role"].as_str().unwrap() {
            "preview" => PREVIEW_WINDOW,
            "blueprint" => WINDOW,
            role => panic!("unexpected window role {role}"),
        };
        let before = app.snapshot().expect("committed projection").pages[0].frames.len();
        let drop = LayoutCommand::CanvasDrop(CanvasDrop {
            surface_id: fixture["surface"].as_str().map(str::to_owned),
            kind: fixture["kind"].as_str().unwrap().into(),
            x: 32.0, y: 64.0,
            width: fixture["viewport"][0].as_f64().unwrap(),
            height: fixture["viewport"][1].as_f64().unwrap(),
            artifact_ref: String::new(), proxy_data_url: String::new(),
            source_document_id: None, source_link_id: None,
        });
        if test["role"] == "preview" { dispatch_refused_in(&mut app, drop, window, "layout.window.blueprint-required").await } else { dispatch_in(&mut app, drop, window).await; }
        let after = app.snapshot().expect("committed projection").pages[0].frames.len();
        assert_eq!(after, before + test["countChange"].as_u64().unwrap() as usize);
    }
}

#[test]
fn dropping_onto_a_layerless_page_creates_its_layer_before_the_frame() {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    document.pages[0].layers.clear();
    document.pages[0].layer_ids.clear();
    let config = LayoutConfig::default();
    let history = HistoryView::empty();
    let doc = ArtifactView::with_operation(&document, &history, operation("layout-a", "local:clock-17"));
    let cfg = ConfigView { snapshot: &config, window: None };
    for kind in ["rect", "pdf"] {
        let emit = handle(&CanvasDrop { surface_id: Some("layout.play.blueprint".into()), kind: kind.into(), x: 10.0, y: 10.0, width: 800.0, height: 600.0, artifact_ref: "doc".into(), proxy_data_url: String::new(), source_document_id: None, source_link_id: None }, &doc, &cfg).expect(kind);
        let layer = emit.artifact_mutations.iter().position(|row| matches!(row, LayoutMutation::CreateLayer(_))).expect("layer");
        let frame = emit.artifact_mutations.iter().position(|row| matches!(row, LayoutMutation::CreateFrame(_))).expect("frame");
        assert!(layer < frame, "{kind}");
        let (LayoutMutation::CreateLayer(created), LayoutMutation::CreateFrame(placed)) = (&emit.artifact_mutations[layer], &emit.artifact_mutations[frame]) else { unreachable!() };
        assert_eq!(placed.layer_id.as_deref(), Some(created.id.as_str()), "{kind}");
    }
}
