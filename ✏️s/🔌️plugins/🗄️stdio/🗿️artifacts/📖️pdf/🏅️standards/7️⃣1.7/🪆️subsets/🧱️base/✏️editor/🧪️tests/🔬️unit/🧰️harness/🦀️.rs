//! 🧰️ Shared PDF 1.7 editor test harness: registered opens, shard hosts, shell sides, fixtures and reference-reader checks, compiled once for every `🔬️unit` law crate.

#![allow(dead_code, unused_imports)]

use crate::editor::pdf17::modes::edit;
use crate::editor::pdf17::modes::edit::windows::main;
use crate::standards::v1_7::subsets::base::schema::mutations::PdfMutation;
use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfSnapshot, STDIO_PDF17_DOCUMENT_SCHEMA};
use semio_plugin::{ArtifactEditor, Editor};
use semio_framework_test_fixtures::{fixture_bytes, fixture_text};
use crate::standards::v1_7::subsets::base::schema::PDF_ARTIFACT_SCHEMA_ID;
use {semio_plugin::built_to_component_tree, semio_plugin::ArtifactView, semio_plugin::ComponentTree, semio_plugin::ConfigView, semio_framework_artifact_reference::Dialect, semio_plugin::DraftView, semio_plugin::Emit, semio_plugin::Fault, semio_plugin::NoConfig, semio_plugin::NoConfigMutation, semio_plugin::NoDraft, semio_plugin::NoDraftMutation, semio_plugin::NoPresence, semio_plugin::NoPresenceMutation, semio_plugin::NoTransient, semio_plugin::NoTransientMutation, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId};
use semio_framework_2d_compute::EngineHandles;
use crate::editor::pdf17::*;

