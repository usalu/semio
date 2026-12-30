//! 🚪️ The host answers `setActiveExample`'s `Effect::LoadDocument` through the archive door with an empty roster; the load must settle `Ready` within bounded rounds.

use super::unit_tests::context::drawing_app;
use semio_s_artifact_draw_drawing_editor::DrawingCommand;
use semio_s_artifact_draw_drawing_editor_commands::{add_layer, edit_selection, set_active_example};
use semio_s_artifact_draw_drawing_editor_tool::canvas_pointer_move;
use semio_plugin::{artifact_app_laws as artifact_laws, MountedOwnerPolicyV1, PluginApp};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

/// 🔁️ Drives one command to its published `LoadOperationDocument` effect.
async fn published_load(app: &mut super::unit_tests::context::DrawingAppFixture, command: DrawingCommand, instance: u32) -> (Vec<u8>, Vec<u8>) {
    let meta = semio_plugin::ActionMeta { instance_id: instance, ..artifact_laws::meta("fixture") };
    let policy = MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut identity = artifact_laws::fixture_identity();
    artifact_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, policy, &mut identity, app.1.cx()).await.expect("example dispatch");
    let settled = artifact_laws::settle_registered_typed_operation(&mut app.0, instance, policy, &mut identity, app.1.cx()).await.expect("example settlement");
    let mut loads = settled.effects.into_iter().filter_map(|effect| match effect {
        semio_plugin::kernel::Effect::LoadOperationDocument { pack, spr, origin } => {
            let operation = origin.operation.parse::<u64>().expect("load operation identity");
            assert!(settled.completion_operations.contains(&operation), "load belongs to a completed operation");
            Some((pack, spr))
        }
        _ => None,
    });
    let loaded = loads.next().expect("load");
    assert!(loads.next().is_none(), "one load");
    loaded
}

async fn settle_archive(app: &mut super::unit_tests::context::DrawingAppFixture, operation: u64, parent_pack: Vec<u8>, parent_spr: Vec<u8>) -> (protocol::DocumentArchiveLoadStatus, usize) {
    artifact_laws::admit_document_archive_load(&mut app.0, operation, protocol::DocumentArchivePack { parent_pack, parent_spr, members: Vec::new() }, app.1.cx()).expect("archive admission");
    let mut status = None;
    let grant = app.1.cx().retained_grant();
    let mut identity = artifact_laws::fixture_identity();
    let mut rounds = 0;
    let mut last = u64::MAX;
    for _ in 0..20_000 {
        rounds += 1;
        artifact_laws::fixture_renew_turn(app.1.cx(), artifact_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("archive fixture turn");
        let polled = PluginApp::poll_document_archive_load(&mut app.0, operation, &mut identity, app.1.cx()).await.expect("archive status");
        if polled.completed != last { eprintln!("{rounds} {}", polled.completed); last = polled.completed; }
        if rounds % 500 == 0 { eprintln!("[TRACE] round={rounds} completed={} total={} {}", polled.completed, polled.total, PluginApp::typed_operation_diagnostic(&app.0)); }
        if matches!(polled.state, protocol::DocumentArchiveLoadState::Ready | protocol::DocumentArchiveLoadState::Cancelled | protocol::DocumentArchiveLoadState::Fault) {
            status = Some(polled);
            break;
        }
        let _ = PluginApp::maintenance_step(&mut app.0, app.1.cx(), MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).expect("archive maintenance step");
        std::thread::yield_now();
    }
    let status = status.expect("archive load reaches a terminal state");
    PluginApp::acknowledge_document_archive_load(&mut app.0, operation).expect("archive acknowledgement");
    eprintln!("rounds {rounds}");
    (status, rounds)
}

#[semio_framework_async_macros::async_test]
async fn demo_example_load_settles_through_the_host_document_archive_door() {
    let mut app = drawing_app().await;
    app.bind_instance_id(7).await;
    let (pack, spr) = published_load(&mut app, DrawingCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "demo".into() }), 7).await;
    let (status, _) = settle_archive(&mut app, 91, pack, spr).await;
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "{}", String::from_utf8_lossy(&status.fault));
    let snapshot = app.snapshot().expect("loaded snapshot");
    assert_eq!(snapshot.id, "semio", "demo replaced boot");
    assert!(!snapshot.layers.is_empty(), "layers");
    let loaded = app.document_pack().await.expect("live document pack");
    let initial = <DrawingSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&loaded.pack).expect("initial pack decodes");
    assert_eq!(initial, snapshot, "initial snapshot");
    let authored = semio_s_artifact_draw_drawing_model::io::text::snapshot::parse_dsl(semio_s_artifact_draw_drawing_examples::demo::PRIMARY_TEXT).expect("parse authored Demo");
    assert_eq!(initial, authored, "authored emblem");
    artifact_laws::close_registered_fixture_app(&mut app.0, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("archive close");
    assert!(app.close_terminal_is_empty());
}

