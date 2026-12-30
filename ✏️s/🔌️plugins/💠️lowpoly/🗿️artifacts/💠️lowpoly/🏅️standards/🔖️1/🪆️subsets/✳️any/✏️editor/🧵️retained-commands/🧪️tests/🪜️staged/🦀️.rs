//! 🪜️ Staged command laws over the language-neutral fixture: no turn spends more than its fuel, the published edit equals the
//! synchronous handler's, cancel at the first, middle and last turn publishes nothing, and neither a finished nor a restored work
//! publishes twice.

use super::tests::{close_turn, retained_context, retained_operation, UNBOUNDED_STEP_GRANT};
use super::*;
use semio_framework_3d::mesh::operations::{self, MeshSelection, SubdivideParams};
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandSnapshotRead};
use semio_s_artifact_lowpoly_lowpoly_model::managed_mesh::LowpolyMeshState;
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::managed_mesh_child_handle;
use semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::snapshot_from_mesh_json;

type Published = Emit<LowpolyMutation, LowpolyConfigMutation>;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/staged.json")).expect("staged fixture")
}

fn command(tool: &str) -> LowpolyCommand {
    match tool {
        "subdivide" => LowpolyCommand::Subdivide(subdivide::Subdivide {}),
        "decimate" => LowpolyCommand::Decimate(decimate::Decimate { decimate_ratio: Some(0.5) }),
        "triangulate" => LowpolyCommand::Triangulate(triangulate::Triangulate {}),
        "unwrapActive" => LowpolyCommand::UnwrapActive(unwrap_active::UnwrapActive {}),
        "joinObjects" => LowpolyCommand::JoinObjects(join_objects::JoinObjects {}),
        "paintFill" => LowpolyCommand::PaintFill(paint_fill::PaintFill { object_id: None, u: Some(0.5), v: Some(0.5), x: None, y: None }),
        "fillBucket" => LowpolyCommand::FillBucket(fill_bucket::FillBucket { object_id: None, u: Some(0.5), v: Some(0.5), x: None, y: None }),
        "importMeshFile" => LowpolyCommand::ImportMeshFile(import_mesh_file::ImportMeshFile { name: "quad.obj".into(), payload: fixture()["rawObj"].as_str().expect("obj").into(), mode: None }),
        other => panic!("unknown staged tool {other}"),
    }
}

fn snapshot() -> LowpolySnapshot {
    let faces: Vec<Vec<u32>> = vec![vec![0, 3, 2, 1], vec![4, 5, 6, 7], vec![0, 1, 5, 4], vec![2, 3, 7, 6], vec![1, 2, 6, 5], vec![0, 4, 7, 3]];
    let positions = [[-0.5, -0.5, -0.5], [0.5, -0.5, -0.5], [0.5, 0.5, -0.5], [-0.5, 0.5, -0.5], [-0.5, -0.5, 0.5], [0.5, -0.5, 0.5], [0.5, 0.5, 0.5], [-0.5, 0.5, 0.5]];
    let cube = semio_framework_3d::mesh::HalfedgeMesh::from_faces(&positions, &faces).expect("cube");
    let levels = u32::try_from(fixture()["cubeLevels"].as_u64().expect("levels")).expect("levels");
    let mesh = operations::subdivide(&cube, &MeshSelection::All, &SubdivideParams { levels, smooth: false }).expect("source").mesh;
    let json = mesh.to_json().expect("mesh json");
    let mut snapshot = snapshot_from_mesh_json(&json, "obj-1", "First / Erstes");
    snapshot.objects.extend(snapshot_from_mesh_json(&json, "obj-2", "Second / Zweites").objects);
    for object in &mut snapshot.objects {
        let state = LowpolyMeshState::from_mesh(mesh.clone());
        object.mesh = Some(managed_mesh_child_handle(&object.id, &state));
        object.mesh_state = Some(state);
    }
    snapshot
}

