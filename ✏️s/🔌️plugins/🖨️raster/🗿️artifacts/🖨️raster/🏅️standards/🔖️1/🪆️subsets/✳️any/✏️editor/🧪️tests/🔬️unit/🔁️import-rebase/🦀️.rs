/// 📥️ Stages a `side`² photo on `app` for `actor` and answers the admitted operation.
async fn rebase_admit(app: &mut context::RasterAppFixture, actor: &str, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, side: u32) -> (u64, u64) {
    let png = semio_framework_pixels::encode_png_rgba8(side, side, &vec![200_u8; (side * side * 4) as usize]).expect("png");
    let payload = format!("data:image/png;base64,{}", semio_framework_io_base64::base64_standard_encode(&png));
    let meta = semio_plugin::artifact_app_laws::meta(actor);
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: "importPngFile".into() };
    let mut admitted = None;
    for chunk in semio_framework::kernel::import_payload_chunks(&payload) {
        let args = semio_framework::kernel::import_chunk_arguments("probe.png", &chunk, None);
        let response = semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args), None, &meta, identity, app.1.cx(), raster_mounted_owner_policy().close).await.expect("staged PNG command dispatch");
        if let (Some(operation), Some(generation)) = (response.output.get("operationId").and_then(|value| value.as_str()), response.output.get("generation").and_then(|value| value.as_str())) {
            admitted = Some((operation.parse::<u64>().expect("operation id"), generation.parse::<u64>().expect("generation")));
        }
    }
    admitted.expect("the final PNG chunk admits an operation")
}

/// ⏭️ Drives `turns` turns of whatever is mounted.
async fn rebase_drive(app: &mut context::RasterAppFixture, actor: &str, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, turns: usize) {
    use semio_plugin::PluginApp;
    for _ in 0..turns {
        if !app.has_pending_typed_operations() {
            break;
        }
        let _ = semio_plugin::artifact_app_laws::advance_registered_typed_operation_within(&mut app.0, semio_plugin::artifact_app_laws::meta(actor).instance_id, raster_mounted_owner_policy(), identity, app.1.cx(), 1).await;
    }
}

/// 📤️ Admits `command` without settling it, so it publishes while an import is mounted.
async fn rebase_edit(app: &mut context::RasterAppFixture, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, command: RasterCommand) {
    let mut action = semio_plugin::artifact_app_laws::meta("local");
    action.view_state = Some(context::raster_view_state().into());
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &action, raster_mounted_owner_policy(), identity, app.1.cx()).await.expect("the edit is admitted");
}

fn rebase_identity() -> semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'static> {
    use semio_os_kernel::os_vcs::io::binary::entity_identity::control::{EntityIdentityAuthority, Observer};
    let observer: &'static mut Observer<'static> = Box::leak(Box::new(|_: semio_framework_value::native_encoding::NativeEncodeProgress| true));
    EntityIdentityAuthority::new(1usize << 24, observer).expect("host authoring identity admission")
}

fn rebase_layers(app: &context::RasterAppFixture) -> usize {
    let snapshot = app.snapshot().expect("the live document");
    let count = snapshot.layers.len();
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
    count
}

/// 🖌️ A short brush stroke on `layer_id`.
fn rebase_stroke(layer_id: String) -> RasterCommand {
    RasterCommand::PaintStroke(semio_s_artifact_raster_raster_editor::commands::paint_stroke::PaintStroke { ps: None, layer_id, tool: "brush".into(), xs: vec![8.5, 16.5], ys: vec![8.5, 16.5], phase: None, reason: None, press: None })
}

/// ↩️ Presses undo without settling what is mounted.
async fn rebase_undo(app: &mut context::RasterAppFixture, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) {
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let undo = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "framework".into(), app_id: create_raster_app().id }, command_id: "undo".into() };
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &undo, None, None, &meta, identity, app.1.cx(), raster_mounted_owner_policy().close).await.expect("undo admission");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("undo commit");
}

