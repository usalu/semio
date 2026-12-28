/// 🧭️ Layer, camera, convergence, utility and import laws of the raster editor.

/// 🛡️ Play-grid boot regression (ticket 26/09/19/SEMIO-TECH-PLAY-GRID-WITH-EVERY-APP): the composite
/// and navigator windows build their `Paint2dScene` through `raster_scene` on every render, and the
/// demo document carries a populated asset pool plus a populated adjustment `params` map. The sync
/// projection used to serialize the whole snapshot through `RasterOwnedMap`'s `ToValue`, whose
/// populated-map guard trapped the wasm guest right after boot.
#[semio_framework_async_macros::async_test]
async fn raster_scene_projects_populated_owned_maps_without_wholesale_serialization() {
    let document = semio_s_artifact_raster_raster_io::testing::raster_image_test_snapshot();
    assert!(!document.assets.is_empty(), "the regression needs a populated asset pool");
    let scene = raster_scene(&document, &semio_s_artifact_raster_raster_editor::config::RasterConfig::default(), "brush", "composite", &[], None);
    let sync_value: Value = semio_framework_pack_json::parse(&scene.document_sync_json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("sync json");
    assert!(sync_value.get("assets").is_none(), "sync json must omit assets");
    assert_eq!(sync_value.get("id").and_then(Value::as_str), Some("semio-demo"));
    assert_eq!(sync_value.get("title").and_then(Value::as_str), Some("Semio Raster Demo"));
    let layers = sync_value.get("layers").and_then(Value::as_array).expect("layers");
    assert_eq!(layers.len(), 2);
    assert_eq!(layers[0].get("kind").and_then(Value::as_str), Some("pixel"));
    assert_eq!(layers[0].get("imageKey").and_then(Value::as_str), Some("semio-emblem"));
    let brighten = &layers[1];
    assert_eq!(brighten.get("kind").and_then(Value::as_str), Some("adjustment"));
    assert_eq!(brighten.get("adjustmentKind").and_then(Value::as_str), Some("brightnessContrast"));
    let params = brighten.get("params").expect("adjustment params");
    assert_eq!(params.get("brightness").and_then(Value::as_f64), Some(0.12));
    assert_eq!(params.get("contrast").and_then(Value::as_f64), Some(0.08));
    assert!(matches!(semio_framework_pack_json::parse(&scene.assets_json, semio_framework_pack_json::JsonMemberPolicy::Reject), Ok(Value::Object(_))), "assets json stays a well-formed object");
    semio_s_artifact_raster_raster_model::retire_raster_value_cold(document);
}

#[semio_framework_async_macros::async_test]
async fn semio_example_preserves_adjustment_params() {
    let document = semio_s_artifact_raster_raster_io::testing::raster_image_test_snapshot();
    let RasterLayerNode::Adjustment { params, adjustment_kind, .. } = document.layers.iter().find(|layer| matches!(layer, RasterLayerNode::Adjustment { id, .. } if id == "brighten")).expect("brighten adjustment") else {
        panic!("expected adjustment");
    };
    assert_eq!(adjustment_kind, "brightnessContrast");
    assert!(params.contains_key("brightness"), "fixture brightness must roundtrip");
    assert!(params.contains_key("contrast"), "fixture contrast must roundtrip");
    semio_s_artifact_raster_raster_model::retire_raster_value_cold(document);
}

/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: layer hover/selection dispatch
/// through the framework-injected `interactionHover`/`interactionSelect` verbs against the
/// `"layers"` domain now (`semio-plugin`'s own suite covers that generic machinery);
/// this app's contribution is declaring the domain and binding the tree to it.
#[semio_framework_async_macros::async_test]
async fn document_tree_binds_the_layers_interaction_domain() {
    let mut app = semio_app().await;
    let json = render(&mut app, document::RASTER_PLAY_BODY_LAYERS).await;
    assert!(json.contains("\"interactionDomain\":\"layers\""), "layer tree must bind the framework-owned layers domain: {json}");
    assert!(json.contains("\"scope\":\"s.raster.raster@1/*#editor\""), "layer selection must address its mounted app controller: {json}");
}

#[semio_framework_async_macros::async_test]
async fn add_layer_action_appends_and_undo_removes() {
    let mut app = app().await;
    let before = app.snapshot().expect("snapshot").layers.len();
    dispatch(&mut app, RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer { kind: "group".into() })).await;
    let projection = app.snapshot().expect("snapshot");
    assert_eq!(projection.layers.len(), before + 1);
    assert!(matches!(projection.layers.last().unwrap(), RasterLayerNode::Group { .. }));
    history(&mut app, "undo").await;
    assert_eq!(app.snapshot().expect("snapshot").layers.len(), before);
}