/// 🛤️ Names how the original PDF bytes reach the mounted editor: whole media, or the sealed paged natural source the browser file chooser delivers.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PdfIntake { Media, NaturalSource }
/// 📏️ Host turns a large document may need to open, re-export and settle: the 48-page vector, Type1 and sampled-image documents measure at most 1,249 under the host's per-turn fuel, so this is eight times below the 32,768-turn fixture ceiling.
pub const LARGE_DOCUMENT_TURN_LIMIT: usize = 4_096;
/// 📏️ Host turns the paged decoder alone may need for the 9 MiB original image: 4,610 measured, one 4,096-unit step each.
pub const LARGE_IMAGE_DECODE_TURN_LIMIT: usize = 8_192;
/// ⛽️ The per-turn fuel the browser guest observes after its fixed turn entry: one 1 MiB host turn minus its admission spend.
pub const BROWSER_TURN_FUEL: u64 = (1 << 20) - 3_685;
/// 🌐️ Opens a PDF exactly as the browser does: a sealed paged natural source, one fresh browser turn of fuel per host turn and the shipped interactive component grants (512 KiB copy, 1 MiB release), so no step may need a contiguous allocation above the grant.
pub async fn open_registered_pdf(input: Vec<u8>, page_count: usize, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope) -> semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<Pdf17Editor>> {
    open_registered_pdf_through(input, page_count, scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL).await
}
pub async fn open_registered_pdf_through(input: Vec<u8>, page_count: usize, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, intake: PdfIntake, fuel: u64) -> semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<Pdf17Editor>> {
    open_registered_pdf_with(input, page_count, scope, intake, fuel, true).await
}
/// 🌐️ [`open_registered_pdf_through`] where `warm` says whether the app's head projection is refreshed before the open starts: the browser opens into a freshly created app whose surface has not rendered yet, so its reserved media cache is born cold inside the open turns.
pub async fn open_registered_pdf_with(input: Vec<u8>, page_count: usize, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, intake: PdfIntake, fuel: u64, warm: bool) -> semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<Pdf17Editor>> {
    try_open_registered_pdf_with(input, page_count, scope, intake, fuel, warm, LARGE_DOCUMENT_TURN_LIMIT).await.unwrap_or_else(|reason| panic!("{reason}")).0
}
/// 📊️ What one open cost the host: the turns that handed the source to the app, the turns the typed operation then needed to settle, the bytes both copied out of the scope's lifetime copy stock, and the wall time of both.
#[derive(Clone, Copy, Debug)]
pub struct OpenCost { pub intake_turns: usize, pub settle_turns: usize, pub copied_bytes: usize, pub retained_bytes: usize, pub released_bytes: usize, pub wall: std::time::Duration }
impl OpenCost {
    pub fn turns(&self) -> usize { self.intake_turns + self.settle_turns }
}
/// 🌐️ [`open_registered_pdf_with`] that reports a refusal, a stall or more than `turn_limit` settlement turns as `Err` and the measured [`OpenCost`] as `Ok`, so a scaling law can state its bound and a probe can print where a document stops opening.
pub async fn try_open_registered_pdf_with(input: Vec<u8>, page_count: usize, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, intake: PdfIntake, fuel: u64, warm: bool, turn_limit: usize) -> Result<(semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<Pdf17Editor>>, OpenCost), String> {
    use semio_plugin::{artifact_app_laws as laws, EditorApp, PluginApp};
    use semio_plugin::app::{MediaArtifact, MediaArtifactDescriptor, MediaWireFormat};
    let started = std::time::Instant::now();
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let meta = laws::meta("local");
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().unwrap();
    let mut app = semio_plugin::with_authoring_identity!(|identity| laws::new_registered_app::<EditorApp<Pdf17Editor>, _>(
        async { semio_plugin::App { definition: create_pdf17_editor(), examples: Vec::new() } },
        semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut identity
    ).await);
    let natural_bytes = (intake == PdfIntake::NaturalSource).then(|| input.clone());
    let artifact = MediaArtifact {
        descriptor: MediaArtifactDescriptor {
            edge_id: None, port_id: Some(semio_plugin::NATURAL_FILE_PORT.into()),
            kind_id: Some(codec.format_kind.into()), media_type: None, blob_hash: None,
            wire: MediaWireFormat::Binary { format_kind: codec.format_kind.into() },
        },
        data: input,
    };
    let outcome: Result<OpenCost, String> = async {
        let cx = scope.cx();
        let before = cx.retained_progress();
        let grant = if intake == PdfIntake::NaturalSource { policy.preparation } else { cx.retained_grant() };
        laws::ensure_fixture_cancellation_issuer(&mut app, cx).expect("mounted PDF instance is born");
        if warm { app.render_ctx().refresh_cache().await.expect("mounted PDF head is projected"); }
        let mut artifact = Some(artifact);
        let mut natural = natural_bytes.map(|bytes| semio_plugin::NaturalFilePagedSource::retain(semio_framework_value::paged::PagedBytes::try_from_slice(&bytes).expect("paged natural source")));
        let mut started_operation = None;
        let mut consumed = false;
        let mut idle = 0;
        let mut intake_turns = 0;
        for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
            laws::fixture_renew_turn(cx, fuel, grant).expect("mounted PDF import turn is funded");
            intake_turns += 1;
            let before = (cx.original_work_units_spent(), cx.retained_progress());
            let accepted = match intake {
                PdfIntake::Media => PluginApp::consume_media(&mut app, semio_plugin::NATURAL_FILE_PORT, &mut artifact, cx)
                    .await.expect("mounted PDF consumes original bytes").is_some(),
                PdfIntake::NaturalSource => {
                    app.dispatch_ctx().advance_original_reserved_natural_source(&mut natural, &None, &Default::default(), &meta, &mut started_operation, cx).await.expect("mounted PDF routes its paged natural source");
                    started_operation.is_some()
                }
            };
            if accepted {
                consumed = true;
                break;
            }
            app.maintenance_step(cx, policy.close).expect("mounted PDF upkeep is funded");
            let after = (cx.original_work_units_spent(), cx.retained_progress());
            idle = if before == after { idle + 1 } else { 0 };
            if idle >= laws::OriginalFixtureCaller::maximum_idle_turns() { break }
        }
        if !consumed { return Err(format!("mounted PDF media intake stalled after {idle} idle turns: {:?}, {}", cx.retained_grant(), app.typed_operation_diagnostic())); }
        let settled = semio_plugin::with_authoring_identity!(|identity| laws::settle_registered_typed_operation_within(
            &mut app, meta.instance_id, policy, &mut identity, scope.cx(), turn_limit
        ).await);
        let (receipt, settle_turns) = settled.map_err(|failure| format!("the mounted PDF import did not settle within {turn_limit} host turns after {intake_turns} intake turns: {failure:?}"))?;
        if receipt.completions != 1 { return Err(format!("the mounted PDF import settled {} times", receipt.completions)); }
        if !receipt.ui_scopes.iter().any(|scope| matches!(scope, semio_plugin::kernel::UiDirtyScope::Full)) {
            return Err(format!("the mounted PDF import dirties the whole UI before any later partial refresh, got {:?} with effects {:?}", receipt.ui_scopes, receipt.effects));
        }
        if receipt.effects.iter().any(|effect| matches!(effect, semio_plugin::Effect::LoadDocument { .. })) { return Err("the mounted PDF import loads a document by reference".into()); }
        let pages = app.snapshot().expect("the mounted PDF is ready").pages.len();
        if pages != page_count { return Err(format!("the mounted PDF opened {pages} pages, not {page_count}")); }
        let after = scope.cx().retained_progress();
        Ok(OpenCost { intake_turns, settle_turns, copied_bytes: after.copied_bytes - before.copied_bytes, retained_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes, released_bytes: after.released_bytes - before.released_bytes, wall: started.elapsed() })
    }.await;
    match outcome {
        Ok(cost) => Ok((app, cost)),
        Err(reason) => {
            if laws::close_registered_fixture_app(&mut app, policy, scope.cx()).is_err() { std::mem::forget(app); }
            Err(reason)
        }
    }
}
/// 📚️ A flat generated document of `pages` vector pages, two objects per page, as the large-document laws open it.
pub fn scaling_document(pages: usize) -> Vec<u8> {
    large_pdf(&serde_json::json!({ "pageCount": pages, "segmentCount": 4 }))
}
/// 📏️ Settlement turns per page the open may need under the browser grants: 5.3 measured at 120 pages and 5.6 at 600, so linear growth with a margin and no fixed per-document ceiling.
pub const OPEN_TURNS_PER_PAGE: usize = 8;
/// 📊️ Opens `pages` pages under the browser grants and asserts the settlement turns stay proportional to the document.
pub async fn open_cost_scales_with(pages: usize) {
    use semio_plugin::artifact_app_laws as laws;
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let mut scope = laws::OriginalFixtureScope::admit();
    let (mut app, cost) = try_open_registered_pdf_with(scaling_document(pages), pages, &mut scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL, true, 256 + OPEN_TURNS_PER_PAGE * pages).await.unwrap_or_else(|reason| panic!("{reason}"));
    assert!(cost.settle_turns <= 256 + OPEN_TURNS_PER_PAGE * pages, "{pages} pages settled in {} turns", cost.settle_turns);
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("registered PDF editor closes");
}
/// ⛽️ The fuel one shard turn grants in the browser (`DEFAULT_SHARD_BUDGET.fuel` of the actor shard runtime): fifty times the 1 MiB turn the first paged-natural regression ran under.
pub const SHARD_TURN_FUEL: u64 = 50_000_000;
/// 📏️ The most original work one host turn may spend while opening or exporting a two-page PDF: a turn that spends (or sizes its probe against) its whole fuel holds the actor lane for the wall bound instead of one bounded step.
pub const SHARD_TURN_WORK_BOUND: u128 = 1 << 20;
/// 🔢️ Host turns the two-page open, and the snapshot export, may need under the shard fuel (68 measured for the open under 1 MiB fuel).
pub const SHARD_TURN_LIMIT: usize = 512;
/// 🔢️ Turns a lifecycle or drain loop of the shard-driven law may spend before the law calls it stuck.
pub const SHARD_STALL_TURNS: usize = 4_096;
/// 🔢️ Host turns `AppCommand::MediaIn` of a small PDF may need until its descriptor, payload and metadata are received and the import operation is live (the mount); measured 2 under the shard grant, and one 64-item interactive grant takes tens of turns.
pub const SHARD_MOUNT_TURN_LIMIT: usize = 64;
/// 🔢️ Host turns the whole `AppCommand::MediaIn` of a small PDF may need until its command completes.
pub const SHARD_MEDIA_IN_TURN_LIMIT: usize = 512;
/// 🌐️ Opens `two-pages.pdf` into a freshly created app under the browser shard's real turn fuel, inside an armed host lifetime: the open settles in a bounded number of turns and no turn spends more than [`SHARD_TURN_WORK_BOUND`] work units (a probe must not open, nor spend, the whole 50,000,000 units of a turn). `warm` refreshes the head projection first, as the native fixtures always did; the browser never does.
pub async fn shard_fuel_open(intake: PdfIntake, warm: bool) {
    use semio_plugin::artifact_app_laws as laws;
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let mut scope = laws::OriginalFixtureScope::admit();
    let fuel = laws::arm_host_turn_fuel(SHARD_TURN_FUEL);
    let lifetime = laws::arm_host_lifetime(scope.cx());
    let mut app = open_registered_pdf_with(input.to_vec(), 2, &mut scope, intake, SHARD_TURN_FUEL, warm).await;
    fuel.settle(scope.cx());
    drop(lifetime);
    assert!(fuel.turns() <= SHARD_TURN_LIMIT, "the shard-fuel open needed {} host turns", fuel.turns());
    assert!(fuel.peak_turn_work() <= SHARD_TURN_WORK_BOUND, "one shard-fuel open turn spent {} work units", fuel.peak_turn_work());
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("registered PDF editor closes");
}
pub type ShardApp = semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<Pdf17Editor>>;
/// 🧾️ What one reactor turn of the shard-driven open reported.
#[derive(Debug)]
pub struct ShardTurn { pub ingress: String, pub status: String, pub sources: String, pub spent: u128, pub fuel_used: u64, pub retained: semio_framework_value::RetainedCloneProgress, pub wall_us: u128 }
/// 🔄️ One reactor turn exactly as a shard grants it: the original caller's context renewed with the shard's fuel (armed through `arm_host_turn_fuel`) and grant, the fixture's retained input, one optional lifecycle event and one optional command page.
pub async fn shard_turn<PA: semio_plugin::PluginApp>(runtime: &semio_plugin::plugin_runtime::PluginRuntime<PA>, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, event: &mut Option<semio_plugin::kernel::Event>, page: &mut Option<(semio_plugin::kernel::CommandPageCursor, semio_plugin::kernel::FixedCommandPage)>) -> Result<(semio_plugin::kernel::TurnResult, ShardTurn), semio_framework_value::ValueError> {
    use semio_plugin::{artifact_app_laws as laws, kernel::Budget};
    let grant = scope.cx().original_turn_ceiling().0;
    let retry_event = event.as_ref().filter(|ev| matches!(ev, semio_plugin::kernel::Event::InstanceOpen { .. } | semio_plugin::kernel::Event::InstanceClose(_) | semio_plugin::kernel::Event::InstanceLifecycleAck(_))).cloned();
    let mut attempts = 0;
    let wall = std::time::Instant::now();
    laws::fixture_succeed_event_stock(scope.cx(), laws::OriginalFixtureCaller::event_stock()).expect("the shard turn is a host event issued its own stock");
    let (result, before, retained_before) = loop {
        laws::fixture_renew_turn(scope.cx(), SHARD_TURN_FUEL, grant)?;
        let (before, retained_before) = (scope.cx().original_work_units_spent(), scope.cx().retained_progress());
        let input = semio_plugin::kernel::RetainedTurnInput { operation: scope.cx().operation().0, generation: scope.cx().generation().0, epoch: 1, work: semio_plugin::kernel::OriginalActorTurnWork { clock_binding: 1, absolute_deadline_us: u64::MAX, fuel: SHARD_TURN_FUEL }, grant: scope.cx().retained_grant() };
        let budget = Budget::from_retained(input, 64, 64, 1 << 20, 8);
        attempts += 1;
        match semio_plugin::reactor_turn_laws::poll_kernel(runtime, turn_state.as_ref(), event, page, None, budget, &mut laws::fixture_identity(), scope.cx()).await {
            Ok(result) => break (result, before, retained_before),
            Err(failure) if attempts < 16 && matches!(&failure.primary, semio_framework_job::OriginalTurnPrimary::Fault(fault) if fault.retryable && fault.code.as_str() == "plugin.reactor-turn-deadline") => {
                *event = retry_event.clone();
            }
            Err(failure) => panic!("shard reactor turn: {failure:?}"),
        }
    };
    let after = scope.cx().retained_progress();
    let retained = semio_framework_value::RetainedCloneProgress { copied_items: after.copied_items.saturating_sub(retained_before.copied_items), copied_bytes: after.copied_bytes.saturating_sub(retained_before.copied_bytes), retained_capacity_bytes: after.retained_capacity_bytes.saturating_sub(retained_before.retained_capacity_bytes), released_bytes: after.released_bytes.saturating_sub(retained_before.released_bytes) };
    let turn = ShardTurn { ingress: format!("{:?}", result.command_ingress).chars().take(240).collect(), status: format!("{:?}", result.status), sources: { let sources = semio_plugin::reactor_turn_laws::last_turn_more_work_sources(); format!("{:?}{}", sources.names(), if sources.typed_operation_contended { " contended" } else { "" }) }, spent: scope.cx().original_work_units_spent().saturating_sub(before), fuel_used: result.fuel_used, retained, wall_us: wall.elapsed().as_micros() };
    Ok((result, turn))
}
/// 🚪️ Opens one instance of the PDF editor through the real lifecycle (bundle, `InstanceOpen`, `Captured`, acknowledgement) like the shell's `createApp`.
pub async fn shard_open_instance<PA: semio_plugin::PluginApp>(runtime: &semio_plugin::plugin_runtime::PluginRuntime<PA>, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, instance: u32, app_id: &str) -> semio_plugin::kernel::ActorInstanceLifetime {
    use semio_plugin::kernel::{ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt as Receipt, ActorInstanceOpenPurpose, ActorInstanceOpenRequest, AppInstanceId, Event};
    let mut event = Some(Event::InstanceOpen { purpose: ActorInstanceOpenPurpose::Ordinary, request: ActorInstanceOpenRequest { activation_generation: 41, instance_id: instance, request_sequence: 8 }, app_id: AppInstanceId(app_id.into()), actor: semio_os_kernel::LOCAL_ACTOR_ID.into(), config: Vec::new(), assets: Vec::new(), capabilities: Vec::new(), quotas: Default::default() });
    let mut captured = None;
    for _ in 0..SHARD_STALL_TURNS {
        let (result, _) = shard_turn(runtime, turn_state.as_ref(), scope, &mut event, &mut None).await.expect("the open turn is funded");
        if let Some(receipt) = result.lifecycle_receipt { captured = Some(receipt); break }
    }
    let receipt = captured.expect("the PDF instance publishes its Captured receipt");
    let Receipt::Captured { lifetime, .. } = receipt else { panic!("open must publish Captured, got {receipt:?}") };
    let mut ack = Some(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt }));
    shard_turn(runtime, turn_state.as_ref(), scope, &mut ack, &mut None).await.expect("the acknowledgement turn is funded");
    lifetime
}
/// 🧹️ Closes the instance through the lifecycle: Accepted, acknowledgement, Retired, acknowledgements until the owner is gone.
pub async fn shard_close_instance<PA: semio_plugin::PluginApp>(runtime: &semio_plugin::plugin_runtime::PluginRuntime<PA>, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, lifetime: semio_plugin::kernel::ActorInstanceLifetime) {
    use semio_plugin::kernel::{ActorInstanceCloseRequest, ActorInstanceLifecycleAck, ActorInstanceLifecycleReceipt as Receipt, Event};
    let mut pending = std::collections::VecDeque::from([Event::InstanceClose(ActorInstanceCloseRequest { lifetime, request_sequence: 9 })]);
    let (mut retired, mut census, mut spent) = (None, std::collections::BTreeMap::<String, usize>::new(), Vec::<u128>::new());
    for _ in 0..16_384 {
        let work = scope.cx().original_work_units_spent();
        let turn = shard_acking_turn(runtime, turn_state.as_ref(), scope, &mut pending).await;
        spent.push(scope.cx().original_work_units_spent().saturating_sub(work));
        *census.entry(format!("{:?} patches={} effects={} receipt={}", turn.status, turn.ui_patches.len(), turn.effects.len(), turn.lifecycle_receipt.is_some())).or_default() += 1;
        match turn.lifecycle_receipt {
            Some(receipt @ Receipt::Retired { .. }) => { retired = Some(receipt); break }
            Some(receipt) => pending.push_back(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt })),
            None => {}
        }
    }
    let retired = retired.unwrap_or_else(|| panic!("the instance retires: {census:?}, pending {}, close work {} over {} turns (first {:?}, last {:?}), retained {:?}, fuel remaining {}, grant {:?}, ceiling {:?}, sources {:?}, app {}\n{}", pending.len(), spent.iter().sum::<u128>(), spent.len(), &spent[..spent.len().min(4)], &spent[spent.len().saturating_sub(4)..], scope.cx().retained_progress(), scope.cx().fuel_remaining(), scope.cx().retained_grant(), scope.cx().original_turn_ceiling().0, semio_plugin::reactor_turn_laws::last_turn_more_work_sources().names(), runtime.instances.borrow().get(lifetime.instance_id).and_then(|cell| cell.host_instance().map(|guard| semio_plugin::PluginApp::typed_operation_diagnostic(&guard.app))).unwrap_or_default(), shard_close_census(runtime, lifetime.instance_id)));
    for _ in 0..8 {
        pending.push_front(Event::InstanceLifecycleAck(ActorInstanceLifecycleAck { receipt: retired }));
        shard_acking_turn(runtime, turn_state.as_ref(), scope, &mut pending).await;
        if runtime.guest_lifetimes.borrow().get(lifetime.instance_id).is_none() { break }
    }
}
/// 🩺️ Which close participant of `instance` is still open: the lifecycle cell, its close-ladder rungs, the runtime close worker and the app cell with its surface registry, printed when an instance does not retire.
pub fn shard_close_census<PA: semio_plugin::PluginApp>(runtime: &semio_plugin::plugin_runtime::PluginRuntime<PA>, instance: u32) -> String {
    use semio_plugin::PluginApp as _;
    use std::sync::atomic::Ordering::SeqCst;
    let lifetimes = runtime.guest_lifetimes.borrow();
    let Some(slot) = lifetimes.get(instance) else { return "close census: no lifetime slot".into() };
    let mut line = format!("close census: live={} receipt={:?} close={} native_created={} instances={} quarantine={}", slot.cell.is_live(), slot.cell.receipt, slot.cell.close.is_some(), slot.native_created, runtime.instances.borrow().get(instance).is_some(), runtime.close_quarantine.borrow().get(instance).is_some());
    let Some(owner) = slot.cell.owner() else { return line + " owner=None" };
    line += &format!(" reserved={:?} active={:?} released={:?} lease_retired={:?}", owner.reserved, owner.active, owner.released, owner.lease.is_retired().map_err(|fault| format!("{fault:?}")));
    let Some(state) = owner.lease.admitted.as_ref() else { return line + " admitted=None" };
    line += &format!(" status={} deadline_resume={} stalled={} elapsed_us={}", state.status.load(SeqCst), state.deadline_resume.load(SeqCst), state.stalled_steps.load(SeqCst), state.last_callback_elapsed_us.load(SeqCst));
    match state.pump.try_lock() {
        Ok(pump) => line += &format!(" pump=[session={} rejected={} outcome_pending={} terminal={} complete={} blocked={} faulted={} resume_pending={}]", pump.session.is_some(), pump.rejected.is_some(), pump.outcome_pending, pump.terminal, pump.complete, pump.blocked, pump.faulted, pump.resume_pending),
        Err(_) => line += " pump=locked",
    }
    match state.cell.try_lock() {
        Ok(cell) => match cell.as_ref() {
            Some(cell) => {
                line += &format!(" cell=[strong={} weak={}", std::sync::Arc::strong_count(cell), std::sync::Arc::weak_count(cell));
                if let Some(guard) = cell.host_instance() {
                    line += &format!(" app_close_empty={} surfaces_empty={} surfaces=[{}]", guard.app.close_terminal_is_empty(), guard.surface_contexts.original_terminal_is_empty(), guard.surface_contexts.close_census());
                    line += &format!(" rung=[{}]", guard.app.close_diagnostic());
                }
                line += &format!(" maintenance_empty={:?} pages_empty={:?}]", cell.maintenance_pump.try_lock().map(|pump| pump.terminal_is_empty()).ok(), cell.result_pages.try_lock().map(|pages| pages.terminal_is_empty()).ok());
            }
            None => line += " cell=None",
        },
        Err(_) => line += " cell=locked",
    }
    line
}
/// 🐚️ One turn fed with the next pending event; every patch it publishes is acknowledged on a later turn, as the shell acknowledges each installed patch.
pub async fn shard_acking_turn<PA: semio_plugin::PluginApp>(runtime: &semio_plugin::plugin_runtime::PluginRuntime<PA>, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, pending: &mut std::collections::VecDeque<semio_plugin::kernel::Event>) -> semio_plugin::kernel::TurnResult {
    let mut event = pending.pop_front();
    let (result, _) = shard_turn(runtime, turn_state.as_ref(), scope, &mut event, &mut None).await.expect("the shell turn is funded");
    if let Some(unconsumed) = event { pending.push_front(unconsumed) }
    if let Some(receipt) = result.ui_patch_receipt {
        for patch in result.ui_patches.iter() { pending.push_back(semio_plugin::kernel::Event::PatchAck { receipt, surface: patch.surface.as_ref().to_string(), revision: patch.revision.0 }) }
    }
    result
}
/// 📂️ What one shard-driven `MediaIn` open reported; `surfaces` lists every declared window whose surface request published nothing.
pub struct ShardOpen { pub mounted_at: Option<usize>, pub completed: bool, pub fault: Option<String>, pub log: Vec<ShardTurn>, pub report: String, pub peak_work: u128, pub shell_pages: usize, pub document_pages: Option<usize>, pub surfaced: usize, pub surfaces: Vec<String>, pub shell: ShardShell }
/// 🐚️ The retained surfaces the browser shell keeps for one instance: every published patch is applied through the contract's own patch-apply producer, so a patch the shell would reject (an invalid row target, a duplicate sibling key, a dangling node) fails here exactly as it fails the shell's intake.
#[derive(Default)]
pub struct ShardShell { pub surfaces: std::collections::BTreeMap<String, semio_ui_contract::UiSnapshotState>, pub generation: u64 }
impl ShardShell {
    /// 🩹️ Applies `patch` to its surface's retained state, or names the contract rejection.
    pub fn apply(&mut self, patch: semio_ui_contract::UiPatch) -> Result<(), String> {
        use semio_ui_contract_validation::{UiDocumentLimits, UiPatchApplyProducer, UiPatchApplyStep};
        let key = patch.surface.as_ref().to_string();
        let state = self.surfaces.remove(&key).unwrap_or_else(|| semio_ui_contract::UiSnapshotState::new(patch.surface.clone()));
        self.generation += 1;
        let mut producer = match UiPatchApplyProducer::try_new(state, patch, UiDocumentLimits::default(), self.generation) {
            Ok(producer) => producer,
            Err(mut refused) => {
                let rejection = format!("{:?}", refused.rejection());
                while !refused.close_step() {}
                self.surfaces.insert(key, refused.take_state().unwrap_or_else(|_| panic!("a closed rejection returns its original state")));
                return Err(rejection);
            }
        };
        loop {
            match producer.drive_one(self.generation, false, false) {
                UiPatchApplyStep::MoreWork => {}
                UiPatchApplyStep::Ready => break,
                UiPatchApplyStep::Rejected => {
                    let mut refused = producer.take_rejected().unwrap_or_else(|_| panic!("a rejected producer hands over its owner"));
                    let rejection = format!("{:?}", refused.rejection());
                    while !refused.close_step() {}
                    self.surfaces.insert(key, refused.take_state().unwrap_or_else(|_| panic!("a closed rejection returns its original state")));
                    return Err(rejection);
                }
            }
        }
        let mut outcome = producer.take_ready().unwrap_or_else(|_| panic!("a ready producer hands over its outcome"));
        while !outcome.close_step() {}
        self.surfaces.insert(key, outcome.take_state().unwrap_or_else(|_| panic!("a closed outcome returns its state")));
        Ok(())
    }
}
/// 🐚️ The acknowledgement the browser shell posts back for one typed-operation result page it received as `Effect::SendMessage`: the ack magic followed by the page's own token (receiver, operation, generation, sequence, attempt), `None` for any other message.
pub fn shell_ack_of(payload: &[u8]) -> Option<Vec<u8>> {
    const PAGE: &[u8] = b"semio.typed-operation-page.v1\0";
    const ACK: &[u8] = b"semio.typed-operation-ack.v1\0";
    let token = payload.strip_prefix(PAGE)?.get(..25)?;
    Some([ACK, token].concat())
}
/// 🧩️ One editor app hosted by the real `PluginRuntime` a shard drives: the runtime, the app declaration exactly as the descriptor serializes it, and the natural-file format kind a `MediaIn` carries.
pub struct ShardHost<PA: semio_plugin::PluginApp> { pub runtime: semio_plugin::plugin_runtime::PluginRuntime<PA>, pub definition: serde_json::Value, pub app_id: String, pub format_kind: String }
/// 🧩️ Assembles the one-app plugin of `$editor` from `$definition` and installs it into a fresh runtime under the mounted policy, as the component's `plugin_exports!` does.
macro_rules! shard_host {
    ($editor:ty, $definition:expr) => {{
        type App = semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<$editor>>;
        let definition = $definition;
        let app_id = definition.id.clone();
        let json = serde_json::to_value(&definition).expect("the app definition serializes as the descriptor does");
        let plugin = semio_plugin::plugin_app_close_prelude::PluginBuilder::<_, App>::new("stdio").label(semio_plugin::LocalizedLabel::native("Stdio", "Stdio")).version("0.0.1").package_id("semio:stdio")
            .document_app::<semio_plugin::EditorApp<$editor>>(semio_plugin::App { definition, examples: Vec::new() }).try_build().expect("the PDF editor plugin assembles");
        let runtime = semio_plugin::plugin_runtime::PluginRuntime::<App>::new(semio_s_artifact_stdio_contract::testing::mounted_policy()).expect("plugin runtime");
        semio_plugin::plugin_runtime::install_plugin_bundle(&runtime, plugin);
        ShardHost { runtime, definition: json, app_id, format_kind: <$editor as ArtifactEditor>::natural_file_codec().expect("the PDF editor declares its natural file codec").format_kind.to_string() }
    }};
}
pub fn pdf17_shard_host() -> ShardHost<ShardApp> { shard_host!(Pdf17Editor, create_pdf17_editor()) }
pub fn pdf17_document_pages(app: &mut ShardApp) -> usize { app.snapshot().expect("the opened PDF is ready").pages.len() }
/// 🔢️ Host turns one surface request may need until its first patch publishes (the shell gives up after its first idle answer).
pub const SHARD_SURFACE_TURN_LIMIT: usize = 256;
/// 🪟️ The declared windows of an app in the order its default layout shows them, then every declared window the layout leaves out, each as (window kind id, body key).
pub fn declared_windows(definition: &serde_json::Value) -> Vec<(String, String)> {
    fn leaves(node: &serde_json::Value, out: &mut Vec<String>) {
        match node {
            serde_json::Value::Object(map) => {
                if let Some(kind) = map.get("windowKindId").and_then(serde_json::Value::as_str) { if !out.iter().any(|known| known == kind) { out.push(kind.into()) } }
                map.values().for_each(|value| leaves(value, out));
            }
            serde_json::Value::Array(items) => items.iter().for_each(|item| leaves(item, out)),
            _ => {}
        }
    }
    let kinds = definition["windowKinds"].as_array().expect("the descriptor lists its window kinds");
    let body = |id: &str| kinds.iter().find(|kind| kind["id"] == id).and_then(|kind| kind["bodyKey"].as_str()).unwrap_or_else(|| panic!("the default layout names the undeclared window kind {id}")).to_string();
    let mut order = Vec::new();
    leaves(&definition["defaultLayout"], &mut order);
    for kind in kinds { let id = kind["id"].as_str().expect("a window kind id"); if !order.iter().any(|known| known == id) { order.push(id.into()) } }
    order.into_iter().map(|id| { let key = body(&id); (id, key) }).collect()
}
/// 🪟️ Requests the surface of window `index` the way the shell's refresh does (`Event::SurfaceVisible` with the packed window view, then continuation turns acknowledging every published patch) and answers the turns it needed, or the turn census of a request that published nothing for its surface.
pub async fn shard_request_surface<PA: semio_plugin::PluginApp>(runtime: &semio_plugin::plugin_runtime::PluginRuntime<PA>, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, shell: &mut ShardShell, instance: u32, windows: &[(String, String)], index: usize, mode: &str, locale: semio_ui_locale::Locale) -> Result<usize, String> {
    use semio_plugin::kernel::Event;
    let (kind, body_key) = &windows[index];
    let view = semio_plugin::ViewModel { locale, active_mode_id: Some(mode.into()), active_window_kind_id: Some(kind.clone()), window_id: Some(kind.clone()), focused_window_id: Some(kind.clone()), window_instances: windows.iter().map(|(kind, _)| semio_plugin::ViewWindowInstance { id: kind.clone(), window_kind_id: kind.clone() }).collect(), ..semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native) };
    let surface = format!("{instance}:{kind}");
    let mut pending = std::collections::VecDeque::from([Event::SurfaceVisible { surface: surface.clone(), body_key: body_key.clone(), view_state: semio_os_kernel::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&view)) }]);
    let (mut published, mut census, mut rejected) = (false, Vec::new(), Vec::new());
    for turn in 0..SHARD_SURFACE_TURN_LIMIT {
        if published && pending.is_empty() { return if rejected.is_empty() { Ok(turn) } else { Err(format!("{surface} (body {body_key}, {locale:?}) published a patch the shell rejects: {rejected:?}")) } }
        let mut event = pending.pop_front();
        let (mut result, report) = shard_turn(runtime, turn_state.as_ref(), scope, &mut event, &mut None).await.map_err(|cause| format!("{surface}: turn {turn} was not funded: {cause}"))?;
        if let Some(unconsumed) = event { pending.push_front(unconsumed) }
        census.push(format!("{} patches={} effects={}", report.status, result.ui_patches.len(), result.effects.len()));
        for patch in std::mem::take(&mut result.ui_patches) {
            let (target, revision) = (patch.surface.as_ref().to_string(), patch.revision.0);
            published |= target == surface;
            if let Err(rejection) = shell.apply(patch) { rejected.push(format!("{target}: {rejection}")) }
            if let Some(receipt) = result.ui_patch_receipt { pending.push_back(Event::PatchAck { receipt, surface: target, revision }) }
        }
        if !published && pending.is_empty() && !report.status.contains("MoreWork") { break }
    }
    if published { return Ok(SHARD_SURFACE_TURN_LIMIT) }
    Err(format!("{surface} (body {body_key}, {locale:?}) published nothing: {census:?}"))
}
/// 🪟️ Requests every declared window in default-layout order in each of `locales`, adding the turns of each publication to `open.surfaced` and every silent window to `open.surfaces`.
pub async fn shard_request_declared_surfaces<PA: semio_plugin::PluginApp>(runtime: &semio_plugin::plugin_runtime::PluginRuntime<PA>, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, instance: u32, definition: &serde_json::Value, locales: &[semio_ui_locale::Locale], stage: &str, open: &mut ShardOpen) {
    let windows = declared_windows(definition);
    let mode = definition["defaultModeId"].as_str().expect("the app names its default mode");
    for locale in locales {
        for index in 0..windows.len() {
            match shard_request_surface(runtime, turn_state.as_ref(), scope, &mut open.shell, instance, &windows, index, mode, *locale).await {
                Ok(_) => open.surfaced += 1,
                Err(silent) => open.surfaces.push(format!("{stage}: {silent}")),
            }
        }
    }
}
/// 🙈️ Hides every requested window surface as the shell does when it tears a pane down, one `Event::SurfaceHidden` per turn.
pub async fn shard_hide_declared_surfaces<PA: semio_plugin::PluginApp>(runtime: &semio_plugin::plugin_runtime::PluginRuntime<PA>, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, instance: u32, definition: &serde_json::Value, locales: &[semio_ui_locale::Locale]) {
    if locales.is_empty() { return }
    for (kind, _) in declared_windows(definition) {
        let mut pending = std::collections::VecDeque::from([semio_plugin::kernel::Event::SurfaceHidden { surface: format!("{instance}:{kind}") }]);
        for _ in 0..SHARD_SURFACE_TURN_LIMIT {
            if pending.is_empty() { break }
            shard_acking_turn(runtime, turn_state.as_ref(), scope, &mut pending).await;
        }
    }
}
/// 📂️ Opens a fresh instance of the hosted app, requests every declared window surface in `locales` before any document is mounted, then (for `bytes`) sends `AppCommand::MediaIn` exactly as `openNaturalFile` does (command pages one per turn, then continuation turns without input), requests every declared window surface again on the mounted document, hands the mounted app to `mounted` (edits and Saves of the opened file) and returns the turn log; `mounted_at` is the first turn the import operation is live. The open must complete or fault within `turn_limit` turns.
pub async fn shard_media_in_open<PA: semio_plugin::PluginApp>(host: fn() -> ShardHost<PA>, bytes: Option<&[u8]>, turn_limit: usize, interactive_grant: bool, locales: &[semio_ui_locale::Locale], pages: fn(&mut PA) -> usize, mounted: impl AsyncFnOnce(&mut PA, &mut semio_plugin::artifact_app_laws::OriginalFixtureScope)) -> ShardOpen {
    shard_media_in_open_with_wall(host, bytes, turn_limit, interactive_grant, locales, pages, std::time::Duration::from_secs(120), mounted).await
}
/// ⏱️ Drives the same MediaIn lifecycle with an explicit fixture wall budget and unchanged logical turn limit.
pub async fn shard_media_in_open_with_wall<PA: semio_plugin::PluginApp>(host: fn() -> ShardHost<PA>, bytes: Option<&[u8]>, turn_limit: usize, interactive_grant: bool, locales: &[semio_ui_locale::Locale], pages: fn(&mut PA) -> usize, wall_limit: std::time::Duration, mounted: impl AsyncFnOnce(&mut PA, &mut semio_plugin::artifact_app_laws::OriginalFixtureScope)) -> ShardOpen {
    use semio_plugin::{app::{MediaArtifactDescriptor, MediaWireFormat}, kernel::{CommandBatch, CommandBatchDriver, CommandEnvelope, CommandEnvelopeSet, CommandIngressStatus}};
    use semio_plugin::{artifact_app_laws as laws, PluginApp as _};
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let _arena = laws::FixtureUiArena::admit();
    let mut scope = laws::OriginalFixtureScope::admit();
    let fuel = laws::arm_host_turn_fuel(SHARD_TURN_FUEL);
    let _grant = interactive_grant.then(|| laws::arm_host_turn_grant(policy.preparation));
    let ShardHost { runtime, definition, app_id, format_kind } = host();
    let turn_state = std::pin::pin!(semio_plugin::reactor_turn_laws::ReactorTurnState::new());
    let instance = 4_022;
    let lifetime = shard_open_instance(&runtime, turn_state.as_ref(), &mut scope, instance, &app_id).await;
    let mut open = ShardOpen { mounted_at: None, completed: false, fault: None, log: Vec::new(), report: String::new(), peak_work: 0, shell_pages: 0, document_pages: None, surfaced: 0, surfaces: Vec::new(), shell: ShardShell::default() };
    shard_request_declared_surfaces(&runtime, turn_state.as_ref(), &mut scope, instance, &definition, locales, "fresh", &mut open).await;
    assert!(open.surfaces.is_empty(), "declared windows that published no surface or one the shell rejects before any document is mounted:\n{}", open.surfaces.join("\n"));
    let Some(bytes) = bytes else {
        fuel.settle(scope.cx());
        shard_hide_declared_surfaces(&runtime, turn_state.as_ref(), &mut scope, instance, &definition, locales).await;
        shard_close_instance(&runtime, turn_state.as_ref(), &mut scope, lifetime).await;
        drop(std::mem::take(&mut open.shell));
        return open;
    };
    let mut command_lifetime = None;
    let descriptor = MediaArtifactDescriptor { edge_id: None, port_id: Some(semio_plugin::NATURAL_FILE_PORT.into()), kind_id: Some(format_kind.clone()), media_type: None, blob_hash: None, wire: MediaWireFormat::Binary { format_kind } };
    let seq = 512;
    let command = semio_os_kernel::AppCommand::MediaIn { seq, port: semio_plugin::NATURAL_FILE_PORT.into(), descriptor: semio_os_kernel::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&descriptor)), data: bytes.to_vec() };
    let encoded = semio_os_kernel::encode_app_command(&command).await.expect("the MediaIn command encodes");
    let mut envelopes = CommandEnvelopeSet::try_new().expect("fixed command batch authority");
    envelopes.try_push(CommandEnvelope { instance, seq, command: encoded }).unwrap_or_else(|(fault, _)| panic!("admit MediaIn: {fault:?}"));
    let batch = CommandBatch::try_new(seq, envelopes).unwrap_or_else(|(fault, _)| panic!("admit MediaIn batch: {fault:?}"));
    let mut driver = CommandBatchDriver::new(seq, batch);
    let mut carried = driver.next_page().expect("the host owner produces its first page");
    let mut acks = std::collections::VecDeque::<Vec<u8>>::new();
    let mut delivered = std::collections::BTreeSet::<Vec<u8>>::new();
    let mut patch_acks = std::collections::VecDeque::<semio_plugin::kernel::Event>::new();
    let started = std::time::Instant::now();
    while open.log.len() < turn_limit && started.elapsed() < wall_limit {
        drop(command_lifetime.take());
        command_lifetime = Some(laws::arm_host_lifetime(scope.cx()));
        let mut shell_event = patch_acks.pop_front().or_else(|| acks.pop_front().map(|payload| semio_plugin::kernel::Event::Message { source: semio_plugin::kernel::MessageEndpoint::Shell { instance: semio_plugin::kernel::PluginInstanceId(instance.to_string()) }, payload }));
        let (result, turn) = match shard_turn(&runtime, turn_state.as_ref(), &mut scope, &mut shell_event, &mut carried).await {
            Ok(next) => next,
            Err(cause) => { open.report = cause.to_string(); break }
        };
        match shell_event {
            Some(semio_plugin::kernel::Event::Message { payload, .. }) => acks.push_front(payload),
            Some(unconsumed @ semio_plugin::kernel::Event::PatchAck { .. }) => patch_acks.push_front(unconsumed),
            _ => {}
        }
        if let Some(receipt) = result.ui_patch_receipt {
            for patch in result.ui_patches.iter() { patch_acks.push_back(semio_plugin::kernel::Event::PatchAck { receipt, surface: patch.surface.as_ref().to_string(), revision: patch.revision.0 }) }
        }
        for effect in &result.effects {
            if let semio_plugin::kernel::Effect::SendMessage { target: semio_plugin::kernel::MessageEndpoint::Shell { .. }, payload  , .. } = effect {
                if let Some(ack) = shell_ack_of(payload) { assert!(delivered.insert(ack.clone()), "the shell received the typed-operation result page {ack:?} twice"); open.shell_pages += 1; acks.push_back(ack) }
            }
        }
        open.log.push(turn);
        let live = runtime.instances.borrow().get(instance).and_then(|cell| cell.host_instance().map(|guard| guard.app.has_pending_typed_operations())).unwrap_or(false);
        if open.mounted_at.is_none() && live { open.mounted_at = Some(open.log.len()) }
        match result.command_ingress {
            CommandIngressStatus::CommandComplete(_) => { open.completed = true; break },
            CommandIngressStatus::Fault { fault, .. } => { open.fault = Some(String::from_utf8_lossy(&fault).into_owned()); break },
            ref accepted @ (CommandIngressStatus::PageAccepted(_) | CommandIngressStatus::Backpressure(_)) => {
                driver.observe(accepted, semio_plugin::kernel::COMMAND_PAGE_MAXIMUM_BYTES).expect("the host owner accepts the status its own page produced");
                carried = driver.next_page().ok().flatten();
            }
            _ => {}
        }
    }
    fuel.settle(scope.cx());
    open.peak_work = fuel.peak_turn_work();
    drop(command_lifetime);
    open.document_pages = runtime.instances.borrow().get(instance).and_then(|cell| cell.host_instance().map(|mut guard| pages(&mut guard.app)));
    if open.report.is_empty() {
        open.report = runtime.instances.borrow().get(instance).and_then(|cell| cell.host_instance().map(|guard| guard.app.typed_operation_diagnostic())).unwrap_or_default();
    }
    if open.completed { shard_request_declared_surfaces(&runtime, turn_state.as_ref(), &mut scope, instance, &definition, locales, "mounted", &mut open).await }
    assert!(open.surfaces.is_empty(), "declared windows that published no surface or one the shell rejects:\n{}", open.surfaces.join("\n"));
    if open.completed {
        let instances = runtime.instances.borrow();
        let mut guard = instances.get(instance).and_then(|cell| cell.host_instance()).expect("the mounted instance is hosted");
        mounted(&mut guard.app, &mut scope).await;
    }
    if !open.completed && open.fault.is_none() { eprintln!("MediaIn unsettled after {} of {turn_limit} turns, {:?} elapsed: {}", open.log.len(), started.elapsed(), shard_census(&open)) }
    shard_hide_declared_surfaces(&runtime, turn_state.as_ref(), &mut scope, instance, &definition, locales).await;
    shard_close_instance(&runtime, turn_state.as_ref(), &mut scope, lifetime).await;
    drop(std::mem::take(&mut open.shell));
    assert!(open.completed || open.fault.is_some(), "MediaIn neither completed nor faulted within {turn_limit} turns: {}", shard_census(&open));
    open
}
/// 📂️ The census a stalled shard open prints: how many turns ended in which ingress and turn status.
pub fn shard_census(open: &ShardOpen) -> String {
    let mut census = std::collections::BTreeMap::<String, usize>::new();
    for turn in &open.log { *census.entry(format!("{} / {} / {}", turn.ingress.split('(').next().unwrap_or(&turn.ingress), turn.status, turn.sources)).or_default() += 1; }
    let idle = open.log.iter().filter(|turn| turn.spent == 0 && turn.fuel_used == 0 && turn.retained == semio_framework_value::RetainedCloneProgress::default()).count();
    let wall: Vec<u128> = open.log.chunks((open.log.len() / 8).max(1)).map(|chunk| chunk.iter().map(|turn| turn.wall_us).sum::<u128>() / chunk.len() as u128).collect();
    format!("{} turns ({idle} idle), mean wall us per eighth {wall:?}, mounted at {:?}, census {census:?}, last {:?}, app: {}", open.log.len(), open.mounted_at, open.log.iter().rev().take(3).collect::<Vec<_>>(), open.report)
}
/// 📂️ LAW: `AppCommand::MediaIn` of a small PDF to a freshly created instance, driven turn by turn through the real `PluginRuntime` under the shard budget (wide grant) or the interactive per-turn grant, receives its descriptor, payload and metadata, mounts its import within [`SHARD_MOUNT_TURN_LIMIT`] turns and completes within [`SHARD_MEDIA_IN_TURN_LIMIT`]. A typed receive advances as many actions per turn as the grant and fuel admit, so the receive no longer costs one host turn per action (the shell's 25 to 250 ms backoff per quiet turn made the old custody look hung).
pub async fn shard_media_in_law(interactive_grant: bool) {
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let open = shard_media_in_open(pdf17_shard_host, Some(input), SHARD_MEDIA_IN_TURN_LIMIT, interactive_grant, &[], pdf17_document_pages, async |_, _| {}).await;
    assert!(open.fault.is_none(), "MediaIn faulted: {:?}", open.fault);
    let mounted = open.mounted_at.unwrap_or_else(|| panic!("MediaIn did not reach its mount: {}", shard_census(&open)));
    assert!(mounted <= SHARD_MOUNT_TURN_LIMIT, "MediaIn needed {mounted} turns to reach its mount (limit {SHARD_MOUNT_TURN_LIMIT}): {}", shard_census(&open));
    assert!(open.completed && open.log.len() <= SHARD_MEDIA_IN_TURN_LIMIT, "MediaIn did not complete within {SHARD_MEDIA_IN_TURN_LIMIT} turns: {}", shard_census(&open));
    assert!(open.peak_work <= SHARD_TURN_WORK_BOUND, "one MediaIn turn spent {} work units: {}", open.peak_work, shard_census(&open));
    assert!(open.shell_pages > 0, "the shell received no typed-operation result page: {}", shard_census(&open));
    assert_eq!(open.document_pages, Some(2), "the opened document is not visible in the app: {}", shard_census(&open));
}
/// 🗃️ Reads the document archive and loads it back into the same instance, as the browser's first persistence of an opened file does: `keepProgramDocument` reads the archive (`readAppDocumentArchive`), writes it to the local catalog and attaches the document, whose attachment lane loads the stored archive back into the instance (`loadAppDocumentArchive`).
pub async fn reload_document_archive(app: &mut PdfApp, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope) {
    use semio_plugin::{artifact_app_laws as laws, PluginApp};
    let archive = PluginApp::document_archive(&*app).await.expect("the opened document reads as one archive");
    laws::admit_document_archive_load(app, laws::LAW_DOCUMENT_LOAD_OPERATION, archive, scope.cx()).expect("the archive load is admitted");
    laws::settle_document_archive_load(app, laws::LAW_DOCUMENT_LOAD_OPERATION, &mut laws::fixture_identity(), scope.cx()).await.expect("the archive loads back into the instance");
}
pub type Shard14App = semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<crate::editor::pdf14::Pdf14Editor>>;
pub fn pdf14_shard_host() -> ShardHost<Shard14App> { shard_host!(crate::editor::pdf14::Pdf14Editor, crate::editor::pdf14::create_pdf14_editor()) }
pub fn pdf14_document_pages(app: &mut Shard14App) -> usize { app.snapshot().expect("the opened PDF is ready").pages.len() }
/// 🪟️ LAW: every window kind an editor declares publishes its surface when the shell requests it through `Event::SurfaceVisible` in default-layout order, in English and German, on a fresh instance before any document is mounted and again after `MediaIn` mounted `bytes`. A declared window that cannot render fails here instead of stopping the browser boot.
pub async fn every_declared_window_publishes_its_surface<PA: semio_plugin::PluginApp>(host: fn() -> ShardHost<PA>, bytes: &[u8], pages: fn(&mut PA) -> usize) {
    use semio_ui_locale::Locale;
    let windows = declared_windows(&host().definition).len();
    let open = shard_media_in_open(host, Some(bytes), SHARD_MEDIA_IN_TURN_LIMIT, false, &[Locale::En, Locale::De], pages, async |_, _| {}).await;
    assert!(open.completed && open.fault.is_none(), "MediaIn did not mount the document: {:?} {}", open.fault, shard_census(&open));
    assert!(open.surfaces.is_empty(), "declared windows that published no surface:\n{}", open.surfaces.join("\n"));
    assert_eq!(open.surfaced, 2 * 2 * windows, "every declared window publishes once per locale before and after the mount");
}
/// 💾️ Saves the edited document through the registered native Save handle and downloads its segmented output pages.
pub async fn save_natural_bytes(app: &mut semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<Pdf17Editor>>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, instance_id: u32, format_kind: &str, media_type: &str, upkeep: bool) -> Vec<u8> {
    save_natural_bytes_under(app, scope, instance_id, format_kind, media_type, upkeep, None).await
}
/// 💾️ Runs one registered Save to its downloaded bytes; with `browser` every submission and poll turn is issued the browser's fresh fuel and the shipped interactive grants instead of the fixture's lifetime stock.
pub async fn save_natural_bytes_under(app: &mut semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<Pdf17Editor>>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, instance_id: u32, format_kind: &str, media_type: &str, upkeep: bool, browser: Option<(u64, semio_framework_value::RetainedCloneGrant)>) -> Vec<u8> {
    save_natural_bytes_with_checkpoints(app, scope, instance_id, format_kind, media_type, upkeep, browser).await.0
}

