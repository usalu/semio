const RUN_FIXTURE: &str = include_str!("../🧫️fixtures/🔣️.json");

fn fixture() -> serde_json::Value {
    serde_json::from_str(RUN_FIXTURE).expect("run fixture parses")
}

fn identity() -> ToolRunIdentity {
    ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [7; 32])
}

fn never() -> Option<u64> {
    Some(0)
}


/// 🎞️ Retained views in the short orbit document.
const ORBIT_SHORT_FRAMES: usize = 8;

/// 📥️ The committed `synthetic-orbit` document (calibrated camera, parameters, frame table) with its
/// thirty-six frames bound through `create-asset`; `orbit-short`, the same document cut to its first
/// [`ORBIT_SHORT_FRAMES`] views — a capture that
/// reconstructs (cameras, points, a mesh) in a fraction of the full orbit's time, for the laws that
/// need a published result; or four identical 24×24 checker frames on one stream sampled at stride 1
/// — a capture no two-view geometry can be solved from (zero baseline), for the laws about a run
/// that completes without cameras.
async fn imported_document(example: &str) -> Arc<RemodelingSnapshot> {
    if example == "synthetic-orbit" || example == "orbit-short" {
        let mut scene = <RemodelingSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(semio_s_artifact_remodel_remodeling_examples::examples::synthetic_orbit::PRIMARY_TEXT).expect("synthetic-orbit document parses");
        let kept = if example == "orbit-short" { ORBIT_SHORT_FRAMES } else { frames().count() };
        for (asset_id, bytes) in frames().take(kept) {
            let image = semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::kit::decode_still_image(FRAME_MIME, bytes).expect("frame decodes");
            let asset = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ImageAsset { mime: FRAME_MIME.into(), data: base64_codec::base64_standard_encode(bytes), width: image.width, height: image.height };
            scene = semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&scene, &create_asset((*asset_id).into(), asset)).expect("frame asset applies");
        }
        if example == "orbit-short" {
            for stream in &mut scene.streams {
                stream.frames.truncate(kept);
            }
        }
        return Arc::new(scene);
    }
    let payload = checker_data_url(24, 24, 3).await;
    let bytes = base64_codec::base64_standard_decode(payload.split_once(',').expect("data url").1).expect("checker bytes");
    let mut scene = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::default_remodeling_scene();
    scene = semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&scene, &semio_s_artifact_remodel_remodeling_mut_params::standards::v1::subsets::any::schema::mutations::update_ingest_params::update_ingest_params(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::IngestParams { frame_sample_stride: 1, ..scene.params.ingest.clone() })).expect("every frame is sampled");
    for index in 0..4u32 {
        let asset_id = format!("checker-frame-{index}");
        let frame = FrameRef { index, timestamp_ms: f64::from(index) * 500.0, asset_id: asset_id.clone() };
        let stream = if index == 0 {
            semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::create_stream::create_stream(semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaStream { id: "checker".into(), name: "checker".into(), kind: semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaKind::ImageSequence, camera_id: None, sync_offset_ms: 0.0, fps_hint: 2.0, frames: vec![frame], source: None })
        } else {
            add_stream_frame("checker".into(), frame, semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::MediaKind::ImageSequence)
        };
        for mutation in [create_asset(asset_id, semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ImageAsset { mime: "image/png".into(), data: base64_codec::base64_standard_encode(&bytes), width: 24, height: 24 }), stream] {
            scene = semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::apply_remodeling_mutation(&scene, &mutation).expect("frame import applies");
        }
    }
    Arc::new(scene)
}

/// 🚦️ What one job turn handed its driver, with every retained page closed.
enum Turn {
    Tick(ToolRunTick),
    Checkpoint(Vec<u8>),
    Complete,
    Fault,
    Cancelled,
    Yield,
}

const FUNDED_GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 4, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 16 };

fn budget(fuel: u64, deadline_us: u64) -> StepBudget {
    StepBudget::new(fuel, deadline_us, FUNDED_GRANT)
}

fn whole_turns() -> StepBudget {
    budget(u64::MAX, u64::MAX)
}

/// 🧮️ Funds the publication work of each orbit and exercises single-unit steps for the checker.
fn fixture_budget(document: &str) -> StepBudget {
    let fuel = if document == "checker" { 1 } else { semio_framework_job::INTERACTIVE_LANE_FUEL };
    budget(fuel, u64::MAX)
}

