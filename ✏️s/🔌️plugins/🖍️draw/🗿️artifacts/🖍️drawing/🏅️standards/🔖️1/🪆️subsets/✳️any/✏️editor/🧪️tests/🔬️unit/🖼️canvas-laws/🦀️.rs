//! 🖼️ Drawing editor unit laws over the canvas and the panels: scene rendering, artboard, layers and catalogue panels, add and patch layer, host utility change, boolean combine, world point and PDF export.

use super::*;

/// 🧾️ Checks the persisted Pack snapshots captured by the isolated MCP Draw journey.
#[test]
#[ignore = "requires SDK journey Pack snapshots"]
fn mcp_draw_persisted_rectangle_oracle() {
    use semio_s_artifact_draw_drawing_model::{flatten_drawing_layers, layer_id, io::binary::snapshot::decode};
    let directory = std::path::PathBuf::from(std::env::var_os("SEMIO_DRAW_ORACLE_DIR").expect("SEMIO_DRAW_ORACLE_DIR required"));
    let expected: serde_json::Value = serde_json::from_slice(&std::fs::read(directory.join("expect.json")).expect("semantic fixture required")).expect("valid semantic fixture");
    assert_eq!(expected, serde_json::json!({"layerDelta": 1, "kind": "shape", "shapeKind": "rect"}));
    let before = decode(&std::fs::read(directory.join("before.pack")).expect("before Pack required")).expect("before Draw Pack decodes");
    let after = decode(&std::fs::read(directory.join("after.pack")).expect("after Pack required")).expect("after Draw Pack decodes");
    let old = flatten_drawing_layers(&before.layers);
    let new = flatten_drawing_layers(&after.layers);
    let old_ids: std::collections::HashSet<_> = old.iter().map(|layer| layer_id(layer).to_string()).collect();
    let new_ids: std::collections::HashSet<_> = new.iter().map(|layer| layer_id(layer).to_string()).collect();
    assert_eq!(old_ids.len(), old.len(), "baseline layer identities must be unique");
    assert_eq!(new_ids.len(), new.len(), "committed layer identities must be unique");
    assert!(old_ids.iter().all(|id| !id.is_empty()) && new_ids.iter().all(|id| !id.is_empty()));
    assert!(old_ids.is_subset(&new_ids), "existing layers must remain");
    assert_eq!(new.len(), old.len() + 1, "exactly one layer must be added");
    let added: Vec<_> = new.into_iter().filter(|layer| !old_ids.contains(&layer_id(layer).to_string())).collect();
    assert_eq!(added.len(), 1);
    assert!(matches!(added[0], DrawingLayerNode::Shape(shape) if shape.shape_kind == "rect"), "the new layer must be a rectangle");
    println!("persisted rectangle: {}", layer_id(added[0]));
}

#[semio_framework_async_macros::async_test]
async fn renders_canvas_scene_with_segments() {
    let mut app = drawing_app().await;
    let example_json = semio_drawing_example_json();
    let node = rendered_drawing_canvas(&mut app, Some(example_json.as_str()), &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).await.expect("render");
    let scene = canvas_scene(node);
    let layers_json = scene.folded_layers_json();
    assert!(layers_json.contains("segments"));
    let records: Vec<serde_json::Value> = serde_json::from_str(&layers_json).unwrap();
    assert!(records.iter().any(|record| record.get("role").and_then(|value| value.as_str()) == Some("meta")));
    assert!(records.iter().any(|record| record.get("id").and_then(|value| value.as_str()) == Some("artboard:frame")), "canvas must show the document artboard frame");
    assert!(
        records.iter().any(|record| { record.get("id").and_then(|value| value.as_str()) == Some("artboard:dimensions") && record.pointer("/text/content").and_then(|value| value.as_str()).is_some_and(|label| label.contains('×')) }),
        "canvas must show document dimension label"
    );
    assert!(layers_json.contains("200 × 200"), "example artboard dimensions must be visible");
}

#[semio_framework_async_macros::async_test]
async fn default_document_exposes_artboard_dimensions_on_canvas() {
    let mut app = drawing_app().await;
    let node = rendered_drawing_canvas(&mut app, None, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).await.expect("render");
    let scene = canvas_scene(node);
    let layers_json = scene.folded_layers_json();
    assert!(layers_json.contains("1024 × 1024"), "blank documents show default artboard dimensions");
}