#[semio_framework_async_macros::async_test]
async fn patch_layer_renames_and_toggles_visibility_round_trip() {
    let mut app = app().await;
    dispatch(&mut app, RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer { kind: "pixel".into() })).await;
    let layer_id = semio_s_artifact_raster_raster_model::layer_node_id(&app.snapshot().expect("snapshot").layers[0]).to_string();
    dispatch(&mut app, RasterCommand::PatchLayer(semio_s_artifact_raster_raster_editor::commands::patch_layer::PatchLayer { layer_id: layer_id.clone(), field: "name".into(), value: "Renamed".into() })).await;
    assert_eq!(layer_name(&app.snapshot().expect("snapshot").layers[0]), "Renamed");
    dispatch(&mut app, RasterCommand::ToggleLayerVisible(semio_s_artifact_raster_raster_editor::commands::toggle_layer_visible::ToggleLayerVisible { layer_id })).await;
    assert!(!layer_visible(&app.snapshot().expect("snapshot").layers[0]));
    history(&mut app, "undo").await;
    assert!(layer_visible(&app.snapshot().expect("snapshot").layers[0]));
}

#[semio_framework_async_macros::async_test]
async fn move_layer_into_group() {
    let mut app = app().await;
    dispatch(&mut app, RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer { kind: "pixel".into() })).await;
    dispatch(&mut app, RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer { kind: "group".into() })).await;
    let (group_id, pixel_id) = {
        let projection = app.snapshot().expect("snapshot");
        let group = projection.layers.iter().find(|layer| matches!(layer, RasterLayerNode::Group { .. })).unwrap();
        let pixel = projection.layers.iter().find(|layer| matches!(layer, RasterLayerNode::Pixel { .. })).unwrap();
        (semio_s_artifact_raster_raster_model::layer_node_id(group).to_string(), semio_s_artifact_raster_raster_model::layer_node_id(pixel).to_string())
    };
    let target_row = group_id.clone();
    dispatch(&mut app, RasterCommand::MoveLayer(semio_s_artifact_raster_raster_editor::commands::move_layer::MoveLayer { layer_id: pixel_id.clone(), target_row_id: target_row, drop_position: "inside".into() })).await;
    let projection = app.snapshot().expect("snapshot");
    let RasterLayerNode::Group { children, .. } = projection.layers.iter().find(|layer| semio_s_artifact_raster_raster_model::layer_node_id(layer) == group_id).unwrap() else {
        panic!("expected group");
    };
    assert_eq!(children.len(), 1);
    assert_eq!(semio_s_artifact_raster_raster_model::layer_node_id(&children[0]), pixel_id);
}