fn view_to_turn(view: JobOutcomeView<'_>) -> Turn {
    match view {
        JobOutcomeView::PreviewReady { payload, .. } => Turn::Tick(ToolRunTick::decode(&(0..payload.page_count()).filter_map(|index| payload.page(index)).flatten().copied().collect::<Vec<u8>>()).expect("tick decodes")),
        JobOutcomeView::CheckpointReady { state, .. } => Turn::Checkpoint(state.single_page().expect("checkpoint page").to_vec()),
        JobOutcomeView::Complete { .. } => Turn::Complete,
        JobOutcomeView::Fault { .. } => Turn::Fault,
        JobOutcomeView::Cancelled { .. } => Turn::Cancelled,
        JobOutcomeView::Yield { .. } => Turn::Yield,
    }
}


const SOURCE_STOCK: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 1_000_000_000, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: 1_000_000_000, maximum_release_bytes: 1_000_000_000, maximum_depth: 128 };

/// 🏠️ The bytes a served application issues one turn (`ORIGINAL_SELF_ISSUED_GRANT` of the actor's retained turn).
const HOST_TURN_BYTES: usize = 64 << 20;

/// 🪙️ A close turn funds what the job quotes, up to the host's turn: one backing buffer is freed whole, in one step, and a turn that grants less than it never admits it.
fn close_turn(job: &impl InteractiveJob) -> RetainedCloneGrant {
    let fund = |quoted: Result<usize, ValueError>| quoted.expect("close demand").clamp(FUNDED_GRANT.maximum_release_bytes, HOST_TURN_BYTES);
    let copy = fund(job.next_close_copy_byte_demand());
    RetainedCloneGrant { maximum_copy_bytes: copy, maximum_capacity_bytes: fund(job.next_close_capacity_byte_demand(copy)), maximum_release_bytes: fund(job.next_close_release_byte_demand()), ..FUNDED_GRANT }
}

/// 🩺️ What a stalled close asks of its next turn, beside the grant it is offered.
fn close_waits_for(job: &impl InteractiveJob) -> String {
    let copy = job.next_close_copy_byte_demand();
    let capacity = copy.as_ref().ok().map(|copy| job.next_close_capacity_byte_demand(*copy));
    format!("demands copy {copy:?}, capacity {capacity:?}, release {:?}, depth {:?}; a turn grants {:?}", job.next_close_release_byte_demand(), job.next_close_depth_demand(), close_turn(job))
}

struct RunDriver {
    caller: Option<OriginalJobFixtureCaller>,
    origin: OriginalJobReturnOrigin,
}

impl RunDriver {
    fn new(clock: fn() -> Option<u64>) -> Self {
        let mut caller = OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(91), semio_framework_job::Generation(1), SOURCE_STOCK, clock, u64::MAX, 1_000_000_000);
        caller.admit_return_table();
        Self { caller: Some(caller), origin: OriginalJobReturnOrigin::empty() }
    }

    fn close_job(&mut self, job: &mut impl InteractiveJob) {
        for _ in 0..4096 {
            if self.origin.outcome().is_none() { break; }
            self.caller.as_mut().expect("original caller").refreshed_turn(FUNDED_GRANT, |cx| self.origin.acknowledge_outcome(cx)).expect("funded result acknowledgement");
        }
        assert!(self.origin.outcome().is_none(), "original outcome acknowledged");
        let mut began = false;
        self.caller.as_mut().expect("original caller").refreshed_turn(FUNDED_GRANT, |cx| semio_framework_job::close_original_granted_step(cx, |_| {
            job.begin_close();
            began = true;
            semio_framework_value::RetainedWorkOutcome::<_, ValueError> { result: Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: 1, ..Default::default() } }), work: 1 }
        })).expect("funded job close admission");
        assert!(began, "original caller funded close admission");
        let mut stalled = 0;
        for _ in 0..10_000_000 {
            let step = self.caller.as_mut().expect("original caller").refreshed_turn(close_turn(job), |cx| job.close_step(cx)).expect("funded job close");
            if matches!(step, InteractiveJobCloseStep::Complete { .. }) {
                assert!(job.terminal_is_empty(), "closed job has no retained owner");
                return;
            }
            stalled = if step.progress() == RetainedCloneProgress::default() { stalled + 1 } else { 0 };
            assert!(stalled < 4_096, "original job retirement stalled before reporting Complete: {}", close_waits_for(job));
        }
        panic!("job did not close");
    }
}