/// 📊️ Returns the distinct applied checkpoint byte counts observed on the registered Original Save.
pub async fn save_natural_bytes_with_checkpoints(app: &mut semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<Pdf17Editor>>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, instance_id: u32, format_kind: &str, media_type: &str, upkeep: bool, browser: Option<(u64, semio_framework_value::RetainedCloneGrant)>) -> (Vec<u8>, Vec<u64>) {
    use semio_plugin::{artifact_app_laws as laws, PluginApp};
    let revision = app.document_base_revision().expect("edited document revision");
    let document = app.document_identity().expect("edited document identity");
    app.bind_instance_id(instance_id).await;
    let mut submitted = None;
    let mut save_turns = 0usize;
    let (save_fuel, save_grant) = browser.unwrap_or_else(|| (laws::OriginalFixtureCaller::turn_fuel(), scope.cx().retained_grant()));
    for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
        laws::fixture_renew_turn(scope.cx(), save_fuel, save_grant).expect("PDF Save submission turn is funded");
        save_turns += 1;
        if app.submit_media_export_checked(semio_plugin::NATURAL_FILE_PORT, &document, revision, None, &mut submitted, scope.cx()).await.expect("checked PDF Save submission") { break }
        if upkeep { app.maintenance_step(scope.cx(), semio_s_artifact_stdio_contract::testing::mounted_policy().close).expect("PDF upkeep is funded between Save turns"); }
    }
    let handle = submitted.unwrap_or_else(|| panic!("registered PDF Save handle after {save_turns} turns: {}", app.typed_operation_diagnostic()));
    assert_eq!(handle.parent_document_id.as_str(), document.as_str());
    let mut completed = None;
    let mut checkpoints = Vec::new();
    for _ in 0..laws::OriginalFixtureCaller::maximum_turns() {
        if browser.is_some() { laws::fixture_renew_turn(scope.cx(), save_fuel, save_grant).expect("PDF Save poll turn is funded"); }
        match laws::poll_fixture_media_export(app, &handle, scope.cx()).await.expect("registered PDF Save poll") {
            semio_plugin::ArtifactMediaExportPoll::Running { applied_progress, .. } => {
                if applied_progress != 0 && checkpoints.last().copied() != Some(applied_progress) {
                    checkpoints.push(applied_progress);
                }
            },
            semio_plugin::ArtifactMediaExportPoll::Complete(result) => { completed = Some(result); break },
            other => panic!("registered PDF Save did not produce its segmented output: {other:?}"),
        }
    }
    let result = completed.unwrap_or_else(|| panic!("registered PDF Save completes within {} turns: {}", laws::OriginalFixtureCaller::maximum_turns(), app.typed_operation_diagnostic()));
    assert_eq!(result.schema, format_kind);
    assert_eq!(result.mime_type, media_type);
    let status = laws::retain_fixture_media_export_result(app, &handle, result, scope.cx()).await.expect("PDF Save publishes download status");
    assert_eq!(status.port, semio_plugin::NATURAL_FILE_PORT);
    let mut bytes = Vec::new();
    let mut terminal = false;
    type Output = semio_plugin::ArtifactOutputChunks;
    for _ in 0..=(Output::MAXIMUM_TOTAL_BYTES / Output::CHUNK_BYTES) {
        if browser.is_some() { laws::fixture_renew_turn(scope.cx(), save_fuel, save_grant).expect("PDF Save download turn is funded"); }
        if let Some(chunk) = laws::take_fixture_media_export_chunk(app, &handle, &mut terminal, scope.cx()).await.expect("PDF Save download page") {
            assert!(!chunk.is_empty() && chunk.len() <= Output::CHUNK_BYTES);
            bytes.extend_from_slice(&chunk);
        }
        if terminal { break }
    }
    assert!(terminal, "PDF Save downloads a terminal page sequence");
    assert_eq!(bytes.len() as u64, status.total_bytes);
    assert_eq!(app.document_base_revision().unwrap(), revision);
    assert_eq!(app.document_identity().as_deref(), Some(document.as_str()));
    (bytes, checkpoints)
}
pub type PdfApp = semio_plugin::VcsArtifactApp<semio_plugin::EditorApp<Pdf17Editor>>;
pub type PdfEdit = (&'static str, semio_framework_value::DslValue);
/// ✏️ The title edit the PDF shell dispatches for the Info panel.
pub fn title_edit(value: &str) -> PdfEdit {
    let text = |value: &str| semio_framework_value::DslValue::String(value.into());
    ("set-info-field", semio_framework_value::DslValue::object([("object".into(), text("title")), ("field".into(), text("text")), ("value".into(), text(value))]))
}
/// ✏️ The insert-text edit of a one-based page at the usual body position.
pub fn insert_text_edit(page: f64, value: &str) -> PdfEdit {
    insert_text_edit_at(page, 72.0, 700.0, value)
}
pub fn insert_text_edit_at(page: f64, x: f64, y: f64, value: &str) -> PdfEdit {
    let number = |value: f64| semio_framework_value::DslValue::float(value);
    ("insert-text", semio_framework_value::DslValue::object([("page".into(), number(page)), ("x".into(), number(x)), ("y".into(), number(y)), ("height".into(), number(12.0)), ("text".into(), semio_framework_value::DslValue::String(value.into()))]))
}
/// 🧭️ Dispatches one PDF 1.7 document edit verb the way the shell does: as the whole-artifact command the editor declares, addressed to the app.
pub async fn dispatch_pdf_command<P: semio_plugin::PluginApp>(app: &mut P, verb: &str, args: Option<semio_framework_value::DslValue>, meta: &semio_plugin::ActionMeta, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx: &mut semio_framework_job::StepContext<'_>, close: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<semio_plugin::InvocationResult, semio_framework_job::OriginalTurnFailure> {
    let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "stdio".into(), app_id: "s.stdio.pdf@1.7/*#editor".into() }, command_id: verb.into() };
    semio_plugin::artifact_app_laws::dispatch_fixture_command(app, &address, args, None, meta, identity, cx, close).await
}
/// ✏️ Dispatches each edit through the registered app and settles it before the next one.
pub async fn edit_open_pdf(app: &mut PdfApp, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, edits: Vec<PdfEdit>) {
    edit_instance_pdf(app, scope, semio_plugin::artifact_app_laws::meta("local").instance_id, edits).await
}
/// ✏️ Dispatches each edit as the app instance `instance_id` (a runtime-hosted instance refuses commands addressed to another) and settles it before the next one.
pub async fn edit_instance_pdf(app: &mut PdfApp, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, instance_id: u32, edits: Vec<PdfEdit>) {
    use semio_plugin::artifact_app_laws as laws;
    let meta = semio_plugin::ActionMeta { instance_id, ..laws::meta("local") };
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    for (action, args) in edits {
        semio_plugin::with_authoring_identity!(|identity| dispatch_pdf_command(
            app, action, Some(args.clone()), &meta, &mut identity, scope.cx(), policy.close
        ).await).unwrap_or_else(|fault| panic!("{action} dispatch refused: {fault:?}"));
        semio_plugin::with_authoring_identity!(|identity| laws::settle_registered_typed_operation(
            app, meta.instance_id, policy, &mut identity, scope.cx()
        ).await).unwrap_or_else(|fault| panic!("{action} settlement refused: {fault:?}"));
    }
}
/// 📎️ The saved file starts with every byte of its base and adds a bounded section.
pub fn assert_appended(base: &[u8], saved: &[u8], limit: usize) {
    assert!(saved.starts_with(base), "the saved file must keep every byte of its base");
    assert!(saved.len() > base.len(), "the edit must append a section");
    assert!(saved.len() - base.len() < limit, "the appended section took {} bytes", saved.len() - base.len());
}
/// 🗃️ The file the local custody holds for an open document, whole.
pub fn custody_file(app: &mut PdfApp) -> Option<Vec<u8>> {
    use crate::standards::v1_7::subsets::base::io::import::original_custody as custody;
    use semio_plugin::PluginApp;
    use semio_framework_value::ByteReadSource;
    let digest = custody::objects_digest(&app.snapshot().unwrap().objects);
    let held = custody::find(&digest, &app.document_identity().unwrap())?;
    let mut bytes = vec![0u8; held.file.byte_len()];
    assert_eq!(held.file.read_bytes(0, &mut bytes), bytes.len());
    Some(bytes)
}
pub fn large_pdf(spec: &serde_json::Value) -> Vec<u8> {
    use std::io::Write;
    let pages = spec["pageCount"].as_u64().unwrap() as usize;
    let lines = spec["segmentCount"].as_u64().unwrap() as usize;
    let font = spec.get("font");
    let first_page = if font.is_some() { 5 } else { 3 };
    let page_stride = if font.is_some() { 3 } else { 2 };
    let kids = (0..pages).map(|page| format!("{} 0 R", first_page + page * page_stride)).collect::<Vec<_>>().join(" ");
    let mut rows = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        format!("<< /Type /Pages /Kids [{kids}] /Count {pages} >>").into_bytes(),
    ];
    if let Some(font) = font {
        let face = font["face"].as_str().unwrap();
        let encoding = font["encoding"].as_str().unwrap();
        let name = font["name"].as_str().unwrap();
        rows.push(format!("<< /Type /Font /Subtype /Type1 /BaseFont /{face} /Encoding /{encoding} >>").into_bytes());
        rows.push(format!("<< /Font << /{name} 3 0 R >> >>").into_bytes());
    }
    for page in 0..pages {
        let mut content = b"q 0.2 0.3 0.4 RG 0.5 w\n".to_vec();
        for index in 0..lines {
            let at = 20 + index * 6;
            writeln!(content, "{at} 40 m {at} {} l", 400 + page).unwrap();
        }
        content.extend_from_slice(b"S Q\n");
        let contents = rows.len() + 2;
        let contents_and_resources = if font.is_some() {
            format!("/Resources 4 0 R /Contents [{contents} 0 R {} 0 R]", contents + 1)
        } else {
            format!("/Contents {contents} 0 R")
        };
        rows.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 360 480] {contents_and_resources} >>").into_bytes());
        if let Some(font) = font {
            let name = font["name"].as_str().unwrap();
            let label = pdf_page_label(spec, page);
            rows.push(pdf_fixture_stream(format!("BT /{name} 11 Tf 48 416 Td ({label}) Tj ET\n").as_bytes()));
        }
        rows.push(pdf_fixture_stream(&content));
    }
    pdf_fixture_file(rows)
}
pub fn pdf_fixture_file(rows: Vec<Vec<u8>>) -> Vec<u8> {
    use std::io::Write;
    let mut output = b"%PDF-1.7\n".to_vec();
    let positions: Vec<_> = rows.into_iter().enumerate().map(|(index, row)| {
        let position = output.len();
        writeln!(output, "{} 0 obj", index + 1).unwrap();
        output.extend(row);
        output.extend_from_slice(b"\nendobj\n");
        position
    }).collect();
    let offset = output.len();
    let size = positions.len() + 1;
    write!(output, "xref\n0 {size}\n0000000000 65535 f \n").unwrap();
    for position in positions { writeln!(output, "{position:010} 00000 n ").unwrap(); }
    write!(output, "trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{offset}\n%%EOF\n").unwrap();
    output
}
pub fn pdf_fixture_stream(content: &[u8]) -> Vec<u8> {
    let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
    stream.extend_from_slice(content);
    stream.extend_from_slice(b"endstream");
    stream
}
pub fn pdf_page_label(spec: &serde_json::Value, index: usize) -> String {
    let label = spec["labelPrefix"].as_str().unwrap();
    let pages = spec["pageCount"].as_u64().unwrap();
    format!("{label} {:02} of {pages}", index + 1)
}
pub fn qpdf_accepts(bytes: &[u8], name: &str) {
    let path = std::env::temp_dir().join(format!("semio-{name}-{}.pdf", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    let output = std::process::Command::new("qpdf").arg("--check").arg(&path).output();
    let _ = std::fs::remove_file(&path);
    match output {
        Ok(output) => assert!(output.status.success(), "qpdf --check refused the saved PDF: {}", String::from_utf8_lossy(&output.stderr)),
        Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "qpdf could not run: {error}"),
    }
}
pub fn sampled_fixture_bytes(spec: &serde_json::Value, mixed: bool) -> (Vec<u8>, Vec<(u32, Vec<u8>)>) {
    use serde_json::Value;
    let dimensions = |key| serde_json::from_value::<[usize; 2]>(spec[key].clone()).unwrap();
    let [width, height] = dimensions("imageSize");
    let [page_width, page_height] = dimensions("pageSize");
    let [x, y] = dimensions("imageOrigin");
    let images = spec["images"].as_array().unwrap();
    let samples = |image: &Value| {
        let quadrants: [Vec<u8>; 4] = serde_json::from_value(image["samples"].clone()).unwrap();
        let row = |index: usize| [quadrants[index].repeat(width / 2), quadrants[index + 1].repeat(width / 2)].concat();
        [row(0).repeat(height / 2), row(2).repeat(height / 2)].concat()
    };
    let source_samples: Vec<_> = images.iter().map(|image| (8, samples(image))).collect();
    let resources = |image: &Value| {
        let name = image["name"].as_str().unwrap();
        let object = image["object"].as_u64().unwrap();
        let font = if mixed { "/Font << /F1 15 0 R >> " } else { "" };
        format!("<< {font}/XObject << /{name} {object} 0 R >> >>")
    };
    let page = |contents, entry: &str| {
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {page_width} {page_height}] /Contents {contents} 0 R{entry} >>").into_bytes()
    };
    let stream = |fields: &str, body: &[u8]| {
        let mut stream = format!("<< /Length {}{fields} >>\nstream\n", body.len()).into_bytes();
        stream.extend_from_slice(body);
        stream.extend_from_slice(b"\nendstream");
        stream
    };
    let content = |image: &Value, index: usize| {
        let name = image["name"].as_str().unwrap();
        let mut body = format!("q {width} 0 0 {height} {x} {y} cm /{name} Do Q\n");
        if mixed {
            let text = spec["mixedText"][index].as_str().unwrap();
            body.push_str(&format!("BT /F1 12 Tf 20 102 Td ({text}) Tj ET\n"));
        }
        stream("", body.as_bytes())
    };
    let picture = |index: usize| {
        let image = &images[index];
        let space = image["space"].as_str().unwrap();
        let mut fields = format!(" /Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /{space} /BitsPerComponent 8");
        let samples = &source_samples[index].1;
        let body = if let Some(filter) = image["filter"].as_str() {
            fields.push_str(&format!(" /Filter /{filter}"));
            fixture_stored_zlib(samples)
        } else { samples.clone() };
        stream(&fields, &body)
    };
    let mut rows = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        format!("<< /Type /Pages /Kids [3 0 R 6 0 R 9 0 R 13 0 R] /Count 4 /Resources {} >>", resources(&images[0])).into_bytes(),
        page(4, ""), content(&images[0], 0), picture(0),
        page(7, &format!(" /Resources {}", resources(&images[1]))), content(&images[1], 1), picture(1),
        page(12, " /Resources 10 0 R"), resources(&images[2]).into_bytes(), picture(2), content(&images[2], 2),
        page(14, ""), content(&images[0], 3),
    ];
    if mixed {
        rows.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec());
    }
    (pdf_fixture_file(rows), source_samples)
}
pub fn fixture_stored_zlib(samples: &[u8]) -> Vec<u8> {
    let length = u16::try_from(samples.len()).unwrap();
    let mut out = vec![0x78, 0x01, 0x01];
    out.extend_from_slice(&length.to_le_bytes());
    out.extend_from_slice(&(!length).to_le_bytes());
    out.extend_from_slice(samples);
    let (a, b) = samples.iter().fold((1u32, 0u32), |(a, b), byte| {
        let a = (a + u32::from(*byte)) % 65_521;
        (a, (b + a) % 65_521)
    });
    out.extend_from_slice(&((b << 16) | a).to_be_bytes());
    out
}
/// 🐚️ The browser shell's side of a runtime-hosted PDF instance: its queued events (crossings first, then the acknowledgements of the typed-operation result pages it received), and every other effect a turn handed it.
pub struct ShellSide { pub instance: u32, pub events: std::collections::VecDeque<semio_plugin::kernel::Event>, pub effects: Vec<semio_plugin::kernel::Effect> }
impl ShellSide {
    /// 🔄️ One reactor turn with the next queued event and the offered command page; an event the turn did not consume stays first in line, every result page is acknowledged on a later turn.
    pub async fn turn(&mut self, runtime: &semio_plugin::plugin_runtime::PluginRuntime<ShardApp>, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, page: &mut Option<(semio_plugin::kernel::CommandPageCursor, semio_plugin::kernel::FixedCommandPage)>) -> semio_plugin::kernel::CommandIngressStatus {
        use semio_plugin::kernel::{CommandIngressStatus, Effect, Event, MessageEndpoint, PluginInstanceId};
        let mut event = self.events.pop_front();
        let (mut result, _) = shard_turn(runtime, turn_state.as_ref(), scope, &mut event, page).await.expect("the shell turn is funded");
        if let Some(event) = event { self.events.push_front(event) }
        for effect in std::mem::take(&mut result.effects) {
            match effect {
                Effect::SendMessage { target: MessageEndpoint::Shell { .. }, ref payload  , .. } if shell_ack_of(payload).is_some() => {
                    let payload = shell_ack_of(payload).expect("typed-operation page");
                    self.events.push_back(Event::Message { source: MessageEndpoint::Shell { instance: PluginInstanceId(self.instance.to_string()) }, payload });
                }
                effect => self.effects.push(effect),
            }
        }
        std::mem::replace(&mut result.command_ingress, CommandIngressStatus::Idle)
    }