struct Harness {
    command: LowpolyCommand,
    snapshot: LowpolySnapshot,
    config: LowpolyConfig,
    interaction: protocol::InteractionState,
    hover: semio_plugin::app::InteractionHoverState,
    history: HistoryView,
    operation: AppOperationContext,
    context: std::sync::Arc<ArtifactOwnedToolJobContext<EditorApp<LowpolyPlayApp>>>,
}

impl Harness {
    fn new(tool: &str) -> Self {
        let mut interaction = protocol::InteractionState::default();
        if tool == "joinObjects" {
            interaction.selection.insert(MESH_INTERACTION_DOMAIN.into(), protocol::DomainSelection { granularity: "object".into(), ids: vec!["lowpoly-document.obj-1".into(), "lowpoly-document.obj-2".into()], anchor_id: None });
        }
        Self {
            command: command(tool),
            snapshot: snapshot(),
            config: LowpolyConfig { paint_color_r: 17, paint_color_g: 34, paint_color_b: 51, paint_color_a: 255, ..Default::default() },
            interaction,
            hover: Default::default(),
            history: HistoryView::empty(),
            operation: retained_operation(),
            context: retained_context(LowpolyTransient::default(), 41),
        }
    }

    fn work(&self) -> LowpolyRetainedCommandWork {
        let tool = self.command.command_id();
        LowpolyRetainedCommandWork::new(tool, lowpoly_command_disposition(tool).expect("disposition"), self.operation.operation_id, self.operation.generation, self.operation.canonical_base_revision, self.context.identity_digest())
    }

    /// 🪜️ One turn under `fuel`; returns the published edit of the publishing turn.
    fn turn(&self, work: &mut LowpolyRetainedCommandWork, fuel: u64) -> Result<(Option<Published>, bool), Fault> {
        let input = ArtifactCommandInputs { snapshot_owner: None, snapshot_read: ArtifactCommandSnapshotRead::unavailable(&self.operation), command: &self.command, snapshot: &self.snapshot, config: &self.config, history: &self.history, interaction: &self.interaction, hover: &self.hover, context: Some(&self.context), operation: &self.operation };
        let (mut consumed, mut receipt) = (0, semio_framework_job::RetainedCloneProgress::default());
        let mut cx = semio_framework_job::StepContext::new(semio_framework_job::allocate_operation_id(), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(fuel, u64::MAX, UNBOUNDED_STEP_GRANT), semio_framework_job::root_cancel_token(), || Some(0), &mut consumed, &mut receipt);
        let step = work.step(&input, &mut cx).map_err(|_| Fault::from("turn-refused"))?;
        assert!(cx.original_work_units_spent() <= u128::from(fuel), "{} spent more than its fuel", self.command.command_id());
        Ok(match step {
            ArtifactCommandWorkStep::Complete(emit) | ArtifactCommandWorkStep::CompleteWithEphemeral { emit, .. } => (Some(emit), false),
            ArtifactCommandWorkStep::Replay { .. } => (None, true),
            _ => (None, false),
        })
    }

    /// 🏁️ Runs `work` to its publication; returns the edit and the number of turns.
    fn finish(&self, work: &mut LowpolyRetainedCommandWork, fuel: u64) -> (Published, u64) {
        for turns in 1..100_000 {
            if let (Some(emit), _) = self.turn(work, fuel).expect("turn") {
                return (emit, turns);
            }
        }
        panic!("{} never published", self.command.command_id());
    }