#[semio_framework_async_macros::async_test]
async fn layers_panel_lists_default_layer() {
    let mut app = drawing_app().await;
    let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, DRAWING_PLAY_BODY_LAYERS, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.expect("retire semantic tree");
    assert!(!json.contains("drawing-play-layers.add"), "the artifact panel holds no add rows: creation is the addLayer command and the catalogue drag");
    assert!(json.contains("Layer 1"));
    assert!(json.contains("\"interactionDomain\":\"strokes\""), "the entity tree binds the strokes domain");
    assert!(json.contains("application/x-semio-tree-row-reorder"), "layer rows are reorder sources");
}

#[semio_framework_async_macros::async_test]
async fn catalogue_panel_lists_the_ten_draggable_layer_kinds_and_no_boolean_operation_rows() {
    let mut app = drawing_app().await;
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        let view_state = ViewModel { locale, ..ViewModel::new(locale, semio_ui_locale::Terminology::Native) };
        let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, DRAWING_PLAY_BODY_CATALOGUE, &view_state, app.1.cx()).await.expect("retire semantic tree");
        for kind in ["path", "shape:rect", "text", "group", "boolean", "shape:ellipse", "shape:line", "shape:polygon", "image", "trace"] {
            assert!(json.contains(&format!("drawing-play-catalogue.{kind}")), "{kind} is a catalogue row");
        }
        assert_eq!(json.matches("application/x-semio-drawing-layer-kind").count(), 10, "each of the ten kinds is a draggable payload");
        for absent in ["Boolean union", "Vereinigung", "combineBoolean"] {
            assert!(!json.contains(absent), "{absent} is not a catalogue row: combining layers is the whole-artifact command");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn add_layer_action_emits_op_and_appends_path() {
    let mut app = drawing_app().await;
    let before = app.snapshot().unwrap().layers.len();
    let meta = artifact_laws::meta("local");
    let (result, receipt) = settled(&mut app, DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() }), &meta).await;
    assert!(result.mutations.is_empty(), "the migrated route retains its operation until publication");
    assert_one_artifact_publication(&receipt);
    let projection = app.snapshot().unwrap();
    assert_eq!(projection.layers.len(), before + 1);
    assert!(projection.layers.iter().any(|layer| matches!(layer, DrawingLayerNode::Shape(shape) if shape.shape_kind == "rect")));
    let created=projection.layers.last().unwrap();
    assert_eq!(selected_strokes(&app).await,vec![layer_id(created).to_string()]);
    assert!(semio_s_artifact_draw_drawing_model::layer_base(created).attributes.fill.is_some());
}

/// 🌐️ `addLayer` settles under the current browser host's mounted policy and publishes its edit.
#[semio_framework_async_macros::async_test]
async fn add_layer_settles_under_the_browser_grant() {
    let mut app = drawing_app().await;
    let before = app.snapshot().unwrap().layers.len();
    let meta = artifact_laws::meta("local");
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    settle_drawing_geometry(&mut app, meta.view_state.as_deref()).await;
    let command = DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() });
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("dispatch addLayer: {fault:?}"));
    let receipt = artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("retained publication of addLayer settles under the browser grant: {fault:?}"));
    assert_one_artifact_publication(&receipt);
    assert_eq!(app.snapshot().unwrap().layers.len(), before + 1);
}

#[semio_framework_async_macros::async_test]
async fn patch_layers_opacity_emits_granular_operation() {
    let mut app = drawing_app().await;
    let id = first_layer_id(&app);
    let meta = artifact_laws::meta("local");
    let (result, receipt) = settled(&mut app, DrawingCommand::PatchLayers(patch_layers::PatchLayers { abort:None,index:None, layer_ids: vec![id], field: "opacity".into(), value: "0.5".into() }), &meta).await;
    assert!(result.mutations.is_empty(), "the migrated route retains its operation until publication");
    assert_one_artifact_publication(&receipt);
    let projection = app.snapshot().unwrap();
    assert!((semio_s_artifact_draw_drawing_model::layer_base(&projection.layers[0]).opacity - 0.5).abs() < f64::EPSILON);
}

