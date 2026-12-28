/// 🪫️ The Demo document loads into a live runtime the way a host drives it, with the retained items of every live cleanup
/// pass running out after each possible count and the turn's time running out at a step boundary. No clock and no chance
/// decide where: the count of the pass and the number of the turn do.
#[semio_framework_async_macros::async_test]
async fn demo_load_survives_a_grant_that_runs_out_at_any_step() {
    let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../🔬️unit/🪫️load-grant-sweep/🧫️fixtures/🔣️.json")).unwrap();
    let files = demo_archive_files().await;
    let whole = load_demo(&files, None, None).await;
    for items in fixture["items"].as_array().unwrap() {
        let items = items.as_u64().unwrap() as usize;
        assert_eq!(load_demo(&files, Some(items), None).await, whole, "{items} retained items per cleanup pass");
    }
}

/// 🌐️ The same load under the per-turn grants a browser host issues to Raster, which are far below the native fixture's:
/// a load that waits for stock no turn brings stands still here and not above.
#[semio_framework_async_macros::async_test]
async fn demo_load_finishes_under_the_hosts_turn_grants() {
    let policy = semio_s_artifact_raster_raster_editor::raster_mounted_owner_policy();
    let files = demo_archive_files().await;
    let whole = load_demo(&files, None, None).await;
    for grant in [policy.maintenance, policy.preparation] {
        assert_eq!(load_demo(&files, None, Some(grant)).await, whole, "{grant:?}");
    }
}

/// ⏳️ The turns a load may take without moving its counts before the law calls it a standstill; the guest's own ceiling of
/// status polls ends a silent load earlier.
const STANDSTILL_TURNS: usize = 256;

async fn demo_archive_files() -> semio_os_kernel::os_store::serialization::ArtifactPackFiles {
    let mut app = context::app().await;
    let command = RasterCommand::SetActiveExample(semio_s_artifact_raster_raster_editor::commands::set_active_example::SetActiveExample { example_id: semio_s_artifact_raster_raster_examples::art_raster_demo::ID.into() });
    let result = context::dispatch(&mut app, command).await;
    result.requested_effects.into_iter().find_map(|effect| match effect {
        semio_framework::kernel::Effect::LoadDocument { pack, spr } | semio_framework::kernel::Effect::LoadOperationDocument { pack, spr, .. } => Some(semio_os_kernel::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() }),
        _ => None,
    }).expect("the Demo publishes its document load")
}