/// 🧪️ One photo import with `edit` landing while it is still preparing: the layers once settled and after one undo.
async fn import_around(edit: &str, cancel: bool) -> (usize, usize) {
    use semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority;
    use semio_plugin::PluginApp;
    use semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer;
    let mut identity: EntityIdentityAuthority<'static> = rebase_identity();
    let mut app = context::app().await;
    context::dispatch(&mut app, RasterCommand::AddLayer(AddLayer { kind: "pixel".into() })).await;
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let close = raster_mounted_owner_policy().close;
    let (operation, generation) = rebase_admit(&mut app, "local", &mut identity, 64).await;
    rebase_drive(&mut app, "local", &mut identity, 2).await;
    assert!(app.has_pending_typed_operations(), "the edit must land while the import is preparing");
    let before = app.0.stores.store.content_revision_now();
    match edit {
        "add" => rebase_edit(&mut app, &mut identity, RasterCommand::AddLayer(AddLayer { kind: "pixel".into() })).await,
        "stroke" => {
            let snapshot = app.snapshot().expect("the live document");
            let layer_id = semio_s_artifact_raster_raster_model::layer_node_id(&snapshot.layers[0]).to_owned();
            semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
            rebase_edit(&mut app, &mut identity, RasterCommand::PaintStroke(semio_s_artifact_raster_raster_editor::commands::paint_stroke::PaintStroke { ps: None, layer_id, tool: "brush".into(), xs: vec![8.5, 16.5], ys: vec![8.5, 16.5], phase: None, reason: None, press: None })).await;
        }
        _ => {
            let undo = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "framework".into(), app_id: create_raster_app().id }, command_id: "undo".into() };
            let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &undo, None, None, &meta, &mut identity, app.1.cx(), close).await.expect("undo admission");
            semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("undo commit");
        }
    }
    if edit != "undo" {
        rebase_drive(&mut app, "local", &mut identity, 2).await;
        assert!(app.has_pending_typed_operations(), "the import is still preparing");
    }
    assert!(app.0.stores.store.content_revision_now() == before, "an ordinary command waits and an undo takes back nothing older");
    if cancel {
        let args = semio_framework_value::DslValue::Object(vec![("operationId".into(), semio_framework_value::DslValue::String(format!("{operation:016x}"))), ("generation".into(), semio_framework_value::DslValue::String(format!("{generation:016x}")))]);
        semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "cancelTypedOperation", Some(args), &meta, &mut identity, app.1.cx(), close).await.expect("exact import cancellation");
    }
    rebase_drive(&mut app, "local", &mut identity, 100_000).await;
    assert!(!app.has_pending_typed_operations(), "the import retires");
    let snapshot = app.snapshot().expect("the settled document");
    let photo_on_top = matches!(snapshot.layers.last(), Some(RasterLayerNode::Pixel { image_key: Some(_), .. }));
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
    assert_eq!(photo_on_top, !cancel && edit == "stroke", "a queued layer lands on the photo and an undone import leaves none");
    let settled = rebase_layers(&app);
    context::history(&mut app, "undo").await;
    (settled, rebase_layers(&app))
}

/// ➕️ A layer added during an import waits for it, then lands on the photo as its own undo step.
#[semio_framework_async_macros::async_test]
async fn a_layer_added_during_an_import_lands_on_the_photo() {
    assert_eq!(import_around("add", false).await, (3, 2));
}

/// 🖌️ A brush stroke during an import waits for it and is applied afterwards: undoing once takes back the stroke, not the photo.
#[semio_framework_async_macros::async_test]
async fn a_stroke_during_an_import_waits_and_keeps_the_photo() {
    assert_eq!(import_around("stroke", false).await, (2, 2));
}

/// ↩️ An undo during an import cancels the import and nothing older; the next undo works as usual.
#[semio_framework_async_macros::async_test]
async fn an_undo_during_an_import_cancels_only_the_import() {
    assert_eq!(import_around("undo", false).await, (1, 0));
}

/// 🛑️ Cancelling the import publishes no photo and lets the queued edit run.
#[semio_framework_async_macros::async_test]
async fn a_cancelled_import_releases_the_queued_edit() {
    assert_eq!(import_around("add", true).await.0, 2);
}