/// 🚦️ Law: a document load admitted while typed operations are live, one of them unstepped and one possibly owing an acknowledgement that never arrives, reaches `Ready` within bounded turns, ends both operations, refuses a writing command admitted beside it as `document.loading`, refuses even a view command once the document is being replaced and leaves the next command working.
#[semio_framework_async_macros::async_test]
async fn a_load_admitted_beside_live_typed_operations_ends_them_and_reaches_ready() {
    let policy = MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let meta = artifact_laws::meta("local");
    let add = || DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() });
    let hover = || DrawingCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { world_x: None, world_y: None, world_samples: Vec::new(), pressure: None, pressures: Vec::new(), ctrl: false, meta: false, space: false, shift: false, alt: false, x: 320.0, y: 420.0, width: 1000.0, height: 800.0, samples: Vec::new() });
    for units in [0usize, 1, 4, 16, 64, 256] {
        let mut app = drawing_app().await;
        let mut identity = artifact_laws::fixture_identity();
        let persisted = app.document_pack().await.expect("document archive");
        let layers = app.snapshot_ref().layers.len();
        artifact_laws::dispatch_original_fixture_command(&mut app.0, &add(), &meta, policy, &mut identity, app.1.cx()).await.expect("first command");
        let grant = app.1.cx().retained_grant();
        for _ in 0..units {
            artifact_laws::fixture_renew_turn(app.1.cx(), artifact_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("one settling turn");
            app.0.advance_typed_operation_publication(&mut identity, app.1.cx()).await.expect("one settling publication unit");
            app.0.maintenance_step(app.1.cx(), policy.maintenance).expect("one settling maintenance turn");
        }
        artifact_laws::dispatch_original_fixture_command(&mut app.0, &hover(), &meta, policy, &mut identity, app.1.cx()).await.expect("second command");
        println!("[TRACE] units={units} before the load: {}", PluginApp::typed_operation_diagnostic(&app.0));
        artifact_laws::admit_document_archive_load(&mut app.0, 94, protocol::DocumentArchivePack { parent_pack: persisted.pack, parent_spr: persisted.spr, members: Vec::new() }, app.1.cx()).expect("archive admission");
        let refused = artifact_laws::dispatch_original_fixture_command(&mut app.0, &add(), &meta, policy, &mut identity, app.1.cx()).await;
        let refusal = format!("{:?}", refused.err().unwrap_or_else(|| panic!("units {units}: a command admitted beside the replacement was taken in instead of refused")));
        assert!(refusal.contains("document.loading"), "units {units}: {refusal}");
        let mut status = None;
        let mut replaced = None;
        let mut faults = String::new();
        for _ in 0..20_000 {
            artifact_laws::fixture_renew_turn(app.1.cx(), artifact_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("archive fixture turn");
            let polled = PluginApp::poll_document_archive_load(&mut app.0, 94, &mut identity, app.1.cx()).await.expect("archive status");
            if matches!(polled.state, protocol::DocumentArchiveLoadState::Ready | protocol::DocumentArchiveLoadState::Cancelled | protocol::DocumentArchiveLoadState::Fault) {
                status = Some(polled);
                break;
            }
            if replaced.is_none() {
                if let Err(fault) = artifact_laws::dispatch_original_fixture_command(&mut app.0, &hover(), &meta, policy, &mut identity, app.1.cx()).await {
                    replaced = Some(format!("{fault:?}"));
                }
            }
            app.0.advance_typed_operation_publication(&mut identity, app.1.cx()).await.expect("publication unit beside the load");
            app.0.maintenance_step(app.1.cx(), policy.maintenance).expect("maintenance turn beside the load");
            while let Some(mut page) = artifact_laws::take_fixture_result_page(&mut app.0, meta.instance_id, policy.preparation, app.1.cx()).expect("presented page") {
                if page.lane == semio_plugin::app::TypedOperationResultLane::Fault {
                    faults.push_str(&String::from_utf8_lossy(page.bytes()));
                }
                artifact_laws::close_fixture_result_page(&mut page, policy.close, app.1.cx()).expect("page close");
            }
        }
        let status = status.unwrap_or_else(|| panic!("units {units}: the load stands still: {}", PluginApp::typed_operation_diagnostic(&app.0)));
        assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "units {units}: {}", String::from_utf8_lossy(&status.fault));
        assert!(units != 0 || faults.contains("document.replaced"), "units {units}: the writing command the load ended was not refused: {faults}");
        let replaced = replaced.unwrap_or_else(|| panic!("units {units}: a view command was taken in throughout the replacement"));
        assert!(replaced.contains("the document is being replaced"), "units {units}: {replaced}");
        PluginApp::acknowledge_document_archive_load(&mut app.0, 94).expect("archive acknowledgement");
        artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await.unwrap_or_else(|failure| panic!("units {units}: a command of the displaced document never ended: {failure:?} {}", PluginApp::typed_operation_diagnostic(&app.0)));
        artifact_laws::dispatch_original_fixture_command(&mut app.0, &add(), &meta, policy, &mut identity, app.1.cx()).await.expect("command after the load");
        artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await.expect("settlement after the load");
        assert_eq!(app.snapshot_ref().layers.len(), layers + 1, "units {units}: the loaded document takes the next command");
        artifact_laws::close_registered_fixture_app(&mut app.0, policy, app.1.cx()).expect("close");
        assert!(app.close_terminal_is_empty());
    }
}

