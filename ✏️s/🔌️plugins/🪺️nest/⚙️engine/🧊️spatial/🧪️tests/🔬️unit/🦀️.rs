//! 🧪️ Behaviour of the 3D engine against the language neutral fixtures of `🧫️fixtures`.

use semio_s_plugin_nest_spatial::*;
use semio_s_plugin_nest_foundation::{ProblemMapping, ViolationKind};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[path = "live-rules.rs"]
mod live_rules;

const MIXED: [&str; 6] = ["📦️boxes", "🔠️ells", "🔻️tetrahedra", "🛢️cylinder", "🕸️mesh-container", "🚧️obstacle"];

/// 🗂️ Folder of the fixtures.
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/🧫️fixtures")
}

/// 📇️ Every fixture name, sorted.
fn names() -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(root()).expect("fixtures").map(|e| e.expect("entry").file_name().into_string().expect("utf-8")).filter(|n| !n.starts_with('.')).collect();
    out.sort();
    out
}

/// 📖️ One fixture document.
fn fixture(name: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(root().join(name).join("🔣️.json")).expect(name)).expect(name)
}

fn number(v: &Value, key: &str, default: f64) -> f64 {
    v.get(key).and_then(Value::as_f64).unwrap_or(default)
}

fn whole(v: &Value, key: &str) -> Option<u32> {
    v.get(key).and_then(Value::as_u64).map(|n| n as u32)
}

fn flag(v: &Value, key: &str, default: bool) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(default)
}

fn items<'a>(v: &'a Value, key: &str) -> &'a [Value] {
    v.get(key).and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default()
}

fn numbers<const N: usize>(v: &Value) -> [f64; N] {
    std::array::from_fn(|i| v[i].as_f64().expect("number"))
}

fn mesh(v: &Value) -> (Vec<[f64; 3]>, Vec<[u32; 3]>) {
    (items(v, "vertices").iter().map(numbers).collect(), items(v, "triangles").iter().map(|t| numbers::<3>(t).map(|i| i as u32)).collect())
}

fn shape(v: &Value) -> SpatialShape {
    if let Some(b) = v.get("box") {
        return SpatialShape::Box { size: numbers(&b["size"]) };
    }
    let (vertices, triangles) = mesh(&v["mesh"]);
    SpatialShape::Mesh { vertices, triangles }
}

fn part(v: &Value) -> SpatialPart {
    let mut out = SpatialPart::new(shape(&v["shape"]), whole(v, "quantity").expect("quantity"));
    out.priority = number(v, "priority", 0.0) as i32;
    out.value = number(v, "value", 0.0);
    out.mass = number(v, "mass", out.mass);
    out.centre_of_mass = v.get("centreOfMass").filter(|c| !c.is_null()).map(numbers);
    out.orientations = match &v["orientations"] {
        Value::Null => OrientationPolicy::default(),
        Value::String(s) => match s.as_str() {
            "fixed" => OrientationPolicy::Fixed,
            "upright" => OrientationPolicy::Upright,
            "quarter" => OrientationPolicy::Quarter,
            "free" => OrientationPolicy::Free,
            other => panic!("orientations {other}"),
        },
        list => OrientationPolicy::List(items(list, "list").iter().map(numbers).collect()),
    };
    out.stackable = flag(v, "stackable", true);
    out.max_load = v.get("maxLoad").and_then(Value::as_f64);
    out.fragile = flag(v, "fragile", false);
    out.group = whole(v, "group");
    out.stop = whole(v, "stop");
    out.clearance = number(v, "clearance", 0.0);
    out.containers = items(v, "containers").iter().map(|c| c.as_u64().expect("index") as u32).collect();
    out
}

fn container(v: &Value) -> SpatialContainer {
    let s = &v["shape"];
    let shape_of = if let Some(b) = s.get("box") {
        ContainerShape::Box { size: numbers(&b["size"]) }
    } else if let Some(c) = s.get("cylinder") {
        ContainerShape::Cylinder { radius: number(c, "radius", 0.0), height: number(c, "height", 0.0) }
    } else {
        let (vertices, triangles) = mesh(&s["mesh"]);
        ContainerShape::Mesh { vertices, triangles }
    };
    let mut out = SpatialContainer::new(shape_of, whole(v, "quantity").expect("quantity"));
    out.obstacles = items(v, "obstacles").iter().map(|o| Obstacle { shape: shape(&o["shape"]), position: numbers(&o["position"]), rotation: numbers(&o["rotation"]) }).collect();
    out.cost = number(v, "cost", out.cost);
    out.max_mass = v.get("maxMass").and_then(Value::as_f64);
    out.wall_clearance = number(v, "wallClearance", 0.0);
    out.loading_side = match v.get("loadingSide").and_then(Value::as_str).unwrap_or("top") {
        "top" => LoadingSide::Top,
        "+x" => LoadingSide::PositiveX,
        "-x" => LoadingSide::NegativeX,
        "+y" => LoadingSide::PositiveY,
        "-y" => LoadingSide::NegativeY,
        other => panic!("loading side {other}"),
    };
    out
}

/// 🧾️ The engine problem of a fixture problem.
fn problem(v: &Value) -> SpatialProblem {
    let r = &v["rules"];
    let defaults = SpatialRules::default();
    let rules = SpatialRules {
        clearance: number(r, "clearance", defaults.clearance),
        objective: match r.get("objective").and_then(Value::as_str).unwrap_or("minimiseHeight") {
            "minimiseHeight" => SpatialObjective::MinimiseHeight,
            "minimiseContainers" => SpatialObjective::MinimiseContainers,
            "minimiseCost" => SpatialObjective::MinimiseCost,
            "maximiseValue" => SpatialObjective::MaximiseValue,
            "subsetSum" => SpatialObjective::SubsetSum,
            other => panic!("objective {other}"),
        },
        min_support: number(r, "minSupport", defaults.min_support),
        gravity: flag(r, "gravity", defaults.gravity),
        balance: r.get("balance").filter(|b| !b.is_null()).map(|b| Balance { x: number(b, "x", 0.0), y: number(b, "y", 0.0) }),
        unload_order: flag(r, "unloadOrder", defaults.unload_order),
        no_interlocking: flag(r, "noInterlocking", defaults.no_interlocking),
        cavities: flag(r, "cavities", defaults.cavities),
        work_limit: r.get("workLimit").and_then(Value::as_u64),
        target_volume: r.get("targetVolume").and_then(Value::as_f64),
        search_lanes: whole(r, "searchLanes").unwrap_or(defaults.search_lanes),
        stall_rounds: whole(r, "stallRounds").unwrap_or(defaults.stall_rounds),
    };
    SpatialProblem { parts: items(v, "parts").iter().map(part).collect(), containers: items(v, "containers").iter().map(container).collect(), rules }
}