    /// ⏳️ Turns until the instance's store constructor has settled, it has no pending typed operation and the shell no unsent acknowledgement.
    pub async fn settle(&mut self, runtime: &semio_plugin::plugin_runtime::PluginRuntime<ShardApp>, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope) {
        use semio_plugin::PluginApp as _;
        for _ in 0..SHARD_STALL_TURNS {
            if self.events.is_empty() && !shell_host(runtime, self.instance, |app| app.has_pending_typed_operations() || app.store_constructor_is_pending()) { return }
            self.turn(runtime, turn_state.as_ref(), scope, &mut None).await;
        }
        panic!("the PDF instance did not settle: {}", shell_host(runtime, self.instance, |app| app.typed_operation_diagnostic()));
    }

    /// 📤️ Crosses one original-media frame like `createOriginalMediaExchange`: offers it until its exact receipt answers, keeps turning without an offer while the receipt is pending, offers it again on `Retry`, and returns the final result.
    pub async fn cross(&mut self, runtime: &semio_plugin::plugin_runtime::PluginRuntime<ShardApp>, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, phase: semio_plugin::kernel::OriginalMediaWirePhase, page_index: Option<u32>, offer: impl Fn() -> (Option<semio_plugin::kernel::Event>, Option<(semio_plugin::kernel::CommandPageCursor, semio_plugin::kernel::FixedCommandPage)>)) -> semio_plugin::kernel::OriginalMediaWireResult {
        use semio_plugin::{PluginApp as _, kernel::{CommandIngressStatus, OriginalMediaWireResult as Result}};
        let mut page = None;
        let mut offering = true;
        for _ in 0..SHARD_STALL_TURNS {
            if offering {
                let (event, offered) = offer();
                if let Some(event) = event { self.events.push_front(event) }
                page = offered;
                offering = false;
            }
            match self.turn(runtime, turn_state.as_ref(), scope, &mut page).await {
                CommandIngressStatus::OriginalMediaAck(ack) if ack.phase == phase && ack.page_index == page_index => match ack.result {
                    Result::Pending => page = None,
                    Result::Retry => offering = true,
                    result => return result,
                },
                CommandIngressStatus::Fault { fault, .. } => panic!("original media {phase:?} faulted: {}", String::from_utf8_lossy(&fault)),
                _ => {}
            }
        }
        panic!("original media {phase:?} received no final receipt: {}", shell_host(runtime, self.instance, |app| app.typed_operation_diagnostic()));
    }