/// ⏱️ Loads one saved pair and answers its status, the rounds it took and the longest single call, naming every call above a quarter second.
async fn timed_load(app: &mut super::unit_tests::context::DrawingAppFixture, operation: u64, parent_pack: Vec<u8>, parent_spr: Vec<u8>) -> (protocol::DocumentArchiveLoadState, usize, std::time::Duration) {
    artifact_laws::admit_document_archive_load(&mut app.0, operation, protocol::DocumentArchivePack { parent_pack, parent_spr, members: Vec::new() }, app.1.cx()).expect("archive admission");
    let (grant, mut identity, mut longest) = (app.1.cx().retained_grant(), artifact_laws::fixture_identity(), std::time::Duration::ZERO);
    for round in 1..=200_000 {
        artifact_laws::fixture_renew_turn(app.1.cx(), artifact_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("archive fixture turn");
        let started = std::time::Instant::now();
        let polled = PluginApp::poll_document_archive_load(&mut app.0, operation, &mut identity, app.1.cx()).await.expect("archive status");
        if matches!(polled.state, protocol::DocumentArchiveLoadState::Ready | protocol::DocumentArchiveLoadState::Cancelled | protocol::DocumentArchiveLoadState::Fault) {
            PluginApp::acknowledge_document_archive_load(&mut app.0, operation).expect("archive acknowledgement");
            return (polled.state, round, longest);
        }
        let _ = PluginApp::maintenance_step(&mut app.0, app.1.cx(), MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).expect("archive maintenance step");
        let took = started.elapsed();
        if took > std::time::Duration::from_millis(250) { eprintln!("[TRACE] round {round} took {took:?} completed={} total={} fuel_left={}", polled.completed, polled.total, app.1.cx().fuel_remaining()); }
        longest = longest.max(took);
    }
    panic!("archive load never ended");
}

/// 🕰️ Law: the saved pairs of a drawing before and after its check-in, kept byte for byte as a program wrote them, both open in bounded calls, take an edit, save and open again.
#[semio_framework_async_macros::async_test]
async fn golden_drawings_with_and_without_a_check_in_open_edit_and_open_again() {
    let policy = MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let meta = artifact_laws::meta("local");
    let goldens: [(&str, &[u8], &[u8]); 3] = [
        ("never-opened-in-the-browser", include_bytes!("🧫️fixtures/never-opened.pack"), include_bytes!("🧫️fixtures/never-opened.spr")),
        ("before-check-in", include_bytes!("🧫️fixtures/before-check-in.pack"), include_bytes!("🧫️fixtures/before-check-in.spr")),
        ("after-check-in", include_bytes!("🧫️fixtures/after-check-in.pack"), include_bytes!("🧫️fixtures/after-check-in.spr")),
    ];
    for (name, pack, spr) in goldens {
        let mut app = drawing_app().await;
        let (state, rounds, longest) = timed_load(&mut app, 98, pack.to_vec(), spr.to_vec()).await;
        eprintln!("[TRACE] {name}: {state:?} after {rounds} rounds, longest call {longest:?}");
        assert_eq!(state, protocol::DocumentArchiveLoadState::Ready, "{name}");
        assert!(longest < std::time::Duration::from_secs(2), "{name}: one call took {longest:?}");
        let layers = app.snapshot_ref().layers.len();
        assert!(layers > 0, "{name}: the drawing came back");
        let mut identity = artifact_laws::fixture_identity();
        artifact_laws::dispatch_original_fixture_command(&mut app.0, &DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() }), &meta, policy, &mut identity, app.1.cx()).await.expect("edit");
        artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await.expect("edit settlement");
        let saved = app.document_pack().await.expect("saved pair");
        artifact_laws::close_registered_fixture_app(&mut app.0, policy, app.1.cx()).expect("close");
        let mut reopened = drawing_app().await;
        let (state, _, longest) = timed_load(&mut reopened, 99, saved.pack, saved.spr).await;
        assert_eq!(state, protocol::DocumentArchiveLoadState::Ready, "{name}: saved again");
        assert!(longest < std::time::Duration::from_secs(2), "{name}: one call took {longest:?}");
        assert_eq!(reopened.snapshot_ref().layers.len(), layers + 1, "{name}");
        artifact_laws::close_registered_fixture_app(&mut reopened.0, policy, reopened.1.cx()).expect("close reopened");
    }
}