/// 🧪️ The definitional merge proof: A adds a layer while B renames the background layer — disjoint
/// tree edits on one backbone that must both survive on both instances.
#[semio_framework_async_macros::async_test]
async fn two_instances_converge_disjoint_layer_edits_via_backbone() {
    let mut instance_a = app().await;
    let mut instance_b = app().await;
    let mut base = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    base.layers = vec![RasterLayerNode::Pixel {
        id: "bg".into(),
        name: "Background".into(),
        visible: true, locked: false, clipping: false, alpha_locked: false,
        opacity: 1.0,
        blend_mode: Default::default(),
        transform: semio_s_artifact_raster_raster_model::RasterTransform::default(),
        mask: None,
        width: Some(512),
        height: Some(512),
        image_key: None,
        content: None,
        style: None,
    }];
    let base_envelope = store::os_store::document_materialize::create_document_envelope::<RasterSnapshot, RasterMutation>(RASTER_DOCUMENT_SCHEMA, "raster", base, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let base_files = store::os_store::text_format::print_document_pack(&base_envelope).await.expect("print document pack");
    context::retire_raster_envelope(base_envelope);
    semio_plugin::artifact_app_laws::load_document(&mut instance_a.0, &base_files, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx()).await.expect("load a");
    semio_plugin::artifact_app_laws::load_document(&mut instance_b.0, &base_files, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_b.1.cx()).await.expect("load b");
    let background_id = "bg".to_string();
    let (backbone_a, backbone_b) = MemoryBackbone::pair("mem://raster-convergence", "mem://raster-convergence").await;
    instance_a.attach_backbone(store::os_store::backbone::Backbones::Memory(backbone_a)).await.expect("attach a");
    instance_b.attach_backbone(store::os_store::backbone::Backbones::Memory(backbone_b)).await.expect("attach b");

    dispatch(&mut instance_a, RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer { kind: "pixel".into() })).await;
    dispatch(&mut instance_b, RasterCommand::PatchLayer(semio_s_artifact_raster_raster_editor::commands::patch_layer::PatchLayer { layer_id: background_id, field: "name".into(), value: "Renamed By B".into() })).await;

    instance_a.0.tick_backbone(&mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx()).await.expect("a folds b's events");
    instance_b.0.tick_backbone(&mut semio_plugin::artifact_app_laws::fixture_identity(), instance_b.1.cx()).await.expect("b folds a's events");

    let projection_a = instance_a.snapshot().expect("projection a");
    let projection_b = instance_b.snapshot().expect("projection b");
    assert_eq!(projection_a.layers.len(), 2, "A keeps its added layer");
    assert_eq!(projection_b.layers.len(), 2, "B converges on A's added layer");
    assert_eq!(layer_name(&projection_a.layers[0]), "Renamed By B", "A converges on B's rename");
    assert_eq!(layer_name(&projection_b.layers[0]), "Renamed By B", "B keeps its rename");

    let local = artifact_app_laws::meta("local");
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut instance_a.0, "commitCheckpoint", None, &local, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("a commits a checkpoint");
    artifact_app_laws::settle_framework_reserved_admission(&mut instance_a.0, admitted, instance_a.1.cx()).await.expect("a's checkpoint commit settles");
    artifact_app_laws::settle_registered_typed_operation(&mut instance_a.0, local.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance_a.1.cx()).await.expect("a's checkpoint publication settles");
    instance_b.0.tick_backbone(&mut semio_plugin::artifact_app_laws::fixture_identity(), instance_b.1.cx()).await.expect("b folds a's checkpoint");
    assert_eq!(instance_a.snapshot().expect("projection a").layers.len(), instance_b.snapshot().expect("projection b").layers.len(), "a replicated checkpoint keeps both instances converged");

    instance_a.detach_backbone().await.expect("a releases its backbone");
    instance_b.detach_backbone().await.expect("b releases its backbone");
}

/// 🔁️ The REGISTERED idempotency law: raster publishes bounded tool proofs, so the registry-less
/// `assert_ingest_idempotent` faults `interactive-job.catalog-authority` while it builds its sender.
#[semio_framework_async_macros::async_test]
async fn ingest_operations_is_idempotent() {
    artifact_app_laws::assert_registered_ingest_idempotent::<EditorApp<RasterPlayApp>, usize, _, _>(
        || async { context::raster_app_manifest_for_tests() },
        RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer { kind: "pixel".into() }),
        |app| app.snapshot().unwrap().layers.len(),semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()
    )
    .await;
}

#[semio_framework_async_macros::async_test]
async fn utility_registry_declares_utilities_scoped_to_the_composite_window() {
    let definition = create_raster_app();
    let tools: Vec<&str> = definition.tools.iter().map(|tool| tool.id.as_str()).collect();
    assert_eq!(tools, semio_s_artifact_raster_raster_editor::modes::edit::RASTER_TOOLS);
    let utility_ids: Vec<&str> = definition.utilities.iter().map(|utility| utility.id.as_str()).collect();
    assert_eq!(utility_ids, ["panCanvas"]);
    assert_eq!(definition.utilities[0].category, Some(UtilityCategory::Utilities));
    for id in [semio_s_artifact_raster_raster_editor::modes::edit::windows::composite::RASTER_PLAY_WINDOW_COMPOSITE, semio_s_artifact_raster_raster_editor::modes::edit::windows::navigator::RASTER_PLAY_WINDOW_NAVIGATOR] {
        let window = definition.window_kinds.iter().find(|window| window.id == id).expect("raster window");
        assert_eq!(window.utilities.iter().map(|utility| utility.as_str()).collect::<Vec<_>>(), ["panCanvas"]);
    }
    assert!(definition.actions.iter().any(|action| action.id == SET_ACTIVE_UTILITY_ACTION_ID && matches!(action.kind, ActionKind::View)));
    assert!(!definition.window_kinds.iter().flat_map(|window| window.actions.iter()).any(|action| action.id == "setActiveUtility" && !matches!(action.kind, ActionKind::View)));
}