/// 🖌️ Stroke, then import, then undo: the import is gone and the stroke stays; the second undo takes the stroke back.
#[semio_framework_async_macros::async_test]
async fn undo_cancels_the_running_import_before_it_touches_the_stroke() {
    use semio_plugin::PluginApp;
    let mut identity = rebase_identity();
    let mut app = context::app().await;
    context::dispatch(&mut app, RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer { kind: "pixel".into() })).await;
    let snapshot = app.snapshot().expect("the live document");
    let layer_id = semio_s_artifact_raster_raster_model::layer_node_id(&snapshot.layers[0]).to_owned();
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
    context::dispatch(&mut app, rebase_stroke(layer_id)).await;
    let stroked = app.0.stores.store.content_revision_now();
    rebase_admit(&mut app, "local", &mut identity, 64).await;
    rebase_drive(&mut app, "local", &mut identity, 2).await;
    rebase_undo(&mut app, &mut identity).await;
    rebase_drive(&mut app, "local", &mut identity, 100_000).await;
    assert!(!app.has_pending_typed_operations(), "the cancelled import retires");
    assert_eq!(rebase_layers(&app), 1, "no photo arrives");
    assert!(app.0.stores.store.content_revision_now() == stroked, "the stroke is still there");
    context::history(&mut app, "undo").await;
    assert_eq!(rebase_layers(&app), 1);
    assert!(app.0.stores.store.content_revision_now() != stroked, "the second undo takes the stroke back");
}

/// 🛟️ A stroke made while an import runs is applied even when the import is cancelled.
#[semio_framework_async_macros::async_test]
async fn a_stroke_waiting_behind_a_cancelled_import_is_applied() {
    use semio_plugin::PluginApp;
    let mut identity = rebase_identity();
    let mut app = context::app().await;
    context::dispatch(&mut app, RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer { kind: "pixel".into() })).await;
    let snapshot = app.snapshot().expect("the live document");
    let layer_id = semio_s_artifact_raster_raster_model::layer_node_id(&snapshot.layers[0]).to_owned();
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
    rebase_admit(&mut app, "local", &mut identity, 64).await;
    rebase_drive(&mut app, "local", &mut identity, 2).await;
    let before = app.0.stores.store.content_revision_now();
    rebase_edit(&mut app, &mut identity, rebase_stroke(layer_id)).await;
    rebase_undo(&mut app, &mut identity).await;
    rebase_drive(&mut app, "local", &mut identity, 100_000).await;
    assert!(!app.has_pending_typed_operations(), "both retire");
    assert_eq!(rebase_layers(&app), 1, "no photo arrives");
    assert!(app.0.stores.store.content_revision_now() != before, "the waiting stroke is applied");
}

/// 👯️ Two imports at once both arrive: the one that finishes second lands on the first.
#[semio_framework_async_macros::async_test]
async fn two_imports_at_once_both_arrive() {
    use semio_plugin::PluginApp;
    let mut identity = rebase_identity();
    let mut app = context::app().await;
    rebase_admit(&mut app, "local", &mut identity, 96).await;
    rebase_admit(&mut app, "local", &mut identity, 32).await;
    rebase_drive(&mut app, "local", &mut identity, 200_000).await;
    assert!(!app.has_pending_typed_operations(), "both imports retire");
    assert_eq!(rebase_layers(&app), 2);
    context::history(&mut app, "undo").await;
    assert_eq!(rebase_layers(&app), 1, "each import is its own undo step");
}

/// 🤝️ A second client's edit arrives during an import: both clients end with the edit and the photo.
#[semio_framework_async_macros::async_test]
async fn a_collaborator_edit_during_an_import_keeps_both_on_both_clients() {
    use semio_plugin::PluginApp;
    let fixture = collab_fixture();
    let files = collab_base(&fixture).await;
    let (mut a, mut b) = (collab_client("author-a", &files).await, collab_client("author-b", &files).await);
    collab_join(&mut a, &mut b, "mem://raster-collab-import").await;
    let layers = rebase_layers(&a);
    let mut identity = rebase_identity();
    rebase_admit(&mut a, "author-a", &mut identity, 64).await;
    rebase_drive(&mut a, "author-a", &mut identity, 2).await;
    collab_act(&mut b, "author-b", RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer { kind: "pixel".into() })).await;
    assert!(a.has_pending_typed_operations(), "the collaborator's edit arrives while the import prepares");
    collab_fold(&mut a).await;
    rebase_drive(&mut a, "author-a", &mut identity, 100_000).await;
    assert!(!a.has_pending_typed_operations(), "the import retires");
    collab_settle(&mut a, &mut b).await;
    assert_eq!((rebase_layers(&a), rebase_layers(&b)), (layers + 2, layers + 2));
    let (document_a, document_b) = (a.snapshot().expect("snapshot a"), b.snapshot().expect("snapshot b"));
    assert_eq!(document_a, document_b, "both clients hold the identical document");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document_a);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document_b);
    a.detach_backbone().await.expect("a releases its backbone");
    b.detach_backbone().await.expect("b releases its backbone");
}