/// 📈️ Law: a check-in over ever more edits loads in rounds proportional to them, and a check-in at every place saves and opens.
#[semio_framework_async_macros::async_test]
async fn a_check_in_loads_in_rounds_proportional_to_its_edits() {
    let policy = MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let meta = artifact_laws::meta("local");
    let mut measured = Vec::new();
    for (name, before, after) in [("empty", 0usize, 0usize), ("one", 1, 0), ("middle", 10, 10), ("20", 20, 0), ("200", 200, 0), ("2000", 2000, 0)] {
        let mut app = drawing_app().await;
        let mut identity = artifact_laws::fixture_identity();
        let mut layer = None;
        for edit in 0..before + after {
            if edit == before && before > 0 {
                let admitted = artifact_laws::dispatch_fixture_action(&mut app.0, "commitCheckpoint", None, &meta, &mut identity, app.1.cx(), policy.close).await.expect("check-in");
                artifact_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("check-in admission");
                artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await.expect("check-in settlement");
            }
            let command = match &layer {
                None => DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() }),
                Some(id) => DrawingCommand::ToggleLayerVisible(semio_s_artifact_draw_drawing_editor_commands::toggle_layer_visible::ToggleLayerVisible { ids: vec![String::clone(id)] }),
            };
            artifact_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, policy, &mut identity, app.1.cx()).await.expect("edit");
            artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await.expect("edit settlement");
            if layer.is_none() { layer = app.snapshot_ref().layers.iter().next().map(|node| semio_s_artifact_draw_drawing_model::layer_base(node).id.to_string_owner()); }
        }
        if after == 0 && before > 0 {
            let admitted = artifact_laws::dispatch_fixture_action(&mut app.0, "commitCheckpoint", None, &meta, &mut identity, app.1.cx(), policy.close).await.expect("check-in");
            artifact_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("check-in admission");
            artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await.expect("check-in settlement");
        }
        let layers = app.snapshot_ref().layers.len();
        let saved = app.document_pack().await.expect("saved pair");
        artifact_laws::close_registered_fixture_app(&mut app.0, policy, app.1.cx()).expect("close");
        let mut reopened = drawing_app().await;
        let started = std::time::Instant::now();
        let (state, rounds, longest) = timed_load(&mut reopened, 100, saved.pack, saved.spr).await;
        eprintln!("[TRACE] check-in {name}: {state:?} rounds={rounds} total={:?} longest={longest:?}", started.elapsed());
        assert_eq!(state, protocol::DocumentArchiveLoadState::Ready, "{name}");
        assert!(longest < std::time::Duration::from_secs(2), "{name}: one call took {longest:?}");
        assert_eq!(reopened.snapshot_ref().layers.len(), layers, "{name}");
        measured.push((before + after, rounds));
        artifact_laws::close_registered_fixture_app(&mut reopened.0, policy, reopened.1.cx()).expect("close reopened");
    }
    let per_edit = |edits: usize| measured.iter().find(|row| row.0 == edits).map(|row| row.1 as f64 / edits as f64).expect("measured size");
    assert!(per_edit(2000) <= per_edit(200) * 2.0, "rounds per edit grow with the history: {measured:?}");
}

/// ⛽️ Law: the drawing that stood still in the browser opens when every turn is lent the browser's fuel and a megabyte of release, in a bounded number of turns and no call over two seconds.
#[semio_framework_async_macros::async_test]
async fn a_drawing_opens_with_fuel_browser() {
    opens_with_fuel(1 << 40).await;
}

#[semio_framework_async_macros::async_test]
async fn a_drawing_opens_with_fuel_two_to_the_32() {
    opens_with_fuel(1 << 32).await;
}

#[semio_framework_async_macros::async_test]
async fn a_drawing_opens_with_fuel_harness() {
    opens_with_fuel(2_000_000).await;
}

/// ⛽️ Loads the drawing that stood still with `fuel` and a megabyte of release lent to every turn.
async fn opens_with_fuel(fuel: u64) {
    let mut app = drawing_app().await;
    artifact_laws::admit_document_archive_load(&mut app.0, 101, protocol::DocumentArchivePack { parent_pack: include_bytes!("🧫️fixtures/never-opened.pack").to_vec(), parent_spr: include_bytes!("🧫️fixtures/never-opened.spr").to_vec(), members: Vec::new() }, app.1.cx()).expect("archive admission");
    artifact_laws::OriginalFixtureCaller::run_clock();
    let grant = MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance;
    let mut identity = artifact_laws::fixture_identity();
    for turn in 1..=4_096 {
        artifact_laws::fixture_renew_turn(app.1.cx(), fuel, grant).expect("archive fixture turn");
        let started = std::time::Instant::now();
        let polled = PluginApp::poll_document_archive_load(&mut app.0, 101, &mut identity, app.1.cx()).await.expect("archive status");
        assert!(polled.state != protocol::DocumentArchiveLoadState::Fault, "turn {turn}: {}", String::from_utf8_lossy(&polled.fault));
        if polled.state == protocol::DocumentArchiveLoadState::Ready {
            eprintln!("[TRACE] opened after {turn} turns");
            PluginApp::acknowledge_document_archive_load(&mut app.0, 101).expect("archive acknowledgement");
            artifact_laws::close_registered_fixture_app(&mut app.0, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("close");
            return;
        }
        app.0.maintenance_step(app.1.cx(), MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).expect("archive maintenance step");
        let took = started.elapsed();
        assert!(took < std::time::Duration::from_secs(2), "turn {turn} took {took:?} completed={} total={}", polled.completed, polled.total);
    }
    panic!("the load never became ready");
}

/// 🚯️ Law: a write still queued when a load is admitted never reaches the loaded document and is refused as `document.replaced`.
#[semio_framework_async_macros::async_test]
async fn a_write_queued_before_a_load_never_reaches_the_new_document() {
    let policy = MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let meta = artifact_laws::meta("local");
    let mut app = drawing_app().await;
    let mut identity = artifact_laws::fixture_identity();
    let persisted = app.document_pack().await.expect("document archive");
    let layers = app.snapshot_ref().layers.len();
    artifact_laws::dispatch_original_fixture_command(&mut app.0, &DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() }), &meta, policy, &mut identity, app.1.cx()).await.expect("write");
    let grant = app.1.cx().retained_grant();
    artifact_laws::admit_document_archive_load(&mut app.0, 96, protocol::DocumentArchivePack { parent_pack: persisted.pack, parent_spr: persisted.spr, members: Vec::new() }, app.1.cx()).expect("archive admission");
    let (mut faults, mut ready) = (String::new(), false);
    for _ in 0..20_000 {
        artifact_laws::fixture_renew_turn(app.1.cx(), artifact_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("archive fixture turn");
        let polled = PluginApp::poll_document_archive_load(&mut app.0, 96, &mut identity, app.1.cx()).await.expect("archive status");
        ready |= polled.state == protocol::DocumentArchiveLoadState::Ready;
        while let Some(mut page) = artifact_laws::take_fixture_result_page(&mut app.0, meta.instance_id, policy.preparation, app.1.cx()).expect("presented page") {
            if page.lane == semio_plugin::app::TypedOperationResultLane::Fault { faults.push_str(&String::from_utf8_lossy(page.bytes())); }
            artifact_laws::close_fixture_result_page(&mut page, policy.close, app.1.cx()).expect("page close");
        }
        if ready && faults.contains("document.replaced") { break; }
        app.0.advance_typed_operation_publication(&mut identity, app.1.cx()).await.expect("publication unit beside the load");
        app.0.maintenance_step(app.1.cx(), policy.maintenance).expect("maintenance turn beside the load");
    }
    assert!(ready, "the load stands still: {}", PluginApp::typed_operation_diagnostic(&app.0));
    PluginApp::acknowledge_document_archive_load(&mut app.0, 96).expect("archive acknowledgement");
    artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await.expect("the queued write ends");
    assert_eq!(app.snapshot_ref().layers.len(), layers, "the queued write reached the loaded document");
    assert!(faults.contains("document.replaced"), "the queued write was not refused: {faults}");
    artifact_laws::close_registered_fixture_app(&mut app.0, policy, app.1.cx()).expect("close");
}

