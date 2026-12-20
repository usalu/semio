use super::*;
use semio_s_artifact_process_process3d_kernel_replay::evaluation::{combine, output_signature};
use crate::tree::PieceState;
use semio_s_artifact_process_process3d_model::snapshot::{piece_id, ProcessStep};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).expect("neutral memo fixture")
}

fn solid(fixture: &serde_json::Value, name: &str) -> WorkingSolid {
    let [width, depth, height] = std::array::from_fn(|index| fixture[name][index].as_f64().unwrap());
    WorkingSolid::Box { width, depth, height }
}

fn stock(fixture: &serde_json::Value) -> Stock {
    Stock { material: None, id: "stock".into(), label: "Stock".into(), solid: solid(fixture, "stockSize"), pose: Pose::default() }
}

fn step(id: &str, input: &str, measure: ProcessMeasure) -> ProcessStep {
    ProcessStep { id: id.into(), label: id.into(), input: input.into(), enabled: true, origin: None, measure }
}

fn noop_cut_pose(fixture: &serde_json::Value) -> Pose {
    Pose { position: std::array::from_fn(|index| fixture["noopCutOffset"][index].as_f64().unwrap()), ..Pose::default() }
}

fn chain_scene(fixture: &serde_json::Value) -> ProcessWorkingScene {
    let count = fixture["noopSteps"].as_u64().unwrap() as usize;
    let mut steps = (0..count).map(|index| {
        let input = if index == 0 { "stock".to_owned() } else { piece_id(&format!("cut-{}", index - 1), 0) };
        step(&format!("cut-{index}"), &input, ProcessMeasure::Cut { tool: solid(fixture, "noopCutSize"), pose: noop_cut_pose(fixture) })
    }).collect::<Vec<_>>();
    steps.push(step("attach", &piece_id(&format!("cut-{}", count - 1), 0), ProcessMeasure::Attach { component: solid(fixture, "attachmentSize"), pose: Pose::default() }));
    ProcessWorkingScene { stock: stock(fixture), steps }
}

fn chain_signatures(session: &ProcessKernelReplay, scene: &ProcessWorkingScene) -> Vec<u64> {
    let mut piece = session.stock_signature;
    let mut signatures = vec![piece];
    for step in &scene.steps {
        let step_signature = fixture_step_signature(piece, step);
        signatures.push(step_signature);
        piece = output_signature(step_signature, 0);
    }
    signatures
}

fn fixture_step_signature(input: u64, step: &ProcessStep) -> u64 {
    combine(combine(input, hash_value(&step.measure)), hash_value(&step.origin))
}

#[test]
fn long_chain_keeps_every_step_result_and_serves_rewinds_from_the_memo() {
    let fixture = fixture();
    let scene = chain_scene(&fixture);
    let mut session = ProcessKernelReplay::new();
    let last = replay_tree(&mut session, &scene, None).expect("replay succeeds");
    let fused = last.leaves().next().expect("the attach leaves one fused piece").clone();
    assert!((fused.volume - fixture["fusedVolume"].as_f64().unwrap()).abs() < 1e-9);
    assert_eq!(last.tree.leaves, vec![piece_id("attach", 0)]);
    let signatures = chain_signatures(&session, &scene);
    assert_eq!(session.tables.results.len(), scene.steps.len() + 1, "a long timeline keeps one result per step and the stock");
    assert_eq!(session.tables.order.iter().copied().collect::<Vec<_>>(), signatures);
    let rewound = replay_tree(&mut session, &scene, Some(0)).expect("rewind succeeds");
    let stock = rewound.leaves().next().expect("stock leaf");
    assert!((stock.volume - fixture["stockVolume"].as_f64().unwrap()).abs() < 1e-9);
    assert_eq!(rewound.tree.root.state, PieceState::Leaf);
    assert_eq!(session.tables.results.len(), scene.steps.len() + 1);
    let again = replay_tree(&mut session, &scene, None).expect("replay succeeds");
    assert_eq!(again.leaves().next().unwrap().handle, fused.handle, "the whole tree is served from the memo");
}

#[test]
fn memo_is_bounded_and_drops_the_least_recently_used_results() {
    let fixture = fixture();
    let mut session = ProcessKernelReplay::new();
    let variants = fixture["variantCuts"].as_u64().unwrap() as usize;
    let scene_of = |index: usize| {
        let tool = WorkingSolid::Box { width: 0.1 + index as f64 * 1e-3, depth: 0.1, height: 0.1 };
        ProcessWorkingScene { stock: stock(&fixture), steps: vec![step("cut", "stock", ProcessMeasure::Cut { tool, pose: noop_cut_pose(&fixture) })] }
    };
    for index in 0..variants {
        replay_tree(&mut session, &scene_of(index), None).expect("variant replays");
    }
    assert_eq!(session.tables.results.len() as u64, fixture["memoCapacity"].as_u64().unwrap());
    let signature = |index: usize| fixture_step_signature(session.stock_signature, &scene_of(index).steps[0]);
    assert!(!session.tables.results.contains_key(&signature(0)));
    assert!(session.tables.results.contains_key(&signature(variants - 1)));
    assert!(session.tables.results.contains_key(&session.stock_signature), "the stock is used by every pass and stays recent");
}