#[semio_framework_async_macros::async_test]
async fn patch_layer_name_emits_op_and_changes_projection() {
    let mut app = drawing_app().await;
    let id = first_layer_id(&app);
    let meta = artifact_laws::meta("local");
    let (result, receipt) = settled(&mut app, DrawingCommand::PatchLayer(patch_layer::PatchLayer { layer_id: id, field: "name".into(), value: "Renamed".into() }), &meta).await;
    assert!(result.mutations.is_empty(), "the migrated route retains its operation until publication");
    assert_one_artifact_publication(&receipt);
    assert_eq!(semio_s_artifact_draw_drawing_model::layer_base(&app.snapshot().unwrap().layers[0]).name, "Renamed");
}

#[semio_framework_async_macros::async_test]
async fn host_utility_change_clears_scratch_and_emits_no_history_entry() {
    let mut app = drawing_app().await;
    let shape_meta = meta_with_utility("shapeRect");
    settled(
        &mut app,
        DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None,
            x: 10.0,
            y: 10.0,
            width: 800.0,
            height: 600.0,
            shift: false,
            ctrl: false,
            meta: false,
            generation: None,
            checkpoint_completed_work: None,
            checkpoint_pending_work: None,
            ..Default::default()
        }),
        &shape_meta,
    )
    .await;
    let before = app.snapshot().unwrap();
    let pen_meta = meta_with_utility("pen");
    let pen_view = pen_meta.view_state.as_ref().expect("host view");
    drop(rendered_drawing_canvas(&mut app, None, pen_view).await.expect("render after utility change"));
    assert_eq!(app.snapshot().unwrap(), before, "utility switching does not mutate the document");
    let (up, _) = settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { alt: false, x: 40.0, y: 40.0, width: 800.0, height: 600.0, shift: false, ctrl: false, meta: false, cancelled: false }), &pen_meta).await;
    assert!(up.mutations.is_empty(), "the in-progress shape draft was cleared on utility switch");
}

#[semio_framework_async_macros::async_test]
async fn combine_boolean_creates_boolean_layer() {
    let mut app = drawing_app().await;
    let first_id = first_layer_id(&app);
    let meta = artifact_laws::meta("local");
    let (_, add_receipt) = settled(&mut app, DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() }), &meta).await;
    assert_one_artifact_publication(&add_receipt);
    let second_id = last_layer_id(&app);
    let (result, receipt) = settled(&mut app, DrawingCommand::CombineBoolean(combine_boolean::CombineBoolean { operation: "union".into(), ids: vec![first_id, second_id] }), &meta).await;
    assert!(result.mutations.is_empty(), "the migrated route retains its operation until publication");
    assert_one_artifact_publication(&receipt);
    assert!(app.snapshot().unwrap().layers.iter().any(|layer| matches!(layer, DrawingLayerNode::Boolean(_))));
}

#[semio_framework_async_macros::async_test]
async fn canvas_point_to_world_matches_host_formula() {
    let camera = store::Viewport2d { x: 100.0, y: 50.0, zoom: 2.0 };
    let (world_x, world_y) = canvas_pointer_down::canvas_point_to_world(&camera, 420.0, 310.0, 800.0, 600.0);
    assert!((world_x - 110.0).abs() < 1e-9);
    assert!((world_y - 55.0).abs() < 1e-9);
}