/// 🛬️ One whole load and what it shows: the archive's counts and the rendered composite. `items` bounds the retained items
/// of each turn's live cleanup pass; the poll that follows is funded, as the host's next plain poll is.
async fn load_demo(files: &semio_os_kernel::os_store::serialization::ArtifactPackFiles, items: Option<usize>, host: Option<semio_framework_value::RetainedCloneGrant>) -> (bool, String) {
    use semio_os_kernel::os_spr::channel::DocumentArchiveLoadState;
    use semio_plugin::artifact_app_laws::{self, fixture_renew_turn, plugin_admit_document_load, plugin_poll_document_load, OriginalFixtureCaller, OriginalFixtureScope};
    use semio_plugin::plugin_runtime::{plugin_destroy_app, plugin_step_close_cleanup, plugin_step_live_cleanup, PluginRuntime, RuntimeAppCell, LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN};
    use semio_plugin::{AppInstance, EditorApp, PluginApp};
    use semio_s_artifact_raster_raster_editor::{raster_mounted_owner_policy, RasterPlayApp};

    let policy = raster_mounted_owner_policy();
    let mut scope = OriginalFixtureScope::admit();
    let mut app = artifact_app_laws::new_app_with_registry::<EditorApp<RasterPlayApp>>(context::raster_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(1).await;
    let runtime = PluginRuntime::new(policy).expect("runtime");
    let cell = std::sync::Arc::new(RuntimeAppCell::new(AppInstance { id: 1, app, surface_contexts: Default::default() }, policy));
    runtime.instances.borrow_mut().insert_admitted(1, cell.clone());
    let cx = scope.cx();
    plugin_admit_document_load(&runtime, 1, files, &mut artifact_app_laws::fixture_identity(), cx).await.expect("admit the Demo archive");
    let (grant, _) = cx.original_turn_ceiling();
    let _host = host.map(artifact_app_laws::arm_host_turn_grant);
    let mut finished = None;
    let (mut counts, mut unmoved) = ((0, 0), 0);
    for turn in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(cx, OriginalFixtureCaller::turn_fuel(), grant).expect("renew the cleanup turn");
        let narrowed = semio_framework_value::RetainedCloneGrant { maximum_items: items.map_or(grant.maximum_items, |items| items), ..cx.retained_grant() };
        let spent_after = items.map(|items| turn % (items + 2));
        cx.with_retained_loan(narrowed, |cx| {
            for pass in 0..LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN {
                if spent_after == Some(pass) {
                    cx.consume_fuel(cx.fuel_remaining());
                }
                if !plugin_step_live_cleanup(&runtime, cx)? {
                    break;
                }
            }
            Ok(())
        })
        .unwrap_or_else(|failure| panic!("turn {turn}, {items:?} items: live cleanup failed: {failure:?}"));
        let status = plugin_poll_document_load(&runtime, 1, &mut artifact_app_laws::fixture_identity(), cx).await.unwrap_or_else(|failure| panic!("turn {turn}, {items:?} items: poll failed: {failure:?}"));
        match status.state {
            DocumentArchiveLoadState::Ready => {
                finished = Some((status.completed, status.total));
                break;
            }
            DocumentArchiveLoadState::Running => {}
            state => panic!("turn {turn}, {items:?} items, host {host:?}: the load ended {state:?} at {}/{}: {}", status.completed, status.total, String::from_utf8_lossy(&status.fault)),
        }
        unmoved = if (status.completed, status.total) == counts { unmoved + 1 } else { 0 };
        counts = (status.completed, status.total);
        if unmoved > STANDSTILL_TURNS {
            let instance = cell.host_instance().expect("the loading instance");
            panic!("turn {turn}, {items:?} items, host {host:?}: the load stands at {counts:?}: {}", artifact_app_laws::fixture_document_load_diagnostic(&instance.app, cx));
        }
    }
    let (completed, total) = finished.unwrap_or_else(|| panic!("{items:?} items: the Demo load never finished"));
    let body = semio_s_artifact_raster_raster_editor::modes::edit::windows::composite::RASTER_PLAY_BODY_COMPOSITE;
    let shown = {
        let mut instance = cell.host_instance().expect("the loaded instance");
        instance.app.acknowledge_document_archive_load(artifact_app_laws::LAW_DOCUMENT_LOAD_OPERATION).expect("acknowledge the Demo archive");
        artifact_app_laws::render_registered_fixture_app(&mut instance.app, body, &context::raster_view_state(), cx).await.expect("render the loaded Demo")
    };
    drop(cell);
    plugin_destroy_app(&runtime, 1).await.expect("discard the instance");
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        if runtime.close_quarantine.borrow().get(1).is_none() {
            break;
        }
        fixture_renew_turn(cx, OriginalFixtureCaller::turn_fuel(), grant).expect("renew the close turn");
        plugin_step_close_cleanup(&runtime, cx).expect("close the instance");
    }
    (completed == total, shown)
}

/// 🪟️ A host reopens a document through the paged receiver, which the load above never enters: the Demo must come back
/// that way too, under the fixture's grants and under the grants a browser host issues to Raster.
#[semio_framework_async_macros::async_test]
async fn demo_document_reopens_through_the_paged_receiver() {
    use semio_plugin::artifact_app_laws::{self, OriginalFixtureScope};
    use semio_plugin::{EditorApp, PluginApp};
    use semio_s_artifact_raster_raster_editor::{raster_mounted_owner_policy, RasterPlayApp};

    let policy = raster_mounted_owner_policy();
    let files = demo_archive_files().await;
    for host in [None, Some(policy.maintenance), Some(policy.preparation)] {
        let mut scope = OriginalFixtureScope::admit();
        let mut app = artifact_app_laws::new_app_with_registry::<EditorApp<RasterPlayApp>>(context::raster_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut artifact_app_laws::fixture_identity()).await;
        app.bind_instance_id(1).await;
        {
            let _host = host.map(artifact_app_laws::arm_host_turn_grant);
            artifact_app_laws::load_document(&mut app, &files, &mut artifact_app_laws::fixture_identity(), scope.cx()).await.expect("open the Demo");
            let saved = semio_plugin::PluginApp::document_pack(&app).await.expect("the document as its folder stores it");
            artifact_app_laws::load_paged_document(&mut app, &saved, &mut artifact_app_laws::fixture_identity(), scope.cx()).await.unwrap_or_else(|failure| panic!("host {host:?}: the paged Demo load failed: {failure:?}"));
        }
        artifact_app_laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("close the reopened Demo");
    }
}