/// 🗄️ Two 3000² photos at once pass admission against the empty document, but only one fits the image budget at publication.
#[semio_framework_async_macros::async_test]
async fn a_second_large_photo_is_refused_and_the_document_still_saves() {
    use semio_plugin::PluginApp;
    let _turns = semio_plugin::artifact_app_laws::arm_host_worker_turns();
    let mut identity = rebase_identity();
    let mut app = context::app().await;
    rebase_admit(&mut app, "local", &mut identity, 3000).await;
    rebase_admit(&mut app, "local", &mut identity, 3000).await;
    rebase_drive(&mut app, "local", &mut identity, 2_000_000).await;
    assert!(!app.has_pending_typed_operations(), "both imports retire");
    assert_eq!(rebase_layers(&app), 1, "the first photo is there and the second is refused");
    store::os_store::text_format::print_document_pack(app.0.stores.store.envelope()).await.expect("the document can be saved");
}

/// 📄️ An undo during a raster JSON import cancels it like any import: nothing older is undone and nothing of the other document arrives; its ids and expected values are never rebased.
#[semio_framework_async_macros::async_test]
async fn a_json_import_stays_strict_when_the_document_moves() {
    use semio_plugin::PluginApp;
    use semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer;
    let mut identity = rebase_identity();
    let mut app = context::app().await;
    for _ in 0..8 {
        context::dispatch(&mut app, RasterCommand::AddLayer(AddLayer { kind: "pixel".into() })).await;
    }
    let source = app.snapshot().expect("the source document");
    let json = semio_s_artifact_raster_raster_io_formats::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(&source).expect("raster json export");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(source);
    let payload = format!("data:application/json;base64,{}", semio_framework_io_base64::base64_standard_encode(&json));
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: "importPngFile".into() };
    for chunk in semio_framework::kernel::import_payload_chunks(&payload) {
        let args = semio_framework::kernel::import_chunk_arguments("example.json", &chunk, None);
        semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args), None, &meta, &mut identity, app.1.cx(), raster_mounted_owner_policy().close).await.expect("staged JSON command dispatch");
    }
    rebase_drive(&mut app, "local", &mut identity, 2).await;
    assert!(app.has_pending_typed_operations(), "the import is admitted");
    let undo = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "framework".into(), app_id: create_raster_app().id }, command_id: "undo".into() };
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &undo, None, None, &meta, &mut identity, app.1.cx(), raster_mounted_owner_policy().close).await.expect("undo admission");
    semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("undo commit");
    rebase_drive(&mut app, "local", &mut identity, 100_000).await;
    assert!(!app.has_pending_typed_operations(), "the outdated import retires");
    assert_eq!(rebase_layers(&app), 8, "no layer is undone and none of the cancelled document arrives");
}