#[semio_framework_async_macros::async_test]
async fn raster_io_declares_image_in_out_and_export_media_covers_all_ports() {
    let projection = empty_raster_document();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&projection, &history);
    let image_out = RasterPlayApp::export_media("image:out", &doc).expect("image:out");
    let MediaPayload::Structured { schema, json } = image_out.payload else { panic!("expected structured payload") };
    assert_eq!(schema, "2d.image");
    assert!(!json.is_empty());
    assert!(RasterPlayApp::export_media("artifact:out", &doc).is_ok());
    assert!(matches!(RasterPlayApp::export_media("unknown:out", &doc), Err(MediaError::NotImplemented)));
}

#[semio_framework_async_macros::async_test]
async fn raster_import_media_appends_layer_from_incoming_image() {
    let mut app = app().await;
    let boot = app.snapshot().expect("snapshot");
    let before = boot.layers.len();
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(boot);
    let media = Media {
        media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Raster },
        payload: MediaPayload::Structured { schema: "2d.image".into(), json: semio_framework_io_base64::base64_standard_encode(semio_s_artifact_raster_raster_examples::art_raster_demo::emblem_image_asset().data) },
    };
    semio_plugin::artifact_app_laws::import_media(&mut app.0, "image:in", media, &artifact_app_laws::meta("local"), app.1.cx()).await.expect("import image:in");
    artifact_app_laws::settle_registered_typed_operation(&mut app.0, artifact_app_laws::meta("local").instance_id, semio_s_artifact_raster_raster_editor::raster_mounted_owner_policy(), &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle imported media");
    let imported = app.snapshot().expect("snapshot");
    let layers = imported.layers.len();
    let image_key = match imported.layers.last().expect("imported layer") {
        RasterLayerNode::Pixel { image_key, .. } => image_key.clone().expect("the imported pixel layer names its asset"),
        other => panic!("image:in must import a pixel layer, got {other:?}"),
    };
    let pixels = semio_s_artifact_raster_raster_io::raster_asset(&imported.assets, &image_key).is_some_and(|asset| asset.mime == "image/png" && !asset.data.is_empty());
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(imported);
    assert_eq!(layers, before + 1, "image:in must append one pixel layer");
    assert!(pixels, "the imported asset resolves to real pixels");
}

#[semio_framework_async_macros::async_test]
async fn raster_file_picker_imports_png_as_one_undoable_layer() {
    let mut app = app().await;
    let picker = dispatch(&mut app, RasterCommand::ImportPng(semio_s_artifact_raster_raster_editor::commands::import_png::ImportPng {})).await;
    assert!(picker.requested_effects.iter().any(|effect| matches!(effect, semio_plugin::Effect::RequestFileOpen { import_action, .. } if import_action == "importPngFile")));

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🎞️reserved-import/🧪️structured-wire/image-cases.json")).unwrap();
    let encoded = fixture["cases"][0]["base64"].as_str().unwrap();
    let mut png = semio_framework_io_base64::base64_standard_decode(encoded.as_bytes()).unwrap();
    let iend = png.split_off(png.len() - 12);
    let chunk = &fixture["stagedPngAncillary"];
    let bytes = u32::try_from(chunk["dataBytes"].as_u64().unwrap()).unwrap();
    png.extend_from_slice(&bytes.to_be_bytes());
    png.extend_from_slice(chunk["type"].as_str().unwrap().as_bytes());
    png.resize(png.len() + bytes as usize, u8::try_from(chunk["dataByte"].as_u64().unwrap()).unwrap());
    png.extend_from_slice(&u32::try_from(chunk["crc32"].as_u64().unwrap()).unwrap().to_be_bytes());
    png.extend_from_slice(&iend);
    let encoded = semio_framework_io_base64::base64_standard_encode(png);
    let payload = format!("data:application/octet-stream;base64,{encoded}");
    assert!(payload.len() > semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM);
    let chunks = semio_framework::kernel::import_payload_chunks(&payload);
    assert!(chunks.len() >= 3);
    let meta = artifact_app_laws::meta("local");
    let policy = semio_s_artifact_raster_raster_editor::raster_mounted_owner_policy();
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: "importPngFile".into() };
    for chunk in chunks {
        let args = semio_framework::kernel::import_chunk_arguments("example.png", &chunk, None);
        artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args), None, &meta, &mut artifact_app_laws::fixture_identity(), app.1.cx(), policy.close).await.expect("staged PNG command dispatch");
        if chunk.chunk + 1 < chunk.chunk_count {
            let pending = app.snapshot().unwrap();
            assert!(pending.layers.is_empty() && pending.assets.is_empty());
            semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(pending);
        }
    }
    artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("retained PNG publication");
    let current = app.snapshot().unwrap();
    let image = current.assets.keys().find_map(|key| semio_s_artifact_raster_raster_model::raster_image(&current.assets, key)).expect("image asset exists");
    assert_eq!(image.frames[0].rgba8, vec![10, 20, 30, 255]);
    assert_eq!(current.layers.len(), 1);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(current);
    history(&mut app, "undo").await;
    let undone = app.snapshot().unwrap();
    assert!(undone.layers.is_empty() && undone.assets.is_empty());
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(undone);
}