/// 📍️ Placements written in a fixture under `key`.
fn placements(case: &Value, key: &str) -> Vec<SpatialPlacement> {
    items(case, key)
        .iter()
        .map(|p| SpatialPlacement {
            instance: InstanceId::new(whole(p, "part").expect("part"), whole(p, "copy").expect("copy")),
            stock: StockId::new(whole(p, "container").expect("container"), whole(p, "containerCopy").expect("containerCopy")),
            pose: SpatialPose { position: numbers(&p["position"]), rotation: numbers(&p["rotation"]) },
            hold: match p.get("hold").and_then(Value::as_str).unwrap_or("free") {
                "free" => Hold::Free,
                "pinned" => Hold::Pinned,
                "dragged" => Hold::Dragged,
                other => panic!("hold {other}"),
            },
        })
        .collect()
}

fn start(case: &Value) -> SpatialNester {
    SpatialNester::new(problem(&case["problem"]), &placements(case, "warm"), case.get("seed").and_then(Value::as_u64).unwrap_or(1)).expect("valid problem")
}

/// 🏃️ Runs about `units` work units.
fn run(nester: &mut SpatialNester, units: u64) -> Advance {
    let mut done = 0;
    nester.step(&mut || {
        done += 1;
        done >= units
    })
}

/// 🏁️ Runs until nothing is left to try.
fn finish(nester: &mut SpatialNester) {
    while nester.step(&mut || false) != Advance::Exhausted {}
}

fn solved(case: &Value) -> SpatialNester {
    let mut nester = start(case);
    finish(&mut nester);
    nester
}

fn kinds(violations: &[Violation]) -> BTreeSet<String> {
    violations.iter().map(|v| v.kind.id().to_owned()).collect()
}

fn found(nester: &SpatialNester, instance: InstanceId) -> Option<&SpatialPlacement> {
    nester.best().placements.iter().find(|p| p.instance == instance)
}

fn assert_valid(problem: &SpatialProblem, nester: &SpatialNester) {
    assert_eq!(verify(problem, &nester.best().placements), Vec::new());
}

/// 🔍️ Compares a solved layout with the `expect` object of a fixture.
fn assert_expected(name: &str, problem: &SpatialProblem, nester: &SpatialNester, expect: &Value) {
    let layout = &nester.best().placements;
    let report = report(problem, layout).expect("valid problem");
    if let Some(volume) = expect["packedVolume"].as_f64() {
        assert!((report.packed_volume - volume).abs() < 1e-8, "{name}: packed volume");
    }
    if let Some(placed) = expect.get("placed").and_then(Value::as_u64) {
        assert_eq!(layout.len() as u64, placed, "{name}: placed");
    }
    if let Some(counts) = expect.get("partCounts").and_then(Value::as_array) {
        let actual: Vec<u64> = (0..problem.parts.len() as u32).map(|p| layout.iter().filter(|l| l.instance.part == p).count() as u64).collect();
        assert_eq!(actual, counts.iter().map(|c| c.as_u64().expect("count")).collect::<Vec<_>>(), "{name}: part counts");
    }
    if let Some(height) = expect.get("maxHeight").and_then(Value::as_f64) {
        assert!(report.containers.iter().all(|c| c.height <= height + 1e-6), "{name}: height {:?}", report.containers);
    }
    let used: BTreeSet<StockId> = layout.iter().map(|l| l.stock).collect();
    if let Some(stocks) = expect.get("stocks").and_then(Value::as_u64) {
        assert_eq!(used.len() as u64, stocks, "{name}: containers used");
    }
    if let Some(wanted) = expect.get("containerKinds").and_then(Value::as_array) {
        let actual: BTreeSet<u64> = used.iter().map(|s| u64::from(s.stock)).collect();
        assert_eq!(actual, wanted.iter().map(|c| c.as_u64().expect("kind")).collect(), "{name}: container kinds");
    }
    if let Some(parts) = expect.get("sameContainer").and_then(Value::as_array) {
        for p in parts.iter().map(|p| p.as_u64().expect("part") as usize) {
            let stocks: Vec<StockId> = layout.iter().filter(|l| l.instance.part as usize == p).map(|l| l.stock).collect();
            assert_eq!(stocks.len() as u32, problem.parts[p].quantity, "{name}: group placed");
            assert!(stocks.windows(2).all(|w| w[0] == w[1]), "{name}: group split {stocks:?}");
        }
    }
    if let Some(order) = expect.get("ascending") {
        let axis = order["axis"].as_u64().expect("axis") as usize;
        let at: Vec<f64> = items(order, "parts").iter().map(|p| found(nester, InstanceId::new(p.as_u64().expect("part") as u32, 0)).expect("placed").pose.position[axis]).collect();
        assert!(at.windows(2).all(|w| w[0] < w[1]), "{name}: order {at:?}");
    }
    for (key, within) in [("comWithin", true), ("comOutside", false)] {
        if let Some(limit) = expect.get(key) {
            let limit: [f64; 2] = numbers(limit);
            let ContainerShape::Box { size } = problem.containers[0].shape else { panic!("{name}: balance needs a box") };
            let com = report.containers[0].centre_of_mass;
            let inside = (0..2).all(|i| (com[i] - size[i] * 0.5).abs() <= limit[i] * size[i] + 1e-6);
            assert_eq!(inside, within, "{name}: centre of mass {com:?}");
        }
    }
}

fn relaxed(case: &Value) -> Value {
    let mut out = case.clone();
    for (pointer, value) in case["relax"].as_object().expect("relax") {
        let (parent, key) = pointer.rsplit_once('/').expect("pointer");
        out["problem"].pointer_mut(parent).and_then(Value::as_object_mut).expect(pointer).insert(key.to_owned(), value.clone());
    }
    out["expect"] = case["relaxedExpect"].clone();
    out
}

fn check_side(name: &str, case: &Value, solve: bool) {
    let problem = problem(&case["problem"]);
    let expect = &case["expect"];
    if case.get("layout").is_some() {
        let wanted: BTreeSet<String> = items(expect, "violations").iter().map(|v| v.as_str().expect("id").to_owned()).collect();
        assert_eq!(kinds(&verify(&problem, &placements(case, "layout"))), wanted, "{name}: hand layout");
    }
    if solve {
        let nester = solved(case);
        assert_valid(&problem, &nester);
        assert_expected(name, &problem, &nester, expect);
    }
}

/// ⚖️ Solves and judges a fixture, then again with its rule switched off.
fn check(name: &str) {
    let case = fixture(name);
    check_side(name, &case, true);
    if case.get("relax").is_some() {
        let other = relaxed(&case);
        let solve = other["expect"].as_object().expect("expectation").keys().any(|k| k != "violations");
        check_side(&format!("{name} relaxed"), &other, solve);
    }
}

#[test]
fn boxes_are_all_placed_validly() {
    check("📦️boxes");
    check("🗼️height");
}

#[test]
fn concave_meshes_are_placed_validly() {
    check("🔠️ells");
}

#[test]
fn tetrahedra_are_placed_validly() {
    check("🔻️tetrahedra");
}