/// 📚️ A JSON import adds to the document, so its images are judged together with the ones already there.
#[semio_framework_async_macros::async_test]
async fn a_json_import_is_refused_when_its_images_do_not_fit_beside_the_current_ones() {
    use semio_plugin::PluginApp;
    let _turns = semio_plugin::artifact_app_laws::arm_host_worker_turns();
    let mut identity = rebase_identity();
    let mut source_app = context::app().await;
    rebase_admit(&mut source_app, "local", &mut identity, 1500).await;
    rebase_drive(&mut source_app, "local", &mut identity, 2_000_000).await;
    let source = source_app.snapshot().expect("the source document");
    let json = semio_s_artifact_raster_raster_io_formats::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(&source).expect("raster json export");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(source);
    let mut app = context::app().await;
    for _ in 0..3 {
        rebase_admit(&mut app, "local", &mut identity, 2000).await;
        rebase_drive(&mut app, "local", &mut identity, 2_000_000).await;
    }
    assert_eq!(rebase_layers(&app), 3, "three photos fit");
    let payload = format!("data:application/json;base64,{}", semio_framework_io_base64::base64_standard_encode(&json));
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: "importPngFile".into() };
    for chunk in semio_framework::kernel::import_payload_chunks(&payload) {
        let args = semio_framework::kernel::import_chunk_arguments("example.json", &chunk, None);
        semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args), None, &meta, &mut identity, app.1.cx(), raster_mounted_owner_policy().close).await.expect("staged JSON command dispatch");
    }
    rebase_drive(&mut app, "local", &mut identity, 2_000_000).await;
    assert!(!app.has_pending_typed_operations(), "the import retires");
    assert_eq!(rebase_layers(&app), 3, "nothing of the refused document arrives");
}

/// 🛑️ An import of 256 and of 1600 pixels cancelled at its turns, publication included, leaves a session that imports again and
/// then edits the imported layer. Past 64 turns the cancel point advances by a sixty-fourth, so a long import stays testable.
#[semio_framework_async_macros::async_test]
async fn an_import_cancelled_at_every_turn_leaves_a_session_that_imports_and_edits() {
    use semio_plugin::PluginApp;
    for side in [256_u32, 1600] {
        let mut identity = rebase_identity();
        let mut app = context::app().await;
        let meta = semio_plugin::artifact_app_laws::meta("local");
        let close = raster_mounted_owner_policy().close;
        let before = rebase_layers(&app);
        let mut turns = 0;
        loop {
            let (operation, generation) = rebase_admit(&mut app, "local", &mut identity, side).await;
            rebase_drive(&mut app, "local", &mut identity, turns).await;
            if !app.has_pending_typed_operations() {
                break;
            }
            let args = semio_framework_value::DslValue::Object(vec![("operationId".into(), semio_framework_value::DslValue::String(format!("{operation:016x}"))), ("generation".into(), semio_framework_value::DslValue::String(format!("{generation:016x}")))]);
            semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "cancelTypedOperation", Some(args), &meta, &mut identity, app.1.cx(), close).await.unwrap_or_else(|error| panic!("{side} px, cancel after {turns} turns: {error:?}"));
            rebase_drive(&mut app, "local", &mut identity, 100_000).await;
            assert!(!app.has_pending_typed_operations(), "{side} px, cancelled after {turns} turns, still open: {}", app.0.typed_operation_diagnostic());
            assert!(rebase_layers(&app) <= before + 1, "{side} px, cancelled after {turns} turns");
            if rebase_layers(&app) > before {
                break;
            }
            turns += 1 + turns / 64;
        }
        assert_eq!(rebase_layers(&app), before + 1, "{side} px: an import succeeds after {turns} cancelled ones");
        let snapshot = app.snapshot().expect("the imported document");
        let layer_id = semio_s_artifact_raster_raster_model::layer_node_id(snapshot.layers.last().expect("the imported layer")).to_owned();
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
        rebase_edit(&mut app, &mut identity, rebase_stroke(layer_id.clone())).await;
        rebase_drive(&mut app, "local", &mut identity, 100_000).await;
        let patch = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: "patchLayers".into() };
        let args = semio_framework_value::DslValue::Object(vec![("field".into(), semio_framework_value::DslValue::String("opacity".into())), ("value".into(), semio_framework_value::DslValue::String("0.5".into())), ("layerIds".into(), semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::String(layer_id)]))]);
        semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &patch, Some(args), None, &meta, &mut identity, app.1.cx(), close).await.unwrap_or_else(|error| panic!("{side} px, patching the imported layer: {error:?}"));
        rebase_drive(&mut app, "local", &mut identity, 100_000).await;
        rebase_undo(&mut app, &mut identity).await;
        assert_eq!(rebase_layers(&app), before + 1, "{side} px: the edit after the cancelled imports is one undo step");
    }
}