    /// 🖼️ Sends one picked file under the published `originalMedia` capsule exactly as `sendOriginalMedia` does (begin, 4 KiB pages, complete; cancel after a refused or stale frame) and returns the first result that is not `Accepted`, or `Accepted` once the complete receipt is accepted.
    pub async fn pick(&mut self, runtime: &semio_plugin::plugin_runtime::PluginRuntime<ShardApp>, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, capsule: &semio_framework_value::DslValue, seq: u64, name: &str, media_type: &str, bytes: &[u8]) -> semio_plugin::kernel::OriginalMediaWireResult {
        use semio_plugin::kernel::{CommandPageCursor, Event, FixedCommandPage, OriginalMediaControlEvent, OriginalMediaWireControl as Control, OriginalMediaWireLoan, OriginalMediaWirePhase as Phase, OriginalMediaWireResult as Result};
        let request = capsule.get("originalMedia").expect("the published picker carries its original-media capsule");
        let loan: OriginalMediaWireLoan = semio_framework_value::FromValue::from_value(request.get("loan").expect("capsule loan").clone()).expect("public wire loan");
        let kind = u8::try_from(request.get("kind").and_then(semio_framework_value::DslValue::as_u64).expect("capsule kind")).unwrap();
        let extent = u32::try_from(bytes.len()).unwrap();
        let generation = u64::from_str_radix(&loan.generation, 16).expect("hexadecimal loan generation");
        let owner = u64::from(self.instance);
        let control = |control: Control| Event::OriginalMediaControl(OriginalMediaControlEvent { loan: loan.clone(), owner, seq, kind, extent, control });
        let pages = bytes.chunks(semio_plugin::kernel::COMMAND_PAGE_MAXIMUM_BYTES).collect::<Vec<_>>();
        let result = 'transfer: {
            let begun = self.cross(runtime, turn_state.as_ref(), scope, Phase::Begin, None, || (Some(control(Control::Begin { name: name.into(), media_type: media_type.into() })), None)).await;
            if begun != Result::Accepted { break 'transfer begun }
            for (index, chunk) in pages.iter().enumerate() {
                let index = u32::try_from(index).unwrap();
                let cursor = CommandPageCursor { owner, generation, command_index: 0, command_count: 1, instance: self.instance, seq, kind, page_index: index, page_count: u32::try_from(pages.len()).unwrap(), item_count: 1, metadata: extent };
                let offer = || {
                    let mut body = [0u8; semio_plugin::kernel::COMMAND_PAGE_MAXIMUM_BYTES];
                    body[..chunk.len()].copy_from_slice(chunk);
                    (None, Some((cursor.clone(), FixedCommandPage::try_from_array(body, u32::try_from(chunk.len()).unwrap()).expect("one fixed command page"))))
                };
                let paged = self.cross(runtime, turn_state.as_ref(), scope, Phase::Page, Some(index), offer).await;
                if paged != Result::Accepted { break 'transfer paged }
            }
            self.cross(runtime, turn_state.as_ref(), scope, Phase::Complete, None, || (Some(control(Control::Complete { preview: false })), None)).await
        };
        if result != Result::Accepted {
            let retired = self.cross(runtime, turn_state.as_ref(), scope, Phase::Cancel, None, || (Some(control(Control::Cancel)), None)).await;
            assert!(matches!(retired, Result::Accepted | Result::Stale), "the shell retires a failed transfer: {retired:?}");
        }
        result
    }
}
/// 🏠️ Runs `read` on the host side of the live runtime instance, as the reactor does between turns.
pub fn shell_host<R>(runtime: &semio_plugin::plugin_runtime::PluginRuntime<ShardApp>, instance: u32, read: impl FnOnce(&mut ShardApp) -> R) -> R {
    let cell = runtime.instances.borrow().get(instance).cloned().expect("the live PDF instance");
    let mut host = cell.host_instance().expect("the PDF instance is not held by a turn");
    read(&mut host.app)
}
/// 📂️ Dispatches `action` to the runtime-hosted instance and turns until its typed operation settles; returns the `RequestFileOpen` effects the shell received meanwhile.
pub async fn shell_action(shell: &mut ShellSide, runtime: &semio_plugin::plugin_runtime::PluginRuntime<ShardApp>, turn_state: std::pin::Pin<&semio_plugin::reactor_turn_laws::ReactorTurnState>, scope: &mut semio_plugin::artifact_app_laws::OriginalFixtureScope, action: &str, args: semio_framework_value::DslValue, meta: &semio_plugin::ActionMeta) -> Vec<semio_plugin::kernel::Effect> {
    let cell = runtime.instances.borrow().get(shell.instance).cloned().expect("the live PDF instance");
    {
        let mut host = cell.host_instance().expect("the PDF instance is not held by a turn");
        semio_plugin::with_authoring_identity!(|identity| dispatch_pdf_command(
            &mut host.app, action, Some(args), meta, &mut identity, scope.cx(), semio_s_artifact_stdio_contract::testing::mounted_policy().close
        ).await).unwrap_or_else(|failure| panic!("{action} admission: {failure:?}"));
    }
    shell.settle(runtime, turn_state.as_ref(), scope).await;
    shell.effects.drain(..).filter(|effect| matches!(effect, semio_plugin::kernel::Effect::RequestFileOpen { .. })).collect()
}
/// 🔮️ What lopdf reads on every page: the text its projection extracts, and the counts of text-showing and XObject-painting operators.
pub fn reference_page_digest(bytes: &[u8]) -> Vec<(Vec<String>, usize, usize)> {
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::project_pdf_1_7;
    let projected: serde_json::Value = serde_json::from_str(&project_pdf_1_7(bytes).unwrap().to_string()).unwrap();
    projected["pages"].as_array().unwrap().iter().map(|page| {
        let text = page["text"].as_array().map(|items| items.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect()).unwrap_or_default();
        let operators = page["contentOperators"].as_array().cloned().unwrap_or_default();
        let count = |names: &[&str]| operators.iter().filter(|operator| operator.as_str().is_some_and(|name| names.contains(&name))).count();
        (text, count(&["Tj", "TJ", "'", "\""]), count(&["Do"]))
    }).collect()
}
/// 🪜️ Pack export work units one import step may spend: the natural-file contract's `max_work_units_per_step`.
pub const REAL_WORLD_UNITS_PER_STEP: usize = 4_096;
/// 🪜️ Import steps one host turn runs under the browser grant (measured: two to four).
pub const REAL_WORLD_STEPS_PER_TURN: usize = 2;
/// 📏️ Pack export work units per decoded stream byte: the typed snapshot is encoded by the bounded compressor and every unit is one fuel unit (institution diagram: 5,673,213 units for 343,228 decoded bytes, 16.5 measured, 1.25x allowed).
pub const REAL_WORLD_PACK_UNITS_PER_DECODED_BYTE: usize = 21;
/// 📏️ Host turns every real-world open may settle in regardless of its size: decode tail, lift, publish and close ladders (institution diagram: under 200 measured outside the Pack export).
pub const REAL_WORLD_BASE_TURNS: usize = 512;
/// ⏳️ Host turns a real-world open may settle in: the base plus the Pack export, whose fuel is proportional to the decoded stream bytes and is spent at most [`REAL_WORLD_UNITS_PER_STEP`] per step and [`REAL_WORLD_STEPS_PER_TURN`] steps per turn (institution diagram: 1,045 open and 1,130 reopen measured against 1,392).
pub const fn real_world_turn_limit(decoded: usize) -> usize {
    REAL_WORLD_BASE_TURNS + (REAL_WORLD_PACK_UNITS_PER_DECODED_BYTE * decoded).div_ceil(REAL_WORLD_UNITS_PER_STEP * REAL_WORLD_STEPS_PER_TURN)
}
/// 📏️ Bytes a real-world open may copy per byte of its encoded file: the file is read once through the byte lexers.
pub const REAL_WORLD_COPY_PER_BYTE: usize = 24;
/// 📏️ Bytes the lift may copy per decoded stream byte: the content program lexes, types and mirrors every decoded byte (site plan: 84 measured, run model of slice 7).
pub const REAL_WORLD_LIFT_PER_DECODED_BYTE: usize = 112;
/// 📏️ Bytes preparation may copy per decoded stream byte: the retained graph holds every stream decoded and scans it in runs (site plan: 74 measured).
pub const REAL_WORLD_PREPARE_PER_DECODED_BYTE: usize = 96;
/// 📏️ Bytes the Pack export may copy per decoded stream byte: the typed snapshot is about five raw Pack bytes per decoded byte, each costing the bounded compressor under five bytes per chain probe (the retained deflate law) and a source pull (site plan: 152 measured).
pub const REAL_WORLD_PACK_PER_DECODED_BYTE: usize = 192;
/// 📏️ Bytes every real-world open may copy regardless of its size: matching-window pages, close ladders and receipts.
pub const REAL_WORLD_BASE_COPY: usize = 4 << 20;
/// 🌍️ Opens a real-world document through the registered browser route (paged natural source, browser fuel, interactive grants) within turns and copy proportional to its file and its decoded streams, checks every typed lane against the cold reader and lopdf, edits the title and inserts text on page 1, saves append-only, checks the saved file with lopdf page by page, and reopens it through the same route; returns the cost of the first open. Saved files land in `SEMIO_PDF_REAL_WORLD_DIR` for the pymupdf oracle.
pub async fn real_world_round_trip(name: &str, input: &[u8], append_limit: usize) -> OpenCost {
    real_world_round_trip_with_limit(name, input, append_limit, None).await
}
/// 🛡️ Uses the existing finite original caller progress monitor for a real document round trip.
pub async fn real_world_round_trip_monitored(name: &str, input: &[u8], append_limit: usize) -> OpenCost {
    real_world_round_trip_with_limit(name, input, append_limit, Some(semio_plugin::artifact_app_laws::OriginalFixtureCaller::maximum_turns())).await
}
async fn real_world_round_trip_with_limit(name: &str, input: &[u8], append_limit: usize, monitored_limit: Option<usize>) -> OpenCost {
    use crate::standards::v1_7::subsets::base::io::import::decode_pdf;
    use semio_plugin::artifact_app_laws as laws;
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::{reference_navigation, reference_page_count, reference_page_fonts};

    let trace = std::env::var_os("SEMIO_PDF_ROUND_TRIP_TRACE").is_some().then(std::time::Instant::now);
    let phase = |label: &str| { if let Some(start) = trace { eprintln!("[pdf-round-trip] {name} +{:.3}s {label}", start.elapsed().as_secs_f64()); } };
    let codec = <Pdf17Editor as ArtifactEditor>::natural_file_codec().expect("PDF editor declares paired natural IO");
    let meta = laws::meta("local");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    phase("reference page count");
    let pages = reference_page_count(input).unwrap();
    phase("cold decode");
    let cold = decode_pdf(input).unwrap();
    phase("reference decoded streams");
    let decoded: usize = semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::reference_stream_bodies(input).unwrap().iter().map(Vec::len).sum();
    let turn_limit = monitored_limit.unwrap_or_else(|| real_world_turn_limit(decoded));
    let copy_limit = REAL_WORLD_BASE_COPY + REAL_WORLD_COPY_PER_BYTE * input.len() + (REAL_WORLD_LIFT_PER_DECODED_BYTE + REAL_WORLD_PREPARE_PER_DECODED_BYTE + REAL_WORLD_PACK_PER_DECODED_BYTE) * decoded;
    phase("admit original scope");
    let mut scope = laws::OriginalFixtureScope::admit();
    phase("registered open");
    let (mut app, cost) = try_open_registered_pdf_with(input.to_vec(), pages, &mut scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL, true, turn_limit).await.unwrap_or_else(|reason| panic!("{name}: {reason}"));
    println!("{name}: {} bytes; open {cost:?}", input.len());
    assert_eq!((REAL_WORLD_BASE_COPY, REAL_WORLD_COPY_PER_BYTE, REAL_WORLD_LIFT_PER_DECODED_BYTE + REAL_WORLD_PREPARE_PER_DECODED_BYTE + REAL_WORLD_PACK_PER_DECODED_BYTE), (4 << 20, 24, 400), "the open-copy bound is 4 MiB + 24 x file + 400 x decoded");
    println!("{name}: open copied {} of {copy_limit} bytes (4 MiB + 24 x {} + 400 x {decoded})", cost.copied_bytes, input.len());
    assert!(cost.copied_bytes <= copy_limit, "{name}: the open copied {} bytes, above {copy_limit} for a {}-byte file with {decoded} decoded stream bytes", cost.copied_bytes, input.len());
    phase("mounted and cold comparisons");
    let mounted = app.snapshot().unwrap().clone();
    assert_eq!(mounted.pages, cold.pages, "{name}: pages");
    assert_eq!((&mounted.fonts, &mounted.images, &mounted.forms), (&cold.fonts, &cold.images, &cold.forms), "{name}: resources");
    assert_eq!((&mounted.optional_content, &mounted.properties, &mounted.ext_g_states), (&cold.optional_content, &cold.properties, &cold.ext_g_states), "{name}: optional content and states");
    assert_eq!((&mounted.outlines, &mounted.named_destinations, &mounted.page_labels, &mounted.open_action), (&cold.outlines, &cold.named_destinations, &cold.page_labels, &cold.open_action), "{name}: navigation");
    assert_eq!((&mounted.info, &mounted.catalog_extra, &mounted.metadata), (&cold.info, &cold.catalog_extra, &cold.metadata), "{name}: document lanes");
    assert_eq!(mounted.admitted_stream_roles, cold.admitted_stream_roles, "{name}: roles");
    assert_eq!(mounted.objects, cold.objects, "{name}: retained objects");
    phase("reference fonts");
    let declared = reference_page_fonts(input).unwrap();
    for (page, fonts) in declared.iter().enumerate() {
        for (font, _, _) in fonts { assert!(mounted.fonts.iter().any(|typed| typed.id == *font), "{name}: page {page} font {font} is typed like lopdf declares it"); }
    }
    phase("reference input page digest");
    let before = reference_page_digest(input);
    phase("reference input navigation");
    let navigation = reference_navigation(input).unwrap();

    let cover = &mounted.pages[0];
    let [left, bottom, right, top] = cover.crop_box.unwrap_or(cover.media_box);
    let x = left + 72.0_f64.min((right - left) / 2.0);
    let y = bottom + 700.0_f64.min((top - bottom) - 24.0);
    phase("edit");
    edit_open_pdf(&mut app, &mut scope, vec![title_edit(&format!("Edited {name}")), insert_text_edit_at(1.0, x, y, "Hello")]).await;
    phase("natural save");
    let saved = save_natural_bytes(&mut app, &mut scope, meta.instance_id, &*codec.format_kind, &*codec.media_type, false).await;
    phase("saved output and append check");
    if let Some(directory) = std::env::var_os("SEMIO_PDF_REAL_WORLD_DIR") { std::fs::write(std::path::Path::new(&directory).join(format!("{}-saved.pdf", name.replace(' ', "-"))), &saved).unwrap(); }
    assert_appended(input, &saved, append_limit);
    phase("reference saved page count");
    assert_eq!(reference_page_count(&saved).unwrap(), pages, "{name}: lopdf reads every page of the saved file");
    phase("reference saved page digest");
    let after = reference_page_digest(&saved);
    assert_eq!(after[1..], before[1..], "{name}: lopdf reads every untouched page unchanged");
    assert_eq!((after[0].1, after[0].2), (before[0].1 + 1, before[0].2), "{name}: lopdf reads one more text operator and the same paints on page 1");
    phase("reference saved navigation");
    assert_eq!(reference_navigation(&saved).unwrap(), navigation, "{name}: lopdf reads every navigation lane unchanged");

    phase("admit reopen scope");
    let mut reopen_scope = laws::OriginalFixtureScope::admit();
    phase("registered reopen");
    let (mut reopened_app, reopen) = try_open_registered_pdf_with(saved, pages, &mut reopen_scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL, true, turn_limit).await.unwrap_or_else(|reason| panic!("{name}: reopen: {reason}"));
    println!("{name}: reopen {reopen:?}");
    phase("reopened assertions");
    let reopened = reopened_app.snapshot().unwrap().clone();
    assert_eq!(reopened.info.title.as_deref(), Some(format!("Edited {name}").as_str()));
    assert_eq!(reopened.pages[1..], mounted.pages[1..], "{name}: untouched pages");
    assert_eq!((&reopened.outlines, &reopened.named_destinations, &reopened.page_labels, &reopened.optional_content), (&mounted.outlines, &mounted.named_destinations, &mounted.page_labels, &mounted.optional_content), "{name}: retained lanes");
    assert_eq!((&reopened.images, &reopened.forms), (&mounted.images, &mounted.forms), "{name}: images and forms");
    for font in &mounted.fonts { assert!(reopened.fonts.contains(font), "{name}: {} is retained", font.id); }
    assert!(crate::editor::page::objects(&reopened).iter().any(|object| object.page == 0 && object.text == "Hello"), "{name}: inserted text");
    for (label, editor, caller) in [("close reopened", &mut reopened_app, &mut reopen_scope), ("close original", &mut app, &mut scope)] {
        phase(label);
        let cx = caller.cx();
        let stock = laws::OriginalFixtureCaller::event_stock();
        laws::fixture_succeed_event_stock(cx, stock).expect("the close event funds the existing source");
        laws::close_registered_fixture_app(editor, policy, cx).expect("the editor releases its document");
    }
    phase("complete");
    cost
}
/// 🏞️ Builds the neutral large one-image PDF and its exact decoded image samples from the schema-first law.
pub fn large_original_image_pdf(law: &serde_json::Value) -> (Vec<u8>, Vec<u8>) {
    let side = law["imageSide"].as_u64().unwrap() as usize;
    let media = law["mediaSide"].as_u64().unwrap();
    let gray = |index: usize| law["grayscale"][index].as_u64().unwrap() as u8;
    let half = side / 2;
    let rows = |left: u8, right: u8| [vec![left; half], vec![right; half]].concat();
    let (top, bottom) = (rows(gray(0), gray(1)), rows(gray(2), gray(3)));
    let image: Vec<u8> = (0..half).flat_map(|_| top.iter()).chain((0..half).flat_map(|_| bottom.iter())).copied().collect();
    let framed = |dictionary: &str, data: &[u8]| [format!("<< {dictionary} /Length {} >>\nstream\n", data.len()).as_bytes(), data, b"\nendstream"].concat();
    let objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Count 1 /Kids [3 0 R] >>".to_vec(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {media} {media}] /Contents 4 0 R /Resources << /XObject << /FixtureImage 5 0 R >> >> >>").into_bytes(),
        framed("", format!("q {media} 0 0 {media} 0 0 cm /FixtureImage Do Q\n").as_bytes()),
        framed(&format!("/Type /XObject /Subtype /Image /Width {side} /Height {side} /ColorSpace /DeviceGray /BitsPerComponent 8"), &image),
    ];
    let mut out = b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        out.extend_from_slice(object);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len() + 1).as_bytes());
    for offset in &offsets { out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes()); }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", offsets.len() + 1).as_bytes());
    (out, image)
}
/// 🏞️ Opens one PDF through the production paged natural-file decoder under a 16 MiB capacity grant and retires it on the bounded close path.
pub fn paged_pdf_snapshot(input: &[u8]) -> (PdfSnapshot, semio_plugin::artifact_app_laws::OriginalWorkFixture, usize) {
    paged_pdf_snapshot_under(input, semio_plugin::app::NATURAL_SOURCE_TOOL_CONTRACT, LARGE_IMAGE_DECODE_TURN_LIMIT)
}
/// 📥️ Admits the production paged decoder of `input` on a hosted fixture: every turn is issued the host's fresh fuel, so a large document is bounded by per-turn fuel and not by a one-time stock.
pub fn admit_paged_decoder(input: &[u8], contract: semio_plugin::ToolExecutionContract) -> (semio_plugin::artifact_app_laws::OriginalWorkFixture, Box<dyn semio_plugin::NaturalFileDecodeCursor<PdfSnapshot>>, semio_framework_value::RetainedCloneGrant) {
    use crate::standards::v1_7::subsets::base::io::import::admit_pdf_paged_natural_decode;
    use semio_framework_value::{paged::PagedBytes, RetainedCloneGrant};
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_plugin::{NaturalFileDecodeOwner, NaturalFilePagedSource};

    let granted = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;
    let mut scope = OriginalWorkFixture::hosted(semio_plugin::artifact_app_laws::HostLifetimeStock::FUEL);
    let mut claimed = None;
    let mut source = Some(NaturalFilePagedSource::retain(PagedBytes::try_from_slice(input).unwrap()));
    assert!(scope.turn(granted, |cx| admit_pdf_paged_natural_decode(&mut source, contract, &mut claimed, cx)).unwrap());
    let Some(NaturalFileDecodeOwner::Controlled(decoder)) = claimed else { panic!("the large PDF must use the controlled decoder") };
    (scope, decoder, granted)
}
/// ♻️ Retires a paged decoder, finished or cancelled, through the bounded close path of its caller and returns how many host turns the close took.
pub fn close_paged_decoder(scope: &mut semio_plugin::artifact_app_laws::OriginalWorkFixture, decoder: Box<dyn semio_plugin::NaturalFileDecodeCursor<PdfSnapshot>>, granted: semio_framework_value::RetainedCloneGrant) -> usize {
    use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, RetirementPollExit};
    use std::mem::size_of_val;

    let mut decoder = Some(decoder);
    let owner = decoder.as_mut().unwrap();
    owner.begin_close();
    let mut turns = 0;
    for _ in 0..4_000_000 {
        if owner.terminal_is_empty() { break; }
        turns += 1;
        scope.turn(granted, |cx| {
            let demand = owner.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
            semio_plugin::__job::close_original_effect_step(cx, demand, |effect| {
                let result = owner.close_step(effect).map(|step| RetainedCloneStep::Progress(step.progress().unwrap_or_default())).map_err(Into::into);
                RetirementPollExit::settle(effect, result)
            })?;
            Ok(())
        }).unwrap();
    }
    assert!(owner.terminal_is_empty());
    let demand = RetirementDemand { release_bytes: size_of_val(&**owner), copy_bytes: size_of_val(&decoder), depth: 1, ..Default::default() };
    scope.turn(granted, |cx| {
        semio_plugin::__job::close_original_retained_step(cx, demand, |_| {
            drop(decoder.take());
            RetainedWorkOutcome { work: 1, result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })) }
        })?;
        Ok(())
    }).unwrap();
    turns
}
/// 🔁️ Drives the production paged decoder under one execution contract, failing when it needs more than `turn_limit` continuations, and returns how many it used.
pub fn paged_pdf_snapshot_under(input: &[u8], contract: semio_plugin::ToolExecutionContract, turn_limit: usize) -> (PdfSnapshot, semio_plugin::artifact_app_laws::OriginalWorkFixture, usize) {
    use semio_plugin::NaturalFileDecodeStep;

    let (mut scope, mut decoder, granted) = admit_paged_decoder(input, contract);
    let mut complete = None;
    for turn in 1..=turn_limit {
        if let NaturalFileDecodeStep::Complete { snapshot, progress } = scope.turn(granted, |cx| Ok(decoder.advance(cx).unwrap())).unwrap() {
            complete = Some((snapshot, progress, turn));
            break;
        }
    }
    let (snapshot, progress, turns) = complete.unwrap_or_else(|| panic!("the paged PDF decoder did not publish within {turn_limit} continuations"));
    assert_eq!(progress.consumed_input_bytes, input.len());
    close_paged_decoder(&mut scope, decoder, granted);
    (snapshot, scope, turns)
}
/// 📝️ The field tree of a typed interactive form in the independent reader's spelling.
pub fn form_field_shape(fields: &[crate::standards::v1_7::subsets::base::schema::snapshot::PdfFormField]) -> Vec<semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::ReferenceField> {
    use crate::standards::v1_7::subsets::base::schema::snapshot::PdfFormFieldKind;
    fields.iter().map(|field| semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::ReferenceField {
        name: field.name.clone(),
        field_type: match field.kind { PdfFormFieldKind::Button { .. } => Some("Btn"), PdfFormFieldKind::Text { .. } => Some("Tx"), PdfFormFieldKind::Choice { .. } => Some("Ch"), PdfFormFieldKind::Signature { .. } => Some("Sig"), PdfFormFieldKind::Container => None }.map(str::to_owned),
        widgets: field.widgets.len(),
        children: form_field_shape(&field.children),
    }).collect()
}