#[test]
fn a_cylinder_is_filled_validly() {
    check("🛢️cylinder");
}

#[test]
fn a_mesh_container_is_filled_validly() {
    check("🕸️mesh-container");
}

#[test]
fn obstacles_are_avoided() {
    check("🚧️obstacle");
}

#[test]
fn support_rule() {
    check("🪵️support");
}

#[test]
fn fragile_rule() {
    check("🥚️fragile");
}

#[test]
fn stackable_rule() {
    check("🚫️stackable");
}

#[test]
fn max_load_rule() {
    check("🏋️max-load");
}

#[test]
fn container_mass_rule() {
    check("⚖️mass");
}

#[test]
fn balance_rule() {
    check("🎯️balance");
}

#[test]
fn unload_order_rule() {
    check("🚚️unload-order");
}

#[test]
fn interlocking_rule() {
    check("🪝️interlock");
}

#[test]
fn part_in_cavity_rule() {
    check("🕳️cavity");
}

#[test]
fn group_rule() {
    check("👪️group");
}

#[test]
fn clearance_rule() {
    check("↔️clearance");
}

#[test]
fn priority_beats_volume() {
    check("🥇️priority");
}

#[test]
fn value_objective() {
    check("💎️value");
}

#[test]
fn cost_objective() {
    check("💶️cost");
}

#[test]
fn several_containers_are_opened() {
    check("🗃️containers");
}

#[test]
fn allowed_containers() {
    check("🔐️allowed");
}

#[test]
fn verify_detects_every_hand_made_violation() {
    let mut seen = BTreeSet::new();
    for name in names() {
        let case = fixture(&name);
        if case.get("layout").is_some() {
            check_side(&name, &case, false);
            seen.extend(items(&case["expect"], "violations").iter().map(|v| v.as_str().expect("id").to_owned()));
        }
    }
    let all = ["overlap", "spacing", "outside-stock", "rotation", "stock-not-allowed", "duplicate", "unknown-instance", "unknown-stock", "support", "load", "fragile", "stackable", "mass", "balance", "unload-order", "interlocked", "group"];
    assert_eq!(seen, all.iter().map(|&k| k.to_owned()).collect());
}

#[test]
fn layouts_do_not_depend_on_the_thread_count() {
    for name in MIXED {
        let case = fixture(name);
        let layouts: Vec<_> = [1, 2, 4]
            .into_iter()
            .map(|threads| {
                let mut nester = start(&case);
                nester.set_threads(threads);
                finish(&mut nester);
                (nester.best().clone(), nester.metrics().work_units)
            })
            .collect();
        assert_eq!(layouts[0], layouts[1], "{name}: 2 threads");
        assert_eq!(layouts[0], layouts[2], "{name}: 4 threads");
    }
}

#[test]
fn layouts_do_not_depend_on_step_slicing() {
    for name in ["📦️boxes", "🔠️ells"] {
        let case = fixture(name);
        let whole = solved(&case);
        for slice in [1, 7, 64] {
            let mut nester = start(&case);
            while run(&mut nester, slice) != Advance::Exhausted {}
            assert_eq!(nester.best(), whole.best(), "{name}: slice {slice}");
            assert_eq!(nester.encode(), whole.encode(), "{name}: slice {slice}");
        }
    }
}

/// 🧰️ Mixed boxes with a work budget no test reaches.
fn roomy() -> (Value, SpatialProblem) {
    let mut case = fixture("📦️boxes");
    case["problem"]["rules"]["workLimit"] = json!(1_000_000);
    let problem = problem(&case["problem"]);
    (case, problem)
}

#[test]
fn incremental_preparation_matches_the_constructor_at_every_slice() {
    let (case, problem) = roomy();
    let warm = placements(&case, "warm");
    let expected = SpatialNester::new(problem.clone(), &warm, 1).unwrap();
    for slice in [1, 7, 64] {
        let mut preparation = SpatialNesterPreparation::new(problem.clone(), &warm, 1).unwrap();
        let mut turns = 0;
        loop {
            let mut visits = 0;
            let done = preparation.step(&mut || { visits += 1; visits >= slice });
            turns += 1;
            assert!(visits <= slice);
            if done { break; }
        }
        if slice == 1 { assert!(turns > problem.parts.iter().map(|part| part.quantity as usize).sum::<usize>()); }
        let mut actual = preparation.finish().expect("complete preparation");
        assert_eq!(actual.encode(), expected.encode());
        run(&mut actual, 100);
        let mut direct = SpatialNester::new(problem.clone(), &warm, 1).unwrap();
        run(&mut direct, 100);
        assert_eq!(actual.encode(), direct.encode());
    }
}

#[test]
fn preparation_processes_warm_rows_one_at_a_time() {
    let (_, problem, mut warm) = two_cubes(Hold::Pinned);
    warm.push(warm[0]);
    let expected = SpatialNester::new(problem.clone(), &warm, 9).unwrap().encode();
    let mut setup = SpatialNesterPreparation::new(problem.clone(), &warm, 9).unwrap();
    let (_, total) = setup.progress();
    for done in 1..=warm.len() as u64 {
        assert!(!setup.step(&mut || true));
        assert_eq!(setup.progress(), (done, total));
    }
    while !setup.step(&mut || true) {}
    let (done, final_total) = setup.progress();
    assert_eq!(done, final_total);
    assert_eq!(setup.finish().unwrap().encode(), expected);
    warm[0].instance = InstanceId::new(1, 0);
    assert!(matches!(SpatialNesterPreparation::new(problem, &warm, 9), Err(NestRefusal::UnknownInstance(_))));
}

#[test]
fn preparation_replays_each_warm_body_per_lane_incrementally() {
    let (_, problem, warm) = two_cubes(Hold::Pinned);
    let expected = SpatialNester::new(problem.clone(), &warm, 9).unwrap().encode();
    let mut setup = SpatialNesterPreparation::new(problem.clone(), &warm, 9).unwrap();
    let preparation_units = warm.len() + warm.iter().filter(|row| !row.hold.fixed()).count() + 1 + problem.parts.len() + problem.parts.iter().map(|part| part.quantity as usize).sum::<usize>();
    for _ in 0..preparation_units { assert!(!setup.step(&mut || true)); }
    let (mut done, estimate) = setup.progress();
    assert!(estimate - done > (problem.rules.search_lanes as usize * (warm.len() + 1)) as u64);
    while !setup.step(&mut || true) {
        let (completed, total) = setup.progress();
        assert_eq!(completed, done + 1);
        assert!(completed <= total);
        done = completed;
    }
    assert_eq!(setup.progress(), (done, done));
    assert_eq!(setup.finish().unwrap().encode(), expected);
}