/// 🗣️ Law: a write the load ends before it committed, whether its job still runs or its publication already started, answers with a `document.replaced` fault page and a completion witness; a committed write is replaced with its document and refused nothing, since keeping it is the host's duty.
#[semio_framework_async_macros::async_test]
async fn a_load_refuses_uncommitted_writes_and_replaces_committed_ones() {
    let policy = MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let meta = artifact_laws::meta("local");
    for (stage, committed) in [(" Worker ", false), (" Publishing ", false), ("committed", true)] {
        let mut app = drawing_app().await;
        let mut identity = artifact_laws::fixture_identity();
        let persisted = app.document_pack().await.expect("document archive");
        let layers = app.snapshot_ref().layers.len();
        artifact_laws::dispatch_original_fixture_command(&mut app.0, &DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() }), &meta, policy, &mut identity, app.1.cx()).await.expect("write");
        let grant = app.1.cx().retained_grant();
        for _ in 0..4_096 {
            if if committed { app.snapshot_ref().layers.len() > layers } else { PluginApp::typed_operation_diagnostic(&app.0).contains(stage) } { break; }
            artifact_laws::fixture_renew_turn(app.1.cx(), artifact_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("one settling turn");
            app.0.advance_typed_operation_publication(&mut identity, app.1.cx()).await.expect("one settling publication unit");
            app.0.maintenance_step(app.1.cx(), policy.maintenance).expect("one settling maintenance turn");
        }
        assert!(committed || PluginApp::typed_operation_diagnostic(&app.0).contains(stage), "{stage}: the write never stood there: {}", PluginApp::typed_operation_diagnostic(&app.0));
        assert_eq!(app.snapshot_ref().layers.len(), layers + usize::from(committed), "{stage}: what the write committed before the load");
        artifact_laws::admit_document_archive_load(&mut app.0, 95, protocol::DocumentArchivePack { parent_pack: persisted.pack, parent_spr: persisted.spr, members: Vec::new() }, app.1.cx()).expect("archive admission");
        let (mut faults, mut completions, mut ready) = (String::new(), 0, false);
        for _ in 0..20_000 {
            artifact_laws::fixture_renew_turn(app.1.cx(), artifact_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("archive fixture turn");
            let polled = PluginApp::poll_document_archive_load(&mut app.0, 95, &mut identity, app.1.cx()).await.expect("archive status");
            ready |= polled.state == protocol::DocumentArchiveLoadState::Ready;
            while let Some(mut page) = artifact_laws::take_fixture_result_page(&mut app.0, meta.instance_id, policy.preparation, app.1.cx()).expect("presented page") {
                if page.lane == semio_plugin::app::TypedOperationResultLane::Fault { faults.push_str(&String::from_utf8_lossy(page.bytes())); }
                artifact_laws::close_fixture_result_page(&mut page, policy.close, app.1.cx()).expect("page close");
            }
            while PluginApp::take_typed_operation_completion(&mut app.0).await.expect("completion").is_some() { completions += 1; }
            if ready && completions > 0 { break; }
            app.0.advance_typed_operation_publication(&mut identity, app.1.cx()).await.expect("publication unit beside the load");
            app.0.maintenance_step(app.1.cx(), policy.maintenance).expect("maintenance turn beside the load");
        }
        assert!(ready, "{stage}: the load stands still: {}", PluginApp::typed_operation_diagnostic(&app.0));
        assert_eq!(faults.contains("document.replaced"), !committed, "{stage}: only an uncommitted write is refused: {faults}");
        assert_eq!(completions, 1, "{stage}: one completion for the ended write");
        assert_eq!(app.snapshot().expect("loaded snapshot").layers.len(), layers, "{stage}: the loaded document replaces what stood there");
        PluginApp::acknowledge_document_archive_load(&mut app.0, 95).expect("archive acknowledgement");
        artifact_laws::close_registered_fixture_app(&mut app.0, policy, app.1.cx()).expect("close");
        assert!(app.close_terminal_is_empty());
    }
}