    /// 🎯️ What the synchronous handler emits for the same command.
    fn at_once(&self) -> Published {
        let doc = ArtifactView::with_operation(&self.snapshot, &self.history, self.operation.clone());
        let cfg = ConfigView { snapshot: &self.config, window: None };
        let mut scratch = LowpolyDispatch::new(&self.snapshot, &self.config, &self.interaction).scratch(&self.context);
        match &self.command {
            LowpolyCommand::Subdivide(payload) => subdivide::handle(payload, &doc, &cfg, &mut scratch),
            LowpolyCommand::Decimate(payload) => decimate::handle(payload, &doc, &cfg, &mut scratch),
            LowpolyCommand::Triangulate(payload) => triangulate::handle(payload, &doc, &cfg, &mut scratch),
            LowpolyCommand::UnwrapActive(payload) => unwrap_active::handle(payload, &doc, &cfg, &mut scratch),
            LowpolyCommand::JoinObjects(payload) => join_objects::handle(payload, &doc, &cfg, &mut scratch),
            LowpolyCommand::PaintFill(payload) => paint_fill::handle(payload, &doc, &cfg, &mut scratch),
            LowpolyCommand::FillBucket(payload) => fill_bucket::handle(payload, &doc, &cfg, &mut scratch),
            LowpolyCommand::ImportMeshFile(payload) => import_mesh_file::handle(payload, &doc, &cfg, &mut scratch),
            _ => panic!("not staged"),
        }
        .expect("synchronous handler")
    }
}

fn cases() -> Vec<(String, u64)> {
    fixture()["cases"].as_array().expect("cases").iter().map(|case| (case["tool"].as_str().expect("tool").to_string(), case["fuel"].as_u64().expect("fuel"))).collect()
}

fn close(work: &mut LowpolyRetainedCommandWork) {
    work.begin_close();
    assert_eq!(close_turn(work, 1), InteractiveJobCloseStep::Complete { progress: Default::default() });
    assert!(work.terminal_is_empty() && work.staged.is_none());
}

/// 🪣️ A bucket press computes its flood in turns and the release computes nothing: one edit, the same pixels as the one-shot fill.
#[test]
fn a_bucket_press_floods_in_turns() {
    let mut harness = Harness::new("paintFill");
    let once = harness.at_once();
    let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.active_tool_id = Some("fill".into());
    std::sync::Arc::get_mut(&mut harness.context).unwrap().view_state = Some(std::sync::Arc::new(view));
    harness.command = LowpolyCommand::PaintAt(paint_at::PaintAt { object_id: None, u: Some(0.5), v: Some(0.5), x: None, y: None, samples: None, phase: None, reason: None });
    let mut work = harness.work();
    let (emit, turns) = harness.finish(&mut work, 4_096);
    assert!(turns >= 4);
    assert_eq!(emit.artifact_mutations, once.artifact_mutations);
    close(&mut work);
}

/// 🪣️ At the fuel the tool contract grants a worker step, a fill of the default texture ends within one turn per 4096 pixels:
/// one pixel per turn never reached the host's completion watchdog.
#[test]
fn a_fill_under_the_contract_fuel_publishes_within_a_few_turns() {
    for tool in ["paintFill", "fillBucket"] {
        let harness = Harness::new(tool);
        let mut work = harness.work();
        let (emit, turns) = harness.finish(&mut work, lowpoly_contract().max_work_units_per_step);
        assert_eq!(emit.artifact_mutations, harness.at_once().artifact_mutations, "{tool}");
        assert!(turns <= 32, "{tool} took {turns} turns");
        close(&mut work);
    }
}

/// 🎯️ A fill without a named object floods the selected object, the same one every mesh edit applies to.
#[test]
fn a_fill_targets_the_selected_object() {
    let mut harness = Harness::new("paintFill");
    harness.interaction.selection.insert(MESH_INTERACTION_DOMAIN.into(), protocol::DomainSelection { granularity: "object".into(), ids: vec!["lowpoly-document.obj-2".into()], anchor_id: None });
    let (emit, _) = harness.finish(&mut harness.work(), lowpoly_contract().max_work_units_per_step);
    assert!(matches!(emit.artifact_mutations.as_slice(), [LowpolyMutation::EditPaintLayer(edit)] if edit.object_id == "obj-2"));
    assert_eq!(emit.artifact_mutations, harness.at_once().artifact_mutations);
}