#[test]
fn pins_and_drags_are_never_moved() {
    let (mut case, problem) = roomy();
    case["warm"] = json!([
        {"part": 0, "copy": 0, "container": 0, "containerCopy": 0, "position": [170.0, 80.0, 15.0], "rotation": [1.0, 0.0, 0.0, 0.0], "hold": "pinned"},
        {"part": 1, "copy": 2, "container": 0, "containerCopy": 0, "position": [100.0, 50.0, 20.0], "rotation": [1.0, 0.0, 0.0, 0.0], "hold": "dragged"}
    ]);
    let held = placements(&case, "warm");
    let mut nester = start(&case);
    for _ in 0..20 {
        run(&mut nester, 100);
        for h in &held {
            assert_eq!(found(&nester, h.instance), Some(h));
            assert!(nester.live().placements.contains(h));
        }
        assert_valid(&problem, &nester);
    }
}

#[test]
fn conflicting_pins_are_kept_and_the_rest_is_nested() {
    let (mut case, problem) = roomy();
    case["warm"] = json!([
        {"part": 1, "copy": 0, "container": 0, "containerCopy": 0, "position": [20.0, 20.0, 20.0], "rotation": [1.0, 0.0, 0.0, 0.0], "hold": "pinned"},
        {"part": 1, "copy": 1, "container": 0, "containerCopy": 0, "position": [30.0, 20.0, 20.0], "rotation": [1.0, 0.0, 0.0, 0.0], "hold": "pinned"}
    ]);
    let mut nester = start(&case);
    run(&mut nester, 400);
    assert_eq!(nester.best().placements.len(), 20);
    let conflicts = verify(&problem, &nester.best().placements);
    assert_eq!(kinds(&conflicts), BTreeSet::from(["overlap".to_owned()]));
    assert!(conflicts.iter().all(|v| v.instances == [InstanceId::new(1, 0), InstanceId::new(1, 1)]));
}

#[test]
fn amendments_continue_the_run() {
    let (case, problem) = roomy();
    let mut nester = start(&case);
    run(&mut nester, 300);
    let instance = InstanceId::new(0, 0);
    let stock = StockId::new(0, 0);
    let pose = SpatialPose { position: [30.0, 20.0, 15.0], rotation: math::IDENTITY };
    let apply = |nester: &mut SpatialNester, amendment| {
        let before = nester.metrics().work_units;
        nester.amend(amendment).expect("amendment");
        assert_valid(&problem, nester);
        run(nester, 200);
        assert!(nester.metrics().work_units > before, "the run restarted or stopped");
        assert_valid(&problem, nester);
    };

    apply(&mut nester, Amendment::Drag { instance, stock, pose });
    assert_eq!(found(&nester, instance), Some(&SpatialPlacement { instance, stock, pose, hold: Hold::Dragged }));

    apply(&mut nester, Amendment::Drop { instance, stock, pose, pin: true });
    assert_eq!(found(&nester, instance), Some(&SpatialPlacement { instance, stock, pose, hold: Hold::Pinned }));

    apply(&mut nester, Amendment::Unpin(instance));
    assert_eq!(found(&nester, instance).map(|p| p.hold), Some(Hold::Free));

    apply(&mut nester, Amendment::Pin(instance));
    let pinned = *found(&nester, instance).expect("placed");
    assert_eq!(pinned.hold, Hold::Pinned);
    run(&mut nester, 500);
    assert_eq!(found(&nester, instance), Some(&pinned));

    apply(&mut nester, Amendment::Unplace(instance));
    run(&mut nester, 500);
    assert_eq!(found(&nester, instance), None);
    assert!(nester.best().unplaced.contains(&instance));

    apply(&mut nester, Amendment::Restore(instance));
    run(&mut nester, 2000);
    assert_eq!(found(&nester, instance).map(|p| p.hold), Some(Hold::Free));

    apply(&mut nester, Amendment::Drop { instance, stock, pose, pin: false });
    assert!(found(&nester, instance).is_none_or(|p| p.hold == Hold::Free));
}

#[test]
fn pin_uses_the_displayed_working_placement() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/📌️pin/live.json");
    let case: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let part = SpatialPart::new(SpatialShape::Box { size: numbers(&case["partSize"]) }, 2);
    let container = SpatialContainer::new(ContainerShape::Box { size: numbers(&case["containerSize"]) }, 1);
    let problem = SpatialProblem { parts: vec![part], containers: vec![container], rules: SpatialRules::default() };
    let warm: Vec<_> = case["warmPositions"].as_array().unwrap().iter().enumerate().map(|(copy, position)| SpatialPlacement {
        instance: InstanceId::new(0, copy as u32), stock: StockId::new(0, 0),
        pose: SpatialPose { position: numbers(position), rotation: math::IDENTITY }, hold: Hold::Free,
    }).collect();
    let mut nester = SpatialNester::new(problem.clone(), &warm, 1).unwrap();
    let mut displayed = None;
    for _ in 0..case["maxSteps"].as_u64().unwrap() {
        let progress = run(&mut nester, 1);
        displayed = nester.live().placements.iter().find(|p| found(&nester, p.instance).is_some_and(|best| best.pose != p.pose || best.stock != p.stock)).copied();
        if displayed.is_some() || progress == Advance::Exhausted { break; }
    }
    let displayed = displayed.expect("a working placement differs from the incumbent");
    nester.amend(Amendment::Pin(displayed.instance)).unwrap();
    assert_eq!(found(&nester, displayed.instance), Some(&SpatialPlacement { hold: Hold::Pinned, ..displayed }));
    run(&mut nester, 200);
    assert_eq!(found(&nester, displayed.instance), Some(&SpatialPlacement { hold: Hold::Pinned, ..displayed }));
    assert_valid(&problem, &nester);
}

#[test]
fn amendments_naming_nothing_are_refused() {
    let (case, _) = roomy();
    let mut nester = start(&case);
    let ghost = InstanceId::new(9, 0);
    assert_eq!(nester.amend(Amendment::Unplace(ghost)), Err(NestRefusal::UnknownInstance(ghost)));
    let stock = StockId::new(0, 3);
    let drag = Amendment::Drag { instance: InstanceId::new(0, 0), stock, pose: SpatialPose::default() };
    assert_eq!(nester.amend(drag), Err(NestRefusal::UnknownStock(stock)));
}

#[test]
fn a_checkpoint_continues_identically() {
    for name in ["📦️boxes", "🔠️ells", "🪵️support"] {
        let case = fixture(name);
        let problem = problem(&case["problem"]);
        let mut first = start(&case);
        run(&mut first, 137);
        let bytes = first.encode();
        let mut second = SpatialNester::restore(problem, &bytes).expect("checkpoint");
        assert_eq!(second.encode(), bytes, "{name}");
        finish(&mut first);
        finish(&mut second);
        assert_eq!(first.best(), second.best(), "{name}");
        assert_eq!(first.metrics(), second.metrics(), "{name}");
        assert_eq!(first.encode(), second.encode(), "{name}");
    }
}