/// 🧾️ Reopens the genesis Pack with a nonempty SPR.
#[semio_framework_async_macros::async_test]
async fn document_archive_replays_the_edited_drawing_on_reopen() {
    let mut app = drawing_app().await;
    let policy = MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let meta = artifact_laws::meta("local");
    let mut identity = artifact_laws::fixture_identity();
    let initial = app.document_pack().await.expect("initial document archive");
    let initial_layers = app.snapshot_ref().layers.len();
    let command = DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() });
    artifact_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, policy, &mut identity, app.1.cx()).await.expect("rectangle dispatch");
    artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await.expect("rectangle settlement");
    let edited = app.snapshot().expect("edited Drawing snapshot");
    assert_eq!(edited.layers.len(), initial_layers + 1);
    let persisted = app.document_pack().await.expect("edited document archive");
    assert_eq!(persisted.pack, initial.pack);
    assert_ne!(persisted.spr, initial.spr);
    artifact_laws::close_registered_fixture_app(&mut app.0, policy, app.1.cx()).expect("close edited Drawing");
    drop(app);

    let mut reopened = drawing_app().await;
    let (status, _) = settle_archive(&mut reopened, 92, persisted.pack, persisted.spr).await;
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "{}", String::from_utf8_lossy(&status.fault));
    assert_eq!(reopened.snapshot_ref(), &edited);
    artifact_laws::close_registered_fixture_app(&mut reopened.0, policy, reopened.1.cx()).expect("close reopened Drawing");
    assert!(reopened.close_terminal_is_empty());
}

/// ✍️ One command, settled.
async fn done(app: &mut super::unit_tests::context::DrawingAppFixture, command: DrawingCommand) {
    let (meta, policy, mut identity) = (artifact_laws::meta("local"), MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, artifact_laws::fixture_identity());
    artifact_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, policy, &mut identity, app.1.cx()).await.expect("command");
    artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await.expect("settlement");
}

/// 🔁️ Saves, closes and opens the drawing again: it must reach `Ready` and hold what was saved.
async fn saved_and_opened_again(mut app: super::unit_tests::context::DrawingAppFixture, label: &str) -> super::unit_tests::context::DrawingAppFixture {
    let held = app.snapshot().expect("snapshot");
    let saved = app.document_pack().await.expect("saved pair");
    artifact_laws::close_registered_fixture_app(&mut app.0, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("close");
    let mut reopened = drawing_app().await;
    let (status, _) = settle_archive(&mut reopened, 110, saved.pack, saved.spr).await;
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "{label}: {}", String::from_utf8_lossy(&status.fault));
    assert_eq!(reopened.snapshot_ref(), &held, "{label}");
    reopened
}

/// 🧩️ A drawing whose one group holds `count` rectangles; a moved and hidden group makes ungrouping write three operations a child.
async fn grouped(count: usize, moved_and_hidden: bool) -> (super::unit_tests::context::DrawingAppFixture, String) {
    let mut app = drawing_app().await;
    done(&mut app, DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() })).await;
    let mut genesis = app.snapshot().expect("one rectangle");
    let rectangle = genesis.layers.iter().last().expect("the rectangle").clone();
    let identity = semio_s_artifact_draw_drawing_model::layer_base(&rectangle).id.to_string_owner();
    done(&mut app, DrawingCommand::EditSelection(edit_selection::EditSelection { operation: "group".into(), ids: vec![identity], value: String::new() })).await;
    let mut group = app.snapshot().expect("one group").layers.iter().last().expect("the group").clone();
    let id = semio_s_artifact_draw_drawing_model::layer_base(&group).id.to_string_owner();
    let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Group(body) = &mut group else { panic!("a group") };
    body.children = (0..count).map(|at| {
        let mut child = rectangle.clone();
        let semio_s_artifact_draw_drawing_model::DrawingLayerNode::Shape(shape) = &mut child else { panic!("a rectangle") };
        shape.base.id = format!("r{at}").as_str().into();
        child
    }).collect();
    if moved_and_hidden {
        body.base.transform.x += 10.0;
        body.base.visible = false;
    }
    genesis.layers = [group].into_iter().collect();
    let pack = <DrawingSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&genesis);
    let blank = drawing_app().await.document_pack().await.expect("blank pair");
    let (status, _) = settle_archive(&mut app, 111, pack, blank.spr).await;
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "genesis of {count}: {}", String::from_utf8_lossy(&status.fault));
    (app, id)
}