/// 🪫️ The browser's path under the same starvation: the Demo arrives page by page, large, small and late, is received by
/// the paged receiver, and every cleanup turn runs out of retained items and of fuel at a step boundary.
#[semio_framework_async_macros::async_test]
async fn demo_paged_load_survives_late_pages_and_a_grant_that_runs_out() {
    let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../🔬️unit/🪫️load-grant-sweep/🧫️fixtures/🔣️.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_u64().unwrap() as usize;
    let files = demo_archive_files().await;
    let whole = load_demo_paged(&files, Some((4096, 1)), None).await;
    for pages in fixture["pages"].as_array().unwrap() {
        assert_eq!(load_demo_paged(&files, Some((number(&pages["bytes"]), number(&pages["every"]))), None).await, whole, "{pages}");
    }
    for items in fixture["pagedItems"].as_array().unwrap() {
        assert_eq!(load_demo_paged(&files, Some((4096, 1)), Some(number(items))).await, whole, "{items} retained items per cleanup turn");
    }
}

/// 🌐️ The browser's own door under the same starvation: one `LoadDocumentArchive` command in wire pages, decoded as the
/// reactor decodes it, admitted by whichever archive owner the decode built, polled while the body is painted between polls.
#[semio_framework_async_macros::async_test]
async fn demo_load_command_survives_a_grant_that_runs_out_between_paints() {
    let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../🔬️unit/🪫️load-grant-sweep/🧫️fixtures/🔣️.json")).unwrap();
    let files = demo_archive_files().await;
    println!("Demo archive: pack {} bytes, SPR {} bytes", files.pack.len(), files.spr.len());
    let whole = load_demo_paged(&files, None, None).await;
    for items in fixture["pagedItems"].as_array().unwrap() {
        assert_eq!(load_demo_paged(&files, None, Some(items.as_u64().unwrap() as usize)).await, whole, "{items} retained items per cleanup turn");
    }
}

/// 🪪️ The id the Demo's archive is written under; a folder is opened with the id its archive was saved under.
const DEMO_DOCUMENT_ID: &str = "semio-demo";

/// 📜️ The version-1 memberless folder archive a host stores: a version octet, the framed Pack and SPR, no member.
fn folder_archive(files: &semio_os_kernel::os_store::serialization::ArtifactPackFiles) -> Vec<u8> {
    let mut bytes = vec![1u8];
    for field in [&files.pack, &files.spr] {
        let mut length = field.len();
        while length >= 128 {
            bytes.push((length & 127) as u8 | 128);
            length >>= 7;
        }
        bytes.push(length as u8);
        bytes.extend_from_slice(field);
    }
    bytes.push(0);
    bytes
}