#[test]
fn broken_checkpoints_and_problems_are_refused() {
    let (case, problem) = roomy();
    let bytes = start(&case).encode();
    let refused = |problem: SpatialProblem, bytes: &[u8]| SpatialNester::restore(problem, bytes).err().map(|e| e.id());
    assert_eq!(refused(problem.clone(), &bytes[..bytes.len() - 8]), Some("checkpoint"));
    let mut other = problem.clone();
    other.parts[0].quantity += 1;
    assert_eq!(refused(other, &bytes), Some("checkpoint"));
    assert_eq!(SpatialNester::new(SpatialProblem { parts: Vec::new(), ..problem }, &[], 1).err(), Some(NestRefusal::EmptyProblem));
}

#[test]
fn replacing_the_problem_keeps_placements_and_places_new_parts() {
    let (case, mut changed) = roomy();
    let mut nester = start(&case);
    run(&mut nester, 400);
    nester.amend(Amendment::Pin(InstanceId::new(0, 0))).expect("placed part");
    let before = nester.best().clone();
    let units = nester.metrics().work_units;
    let mapping = ProblemMapping::identity(changed.parts.len(), changed.containers.len());
    changed.parts.push(SpatialPart::new(SpatialShape::Box { size: [10.0; 3] }, 2));
    nester.replace_problem(changed.clone(), &mapping).expect("valid problem");
    for p in &before.placements {
        assert_eq!(found(&nester, p.instance), Some(p));
    }
    run(&mut nester, 1000);
    assert!(nester.metrics().work_units > units);
    assert_eq!(nester.best().placements.len(), before.placements.len() + 2);
    assert_valid(&changed, &nester);
}

/// 🧊️ Two free cubes at both ends of a long container, the first one optionally pinned.
fn two_cubes(hold: Hold) -> (SpatialNester, SpatialProblem, Vec<SpatialPlacement>) {
    let cube = SpatialPart::new(SpatialShape::Box { size: [30.0; 3] }, 2);
    let long = SpatialContainer::new(ContainerShape::Box { size: [100.0, 40.0, 40.0] }, 1);
    let problem = SpatialProblem { parts: vec![cube], containers: vec![long], rules: SpatialRules::default() };
    let at = |copy, x, hold| SpatialPlacement { instance: InstanceId::new(0, copy), stock: StockId::new(0, 0), pose: SpatialPose { position: [x, 15.0, 15.0], rotation: math::IDENTITY }, hold };
    let warm = vec![at(0, 15.0, Hold::Free), at(1, 85.0, hold)];
    (SpatialNester::new(problem.clone(), &warm, 1).expect("valid problem"), problem, warm)
}

#[test]
fn pruned_warm_copy_returns_to_the_queue() {
    let case: Value = serde_json::from_str(include_str!("warm-queue.json")).unwrap();
    let (_, problem, mut warm) = two_cubes(Hold::Free);
    warm[0].hold = Hold::Pinned;
    warm[1].pose.position = warm[0].pose.position;
    let mut nester = SpatialNester::new(problem.clone(), &warm, 1).unwrap();
    assert_eq!(nester.best().placements.len(), case["initialPlaced"].as_u64().unwrap() as usize);
    assert_eq!(nester.best().unplaced, vec![warm[1].instance]);
    finish(&mut nester);
    assert_eq!(nester.best().placements.len(), case["finalPlaced"].as_u64().unwrap() as usize);
    assert_eq!(found(&nester, warm[0].instance), Some(&warm[0]));
    assert_valid(&problem, &nester);
}

#[test]
fn replacing_the_problem_unplaces_only_what_became_invalid() {
    let (mut nester, mut changed, warm) = two_cubes(Hold::Free);
    changed.containers[0].shape = ContainerShape::Box { size: [60.0, 40.0, 40.0] };
    nester.replace_problem(changed.clone(), &ProblemMapping::identity(1, 1)).expect("valid problem");
    assert_eq!(found(&nester, warm[0].instance), Some(&warm[0]));
    assert_ne!(found(&nester, warm[1].instance).map(|p| p.pose), Some(warm[1].pose));
    assert_valid(&changed, &nester);
}

#[test]
fn replacing_the_problem_keeps_pins() {
    let (mut nester, mut changed, warm) = two_cubes(Hold::Pinned);
    changed.containers[0].shape = ContainerShape::Box { size: [60.0, 40.0, 40.0] };
    nester.replace_problem(changed, &ProblemMapping::identity(1, 1)).expect("valid problem");
    assert_eq!(found(&nester, warm[1].instance), Some(&warm[1]));
}

#[test]
fn removing_stock_discards_pins_without_placements() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/stock-removal.json")).unwrap();
    for case in fixture.as_array().unwrap() {
        let (_, mut problem, mut warm) = two_cubes(Hold::Free);
        let stock_kind = case["stockKind"].as_u64().unwrap() as u32;
        let stock_copy = case["stockCopy"].as_u64().unwrap() as u32;
        problem.containers[0].quantity = 2;
        if stock_kind > 0 { problem.containers.push(problem.containers[0].clone()); }
        warm[1].stock = StockId::new(stock_kind, stock_copy);
        let mut free = SpatialNester::new(problem.clone(), &warm, 1).unwrap();
        warm[1].hold = Hold::Pinned;
        let mut pinned = SpatialNester::new(problem.clone(), &warm, 1).unwrap();
        let counts = case["afterCounts"].as_array().unwrap();
        problem.containers.truncate(counts.len());
        for (container, count) in problem.containers.iter_mut().zip(counts) { container.quantity = count.as_u64().unwrap() as u32; }
        let stock = case["stockMapping"].as_array().unwrap().iter().map(|value| value.as_u64().map(|index| index as u32)).collect();
        let mapping = ProblemMapping { parts: vec![Some(0)], stock };
        free.replace_problem(problem.clone(), &mapping).unwrap();
        pinned.replace_problem(problem.clone(), &mapping).unwrap();
        assert_eq!(found(&pinned, warm[1].instance).is_some(), case["keepsPlacement"].as_bool().unwrap(), "{}", case["name"]);
        assert_eq!(pinned.best(), free.best());
        assert_eq!(pinned.encode(), free.encode());
        run(&mut pinned, 400);
        assert_valid(&problem, &pinned);
    }
}

#[test]
fn replacing_the_problem_renumbers_parts() {
    let (case, mut changed) = roomy();
    let mut nester = start(&case);
    run(&mut nester, 400);
    let before = nester.best().clone();
    changed.parts.remove(0);
    let mapping = ProblemMapping { parts: vec![None, Some(0), Some(1)], stock: vec![Some(0)] };
    nester.replace_problem(changed.clone(), &mapping).expect("valid problem");
    for p in before.placements.iter().filter(|p| p.instance.part > 0) {
        let renamed = SpatialPlacement { instance: mapping.instance(p.instance).expect("kept"), ..*p };
        assert_eq!(found(&nester, renamed.instance), Some(&renamed));
    }
    assert!(nester.best().placements.iter().all(|p| p.instance.part < 2));
    assert_valid(&changed, &nester);
}