/// 🧰️ The React host arms utilities PER WINDOW (`active_utility_by_window_id`, keyed by the window
/// instance) and mirrors only the shell's active window into the flat `active_utility_id`; a drag
/// whose view state carries the map alone must still draw the rectangle, not marquee-select.
#[semio_framework_async_macros::async_test]
async fn shape_rect_drag_commits_with_the_per_window_utility_map_alone() {
    let (mut app, meta) = inline_selection_app().await;
    let mut utility_meta = meta.clone();
    let view = meta.view_state.as_deref().expect("canvas window view").clone();
    utility_meta.view_state = Some(ViewModel {
        active_utility_by_window_id: [("drawing-canvas".to_string(), Some("shapeRect".to_string()))].into(),
        active_utility_id: None,
        ..view
    }.into());
    let before = app.snapshot().unwrap().layers.len();
    settled(
        &mut app,
        DrawingCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown { pressure: None, x: 500.0, y: 400.0, width: 1000.0, height: 800.0, shift: false, ctrl: false, meta: false, generation: None, checkpoint_completed_work: None, checkpoint_pending_work: None, ..Default::default() }),
        &utility_meta,
    )
    .await;
    settled(&mut app, DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 600.0, y: 500.0, width: 1000.0, height: 800.0, samples: Vec::new() }), &utility_meta).await;
    let (_result, receipt) = settled(&mut app, DrawingCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { alt: false, x: 600.0, y: 500.0, width: 1000.0, height: 800.0, shift: false, ctrl: false, meta: false, cancelled: false }), &utility_meta).await;
    let projection = app.snapshot().unwrap();
    assert_eq!(projection.layers.len(), before + 1, "the per-window map arms the rectangle utility: {:?}", receipt.lanes);
    assert!(projection.layers.iter().any(|layer| matches!(layer, DrawingLayerNode::Shape(shape) if shape.shape_kind == "rect")));
    assert!(receipt.effects.iter().any(|effect| matches!(effect, Effect::SetActiveUtility { utility_id, .. } if utility_id == "selectDirect")), "the canvas returns to select-direct: {:?}", receipt.effects);
    assert_eq!(drawing_active_utility(&ViewModel { active_utility_id: Some("pen".into()), ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }), "pen", "the flat field still resolves when no map entry addresses the window");
    assert_eq!(drawing_active_utility(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)), DRAWING_DEFAULT_UTILITY);
    artifact_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
    retire_owned_fixture_view(utility_meta);
}

/// 📥️ `importDocument` without content asks the host for a drawing file; with SVG text it replaces the drawing by the parsed, still editable SVG layers.
#[semio_framework_async_macros::async_test]
async fn import_document_requests_a_file_and_replaces_the_document_with_the_parsed_svg() {
    use semio_os_kernel::os_pack::snapshot::ArtifactPack;
    let (mut app, meta) = inline_selection_app().await;
    let (result, receipt) = settled(&mut app, DrawingCommand::ImportDocument(import_document::ImportDocument::default()), &meta).await;
    assert!(result.mutations.is_empty(), "a file request is not a document operation");
    assert!(receipt.effects.iter().any(|effect| matches!(effect, Effect::RequestFileOpen { import_action, read_as, .. } if import_action == "importDocument" && read_as.as_deref() == Some("dataUrl"))), "{:?}", receipt.effects);
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="30" viewBox="0 0 40 30"><rect x="2" y="3" width="10" height="8" fill="#ff0000"/><circle cx="20" cy="15" r="6" fill="#0000ff"/></svg>"##;
    let (_, receipt) = settled(&mut app, DrawingCommand::ImportDocument(import_document::ImportDocument { payload: svg.into(), name: Some("two.svg".into()) }), &meta).await;
    let mut loads = receipt.effects.iter().filter_map(|effect| match effect {
        Effect::LoadOperationDocument { pack, origin, .. } => {
            let operation = origin.operation.parse::<u64>().expect("load operation identity");
            assert!(receipt.completion_operations.contains(&operation), "load belongs to a completed operation");
            Some(pack)
        }
        _ => None,
    });
    let pack = loads.next().expect("the import replaces the document through a typed load effect");
    assert!(loads.next().is_none(), "one import load");
    let imported = <DrawingSnapshot as ArtifactPack>::decode_pack(pack).expect("the published pack decodes");
    let mut painted = 0;
    for _layer in semio_s_artifact_draw_drawing_model::flatten_drawing_layers(&imported.layers) { painted += 1; }
    assert!(painted >= 2, "the rectangle and the circle both import as layers, found {painted}");
    artifact_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}