/// 🧹️ A typed line that was understood is emptied with its edit; any other text stays for the author to correct.
#[test]
fn a_taken_line_is_emptied_and_an_unknown_one_stays() {
    for (typed, taken) in [("move x 0.5", true), ("subdivide", true), ("bogus", false)] {
        let mut harness = Harness::new("subdivide");
        harness.interaction.selection.insert(MESH_INTERACTION_DOMAIN.into(), protocol::DomainSelection { granularity: "object".into(), ids: vec!["lowpoly-document.obj-1".into()], anchor_id: None });
        let doc = ArtifactView::with_operation(&harness.snapshot, &harness.history, harness.operation.clone());
        let cfg = ConfigView { snapshot: &harness.config, window: None };
        let mut scratch = LowpolyDispatch::new(&harness.snapshot, &harness.config, &harness.interaction).scratch(&harness.context);
        let emit = engagement_submit::handle(&engagement_submit::EngagementSubmit { value: Some(typed.into()) }, &doc, &cfg, &mut scratch).expect("submit");
        let emptied = matches!(emit.config_mutations.last(), Some(LowpolyConfigMutation::SetEngagementInput(edit)) if edit.value.is_empty());
        assert_eq!((emptied, !emit.artifact_mutations.is_empty()), (taken, taken), "{typed}");
    }
}

#[test]
fn every_staged_tool_has_a_case() {
    let mut tools: Vec<String> = cases().into_iter().map(|(tool, _)| tool).collect();
    let elsewhere: Vec<String> = fixture()["coveredElsewhere"].as_array().expect("tools").iter().map(|tool| tool.as_str().expect("tool").to_string()).collect();
    let mut staged: Vec<String> = LOWPOLY_STAGED_TOOL_IDS.iter().map(|tool| (*tool).to_string()).filter(|tool| !elsewhere.contains(tool)).collect();
    tools.sort();
    staged.sort();
    assert_eq!(tools, staged);
}

#[test]
fn staged_turns_stay_within_fuel_and_publish_the_synchronous_edit_once() {
    for (tool, fuel) in cases() {
        let harness = Harness::new(&tool);
        let mut work = harness.work();
        let (emit, turns) = harness.finish(&mut work, fuel);
        let expected = harness.at_once();
        assert_eq!(emit.artifact_mutations, expected.artifact_mutations, "{tool}");
        assert!(!emit.artifact_mutations.is_empty(), "{tool}");
        assert!(turns >= 4, "{tool} must show work between preparing and publishing");
        assert!(harness.turn(&mut work, fuel).is_err(), "{tool} published twice");
        close(&mut work);
    }
}

#[test]
fn cancel_at_the_first_middle_and_last_turn_publishes_nothing() {
    for (tool, fuel) in cases() {
        let harness = Harness::new(&tool);
        let (_, turns) = harness.finish(&mut harness.work(), fuel);
        for cancel_after in [1, turns / 2, turns - 1] {
            let mut work = harness.work();
            for _ in 0..cancel_after {
                assert!(harness.turn(&mut work, fuel).expect("turn").0.is_none(), "{tool} published before turn {turns}");
            }
            close(&mut work);
            assert!(harness.turn(&mut work, fuel).is_err(), "{tool} ran after cancel");
        }
    }
}

#[test]
fn a_restored_work_replays_and_publishes_once() {
    for (tool, fuel) in cases() {
        let harness = Harness::new(&tool);
        let mut original = harness.work();
        let (_, turns) = harness.finish(&mut harness.work(), fuel);
        for _ in 0..turns - 1 {
            harness.turn(&mut original, fuel).expect("turn");
        }
        let checkpoint: Vec<u8> = (0..).map_while(|index| original.checkpoint_byte(index)).collect();
        let mut restored = harness.work();
        restored.restore(&checkpoint).expect("restore");
        assert!(harness.turn(&mut restored, fuel).expect("turn").1, "{tool} must report its replay");
        let (emit, _) = harness.finish(&mut restored, fuel);
        assert_eq!(emit.artifact_mutations, harness.at_once().artifact_mutations, "{tool}");
        let finished: Vec<u8> = (0..).map_while(|index| restored.checkpoint_byte(index)).collect();
        let mut after = harness.work();
        after.restore(&finished).expect("restore");
        assert!(harness.turn(&mut after, fuel).is_err(), "{tool} published again after restart");
        close(&mut original);
    }
}