#[test]
fn editing_one_branch_never_re_evaluates_its_siblings() {
    let fixture = fixture();
    let cut = |id: &str, input: &str, width: f64| step(id, input, ProcessMeasure::Cut { tool: WorkingSolid::Box { width, depth: 4.0, height: 4.0 }, pose: Pose::default() });
    let drill = |input: &str, radius: f64| step("drill", input, ProcessMeasure::Drill { radius, depth: 4.0, pose: Pose { position: [0.7, 0.0, 0.0], ..Pose::default() } });
    let scene_of = |radius: f64| ProcessWorkingScene { stock: stock(&fixture), steps: vec![cut("split", "stock", 0.5), drill("split#1", radius), step("attach", "split#0", ProcessMeasure::Attach { component: WorkingSolid::Box { width: 0.2, depth: 0.2, height: 0.2 }, pose: Pose { position: [-0.5, 0.0, 1.05], ..Pose::default() } })] };
    let mut session = ProcessKernelReplay::new();
    let before = replay_tree(&mut session, &scene_of(0.1), None).expect("replay succeeds");
    assert_eq!(before.tree.leaves, vec![piece_id("attach", 0), piece_id("drill", 0)]);
    let sibling = before.pieces.iter().find(|piece| piece.id == piece_id("attach", 0)).unwrap().handle.clone();
    let entries = session.tables.results.len();
    let after = replay_tree(&mut session, &scene_of(0.2), None).expect("replay succeeds");
    let sibling_after = after.pieces.iter().find(|piece| piece.id == piece_id("attach", 0)).unwrap().handle.clone();
    assert_eq!(sibling, sibling_after, "the sibling branch is served from the memo");
    assert_eq!(session.tables.results.len(), entries + 1, "only the edited step is evaluated again");
}

/// 🌿️ A cure changes only the selected branch and carries no extra material.
#[test]
fn wet_cure_keeps_sibling_branch_and_volume() {
    let fixture = fixture();
    let mut concrete = stock(&fixture);
    concrete.material = Some(semio_s_artifact_process_process3d_model::snapshot::StockMaterial::Concrete);
    let split = step("split", "stock", ProcessMeasure::Cut { tool: WorkingSolid::Box { width: 0.5, depth: 4.0, height: 4.0 }, pose: Pose::default() });
    let cure = step("cure", "split#0", ProcessMeasure::WetCure { duration_seconds: 604800.0, blanket_width: 2.0, blanket_depth: 2.0, pose: Pose::default() });
    let scene = ProcessWorkingScene { stock: concrete, steps: vec![split, cure] };
    let mut session = ProcessKernelReplay::new();
    let before = replay_tree(&mut session, &scene, Some(1)).unwrap();
    let volume: f64 = before.leaves().map(|piece| piece.volume).sum();
    let after = replay_tree(&mut session, &scene, None).unwrap();
    after.require_no_failure().unwrap();
    assert_eq!(after.leaves().map(|piece| piece.volume).sum::<f64>(), volume);
    assert_eq!(after.pieces.iter().find(|piece| piece.id == "cure#0").unwrap().curing.unwrap().moist_seconds, 604800.0);
    assert_eq!(after.pieces.iter().find(|piece| piece.id == "split#1").unwrap().curing.unwrap().moist_seconds, 0.0);
}

#[test]
fn preview_replay_retires_transient_operands_and_memoizes_pieces() {
    let fixture = fixture();
    let scene = chain_scene(&fixture);
    let mut preview = ProcessPreviewReplay::default();
    let (mesh, volume) = preview.evaluate(&scene, None).unwrap();
    assert!(mesh.is_some());
    assert!((volume - fixture["fusedVolume"].as_f64().unwrap()).abs() < 1e-9);
    let live = preview.replay.tables.live().len();
    assert_eq!(preview.replay.kernel.registry_len(), live);
    let pieces = preview.pieces(&scene, None).unwrap();
    assert_eq!(pieces.iter().map(|piece| (piece.id.as_str(), piece.attachment)).collect::<Vec<_>>(), vec![("attach@component", true), ("attach#0", false)]);
    let meshes = preview.meshes.len();
    let (_, volume) = preview.evaluate(&scene, Some(0)).unwrap();
    assert!((volume - fixture["stockVolume"].as_f64().unwrap()).abs() < 1e-9);
    assert_eq!(preview.meshes.len(), meshes + 1);
    assert_eq!(preview.replay.kernel.registry_len(), preview.replay.tables.live().len());
    let (_, volume) = preview.evaluate(&scene, Some(scene.steps.len() - 1)).unwrap();
    assert!((volume - fixture["stockVolume"].as_f64().unwrap()).abs() < 1e-9);
    let (_, volume) = preview.evaluate(&scene, None).unwrap();
    assert!((volume - fixture["fusedVolume"].as_f64().unwrap()).abs() < 1e-9);
}