/// 🖼️ `exportDocument` with `png` (explicit pixel extent and background), `dxf` and `dwg` hands the host one segmented download each, carrying the format's own magic.
#[semio_framework_async_macros::async_test]
async fn export_document_downloads_png_dxf_and_dwg_with_their_own_media_types() {
    let (mut app, meta) = inline_selection_app().await;
    for (format, extension, media, magic) in [("png", ".png", "image/png", &b"\x89PNG\r\n\x1a\n"[..]), ("dxf", ".dxf", "image/vnd.dxf", &b"0\nSECTION"[..]), ("dwg", ".dwg", "image/vnd.dwg", &b"AC10"[..])] {
        let payload = export_document::ExportDocument { format: format.into(), width: (format == "png").then_some(64), height: (format == "png").then_some(32), transparent: (format == "png").then_some(false), scale: None, selection: None, clipboard: None };
        let (result, receipt) = settled(&mut app, DrawingCommand::ExportDocument(payload), &meta).await;
        assert!(result.mutations.is_empty(), "an export is not a document operation");
        let [download] = receipt.downloads.as_slice() else { panic!("one segmented {format} download required") };
        assert!(download.filename.ends_with(extension), "{}", download.filename);
        assert_eq!(download.mime_type, media);
        let bytes = base64_codec::base64_standard_decode(std::str::from_utf8(&download.data).unwrap()).expect("base64 body");
        assert!(bytes.starts_with(magic), "{format} magic: {:?}", &bytes[..bytes.len().min(16)]);
    }
    artifact_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}

/// 📤️ `exportDocument` (palette default `pdf`) hands the host one `DownloadMediaExport` whose base64
/// body is a PDF that `s.stdio.pdf`'s 1.4 reader opens on the artboard page — no document operation.
#[semio_framework_async_macros::async_test]
async fn export_document_downloads_a_real_pdf_of_the_document() {
    let (mut app, meta) = inline_selection_app().await;
    let (result, receipt) = settled(&mut app, DrawingCommand::ExportDocument(export_document::ExportDocument { format: "pdf".into(), ..Default::default() }), &meta).await;
    assert!(result.mutations.is_empty(), "an export is not a document operation");
    let [download] = receipt.downloads.as_slice() else { panic!("one segmented PDF download required") };
    let (filename, mime_type, data, encoding) = (&download.filename, &download.mime_type, std::str::from_utf8(&download.data).unwrap(), &download.encoding);
    assert!(filename.ends_with(".pdf"), "{filename}");
    assert_eq!(mime_type, "application/pdf");
    assert_eq!(encoding.as_deref(), Some("base64"));
    let bytes = base64_codec::base64_standard_decode(data).expect("base64 body");
    assert!(bytes.starts_with(b"%PDF-1.4\n"));
    let read = semio_s_artifact_stdio_pdf_graph_projection::standards::v1_4::subsets::base::io::decode_pdf(&bytes).expect("stdio's reader opens the download");
    assert_eq!(read.pages.len(), 1);
    let (_result, receipt) = settled(&mut app, DrawingCommand::ExportDocument(export_document::ExportDocument { format: "svg".into(), ..Default::default() }), &meta).await;
    let [download] = receipt.downloads.as_slice() else { panic!("one segmented SVG download required") };
    let (mime_type, data, encoding) = (&download.mime_type, std::str::from_utf8(&download.data).unwrap(), &download.encoding);
    assert_eq!(mime_type,"image/svg+xml");assert_eq!(encoding.as_deref(),Some("base64"));assert!(base64_codec::base64_standard_decode(data).unwrap().starts_with(b"<svg"));
    for format in ["svg", "png"] {
        let (result, receipt) = settled(&mut app, DrawingCommand::ExportDocument(export_document::ExportDocument { format: format.into(), clipboard: Some(true), ..Default::default() }), &meta).await;
        assert!(result.mutations.is_empty() && receipt.downloads.is_empty(), "copying neither edits the document nor downloads a file");
        let [semio_plugin::Effect::ClipboardWrite { fragment }, semio_plugin::Effect::Notify { .. }] = receipt.effects.as_slice() else { panic!("one {format} clipboard write required") };
        if format == "svg" { assert!(fragment.dsl_text.starts_with("<svg") && fragment.pack_bytes.is_none()); } else { assert!(fragment.dsl_text.is_empty() && fragment.pack_bytes.as_deref().is_some_and(|bytes| bytes.starts_with(b"\x89PNG\r\n\x1a\n"))); }
    }
    artifact_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}