impl Drop for RunDriver {
    fn drop(&mut self) {
        if std::thread::panicking() { return; }
        let caller = self.caller.as_mut().expect("original caller");
        for _ in 0..4096 {
            if self.origin.terminal_is_empty() { break; }
            caller.refreshed_turn(FUNDED_GRANT, |cx| self.origin.close_step(cx)).expect("funded return close");
        }
        assert!(self.origin.terminal_is_empty(), "original return closed");
        self.caller.take().expect("original caller").retire(SOURCE_STOCK);
    }
}

thread_local! { static UNIT_CLOCK: std::cell::Cell<u64> = const { std::cell::Cell::new(0) }; }

fn unit_clock() -> Option<u64> { Some(UNIT_CLOCK.with(std::cell::Cell::get)) }

struct DeadlineUnitJob<'a, J>(&'a mut J, Option<u64>);

impl<J: InteractiveJob> InteractiveJob for DeadlineUnitJob<'_, J> {
    fn step<'a>(&'a mut self, cx: &mut StepContext<'_>, claim: &mut semio_framework_job::OriginalJobReturnClaim<'_>) -> semio_framework_job::InteractiveJobStep<'a> {
        if let Some(deadline) = self.1 {
            UNIT_CLOCK.with(|clock| clock.set(deadline));
            cx.observe_step_clock(Some(deadline));
        }
        self.0.step(cx, claim)
    }
    fn borrow_outcome<'a>(&'a self, descriptor: &'a JobOutcomeDescriptor) -> Result<JobOutcomeView<'a>, ValueError> { self.0.borrow_outcome(descriptor) }
    fn begin_close(&mut self) { self.0.begin_close(); }
    fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, semio_framework_job::OriginalTurnFailure> { self.0.close_step(cx) }
    fn terminal_is_empty(&self) -> bool { self.0.terminal_is_empty() }
}

/// 🚦️ One funded caller turn receives and acknowledges its actual returned ownership.
fn step_once(job: &mut impl InteractiveJob, step_budget: StepBudget, driver: &mut RunDriver) -> Option<Turn> {
    let origin = &mut driver.origin;
    driver.caller.as_mut().expect("original caller").refreshed_turn(step_budget.retained, |cx| {
        if origin.outcome().is_some() {
            origin.acknowledge_outcome(cx)?;
            return Ok(None);
        }
        cx.acknowledge_return_rows_locally();
        if !origin.admit(cx)? {
            return Ok(None);
        }
        let deadline = if step_budget.deadline_us == 0 { unit_clock().expect("unit clock") + 1 } else { step_budget.deadline_us };
        let mut outcome = None;
        cx.with_original_work_loan(step_budget.fuel, deadline, |cx| {
            let mut verdict = None;
            let mut unit = DeadlineUnitJob(job, (step_budget.deadline_us == 0).then_some(deadline));
            let returned = semio_framework_job::drive_step(&mut unit, cx, origin.receiver()?, "remodeling.run", InteractiveStage::InteractiveStep, &mut verdict)?;
            match returned {
                OriginalJobReturn::Preparing | OriginalJobReturn::Pending => Ok(()),
                OriginalJobReturn::Outcome(reply) => {
                    let mut returned = Some(reply.into_descriptor());
                    origin.receive_outcome(cx, &mut returned)?;
                    outcome = origin.outcome().map(|descriptor| view_to_turn(unit.borrow_outcome(descriptor).expect("remodeling job outcome")));
                    Ok(())
                }
                OriginalJobReturn::Continuation(reply) => {
                    let failure = format!("{:?} {:?} {:?}", reply.view().callback, reply.view().qualification, reply.view().receipt_qualification);
                    let mut returned = Some(reply);
                    origin.receive_continuation(cx, &mut returned)?;
                    panic!("remodeling job continuation: {failure}");
                }
            }
        })?;
        Ok(outcome)
    }).expect("original remodeling caller turn")
}

fn try_turn(job: &mut impl InteractiveJob, step_budget: StepBudget, driver: &mut RunDriver) -> Option<Turn> {
    for _ in 0..1_000_000 {
        if let Some(turn) = step_once(job, StepBudget::new(step_budget.fuel, step_budget.deadline_us, step_budget.retained), driver) { return Some(turn); }
    }
    None
}

fn turn(job: &mut impl InteractiveJob, step_budget: StepBudget, driver: &mut RunDriver) -> Turn {
    try_turn(job, step_budget, driver).expect("the job never delivered an outcome")
}