/// 🗂️ A document holds many layers: the stack is bounded by its own allocation, not by the page of one field.
#[semio_framework_async_macros::async_test]
async fn forty_layers_are_added_one_by_one() {
    use semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer;
    let mut app = context::app().await;
    let before = rebase_layers(&app);
    for _ in 0..40 {
        context::dispatch(&mut app, RasterCommand::AddLayer(AddLayer { kind: "pixel".into() })).await;
    }
    assert_eq!(rebase_layers(&app), before + 40);
}

/// 🎛️ Adjustment layers own parameter pages, which the document bound has to hold for many of them.
#[semio_framework_async_macros::async_test]
async fn twenty_adjustment_layers_are_added_one_by_one() {
    use semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer;
    let mut app = context::app().await;
    let before = rebase_layers(&app);
    for _ in 0..20 {
        context::dispatch(&mut app, RasterCommand::AddLayer(AddLayer { kind: "brightnessContrast".into() })).await;
    }
    assert_eq!(rebase_layers(&app), before + 20);
}

/// 🏷️ A layer of `kind` with a name of 255 characters.
fn reopen_layer(kind: &str, index: usize) -> RasterLayerNode {
    let mut layer = semio_s_artifact_raster_raster_model::create_layer_of_kind(kind).expect("a layer kind");
    match &mut layer {
        RasterLayerNode::Pixel { id, name, .. } | RasterLayerNode::Group { id, name, .. } | RasterLayerNode::Adjustment { id, name, .. } => {
            *id = format!("reopen-{kind}-{index}");
            *name = format!("{index:n>255}");
        }
    }
    layer
}

/// 📄️ The raster JSON of a document of `layers`, as its export writes it.
fn reopen_json(layers: Vec<RasterLayerNode>) -> Vec<u8> {
    let mut source = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    source.layers = layers;
    let json = semio_s_artifact_raster_raster_io_formats::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(&source).expect("raster json export");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(source);
    json
}

/// 📥️ Sends `json` through the file import as the browser does.
async fn reopen_import(app: &mut context::RasterAppFixture, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, json: &[u8]) {
    let payload = format!("data:application/json;base64,{}", semio_framework_io_base64::base64_standard_encode(json));
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: "importPngFile".into() };
    for chunk in semio_framework::kernel::import_payload_chunks(&payload) {
        let args = semio_framework::kernel::import_chunk_arguments("example.json", &chunk, None);
        semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args), None, &meta, identity, app.1.cx(), raster_mounted_owner_policy().close).await.expect("staged JSON command dispatch");
    }
}

/// 💾️ Five hundred layers, forty of them adjustments, ten groups deep and with names of 255 characters, are saved, everything
/// is dropped, and the reopened document is the saved one.
#[semio_framework_async_macros::async_test]
async fn a_large_document_is_saved_and_reopens_as_itself() {
    use semio_plugin::PluginApp;
    let _turns = semio_plugin::artifact_app_laws::arm_host_worker_turns();
    let mut identity = rebase_identity();
    let mut nest = reopen_layer("pixel", 0);
    for depth in 1..=10 {
        let mut group = reopen_layer("group", depth);
        if let RasterLayerNode::Group { children, .. } = &mut group {
            children.push(nest);
        }
        nest = group;
    }
    let mut layers = vec![nest];
    layers.extend((0..40).map(|index| reopen_layer("brightnessContrast", index)));
    layers.extend((1..450).map(|index| reopen_layer("pixel", index)));
    let json = reopen_json(layers);
    let mut app = context::app().await;
    reopen_import(&mut app, &mut identity, &json).await;
    rebase_drive(&mut app, "local", &mut identity, 2_000_000).await;
    assert!(!app.has_pending_typed_operations(), "the import retires");
    let saved = app.snapshot().expect("the saved document");
    assert_eq!(saved.layers.len(), 490);
    let files = store::os_store::text_format::print_document_pack(app.0.stores.store.envelope()).await.expect("save");
    drop(app);
    let mut reopened = context::app().await;
    semio_plugin::artifact_app_laws::load_document(&mut reopened.0, &files, &mut identity, reopened.1.cx()).await.expect("reopen");
    let read = reopened.snapshot().expect("the reopened document");
    assert!(read == saved, "the reopened document is the saved one");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(saved);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(read);
}