#[test]
fn nearest_valid_snaps_an_overlapping_drag() {
    let (_, problem, warm) = two_cubes(Hold::Free);
    let mut moved = warm[1];
    assert_eq!(nearest_valid(&problem, &warm, moved), Some(moved.pose));
    moved.pose.position = [35.0, 15.0, 15.0];
    let pose = nearest_valid(&problem, &warm, moved).expect("room beside the other cube");
    assert!((pose.position[0] - 45.0).abs() <= 1.0, "{pose:?}");
    assert_eq!(verify(&problem, &[warm[0], SpatialPlacement { pose, ..moved }]), Vec::new());
}

#[test]
fn nearest_valid_gives_up_in_a_full_container() {
    let cube = SpatialPart::new(SpatialShape::Box { size: [40.0; 3] }, 2);
    let tight = SpatialContainer::new(ContainerShape::Box { size: [40.0; 3] }, 1);
    let problem = SpatialProblem { parts: vec![cube], containers: vec![tight], rules: SpatialRules::default() };
    let at = |copy| SpatialPlacement { instance: InstanceId::new(0, copy), stock: StockId::new(0, 0), pose: SpatialPose { position: [20.0; 3], rotation: math::IDENTITY }, hold: Hold::Free };
    assert_eq!(nearest_valid(&problem, &[at(0)], at(1)), None);
}

#[test]
fn report_names_support_load_mass_and_loading_order() {
    let mut case = fixture("🪵️support");
    case["problem"]["parts"][0]["mass"] = json!(10);
    case["problem"]["parts"][1]["mass"] = json!(4);
    case["layout"][1]["position"] = json!([30, 30, 75]);
    case["problem"]["parts"][1]["shape"] = json!({"box": {"size": [60, 60, 30]}});
    let problem = problem(&case["problem"]);
    let report = report(&problem, &placements(&case, "layout")).expect("valid problem");
    let (a, b) = (InstanceId::new(0, 0), InstanceId::new(1, 0));
    let of = |id| report.supports.iter().find(|s| s.instance == id).expect("reported");
    assert_eq!((of(b).support, of(b).supporters.clone()), (1.0, vec![a]));
    assert!((of(a).carried - 4.0).abs() < 1e-9 && of(b).carried == 0.0);
    let cargo = &report.containers[0];
    assert_eq!((cargo.stock, cargo.mass, cargo.height), (StockId::new(0, 0), 14.0, 90.0));
    assert!((cargo.centre_of_mass[2] - 600.0 / 14.0).abs() < 1e-9);
    assert!((cargo.fill - 324_000.0 / 600_000.0).abs() < 1e-9);
    assert_eq!(report.sequence, vec![a, b]);
}

#[test]
fn metrics_describe_the_best_layout() {
    let (case, problem) = roomy();
    let mut nester = start(&case);
    run(&mut nester, 500);
    let metrics = nester.metrics();
    assert_eq!((metrics.placed, metrics.unplaced, metrics.used_stock), (20, 0, 1));
    assert!((metrics.utilization - 748_000.0 / 2_000_000.0).abs() < 1e-9);
    assert_eq!(metrics.used_length, report(&problem, &nester.best().placements).expect("valid problem").containers[0].height);
    assert!(metrics.history.windows(2).all(|w| w[0].work_units <= w[1].work_units) && !metrics.history.is_empty());
}

#[test]
#[ignore = "writes layouts for the Python oracle into NEST_SPATIAL_OUT"]
fn export_layouts() {
    let out = PathBuf::from(std::env::var_os("NEST_SPATIAL_OUT").expect("NEST_SPATIAL_OUT"));
    std::fs::create_dir_all(&out).expect("output folder");
    let cases: BTreeMap<String, Value> = names().into_iter().map(|n| (n.clone(), fixture(&n))).collect();
    for (name, case) in cases {
        let layout: Vec<Value> = solved(&case)
            .best()
            .placements
            .iter()
            .map(|p| json!({"part": p.instance.part, "copy": p.instance.copy, "container": p.stock.stock, "containerCopy": p.stock.copy, "position": p.pose.position, "rotation": p.pose.rotation}))
            .collect();
        std::fs::write(out.join(format!("{name}.json")), json!({"problem": case["problem"], "layout": layout}).to_string()).expect("write");
    }
}

/// 🧨️ With the solver's clash test blinded, the independent judge still keeps overlaps out of `best`.
#[test]
fn a_broken_solver_predicate_never_reaches_the_best_layout() {
    let mut problem = SpatialProblem {
        parts: vec![SpatialPart::new(SpatialShape::Box { size: [10.0; 3] }, 8)],
        containers: vec![SpatialContainer::new(ContainerShape::Box { size: [40.0, 40.0, 40.0] }, 1)],
        rules: SpatialRules::default(),
    };
    problem.rules.work_limit = Some(200);
    let mut nester = SpatialNester::new(problem.clone(), &[], 1).expect("valid problem");
    while nester.step(&mut || false) != Advance::Exhausted {}
    let [first, second] = [nester.best().placements[0], nester.best().placements[1]];
    shape::BLIND.set(true);
    nester.amend(Amendment::Drag { instance: first.instance, stock: second.stock, pose: second.pose }).expect("amend");
    let layout = nester.best().placements.clone();
    let caught = verify(&problem, &[second, SpatialPlacement { instance: first.instance, ..second }]);
    shape::BLIND.set(false);
    assert!(caught.iter().any(|v| v.kind == ViolationKind::Overlap), "{caught:?}");
    assert_eq!(verify(&problem, &layout), Vec::new());
}

#[test]
fn the_solver_clash_test_sees_every_crossing_the_judge_sees() {
    use semio_s_plugin_nest_spatial::shape::{clash, penetrates, Solid};
    let flat = [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 10.0, 0.0]];
    assert!(penetrates(&flat, &[[2.0, 2.0, -1.0], [2.0, 2.0, 1.0], [8.0, 8.0, 1.0]]));
    assert!(!penetrates(&flat, &[[2.0, 2.0, 0.0], [2.0, 2.0, 1.0], [8.0, 8.0, 1.0]]));
    let shape = SpatialShape::Mesh { vertices: vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 10.0, 0.0], [0.0, 0.0, 10.0]], triangles: vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]] };
    let mut problem = SpatialProblem { parts: vec![SpatialPart::new(shape.clone(), 2)], containers: vec![SpatialContainer::new(ContainerShape::Box { size: [100.0; 3] }, 1)], ..SpatialProblem::default() };
    problem.rules.gravity = false;
    problem.parts[0].orientations = OrientationPolicy::Free;
    let rotations = model::rotations(&OrientationPolicy::Free);
    let mut rng = semio_s_plugin_nest_foundation::Rng::from_seed(7);
    let mut crossings = 0;
    for _ in 0..4000 {
        let (p, q) = (rotations[rng.next_range(0, rotations.len() as u64) as usize], rotations[rng.next_range(0, rotations.len() as u64) as usize]);
        let at = [50.0; 3];
        let to: [f64; 3] = std::array::from_fn(|_| 50.0 + 20.0 * (rng.next_f64() - 0.5));
        let place = |copy: u32, rotation, position| SpatialPlacement { instance: InstanceId::new(0, copy), stock: StockId::new(0, 0), pose: SpatialPose { position, rotation }, hold: Hold::Free };
        if verify(&problem, &[place(0, p, at), place(1, q, to)]).iter().any(|v| v.kind == ViolationKind::Overlap) {
            crossings += 1;
            assert!(clash(&Solid::new(&shape, p), at, &Solid::new(&shape, q), to, 0.0), "missed overlap {p:?} {q:?} {to:?}");
        }
    }
    assert!(crossings > 100);
}