#[semio_framework_async_macros::async_test]
async fn raster_refused_file_import_leaves_the_document_unchanged() {
    let mut app = app().await;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🎞️reserved-import/🪜️base64/📏️image-storage/🧪️tests/over-budget-png.json")).unwrap();
    let payload = format!("data:image/png;base64,{}", fixture["base64"].as_str().unwrap());
    let meta = artifact_app_laws::meta("local");
    let policy = semio_s_artifact_raster_raster_editor::raster_mounted_owner_policy();
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: "importPngFile".into() };
    let mut held = Vec::new();
    let mut outcome = None;
    for _ in 0..2 {
        for chunk in semio_framework::kernel::import_payload_chunks(&payload) {
            let args = semio_framework::kernel::import_chunk_arguments("over-budget.png", &chunk, None);
            artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args), None, &meta, &mut artifact_app_laws::fixture_identity(), app.1.cx(), policy.close).await.expect("staged PNG command dispatch");
        }
        match artifact_app_laws::advance_registered_typed_operation_within(&mut app.0, meta.instance_id, policy, &mut artifact_app_laws::fixture_identity(), app.1.cx(), 1_000_000).await {
            Ok(_) => {
                artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("fitted import publication");
                let filled = app.snapshot().unwrap();
                held = filled.assets.keys().cloned().collect();
                assert_eq!((filled.layers.len(), held.len()), (1, 1), "the first import is scaled down and fits");
                semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(filled);
            }
            Err(refusal) => outcome = Some(refusal),
        }
    }
    let Some(refusal) = outcome else { panic!("an import over the document's image budget must be refused") };
    assert!(format!("{refusal:?}").contains("raster.image.too-large"), "{refusal:?}");
    artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("refused import retirement");
    let after = app.snapshot().unwrap();
    assert_eq!(after.layers.len(), 1, "a refused import publishes no layer");
    assert_eq!(after.assets.keys().cloned().collect::<Vec<_>>(), held, "a refused import publishes no asset");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(after);
}

#[semio_framework_async_macros::async_test]
async fn raster_file_picker_import_obeys_mounted_checkpoint_cadence() {
    let mut app = app().await;
    let png = semio_s_artifact_raster_raster_examples::art_raster_demo::emblem_image_asset().data;
    let payload = format!("data:image/png;base64,{}", semio_framework_io_base64::base64_standard_encode(png));
    let meta = artifact_app_laws::meta("local");
    let policy = semio_s_artifact_raster_raster_editor::raster_mounted_owner_policy();
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: "importPngFile".into() };
    for chunk in semio_framework::kernel::import_payload_chunks(&payload) {
        let args = semio_framework::kernel::import_chunk_arguments("example.png", &chunk, None);
        artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args), None, &meta, &mut artifact_app_laws::fixture_identity(), app.1.cx(), policy.close).await.expect("staged PNG command dispatch");
    }
    let (receipt, turns, complete) = artifact_app_laws::advance_registered_typed_operation_within(&mut app.0, meta.instance_id, policy, &mut artifact_app_laws::fixture_identity(), app.1.cx(), 100_000).await.expect("mounted PNG operation");
    let work_turns = receipt.turn_costs.iter().filter(|turn| turn.publication_stage == "raster-import-decode").count();
    eprintln!("RASTER_PNG_CADENCE turns={turns} work_turns={work_turns} complete={complete}");
    assert!(complete, "PNG operation did not settle");
    assert!(work_turns > 64, "fixture must exercise the declared checkpoint interval: {work_turns}");
    assert!(turns < work_turns * 8, "checkpoint publication must be amortized over work: {turns} turns for {work_turns} work steps");
    let snapshot = app.snapshot().unwrap();
    assert_eq!(snapshot.layers.len(), 1);
    assert_eq!(snapshot.assets.len(), 1);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
}