/// 🚧️ A stack past its bound is refused before it enters the document: what is saved stays as it was.
#[semio_framework_async_macros::async_test]
async fn a_stack_past_its_bound_is_refused_and_the_saved_document_stays() {
    use semio_plugin::PluginApp;
    let _turns = semio_plugin::artifact_app_laws::arm_host_worker_turns();
    let mut identity = rebase_identity();
    let mut group = reopen_layer("group", 0);
    if let RasterLayerNode::Group { children, .. } = &mut group {
        children.extend((0..3000).map(|index| reopen_layer("pixel", index)));
    }
    let json = reopen_json(vec![group]);
    let mut app = context::app().await;
    let before = store::os_store::text_format::print_document_pack(app.0.stores.store.envelope()).await.expect("save");
    reopen_import(&mut app, &mut identity, &json).await;
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let refused = semio_plugin::artifact_app_laws::advance_registered_typed_operation_within(&mut app.0, meta.instance_id, raster_mounted_owner_policy(), &mut identity, app.1.cx(), 2_000_000).await;
    let _ = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, raster_mounted_owner_policy(), &mut identity, app.1.cx()).await;
    assert!(refused.map_or(true, |(receipt, _, _)| receipt.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Fault)), "the refusal reaches the person");
    assert_eq!(rebase_layers(&app), 0);
    let after = store::os_store::text_format::print_document_pack(app.0.stores.store.envelope()).await.expect("save");
    assert_eq!((after.pack, after.spr), (before.pack, before.spr), "the saved state is untouched");
}

/// ✍️ Dispatches `command_id` with `args` and settles it; false when it was refused.
async fn full_edit(app: &mut context::RasterAppFixture, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, command_id: &str, args: Vec<(&str, String)>) -> bool {
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: String::new(), app_id: create_raster_app().id }, command_id: command_id.into() };
    let args = semio_framework_value::DslValue::Object(args.into_iter().map(|(key, value)| (key.to_string(), semio_framework_value::DslValue::String(value))).collect());
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, Some(args), None, &meta, identity, app.1.cx(), raster_mounted_owner_policy().close).await.is_ok();
    admitted && semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, raster_mounted_owner_policy(), identity, app.1.cx()).await.is_ok()
}

/// 🧯️ A document at its archive limit warns before it is full, refuses the next ordinary edit without touching what is saved,
/// still deletes, undoes and saves, and reopens as what was saved last.
#[semio_framework_async_macros::async_test]
async fn a_full_document_refuses_edits_and_still_deletes_undoes_saves_and_reopens() {
    use semio_plugin::PluginApp;
    use semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer;
    let mut identity = rebase_identity();
    let mut app = context::app().await;
    context::dispatch(&mut app, RasterCommand::AddLayer(AddLayer { kind: "pixel".into() })).await;
    let snapshot = app.snapshot().expect("the live document");
    let layer_id = semio_s_artifact_raster_raster_model::layer_node_id(&snapshot.layers[0]).to_owned();
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
    semio_os_kernel::limit_document_archive_extent(semio_os_kernel::document_archive_extent() + 64_000);
    let mut accepted = 0;
    let refused = loop {
        let name = format!("{accepted:n>3000}");
        let before = app.0.stores.store.content_revision_now();
        if !full_edit(&mut app, &mut identity, "patchLayer", vec![("layerId", layer_id.clone()), ("field", "name".into()), ("value", name)]).await {
            break app.0.stores.store.content_revision_now() == before;
        }
        accepted += 1;
        assert!(accepted < 100, "the limit refuses an edit");
    };
    assert!(refused, "the refused edit left the document as it was");
    assert!(accepted > 2 && semio_os_kernel::document_archive_full_percent() >= 80, "the person is warned before the refusal: {accepted} edits");
    assert!(full_edit(&mut app, &mut identity, "deleteLayer", vec![("layerId", layer_id)]).await, "a full document still deletes");
    context::history(&mut app, "undo").await;
    let saved = app.snapshot().expect("the saved document");
    let files = store::os_store::text_format::print_document_pack(app.0.stores.store.envelope()).await.expect("a full document still saves");
    semio_os_kernel::limit_document_archive_extent(semio_os_kernel::DOCUMENT_ARCHIVE_MAXIMUM_BYTES);
    drop(app);
    let mut reopened = context::app().await;
    semio_plugin::artifact_app_laws::load_document(&mut reopened.0, &files, &mut identity, reopened.1.cx()).await.expect("reopen");
    let read = reopened.snapshot().expect("the reopened document");
    assert!(read == saved, "the reopened document is the last saved one");
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(saved);
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(read);
}