/// 🪞️ Everything a run handed the ledger, folded the way the ledger folds it.
#[derive(Default)]
struct Mirror {
    verdicts: Vec<(u64, ToolRunVerdict, u16)>,
    resident: std::collections::BTreeMap<u64, (ToolRunVerdict, u16, ToolRunTraceSubject)>,
    steps: Vec<(ToolRunStepKind, u16, Vec<u64>)>,
    ops: Vec<RemodelingMutation>,
    largest_wire: Option<(usize, Vec<u8>)>,
    stages: Vec<u16>,
    ticks: usize,
    evidence_ticks: usize,
    checkpoints: Vec<Vec<u8>>,
    last: Option<ToolRunProgress>,
    completed: bool,
    faulted: bool,
}

impl Mirror {
    fn fold(&mut self, tick: ToolRunTick) {
        self.ticks += 1;
        if let Some(retract) = tick.retract_to {
            self.ops.truncate(retract as usize);
        }
        let mut evidence = !tick.steps.is_empty() || !tick.append_ops.is_empty();
        for page in &tick.trace {
            for op in &page.ops {
                match op {
                    ToolRunTraceOp::Upsert { key, verdict, reason, subject } => {
                        evidence = true;
                        self.verdicts.push((*key, *verdict, *reason));
                        self.resident.insert(*key, (*verdict, *reason, *subject));
                    }
                    ToolRunTraceOp::Retire { key } => {
                        self.resident.remove(key);
                    }
                    ToolRunTraceOp::Clear => self.resident.clear(),
                }
            }
        }
        self.evidence_ticks += usize::from(evidence);
        for step in tick.steps {
            self.steps.push((step.kind, step.reason, step.args.iter().map(|arg| if let ToolRunStepArg::Unsigned(value) = arg { *value } else { 0 }).collect()));
        }
        for bytes in tick.append_ops {
            self.ops.push(<RemodelingMutation as protocol::OpBinary>::decode_op(&bytes).expect("provisional op decodes"));
            if self.largest_wire.as_ref().is_none_or(|(_, largest)| bytes.len() > largest.len()) { self.largest_wire = Some((self.ticks, bytes)); }
        }
        if let Some(progress) = tick.progress {
            if self.stages.last() != Some(&progress.stage) {
                self.stages.push(progress.stage);
            }
            self.last = Some(progress);
        }
    }

    fn counter(&self, counter: ReconstructionRunCounter) -> u64 {
        self.last.as_ref().and_then(|progress| progress.counters.iter().find(|entry| entry.counter == counter.index())).map_or(0, |entry| entry.value)
    }
}

/// ▶️ Drives `job` to its terminal outcome under `budget`, folding every tick.
fn run_to_end(job: &mut ReconstructionRunJob, budget: StepBudget) -> Mirror {
    let mut mirror = Mirror::default();
    let mut sequence = RunDriver::new(never);
    for _ in 0..10_000_000 {
        let turn = try_turn(job, budget, &mut sequence).unwrap_or_else(|| {
            let caller = sequence.caller.as_ref().expect("original caller");
            panic!(
                "no outcome after {} decisions: last reported stage {:?}, retained grant {:?}, source fuel {}",
                job.checkpoint().decisions, mirror.stages.last(), caller.remaining_grant(), caller.fuel_remaining()
            );
        });
        match turn {
            Turn::Tick(tick) => mirror.fold(tick),
            Turn::Checkpoint(bytes) => mirror.checkpoints.push(bytes),
            terminal @ (Turn::Complete | Turn::Fault) => {
                mirror.completed = matches!(terminal, Turn::Complete);
                mirror.faulted = !mirror.completed;
                sequence.close_job(job);
                return mirror;
            }
            Turn::Cancelled => panic!("the reconstruction run was unexpectedly cancelled"),
            Turn::Yield => {}
        }
    }
    panic!("the reconstruction run did not settle")
}

fn reason_id(code: u16) -> &'static str {
    ReconstructionRunReason::from_code(code).map_or("framework", ReconstructionRunReason::id)
}

fn verdict_id(verdict: ToolRunVerdict) -> &'static str {
    match verdict {
        ToolRunVerdict::Testing => "testing",
        ToolRunVerdict::Success => "success",
        ToolRunVerdict::Warning => "warning",
        ToolRunVerdict::Danger => "danger",
    }
}

fn step_kind_id(kind: ToolRunStepKind) -> &'static str {
    match kind {
        ToolRunStepKind::Info => "info",
        ToolRunStepKind::Success => "success",
        ToolRunStepKind::Warning => "warning",
        ToolRunStepKind::Danger => "danger",
    }
}

fn fresh_run(document: Arc<RemodelingSnapshot>) -> ReconstructionRunJob {
    ReconstructionRunJob::new(identity(), document, None, 0)
}