/// 🪟️ One whole load through a folder door (`page` bytes every `every` turns) or the command door (`None`); `items` bounds
/// each cleanup turn's retained items, and the turn's fuel is taken at a step boundary its number chooses. Every fifth
/// ingress, decode and admission turn has no item. Cleanup runs on the mounted maintenance loan, as in the browser.
async fn load_demo_paged(files: &semio_os_kernel::os_store::serialization::ArtifactPackFiles, door: Option<(usize, usize)>, items: Option<usize>) -> (bool, String) {
    use semio_framework_value::RetainedCloneGrant;
    use semio_os_kernel::os_spr::channel::archive_ingress::{DocumentArchiveIngressLimits, DocumentArchiveIngressSeal, FolderDocumentIdentity, PagedDocumentArchiveIngress};
    use semio_os_kernel::os_spr::channel::DocumentArchiveLoadState;
    use semio_plugin::artifact_app_laws::{self, fixture_next_host_turn, OriginalFixtureCaller, OriginalFixtureScope, LAW_DOCUMENT_LOAD_OPERATION};
    use semio_plugin::{EditorApp, PluginApp};
    use semio_s_artifact_raster_raster_editor::{raster_mounted_owner_policy, RasterPlayApp};

    let at = format!("door {door:?}, pack {} and SPR {} bytes, {items:?} items", files.pack.len(), files.spr.len());
    let policy = raster_mounted_owner_policy();
    let mut scope = OriginalFixtureScope::admit();
    let mut app = artifact_app_laws::new_app_with_registry::<EditorApp<RasterPlayApp>>(context::raster_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(1).await;
    let cx = scope.cx();
    artifact_app_laws::ensure_fixture_cancellation_issuer(&mut app, cx).expect("the cancellation issuer");
    let starved = |turn: usize, grant: RetainedCloneGrant| RetainedCloneGrant { maximum_items: if turn % 5 == 4 { 0 } else { grant.maximum_items }, ..grant };

    if let Some((page, every)) = door {
        let bytes = folder_archive(files);
        let seal = DocumentArchiveIngressSeal { bytes: bytes.len(), sha256: semio_framework_hash::Sha256::digest(&bytes) };
        let mut ingress = PagedDocumentArchiveIngress::new(seal, DocumentArchiveIngressLimits { archive_bytes: bytes.len(), pack_bytes: files.pack.len(), spr_bytes: files.spr.len() }).expect("the archive ingress");
        let mut verified = None;
        let mut turn = 0;
        while verified.is_none() {
            turn += 1;
            assert!(turn < OriginalFixtureCaller::maximum_turns() * every, "{at}: the pages were never verified, {} of {}", ingress.accepted(), bytes.len());
            fixture_next_host_turn(cx).expect("an ingress turn");
            if !ingress.ready() && turn % every != 0 {
                continue;
            }
            let grant = starved(turn, cx.retained_grant());
            if ingress.ready() {
                if let Some((transfer, work)) = cx.with_original_effect(grant, |_, effect| ingress.take_verified(effect)).expect("take the verified pages") {
                    cx.consume_work(work);
                    if let Some((taken, progress)) = transfer.expect("the verified pages") {
                        verified = Some(taken);
                        cx.consume_retained(progress).expect("the transfer receipt");
                    }
                }
                continue;
            }
            let accepted = ingress.accepted();
            let fragment = &bytes[accepted..bytes.len().min(accepted + page)];
            let outcome = cx.with_original_effect(grant, |_, effect| if accepted < bytes.len() { ingress.step(accepted, fragment, effect) } else { ingress.finish(effect) }).expect("an ingress effect");
            if let Some((turn, work)) = outcome {
                cx.consume_work(work);
                cx.consume_retained(turn.result.unwrap_or_else(|failure| panic!("{at}: the ingress refused a page: {failure:?}"))).expect("the page receipt");
            }
        }

        let document = DEMO_DOCUMENT_ID;
        let witness = PluginApp::document_witness_state(&app).expect("the document witness");
        let folder = FolderDocumentIdentity::from_label(document, witness).expect("a folder identity");
        let mut bound = false;
        for turn in 0..OriginalFixtureCaller::maximum_turns() {
            fixture_next_host_turn(cx).expect("a binding turn");
            let grant = starved(turn, cx.retained_grant());
            let Some((binding, work)) = cx.with_original_effect(grant, |_, effect| verified.as_mut().expect("verified pages").bind_folder_identity(&folder, effect)).expect("bind the identity") else { continue };
            cx.consume_work(work);
            if let Some(progress) = binding.expect("the identity") {
                cx.consume_retained(progress).expect("the binding receipt");
                bound = true;
                break;
            }
        }
        assert!(bound, "{at}: the identity was never bound");
        let mut admitted = false;
        for turn in 0..OriginalFixtureCaller::maximum_turns() {
            fixture_next_host_turn(cx).expect("an admission turn");
            let grant = starved(turn, cx.retained_grant());
            cx.with_retained_loan(grant, |cx| {
                admitted = PluginApp::begin_paged_document_archive_load(&mut app, LAW_DOCUMENT_LOAD_OPERATION, &mut verified, cx)?;
                Ok(())
            })
            .unwrap_or_else(|failure| panic!("{at}: admission failed: {failure:?}"));
            if admitted {
                break;
            }
        }
        assert!(admitted, "{at}: the paged load was never admitted");
    } else {
        admit_demo_command(&mut app, cx, files, &starved, &at).await;
    }

    let mut finished = None;
    let (mut counts, mut unmoved) = ((0, 0), 0);
    for turn in 0..OriginalFixtureCaller::maximum_turns() {
        if door.is_none() && turn % 3 == 2 {
            fixture_next_host_turn(cx).expect("a paint turn");
            let body = semio_s_artifact_raster_raster_editor::modes::edit::windows::composite::RASTER_PLAY_BODY_COMPOSITE;
            let _ = artifact_app_laws::render_registered_fixture_app(&mut app, body, &context::raster_view_state(), cx).await;
        }
        fixture_next_host_turn(cx).expect("a cleanup turn");
        let mounted = mounted_maintenance_loan(policy.maintenance, cx.retained_grant());
        let narrowed = RetainedCloneGrant { maximum_items: items.map_or(mounted.maximum_items, |items| items.min(mounted.maximum_items)), ..mounted };
        let spent_after = items.map(|items| turn % (items + 2));
        cx.with_retained_loan(narrowed, |cx| {
            for pass in 0..32 {
                if spent_after == Some(pass) {
                    cx.consume_fuel(cx.fuel_remaining());
                }
                let grant = cx.retained_grant();
                PluginApp::maintenance_step(&mut app, cx, grant)?;
            }
            Ok(())
        })
        .unwrap_or_else(|failure| panic!("{at}, turn {turn}: cleanup failed: {failure:?}"));
        fixture_next_host_turn(cx).expect("a poll turn");
        cx.consume_fuel(1);
        let grant = mounted_maintenance_loan(policy.maintenance, cx.retained_grant());
        cx.with_retained_loan(grant, |cx| {
            PluginApp::maintenance_step(&mut app, cx, grant)?;
            Ok(())
        })
        .unwrap_or_else(|failure| panic!("{at}, turn {turn}: the funded cleanup failed: {failure:?}"));
        let status = PluginApp::poll_document_archive_load(&mut app, LAW_DOCUMENT_LOAD_OPERATION, &mut artifact_app_laws::bare_identity(), cx).await
        .unwrap_or_else(|failure| panic!("{at}, turn {turn}: poll failed: {failure:?}"));
        match status.state {
            DocumentArchiveLoadState::Ready => {
                finished = Some((status.completed, status.total));
                break;
            }
            DocumentArchiveLoadState::Running | DocumentArchiveLoadState::Pending => {}
            state => panic!("{at}, turn {turn}: the load ended {state:?} at {}/{}: {}", status.completed, status.total, String::from_utf8_lossy(&status.fault)),
        }
        unmoved = if (status.completed, status.total) == counts { unmoved + 1 } else { 0 };
        counts = (status.completed, status.total);
        assert!(unmoved <= STANDSTILL_TURNS, "{at}, turn {turn}: the load stands at {counts:?}: {}", artifact_app_laws::fixture_document_load_diagnostic(&app, cx));
    }
    let (completed, total) = finished.unwrap_or_else(|| panic!("{at}: the paged Demo load never finished"));
    PluginApp::acknowledge_document_archive_load(&mut app, LAW_DOCUMENT_LOAD_OPERATION).expect("acknowledge the Demo archive");
    let body = semio_s_artifact_raster_raster_editor::modes::edit::windows::composite::RASTER_PLAY_BODY_COMPOSITE;
    let shown = artifact_app_laws::render_registered_fixture_app(&mut app, body, &context::raster_view_state(), cx).await.expect("render the reopened Demo");
    artifact_app_laws::close_registered_fixture_app(&mut app, policy, cx).expect("close the reopened Demo");
    (completed == total, shown)
}

/// 🎟️ The loan a mounted app's maintenance runs on: its policy's ceiling on every axis, never more than the turn holds.
fn mounted_maintenance_loan(policy: semio_framework_value::RetainedCloneGrant, turn: semio_framework_value::RetainedCloneGrant) -> semio_framework_value::RetainedCloneGrant {
    semio_framework_value::RetainedCloneGrant {
        maximum_items: policy.maximum_items.min(turn.maximum_items),
        maximum_copy_bytes: policy.maximum_copy_bytes.min(turn.maximum_copy_bytes),
        maximum_capacity_bytes: policy.maximum_capacity_bytes.min(turn.maximum_capacity_bytes),
        maximum_release_bytes: policy.maximum_release_bytes.min(turn.maximum_release_bytes),
        maximum_depth: policy.maximum_depth.min(turn.maximum_depth),
    }
}

/// 📮️ Sends the Demo as the browser does: the encoded command's wire pages, one retained decode step per turn, then the
/// command archive owner when the decode paged a parent field and the whole archive owner when it did not.
async fn admit_demo_command(app: &mut impl semio_plugin::PluginApp, cx: &mut semio_framework_job::StepContext<'_>, files: &semio_os_kernel::os_store::serialization::ArtifactPackFiles, starved: &impl Fn(usize, semio_framework_value::RetainedCloneGrant) -> semio_framework_value::RetainedCloneGrant, at: &str) {
    use semio_os_kernel::os_spr::channel::{encode_app_command, AppCommand, DocumentArchivePack, PagedAppCommandDecodeCursor};
    use semio_plugin::artifact_app_laws::{fixture_next_host_turn, OriginalFixtureCaller, LAW_DOCUMENT_LOAD_OPERATION};
    use semio_plugin::PluginApp;

    let command = AppCommand::LoadDocumentArchive { seq: 1, archive: DocumentArchivePack { parent_pack: files.pack.clone(), parent_spr: files.spr.clone(), members: Vec::new() } };
    let mut cursor = PagedAppCommandDecodeCursor::new(encode_app_command(&command).await.expect("the load command's wire pages"));
    let mut decoded = None;
    for turn in 0.. {
        assert!(turn < OriginalFixtureCaller::maximum_turns(), "{at}: the command was never decoded");
        fixture_next_host_turn(cx).expect("a decode turn");
        let grant = starved(turn, cx.retained_grant());
        let mut done = false;
        cx.with_retained_loan(grant, |cx| {
            done = cursor.step_original(&mut decoded, cx)?;
            Ok(())
        })
        .unwrap_or_else(|failure| panic!("{at}: decode failed: {failure:?}"));
        if done {
            break;
        }
    }
    let owner = decoded.as_mut().expect("the decoded command");
    let Some(AppCommand::LoadDocumentArchive { archive, .. }) = owner.original_command_mut() else { panic!("{at}: another command was decoded") };
    let mut archive = std::mem::take(archive);
    let paged = owner.archive_parent_pages_mut().is_some();
    println!("{at}: the command door is {}", if paged { "paged" } else { "whole" });
    let mut admission = semio_plugin::plugin_app_close_prelude::semio_plugin_document_media::OriginalDocumentArchiveAdmission::empty();
    for turn in 0.. {
        assert!(turn < OriginalFixtureCaller::maximum_turns(), "{at}: the command load was never admitted");
        fixture_next_host_turn(cx).expect("an admission turn");
        let grant = starved(turn, cx.retained_grant());
        let mut admitted = false;
        cx.with_retained_loan(grant, |cx| {
            admitted = match owner.archive_parent_pages_mut() {
                Some(pages) => PluginApp::begin_command_document_archive_load(app, LAW_DOCUMENT_LOAD_OPERATION, &mut archive, pages, &mut admission, cx)?,
                None => PluginApp::begin_document_archive_load(app, LAW_DOCUMENT_LOAD_OPERATION, &mut archive, &mut admission, cx)?,
            };
            Ok(())
        })
        .unwrap_or_else(|failure| panic!("{at}: admission failed: {failure:?}"));
        if admitted {
            break;
        }
    }
    for turn in 0.. {
        assert!(turn < OriginalFixtureCaller::maximum_turns(), "{at}: the command owner never closed");
        fixture_next_host_turn(cx).expect("a command close turn");
        let mut closed = false;
        let grant = cx.retained_grant();
        cx.with_retained_loan(grant, |cx| {
            closed = owner.close_original_step(cx)? && cursor.close_original_step(cx)?;
            Ok(())
        })
        .unwrap_or_else(|failure| panic!("{at}: command close failed: {failure:?}"));
        if closed {
            break;
        }
    }
}