#[test]
fn subset_priority_preparation_yields_with_progress_and_matches_the_constructor() {
    let case = fixture("🧮️subset-sum"); let problem = problem(&case["problem"]);
    let expected = SpatialNester::new(problem.clone(), &[], 7).unwrap().encode();
    let mut setup = SpatialNesterPreparation::new(problem.clone(), &[], 7).unwrap();
    let mut previous = 0; let mut turns = 0;
    while !setup.step(&mut || true) {
        let (done, total) = setup.progress(); assert!(done >= previous && done <= total); previous = done; turns += 1; assert!(turns < 1_000_000);
    }
    let (done, total) = setup.progress(); assert_eq!(done, total); assert!(turns > 100);
    assert_eq!(setup.finish().unwrap().encode(), expected);
    let mut cancelled = SpatialNesterPreparation::new(problem, &[], 7).unwrap();
    assert!(!cancelled.step(&mut || true)); assert!(cancelled.finish().is_none());
}

#[test]
fn prepared_model_retarget_observes_pins_added_after_capture() {
    let case = fixture("🧮️subset-sum"); let mut nester = solved(&case);
    let mut next = problem(&case["problem"]); next.rules.target_volume = Some(10.0);
    let old_model = nester.model_source(); let mut preparation = nester.prepare_model_replacement(next).unwrap();
    let pinned = nester.best().placements[0].instance; nester.amend(Amendment::Pin(pinned)).unwrap();
    assert!(std::sync::Arc::ptr_eq(&old_model, &nester.model_source()));
    while !preparation.advance(1) {}
    assert!(nester.install_model_replacement(preparation.finish().unwrap(), &ProblemMapping::identity(3, 1)).is_none());
    assert!(nester.best().placements.iter().any(|row| row.instance == pinned && row.hold == Hold::Pinned));
}

#[test]
fn retained_retarget_is_atomic_and_restarts_after_a_new_hold() {
    use std::sync::Arc;
    let case = fixture("🧮️subset-sum");
    let mut staged = solved(&case);
    let old = problem(&case["problem"]);
    let mut synchronous = SpatialNester::restore(old, &staged.encode()).unwrap();
    let mut next = problem(&case["problem"]);
    next.rules.target_volume = Some(10.0);
    let mapping = Arc::new(ProblemMapping::identity(3, 1));
    let mut geometry = staged.prepare_model_replacement(next.clone()).unwrap();
    while !geometry.advance(1) {}
    let mut work = SpatialInstallPreparation::new(&staged, geometry.finish().unwrap(), Arc::clone(&mapping)).ok().unwrap();
    let before = staged.encode();
    assert!(!work.advance(&staged, 1));
    assert_eq!(staged.encode(), before);
    assert!(work.owns_mapping(&mapping));
    assert!(!work.owns_mapping(&Arc::new(ProblemMapping::identity(3, 1))));
    let absent = InstanceId::new(999, 0);
    assert_eq!(staged.amend(Amendment::Pin(absent)), Err(NestRefusal::UnknownInstance(absent)));
    assert_eq!(staged.amend_exclusions(&[absent], &[]), Err(NestRefusal::UnknownInstance(absent)));
    assert!(staged.amend_exclusions(&[], &[]).is_ok());
    staged.set_threads(1);
    assert!(!staged.retune_search_budget(Some(1), staged.model_source().problem.rules.stall_rounds));
    assert_eq!(staged.step(&mut || true), Advance::Exhausted);
    assert!(work.is_current(&staged));
    assert_eq!(staged.encode(), before);
    let pinned = staged.best().placements[0].instance;
    staged.amend(Amendment::Pin(pinned)).unwrap();
    synchronous.amend(Amendment::Pin(pinned)).unwrap();
    assert!(!work.is_current(&staged));
    assert!(!work.advance(&staged, 1));
    assert!(work.restart(&staged));
    let pinned_state = staged.encode();
    while !work.advance(&staged, 7) { assert_eq!(staged.encode(), pinned_state); }
    assert!(work.matches_mapping(&mapping));
    assert!(work.install(&mut staged));
    synchronous.replace_problem(next, &mapping).unwrap();
    assert_eq!(staged.encode(), synchronous.encode());
    assert!(staged.best().placements.iter().any(|row| row.instance == pinned && row.hold == Hold::Pinned));
}

#[test]
fn dropping_retained_retarget_leaves_the_accepted_solver_unchanged() {
    use std::sync::Arc;
    let case = fixture("🧮️subset-sum");
    let mut nester = start(&case);
    let mut next = problem(&case["problem"]);
    next.rules.target_volume = Some(10.0);
    let mut geometry = nester.prepare_model_replacement(next).unwrap();
    while !geometry.advance(1) {}
    let mut work = SpatialInstallPreparation::new(&nester, geometry.finish().unwrap(), Arc::new(ProblemMapping::identity(3, 1))).ok().unwrap();
    let best = nester.best().placements.clone();
    let before_step = nester.encode();
    assert_eq!(nester.step(&mut || true), Advance::Working);
    assert_ne!(nester.encode(), before_step);
    assert_eq!(nester.best().placements, best);
    let before = nester.encode();
    assert!(work.is_current(&nester));
    assert!(!work.advance(&nester, 1));
    drop(work);
    assert_eq!(nester.encode(), before);
}

#[test]
fn subset_sum_retargets_with_held_rows() {
    let case = fixture("🧮️subset-sum");
    let mut nester = solved(&case);
    let mut next = problem(&case["problem"]);
    let pinned = nester.best().placements[0].instance;
    nester.amend(Amendment::Pin(pinned)).unwrap();
    next.rules.target_volume = Some(10.0);
    nester.replace_problem(next.clone(), &ProblemMapping::identity(3, 1)).unwrap();
    let mut nester = SpatialNester::restore(next.clone(), &nester.encode()).unwrap();
    finish(&mut nester);
    assert_valid(&next, &nester);
    assert_eq!(found(&nester, pinned).unwrap().hold, Hold::Pinned);
    assert_eq!(nester.best().placements.len(), 2);
    assert!(found(&nester, InstanceId::new(2, 0)).is_some());
}