#[semio_framework_async_macros::async_test]
async fn raster_file_picker_cancel_retires_mounted_operation_without_publication() {
    use semio_plugin::{PluginApp, app::TypedOperationResultLane};
    let mut app = app().await;
    let before = app.snapshot().unwrap();
    let (layers, assets) = (before.layers.len(), before.assets.len());
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(before);
    let png = semio_s_artifact_raster_raster_examples::art_raster_demo::emblem_image_asset().data;
    let payload = format!("data:image/png;base64,{}", semio_framework_io_base64::base64_standard_encode(png));
    let chunks = semio_framework::kernel::import_payload_chunks(&payload);
    let meta = artifact_app_laws::meta("local");
    let policy = semio_s_artifact_raster_raster_editor::raster_mounted_owner_policy();
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: "importPngFile".into() };
    let mut identity = None;
    for chunk in chunks {
        let args = semio_framework::kernel::import_chunk_arguments("example.png", &chunk, None);
        let response = artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args), None, &meta, &mut artifact_app_laws::fixture_identity(), app.1.cx(), policy.close).await.expect("staged PNG command dispatch");
        if let (Some(operation), Some(generation)) = (response.output.get("operationId").and_then(|v| v.as_str()), response.output.get("generation").and_then(|v| v.as_str())) {
            identity = Some((operation.parse::<u64>().expect("operation id"), generation.parse::<u64>().expect("generation")));
        }
    }
    let (operation, generation) = identity.expect("the final PNG chunk admits an operation");
    assert!(app.has_pending_typed_operations(), "admission must retain the real import operation");
    for _ in 0..10 {
        let (_, _, complete) = artifact_app_laws::advance_registered_typed_operation_within(&mut app.0, meta.instance_id, policy, &mut artifact_app_laws::fixture_identity(), app.1.cx(), 1).await.expect("funded import turn");
        assert!(!complete, "import completed before cancellation could be observed");
    }
    let args = semio_framework_value::DslValue::Object(vec![("operationId".into(), semio_framework_value::DslValue::String(format!("{operation:016x}"))), ("generation".into(), semio_framework_value::DslValue::String(format!("{generation:016x}")))]);
    artifact_app_laws::dispatch_fixture_action(&mut app.0, "cancelTypedOperation", Some(args), &meta, &mut artifact_app_laws::fixture_identity(), app.1.cx(), policy.close).await.expect("exact import cancellation");
    let (receipt, turns, complete) = artifact_app_laws::advance_registered_typed_operation_within(&mut app.0, meta.instance_id, policy, &mut artifact_app_laws::fixture_identity(), app.1.cx(), 100_000).await.expect("funded cancellation retirement");
    assert!(complete, "PNG cancellation did not retire after {turns} turns: {}", app.0.typed_operation_diagnostic());
    assert!(receipt.lanes.contains(&TypedOperationResultLane::Terminal), "cancelled operation must publish and acknowledge its terminal page");
    assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault), "cancellation is not a fault");
    let after = app.snapshot().unwrap();
    assert_eq!((after.layers.len(), after.assets.len()), (layers, assets), "cancelled import must not publish");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(after);
}

/// 🪣️ The renderer receives the current magic selection setting, including a changed non-default value.
#[semio_framework_async_macros::async_test]
async fn raster_scene_projects_magic_contiguous() {
    let document = semio_s_artifact_raster_raster_io::testing::raster_image_test_snapshot();
    let mut config = semio_s_artifact_raster_raster_editor::config::RasterConfig::default();
    for value in [true, false] {
        config.paint_tools.magic_contiguous = value;
        let scene = raster_scene(&document, &config, "paintMagicEraser", "composite", &[], None);
        assert_eq!(scene.editing_options.paint_tools.magic_contiguous, value);
    }
    semio_s_artifact_raster_raster_model::retire_raster_value_cold(document);
}
