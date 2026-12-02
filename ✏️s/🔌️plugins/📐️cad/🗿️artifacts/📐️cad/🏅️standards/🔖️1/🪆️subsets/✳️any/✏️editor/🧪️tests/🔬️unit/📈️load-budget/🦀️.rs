//! 📈️ Load budget of the CAD editor unit tests: how many records a whole-document load of the bundled Demo costs, counted by the load's own status (never by wall clock). See [`super`].

use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static LOCAL_ADMISSIONS: AtomicUsize = AtomicUsize::new(0);
static LOCAL_ITEMS: AtomicUsize = AtomicUsize::new(0);
static LOCAL_WORK: AtomicUsize = AtomicUsize::new(0);

/// 🧮️ The records one Demo load may cost, `completed` of `total` of the load's terminal status. Measured in the browser (prototype wasm, 2026-11-29): 65 247. Lower it to the measured native count after each win; never raise it.
const DEMO_LOAD_RECORD_BUDGET: u64 = 65_247;

async fn measured_load(snapshot: CadSnapshot) -> (semio_plugin::artifact_app_laws::DocumentLoadMeasure, std::collections::BTreeMap<String, (u64, u128, u64)>, (usize, usize, usize, Option<usize>)) {
    let envelope = store::os_store::document_materialize::create_document_envelope::<CadSnapshot, CadMutation>(CAD_DOCUMENT_SCHEMA, "cad-play", snapshot, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    let files = store::os_store::text_format::print_document_pack(&envelope).await.expect("print document pack");
    envelope.retire_unadopted();
    let mut app = new_app().await;
    LOCAL_ADMISSIONS.store(0, Ordering::Relaxed);
    LOCAL_ITEMS.store(0, Ordering::Relaxed);
    LOCAL_WORK.store(0, Ordering::Relaxed);
    let launcher = <CadPlayApp as semio_plugin::app::ArtifactEditor>::local_member_genesis().expect("CAD local Model launcher");
    app.ingest.local_member_genesis = Some(store::os_store::member_open::LocalMemberGenesisLauncher {
        birth_demands: launcher.birth_demands,
        launch: |parent, parent_id, request, cx, output| {
            let before_items = cx.retained_progress().copied_items;
            let before_work = cx.original_work_units_spent();
            let result = (<CadPlayApp as semio_plugin::app::ArtifactEditor>::local_member_genesis().expect("CAD local Model launcher").launch)(parent, parent_id, request, cx, output)?;
            if matches!(result, store::os_store::member_open::LocalMemberGenesisLaunch::Admitted) {
                assert!(output.is_some() && request.is_none(), "admission moves the exact request into its retained local stage");
                LOCAL_ADMISSIONS.fetch_add(1, Ordering::Relaxed);
                LOCAL_ITEMS.fetch_add(cx.retained_progress().copied_items.checked_sub(before_items).expect("local admission items are cumulative"), Ordering::Relaxed);
                LOCAL_WORK.fetch_add(usize::try_from(cx.original_work_units_spent().checked_sub(before_work).expect("local admission work is cumulative")).expect("local admission work fits usize"), Ordering::Relaxed);
            }
            Ok(result)
        },
    });
    let operation = semio_plugin::artifact_app_laws::LAW_DOCUMENT_LOAD_OPERATION;
    let archive = PluginApp::document_load_archive(&app.0, &files).expect("archive");
    admit_document_archive_load(&mut app.0, operation, archive, app.1.cx()).expect("admit archive");
    let mut phases = std::collections::BTreeMap::new();
    let mut previous = ("before replacement".to_string(), 0u64);
    let mut generated_start = None;
    let measure = semio_plugin::artifact_app_laws::settle_document_archive_load_observed(&mut app.0, operation, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), |app, stage, work| {
        let load = app.ingest.document_archive_loads.get(operation).expect("load remains owned until acknowledgement");
        let replacement = load.replacement.and_then(|handle| app.ingest.store_replacement_jobs.get(handle.operation.0));
        if let Some((start, _)) = replacement.and_then(|job| job.local_member_genesis_birth) { generated_start = Some(start); }
        let state = replacement.map_or_else(|| "no replacement".to_string(), |job| format!("{:?}", job.state));
        let decoded = replacement.map_or(load.replacement_decoded, |job| job.decoded.max(load.replacement_decoded));
        let key = if state == previous.0 { if state == "OpeningMembers" { format!("{state}: {stage}") } else { state.clone() } } else { format!("{} -> {state}", previous.0) };
        let phase = phases.entry(key).or_insert((0u64, 0u128, 0u64));
        phase.0 += decoded.saturating_sub(previous.1);
        phase.1 += work;
        phase.2 += 1;
        previous = (state, decoded);
    }).await.unwrap_or_else(|failure| panic!("the document loads: {failure:?}; paid steps by phase {phases:?}"));
    close(&mut app);
    (measure, phases, (LOCAL_ADMISSIONS.load(Ordering::Relaxed), LOCAL_ITEMS.load(Ordering::Relaxed), LOCAL_WORK.load(Ordering::Relaxed), generated_start))
}

/// 📈️ LAW: loading the bundled Demo finishes (`completed` equals `total`) within [`DEMO_LOAD_RECORD_BUDGET`] records, and costs no fewer records than the empty default document it replaces.
#[semio_framework_async_macros::async_test]
async fn the_demo_document_loads_within_its_record_budget() {
    let demo = <CadSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(semio_s_artifact_cad_cad_examples::PRIMARY_TEXT).expect("the Demo parses");
    let (default, default_phases, default_local) = measured_load(default_document()).await;
    let (demo, demo_phases, demo_local) = measured_load(demo).await;
    println!("load phase intervals (items, original business Work units, turns): default {default_phases:?}; Demo {demo_phases:?}");
    println!("local Model admissions (count, items, Work, generated range start): default {default_local:?}; Demo {demo_local:?}");
    assert_eq!(demo_local.3, Some(0), "the parent-only Demo generates its members from the first ordinal");
    assert_eq!(demo_local.0, 4, "each declared Demo pane must admit its actual local Model stage");
    assert!(demo_local.1 > 0 && demo_local.2 > 0, "local Model admission must spend original items and Work: {demo_local:?}");
    assert_eq!(demo.completed, demo.total, "a ready load did all its work: {demo:?}");
    assert!(demo.total <= DEMO_LOAD_RECORD_BUDGET, "the Demo load cost {demo:?} records, budget {DEMO_LOAD_RECORD_BUDGET}; phase intervals {demo_phases:?}; the default document cost {default:?}, phase intervals {default_phases:?}");
    assert!(default.total <= demo.total, "the default document ({default:?}) must not cost more than the Demo ({demo:?})");
}
