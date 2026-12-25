//! 🌱️ The bound genesis artifact and the whole-solve relay grant, proven where the editor that prints the genesis pair is mounted.
use crate::host::inferences::{solve_with_clock, BitmapInferenceJob, BitmapInferenceRequest};
use crate::schema::snapshot::BitmapSnapshot;
use semio_framework_job::InteractiveJob;
use semio_framework_test_fixtures::fixture_text;

//#region 🌱️ArtifactBoundGenesis
/// 🌱️ The genesis snapshot as the host binds it: the head pack of the pair the SDK's one genesis producer prints, which is
/// what `artifact_create` of an `s.wfc.bitmap` answers.
fn genesis() -> BitmapSnapshot {
    let pair = semio_framework_async::poll::resolve_ready(semio_plugin::artifact_app_genesis_pair::<semio_plugin::EditorApp<crate::editor::bitmap::BitmapEditor>>("artifact-0123456789abcdef0123456789abcdef")).expect("the genesis export produces a pair");
    <BitmapSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&pair.pack).expect("the genesis pack decodes")
}

#[test]
fn the_genesis_artifact_pack_decodes_and_solves() {
    let snapshot = genesis();
    assert_eq!((snapshot.input.width, snapshot.input.height, snapshot.input.palette.len()), (16, 16, 3));
    assert_eq!((snapshot.output.width, snapshot.output.height, snapshot.output.periodic), (24, 24, true));
    assert_eq!((snapshot.model.pattern_size, snapshot.model.symmetry), (3, 8));
    let commit = solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("the genesis snapshot solves");
    assert!(!commit.contradiction);
    assert_eq!(commit.pixels.clone().len(), 24 * 24);
}
//#endregion 🌱️ArtifactBoundGenesis

//#region ⏱️RelayCrossingGrant
static RELAY_CROSSING_LAW: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/💡️inferences/⏱️relay-crossing-grant-law.json"));

/// 🏁 Drives the genesis inference job under the whole-solve grant exactly as the host relay does, one fixture step per crossing, and reports how many crossings it took and how long.
fn run_genesis_crossings(snapshot: &BitmapSnapshot, grant: &serde_json::Value) -> (usize, std::time::Duration, std::collections::BTreeMap<String, usize>) {
    use semio_framework_job::JobOutcomeBorrow;
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), snapshot.seed);
    let mut job = BitmapInferenceJob::new(operation, BitmapInferenceRequest { snapshot: Some(snapshot.clone()), checkpoint: None }).expect("the genesis job admits").with_terminal_publications();
    let fuel = grant["fuel"].as_u64().expect("law fuel");
    let mut driver = semio_s_plugin_wfc_engine_oracle::step_context::TestJobDriver::with_work_stock(operation.operation, operation.generation, fuel);
    let started = std::time::Instant::now();
    let mut crossings = 0usize;
    let mut stages = std::collections::BTreeMap::<String, usize>::new();
    let completed = loop {
        crossings += 1;
        *stages.entry(format!("{:?}", job.stage())).or_default() += 1;
        if crossings > 5_000_000 {
            let stall = job.stall_report();
            let work = driver.turn(|context| Ok(context.original_source_fuel_remaining())).expect("live original fixture Source");
            driver.close(&mut job);
            panic!("the genesis solve stayed in {stall} with {work} original work units remaining");
        }
        let settled = driver.step(&mut job, fuel, |outcome| match outcome {
            Some(JobOutcomeBorrow::Complete { .. }) => Some(true),
            Some(JobOutcomeBorrow::Fault { .. }) | Some(JobOutcomeBorrow::Cancelled { .. }) => Some(false),
            _ => None,
        });
        if let Some(completed) = settled { break completed; }
    };
    let elapsed = started.elapsed();
    driver.close(&mut job);
    assert!(completed, "the genesis solve failed after {crossings} crossings");
    (crossings, elapsed, stages)
}

/// ⏱️ With a grant that covers the whole solve, the machine needs only its fixed state walk — dispatch, the pump, the commit's outcome pages and the session's retirement — never a crossing
/// per preview, and it costs no more than the law's wall ratio over the headless native driver solving the same snapshot in the same process. The crossing count is load-independent: a crossing
/// ends on the grant, a lossless outcome or the terminal, never on time.
#[test]
fn a_whole_solve_grant_settles_the_genesis_inference_in_a_bounded_state_walk() {
    let law: serde_json::Value = serde_json::from_str(*RELAY_CROSSING_LAW).expect("relay crossing law parses");
    let grant = &law["wholeSolveGrant"];
    let snapshot = genesis();
    let native_started = std::time::Instant::now();
    solve_with_clock(&snapshot, semio_framework_job::logical_now_us).expect("the genesis snapshot solves natively");
    let native = native_started.elapsed();
    let (crossings, relayed, stages) = run_genesis_crossings(&snapshot, grant);
    println!("genesis crossings {crossings} by stage {stages:?}");
    let ceiling = grant["maxCrossings"].as_u64().expect("law crossing ceiling") as usize;
    assert!(crossings <= ceiling, "the genesis solve took {crossings} crossings under a whole-solve grant ({relayed:?}); the law allows {ceiling}; by stage {stages:?}");
    let ratio = relayed.as_secs_f64() / native.as_secs_f64();
    let wall_ceiling = grant["maxWallRatioToHeadlessNative"].as_f64().expect("law wall ratio");
    assert!(ratio <= wall_ceiling, "the job protocol took {relayed:?} against {native:?} for the headless native driver ({ratio:.2}x); the law allows {wall_ceiling}x");
}
//#endregion ⏱️RelayCrossingGrant
