const RUN_FIXTURE: &str = include_str!("../../../✏️editor/🧵️simulation-session/🧪️tests/🧫️fixtures/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(RUN_FIXTURE).expect("run fixture parses")
}

fn number(value: &serde_json::Value) -> u64 {
    value.as_u64().unwrap_or_else(|| panic!("fixture number expected, found {value}"))
}

/// 🧫️ The fixture scenario: the ANSI/ASHRAE 140 case model with the fixture run period and settings.
fn scenario() -> (Arc<EnergyModelSnapshot>, SimulationConfig) {
    let fixture = fixture();
    let scenario = &fixture["scenario"];
    assert_eq!(scenario["example"], "bestest-600");
    let mut model = crate::examples::bestest_600::model();
    let period = &scenario["runPeriod"];
    model.run_period.start_month = number(&period["startMonth"]) as u8;
    model.run_period.start_day = number(&period["startDay"]) as u8;
    model.run_period.end_month = number(&period["endMonth"]) as u8;
    model.run_period.end_day = number(&period["endDay"]) as u8;
    let settings = &scenario["settings"];
    let template = SimulationConfig { zone_timestep_minutes: number(&settings["zoneTimestepMinutes"]) as u32, system_timestep_minutes: number(&settings["systemTimestepMinutes"]) as u32, warmup_days: number(&settings["warmupDays"]) as u32, ..SimulationConfig::default() };
    (document(&model), template)
}

fn document(model: &Model) -> Arc<EnergyModelSnapshot> {
    Arc::new(EnergyModelSnapshot::from_model(model).expect("scenario document"))
}

fn plain_model(snapshot: &EnergyModelSnapshot) -> Model {
    snapshot.to_reference().expect("the document projects to a plain model").model
}

fn identity() -> ToolRunIdentity {
    ToolRunIdentity::new(ToolRunId { app_instance_id: 7, run: 1 }, [3; 32])
}

const TEST_GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 2 << 20, maximum_depth: 128 };

/// 🧭️ What one driven call of the run job lent to its caller.
#[derive(Debug, PartialEq, Eq)]
enum Stepped {
    Yield,
    Tick(Vec<u8>),
    Checkpoint,
    Complete,
    Fault,
    Cancelled,
}

/// 🎟️ A declared preborn run retains its one original caller and decoder through every refused turn and close.
struct RunFixture {
    job: Option<EnergySimulationRunJob>,
    caller: Option<semio_framework_job::OriginalJobFixtureCaller>,
    decoder: semio_framework_job::OriginalJobDecodeOwner,
}

impl RunFixture {
    fn new(identity: ToolRunIdentity, snapshot: Arc<EnergyModelSnapshot>, template: SimulationConfig) -> Self {
        Self::from_job(EnergySimulationRunJob::new(identity, snapshot, template))
    }

    fn from_job(job: EnergySimulationRunJob) -> Self {
        let policy = source_policy();
        let source = &policy["source"];
        Self { job: Some(job), caller: Some(semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(number(&source["operation"])), semio_framework_job::Generation(number(&source["generation"])), source_stock(), semio_framework_job::default_now_us, u64::MAX, number(&source["fuel"]))), decoder: semio_framework_job::OriginalJobDecodeOwner::empty() }
    }

    fn cancel(&self) { self.caller.as_ref().expect("original Energy caller").cancel().cancel_now(); }
}

impl std::ops::Deref for RunFixture {
    type Target = EnergySimulationRunJob;
    fn deref(&self) -> &Self::Target { self.job.as_ref().expect("original Energy run remains retained") }
}

impl std::ops::DerefMut for RunFixture {
    fn deref_mut(&mut self) -> &mut Self::Target { self.job.as_mut().expect("original Energy run remains retained") }
}

impl Drop for RunFixture {
    fn drop(&mut self) { if !std::thread::panicking() { close(self); } }
}

fn source_stock() -> RetainedCloneGrant {
    let law = source_policy();
    let row = &law["stock"];
    RetainedCloneGrant { maximum_items: number(&row["items"]) as usize, maximum_copy_bytes: number(&row["copyBytes"]) as usize, maximum_capacity_bytes: number(&row["capacityBytes"]) as usize, maximum_release_bytes: number(&row["releaseBytes"]) as usize, maximum_depth: number(&row["depth"]) as usize }
}

fn source_policy() -> serde_json::Value { serde_json::from_str(include_str!("../🎟️source/🔣️.json")).expect("original source policy") }