/// 🏁️ An input whose turns are overtaken by the import's publication, at every one of its turn boundaries: the input is
/// taken, the photo lands once and the session goes on.
#[semio_framework_async_macros::async_test]
async fn an_input_overtaken_by_an_import_at_every_turn_is_taken() {
    use semio_plugin::PluginApp;
    let meta = semio_plugin::artifact_app_laws::meta("local");
    let close = raster_mounted_owner_policy().close;
    for at in 0.. {
        let mut identity = semio_plugin::artifact_app_laws::bare_identity();
        let mut app = context::app().await;
        let before = rebase_layers(&app);
        rebase_admit(&mut app, "local", &mut identity, 64).await;
        let args = semio_framework_value::DslValue::Object(vec![("toolId".into(), semio_framework_value::DslValue::String("transformMove".into()))]);
        let (_, overtaken) = semio_plugin::artifact_app_laws::dispatch_fixture_action_overtaken(&mut app.0, "setActiveTool", Some(args), &meta, &mut identity, app.1.cx(), close, raster_mounted_owner_policy(), at)
            .await
            .unwrap_or_else(|error| panic!("tool selection overtaken at turn {at}: {error:?}"));
        rebase_drive(&mut app, "local", &mut identity, 100_000).await;
        assert!(!app.has_pending_typed_operations(), "overtaken at turn {at}: {}", app.0.typed_operation_diagnostic());
        assert_eq!(rebase_layers(&app), before + 1, "overtaken at turn {at}");
        rebase_edit(&mut app, &mut identity, RasterCommand::AddLayer(semio_s_artifact_raster_raster_editor::commands::add_layer::AddLayer { kind: "pixel".into() })).await;
        rebase_drive(&mut app, "local", &mut identity, 100_000).await;
        assert_eq!(rebase_layers(&app), before + 2, "overtaken at turn {at}: the session goes on");
        if !overtaken {
            assert!(at > 0, "no boundary was walked");
            break;
        }
    }
}

/// 🕳️ A stroke given before its layer was deleted is never applied to anything else, however far it had come when the
/// deletion published: the document is the one the deletion alone leaves.
#[semio_framework_async_macros::async_test]
async fn a_stroke_overtaken_by_the_deletion_of_its_layer_edits_nothing_else() {
    use semio_plugin::PluginApp;
    use semio_s_artifact_raster_raster_editor::commands::{add_layer::AddLayer, delete_layer::DeleteLayer};
    let mut expected = None;
    for turns in 0.. {
        let mut identity = rebase_identity();
        let mut app = context::app().await;
        context::dispatch(&mut app, RasterCommand::AddLayer(AddLayer { kind: "pixel".into() })).await;
        let snapshot = app.snapshot().expect("the document with the new layer");
        let layer_id = semio_s_artifact_raster_raster_model::layer_node_id(snapshot.layers.last().expect("the added layer")).to_owned();
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
        rebase_edit(&mut app, &mut identity, rebase_stroke(layer_id.clone())).await;
        rebase_drive(&mut app, "local", &mut identity, turns).await;
        let stroke_was_mounted = app.has_pending_typed_operations();
        rebase_edit(&mut app, &mut identity, RasterCommand::DeleteLayer(DeleteLayer { layer_id })).await;
        rebase_drive(&mut app, "local", &mut identity, 100_000).await;
        assert!(!app.has_pending_typed_operations(), "deleted after {turns} turns: {}", app.0.typed_operation_diagnostic());
        let snapshot = app.snapshot().expect("the document after the deletion");
        let left = format!("{:?}", snapshot.layers);
        semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
        assert_eq!(&left, expected.get_or_insert_with(|| left.clone()), "deleted after {turns} turns");
        if !stroke_was_mounted {
            break;
        }
    }
}