/// 🧷️ Law: one edit of 128, 129, 1 000 and the most operations the layer cap allows is written, saved, opened to `Ready` and equal, takes one
/// more edit and opens again; deleting every layer it left and undoing that do too.
#[semio_framework_async_macros::async_test]
async fn a_drawing_with_one_edit_of_many_operations_opens_again() {
    for (children, moved_and_hidden) in [(127, false), (128, false), (999, false), (1023, true)] {
        let operations = if moved_and_hidden { 3 * children + 1 } else { children + 1 };
        let (mut app, group) = grouped(children, moved_and_hidden).await;
        done(&mut app, DrawingCommand::EditSelection(edit_selection::EditSelection { operation: "ungroup".into(), ids: vec![group], value: String::new() })).await;
        assert_eq!(app.snapshot_ref().layers.len(), children, "{operations} operations");
        let mut app = saved_and_opened_again(app, &format!("ungroup, {operations} operations")).await;
        done(&mut app, DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() })).await;
        let mut app = saved_and_opened_again(app, &format!("one more edit after {operations}")).await;
        if !moved_and_hidden {
            let ids = app.snapshot_ref().layers.iter().map(|node| semio_s_artifact_draw_drawing_model::layer_base(node).id.to_string_owner()).collect();
            done(&mut app, DrawingCommand::EditSelection(edit_selection::EditSelection { operation: "delete".into(), ids, value: String::new() })).await;
            assert!(app.snapshot_ref().layers.is_empty(), "{operations} operations");
            let mut app = saved_and_opened_again(app, &format!("delete all after {operations}")).await;
            let (meta, mut identity) = (artifact_laws::meta("local"), artifact_laws::fixture_identity());
            let admitted = artifact_laws::dispatch_fixture_action(&mut app.0, "undo", None, &meta, &mut identity, app.1.cx(), MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("undo");
            artifact_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("undo admission");
            artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut identity, app.1.cx()).await.expect("undo settlement");
            assert_eq!(app.snapshot_ref().layers.len(), children + 1);
            let mut app = saved_and_opened_again(app, &format!("undo of the delete after {operations}")).await;
            artifact_laws::close_registered_fixture_app(&mut app.0, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("close");
        } else {
            artifact_laws::close_registered_fixture_app(&mut app.0, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("close");
        }
    }
}