fn step_once(fixture: &mut RunFixture, fuel: u64, deadline_us: u64) -> Stepped {
    let mut outcome = None;
    let job = fixture.job.as_mut().expect("original Energy run");
    fixture.caller.as_mut().expect("original Energy caller").turn_with_decoder(TEST_GRANT, &mut fixture.decoder, |cx| {
        cx.with_original_work_loan(fuel, deadline_us, |cx| {
            let mut verdict = None;
            outcome = Some(match semio_framework_job::drive_step(job, cx, "energy.simulation.run.test", semio_framework_job::InteractiveStage::InteractiveStep, &mut verdict)? {
                None | Some(JobOutcomeBorrow::Yield { .. }) => Stepped::Yield,
                Some(JobOutcomeBorrow::PreviewReady { payload, .. }) => Stepped::Tick((0..payload.page_count()).flat_map(|index| payload.page(index).expect("tick page").to_vec()).collect()),
                Some(JobOutcomeBorrow::CheckpointReady { .. }) => Stepped::Checkpoint,
                Some(JobOutcomeBorrow::Complete { .. }) => Stepped::Complete,
                Some(JobOutcomeBorrow::Fault { .. }) => Stepped::Fault,
                Some(JobOutcomeBorrow::Cancelled { .. }) => Stepped::Cancelled,
            });
            Ok(())
        })
    }).expect("same original Energy run turn");
    outcome.expect("original run outcome")
}

/// 🦶️ Every observable outcome of driving a run job to settlement with a fixed fuel budget per call.
struct Drive {
    ticks: Vec<ToolRunTick>,
    settled: Stepped,
    calls: usize,
}

fn drive(job: &mut RunFixture, fuel: u64) -> Drive {
    let mut ticks = Vec::new();
    for calls in 1..=50_000_000 {
        let now = semio_framework_job::default_now_us().expect("clock");
        match step_once(job, fuel, now + semio_framework_job::INTERACTIVE_LANE_WALL_US * 4) {
            Stepped::Yield => {}
            Stepped::Tick(bytes) => ticks.push(ToolRunTick::decode(&bytes).expect("tick decodes")),
            Stepped::Checkpoint => panic!("a restart-policy run never reports a checkpoint"),
            settled => return Drive { ticks, settled, calls },
        }
    }
    panic!("the run never settled");
}

fn close(fixture: &mut RunFixture) {
    let Some(job) = fixture.job.as_mut() else { return };
    job.begin_close();
    for _ in 0..10_000_000 {
        let demand = RetirementDemand {
            copy_bytes: job.next_close_copy_byte_demand().expect("a locally owned run quotes its copy demand"),
            capacity_bytes: job.next_close_capacity_byte_demand(usize::MAX).expect("a locally owned run quotes its capacity demand"),
            release_bytes: job.next_close_release_byte_demand().expect("a locally owned run quotes its release demand"),
            depth: job.next_close_depth_demand().expect("a locally owned run quotes its depth demand"),
        };
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
        match fixture.caller.as_mut().expect("original Energy caller remains live").turn_with_decoder(grant, &mut fixture.decoder, |cx| job.close_step(cx)).expect("same original Energy run close") {
            InteractiveJobCloseStep::Complete { .. } => {
                assert!(job.terminal_is_empty(), "a closed run job holds no owner");
                break;
            }
            InteractiveJobCloseStep::Pending { progress } => assert!(progress.fits(grant), "a close receipt fits its own quoted grant"),
            InteractiveJobCloseStep::Blocked => panic!("the run job close blocked"),
        }
    }
    assert!(job.terminal_is_empty(), "the run job close never completed");
    fixture.job.take();
    let caller = fixture.caller.as_mut().expect("original Energy source closes after run");
    while !fixture.decoder.terminal_is_empty() { caller.turn(source_stock(), |cx| { let demand = fixture.decoder.retirement_demands(cx.retained_grant().maximum_copy_bytes)?; fixture.decoder.close_on_source(cx)?; Ok(()) }).expect("same original Energy decoder close"); }
    fixture.caller.take().expect("original Energy caller closes once").retire(source_stock());
}

fn reason_ids(ticks: &[ToolRunTick]) -> Vec<&'static str> {
    ticks.iter().flat_map(|tick| tick.steps.iter()).filter_map(|step| EnergySimulationRunReason::from_code(step.reason)).map(EnergySimulationRunReason::id).collect()
}


const WEATHER_SOURCES: &str = include_str!("../🧫️fixtures/🌦️weather-sources/🔣️.json");
const DENVER_EPW: &str = include_str!("../../../🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw");

fn weather_law() -> serde_json::Value {
    serde_json::from_str(WEATHER_SOURCES).expect("weather source law parses")
}

fn weather_link(uri: &str) -> store::ArtifactLink {
    store::ArtifactLink { target: semio_framework_artifact_reference::ArtifactRef::parse_uri(uri).expect("law uri"), pin: store::LinkPin::Head, role: "weather".into() }
}



fn counter_value(progress: &ToolRunProgress, counter: EnergySimulationRunCounter) -> u64 {
    progress.counters.iter().find(|entry| entry.counter == counter.index()).map_or(0, |entry| entry.value)
}