#[test]
fn box_intersection_matches_neutral_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../../🔢️subset-sum/📦️box-intersection.json")).unwrap();
    for case in items(&fixture, "cases") {
        let actual = box_inside_box_volume(numbers(&case["part"]), numbers(&case["translation"]), numbers(&case["rotation"]), numbers(&case["target"]));
        let expected = case["volume"].as_f64().unwrap();
        let actual = actual.unwrap();
        assert!((actual - expected).abs() <= 1e-10 * expected.abs().max(1.0), "{}: {actual} != {expected}", case["name"]);
    }
    assert_eq!(box_inside_box_volume([1.0; 3], [0.0; 3], [0.0; 4], [1.0; 3]), None);
    assert_eq!(box_inside_box_volume([f64::NAN; 3], [0.0; 3], [0.0, 0.0, 0.0, 1.0], [1.0; 3]), None);
    assert_eq!(box_inside_box_volume([1.0; 3], [f64::MAX; 3], [0.0, 0.0, 0.0, 1.0], [1.0; 3]), Some(0.0));
}

#[test]
fn cylinder_intersection_matches_neutral_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../../🔢️subset-sum/🛢️cylinder-intersection.json")).unwrap();
    for case in items(&fixture, "cases") {
        let actual = box_inside_cylinder_volume(numbers(&case["size"]), numbers(&case["translation"]), [0.0, 0.0, 0.0, 1.0], fixture["radius"].as_f64().unwrap(), fixture["height"].as_f64().unwrap()).unwrap();
        let expected = case["volume"].as_f64().unwrap();
        assert!((actual - expected).abs() <= 1e-10 * expected.abs().max(1.0), "{}: {actual} != {expected}", case["name"]);
    }
    for case in items(&fixture, "obliqueCases") {
        let actual = box_inside_cylinder_volume(numbers(&case["size"]), numbers(&case["translation"]), numbers(&case["rotation"]), 1.0, 1.0);
        match case["volume"].as_f64() {
            Some(expected) => assert!((actual.unwrap() - expected).abs() < 1e-12, "{}", case["name"]),
            None => assert_eq!(actual, None, "{}", case["name"]),
        }
    }
}

#[test]
fn rejected_free_drop_disappears_from_live_without_disturbing_pin() {
    let part = SpatialPart::new(SpatialShape::Box { size: [10.0; 3] }, 2);
    let stock = SpatialContainer::new(ContainerShape::Box { size: [100.0; 3] }, 1);
    let problem = SpatialProblem { parts: vec![part], containers: vec![stock], rules: SpatialRules::default() };
    let row = |copy, position, hold| SpatialPlacement { instance: InstanceId::new(0, copy), stock: StockId::new(0, 0), pose: SpatialPose { position, rotation: math::IDENTITY }, hold };
    let pin = row(0, [10.0, 10.0, 5.0], Hold::Pinned);
    let free = row(1, [30.0, 10.0, 5.0], Hold::Free);
    let mut nester = SpatialNester::new(problem.clone(), &[pin, free], 1).unwrap();
    let outside = SpatialPose { position: [110.0, 10.0, 5.0], rotation: math::IDENTITY };
    nester.amend(Amendment::Drag { instance: free.instance, stock: free.stock, pose: outside }).unwrap();
    nester.amend(Amendment::Drop { instance: free.instance, stock: free.stock, pose: outside, pin: false }).unwrap();
    assert!(nester.best().placements.contains(&pin));
    assert!(nester.live().placements.contains(&pin));
    assert!(!nester.live().placements.iter().any(|row| row.instance == free.instance));
    assert!(nester.live().unplaced.contains(&free.instance));
    assert!(verify(&problem, nester.live().placements).is_empty());
    nester.amend(Amendment::Drop { instance: free.instance, stock: free.stock, pose: free.pose, pin: false }).unwrap();
    assert!(nester.best().placements.contains(&free));
    assert!(nester.live().placements.contains(&free));
    assert!(nester.best().placements.contains(&pin));
}

#[test]
fn cylinder_bounds_enclose_independent_analytic_cases_and_cancel_safely() {
    let fixture: Value = serde_json::from_str(include_str!("../../🔢️subset-sum/🛢️cylinder-bounds.json")).unwrap();
    for case in items(&fixture, "cases") {
        let size = numbers(&case["size"]);
        let translation = numbers(&case["translation"]);
        let rotation = numbers(&case["rotation"]);
        let radius = case["radius"].as_f64().unwrap();
        let height = case["height"].as_f64().unwrap();
        let expected = case["reference"].as_f64().unwrap();
        let tolerance = case["tolerance"].as_f64().unwrap();
        for budget in [0, 1, 256, 4096] {
            let bounds = box_inside_cylinder_bounds(size, translation, rotation, radius, height, budget).unwrap();
            assert!(bounds.lower <= expected + tolerance && bounds.upper >= expected - tolerance, "{}: {:?}", case["name"], bounds);
            assert!(bounds.visited <= budget && !bounds.cancelled);
        }
        let mut calls = 0;
        let bounds = box_inside_cylinder_bounds_controlled(size, translation, rotation, radius, height, 256, &mut || { calls += 1; calls > 7 }).unwrap();
        assert!(bounds.lower <= expected + tolerance && bounds.upper >= expected - tolerance);
        assert!(bounds.visited <= 7);
    }
    assert!(box_inside_cylinder_bounds([f64::NAN; 3], [0.0; 3], [0.0,0.0,0.0,1.0], 1.0, 1.0, 256).is_none());
    assert!(box_inside_cylinder_bounds([1.0; 3], [0.0; 3], [0.0; 4], 1.0, 1.0, 256).is_none());
}

#[test]
fn excluding_waiting_copies_updates_both_candidates_and_restores_eligibility() {
    let (case, _) = roomy();
    let mut nester = start(&case);
    let reserved = [InstanceId::new(0, 0), InstanceId::new(1, 0)];
    let ghost = InstanceId::new(99, 0);
    run(&mut nester, 400);
    assert!(reserved.iter().all(|&id| found(&nester, id).is_some()));
    assert_eq!(nester.amend_exclusions(&[reserved[0], ghost], &[]), Err(NestRefusal::UnknownInstance(ghost)));
    assert!(reserved.iter().all(|&id| found(&nester, id).is_some()));
    nester.amend_exclusions(&reserved, &[]).unwrap();
    assert!(reserved.iter().all(|id| nester.best().unplaced.contains(id)));
    assert!(nester.live().placements.iter().all(|row| !reserved.contains(&row.instance)));
    run(&mut nester, 100);
    assert!(reserved.iter().all(|&id| found(&nester, id).is_none()));
    nester.amend_exclusions(&[], &reserved).unwrap();
    run(&mut nester, 2000);
    assert!(reserved.iter().all(|&id| found(&nester, id).is_some()));
}