/// 🖼️ One noise or flat picture as a PNG or JPEG file.
fn picture(width: u32, height: u32, jpeg: bool, noise: bool) -> Vec<u8> {
    let pixels: Vec<u8> = (0..width * height * 4).map(|at| if at % 4 == 3 { 255 } else if noise { (at.wrapping_add(1).wrapping_mul(2_654_435_761) >> 13) as u8 } else { 128 }).collect();
    let mut file = Vec::new();
    if jpeg {
        let mut encoder = semio_framework_pixels::jpeg_encoding::JpegRowEncoder::new(width, height, 90, [255; 3]).expect("jpeg extent");
        while !encoder.done() {
            file.reserve(semio_framework_pixels::jpeg_encoding::JpegRowEncoder::MAXIMUM_APPEND_BYTES);
            encoder.encode(&pixels, 0, &mut file).expect("jpeg units");
        }
    } else {
        let mut encoder = png::Encoder::new(&mut file, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        encoder.write_header().expect("png header").write_image_data(&pixels).expect("png pixels");
    }
    file
}

/// 🖼️ Law: every picture from one pixel to 4 000 × 3 000, PNG and JPEG, noise and flat, is imported, saved, opened and equal; a file above the
/// picture limit changes nothing and the drawing takes the next edit.
#[semio_framework_async_macros::async_test]
async fn pictures_of_every_size_are_imported_saved_and_opened_again() {
    let limit = 26_214_400;
    let mut failed = Vec::new();
    for (width, height) in [(1u32, 1u32), (7, 3), (82, 82), (90, 90), (116, 116), (130, 130), (200, 200), (640, 480), (1_600, 1_200), (4_000, 3_000)] {
        for (jpeg, noise) in [(false, false), (false, true), (true, false), (true, true)] {
            let file = picture(width, height, jpeg, noise);
            let label = format!("{width} × {height} {} {}, {} bytes", if jpeg { "JPEG" } else { "PNG" }, if noise { "noise" } else { "flat" }, file.len());
            eprintln!("[TRACE] {label}");
            let mime = if jpeg { "image/jpeg" } else { "image/png" };
            let payload = format!("data:{mime};base64,{}", base64_codec::base64_standard_encode(&file));
            let command = DrawingCommand::ImportImage(semio_s_artifact_draw_drawing_editor_commands::import_image::ImportImage { payload: payload.into(), name: Some("Noise".into()), parent_id: None, insert_index: None, x: None, y: None, replace_id: None });
            let mut app = drawing_app().await;
            let (meta, policy, mut identity) = (artifact_laws::meta("local"), MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, artifact_laws::fixture_identity());
            if artifact_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, policy, &mut identity, app.1.cx()).await.is_ok() {
                let _ = artifact_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, policy, &mut identity, app.1.cx()).await;
            }
            let imported = app.snapshot_ref().assets.values().next().is_some_and(|asset| asset.bytes() == &file[..]);
            if file.len() > limit {
                assert!(app.snapshot_ref().assets.is_empty(), "{label}: above the limit");
                done(&mut app, DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() })).await;
                artifact_laws::close_registered_fixture_app(&mut app.0, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("close");
                continue;
            }
            if !imported {
                failed.push(format!("{label}: not imported"));
                artifact_laws::close_registered_fixture_app(&mut app.0, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("close");
                continue;
            }
            let held = app.snapshot().expect("snapshot");
            let saved = app.document_pack().await.expect("saved pair");
            artifact_laws::close_registered_fixture_app(&mut app.0, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("close");
            let mut reopened = drawing_app().await;
            let (status, rounds) = settle_archive(&mut reopened, 130, saved.pack, saved.spr).await;
            if status.state != protocol::DocumentArchiveLoadState::Ready || reopened.snapshot_ref() != &held {
                failed.push(format!("{label}: {:?} after {rounds} rounds, {}", status.state, String::from_utf8_lossy(&status.fault)));
            }
            artifact_laws::close_registered_fixture_app(&mut reopened.0, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, reopened.1.cx()).expect("close reopened");
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 🗿️ Law: the archive of 1 000 layers a browser saved and could not open again opens, takes an edit and opens once more.
#[semio_framework_async_macros::async_test]
async fn the_saved_drawing_of_a_thousand_layers_opens() {
    let pair = semio_os_kernel::decode_document_archive_bytes(include_bytes!("🧫️fixtures/layers-1000.archive")).await.expect("the archive decodes");
    let mut app = drawing_app().await;
    let (status, _) = settle_archive(&mut app, 112, pair.parent_pack, pair.parent_spr).await;
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "{}", String::from_utf8_lossy(&status.fault));
    done(&mut app, DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() })).await;
    let mut app = saved_and_opened_again(app, "the saved thousand").await;
    artifact_laws::close_registered_fixture_app(&mut app.0, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("close");
}

/// 🪆️ Measurement and law: a rectangle grouped 32, 63, 64, 65 and 100 times, saved and opened; every depth the program lets a person make
/// opens again.
#[semio_framework_async_macros::async_test]
async fn a_drawing_of_nested_groups_opens_again() {
    let mut failed = Vec::new();
    for depth in [8usize, 16, 32, 63, 64, 65, 100] {
        let mut app = drawing_app().await;
        done(&mut app, DrawingCommand::AddLayer(add_layer::AddLayer { kind: "shape:rect".into() })).await;
        for level in 0..depth {
            let top = app.snapshot_ref().layers.iter().last().expect("the top layer");
            let ids = vec![semio_s_artifact_draw_drawing_model::layer_base(top).id.to_string_owner()];
            eprintln!("[TRACE] depth {depth}: grouping level {}", level + 1);
            done(&mut app, DrawingCommand::EditSelection(edit_selection::EditSelection { operation: "group".into(), ids, value: String::new() })).await;
        }
        let saved = app.document_pack().await.expect("saved pair");
        artifact_laws::close_registered_fixture_app(&mut app.0, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("close");
        let mut reopened = drawing_app().await;
        let (status, _) = settle_archive(&mut reopened, 113, saved.pack, saved.spr).await;
        eprintln!("[TRACE] depth {depth}: {:?} {}", status.state, String::from_utf8_lossy(&status.fault));
        if status.state != protocol::DocumentArchiveLoadState::Ready { failed.push(depth); }
        artifact_laws::close_registered_fixture_app(&mut reopened.0, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, reopened.1.cx()).expect("close reopened");
    }
    assert!(failed.is_empty(), "saved drawings that do not open: group depths {failed:?}");
}

/// 🔂️ The browser's boot-then-pick sequence: Demo replaces the boot store, then Blank replaces Demo while Demo's displaced store may still retire.
#[semio_framework_async_macros::async_test]
async fn demo_then_blank_example_load_settles_two_consecutive_replacements() {
    let mut app = drawing_app().await;
    app.bind_instance_id(7).await;
    let (pack, spr) = published_load(&mut app, DrawingCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "demo".into() }), 7).await;
    let (status, _) = settle_archive(&mut app, 91, pack, spr).await;
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "{}", String::from_utf8_lossy(&status.fault));
    assert_eq!(app.snapshot().expect("demo snapshot").id, "semio");
    let (pack, spr) = published_load(&mut app, DrawingCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "blank".into() }), 7).await;
    let (status, _) = settle_archive(&mut app, 93, pack, spr).await;
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "{}", String::from_utf8_lossy(&status.fault));
    let snapshot = app.snapshot().expect("blank snapshot");
    assert_eq!(snapshot.id, "blank", "blank replaced demo");
    assert!(snapshot.layers.is_empty(), "blank has no layers");
    artifact_laws::close_registered_fixture_app(&mut app.0, MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("archive close");
    assert!(app.close_terminal_is_empty());
}
