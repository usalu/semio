//! ⚖️ Fixture expectations and random-problem laws of the planar nester.

use semio_s_plugin_nest_planar::*;
use serde_json::{json, Value};
use std::path::PathBuf;

const QUICK: u64 = 3;
const LONG: u64 = 40;
const WORK_LIMIT: u64 = 5_000;
const STEP_CAP: usize = 20_000;

fn number(v: &Value, or: f64) -> f64 {
    v.as_f64().unwrap_or(or)
}

fn integer(v: &Value, or: u64) -> u64 {
    v.as_u64().unwrap_or(or)
}

fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

fn point(v: &Value) -> Point {
    [number(&v[0], 0.0), number(&v[1], 0.0)]
}

fn contour(v: &Value) -> Contour {
    if v["rectangle"].is_array() {
        let ([w, h], [x, y]) = (point(&v["rectangle"]), point(&v["at"]));
        Contour::polygon(&[[x, y], [x + w, y], [x + w, y + h], [x, y + h]])
    } else if v["polygon"].is_array() {
        Contour::polygon(&list(&v["polygon"]).iter().map(point).collect::<Vec<_>>())
    } else if v["circle"].is_object() {
        Contour::circle(point(&v["circle"]["centre"]), number(&v["circle"]["radius"], 0.0))
    } else {
        let edges = list(&v["edges"])
            .iter()
            .map(|e| {
                if let Some(a) = e.get("arc") {
                    Edge::Arc { to: point(&a["to"]), bulge: number(&a["bulge"], 0.0) }
                } else if let Some(q) = e.get("quadratic") {
                    Edge::Quadratic { control: point(&q["control"]), to: point(&q["to"]) }
                } else if let Some(c) = e.get("cubic") {
                    Edge::Cubic { first: point(&c["first"]), second: point(&c["second"]), to: point(&c["to"]) }
                } else {
                    Edge::Line { to: point(&e["line"]) }
                }
            })
            .collect();
        Contour { start: point(&v["start"]), edges }
    }
}

fn contours(v: &Value) -> Vec<Contour> {
    list(v).iter().map(contour).collect()
}

fn part(v: &Value) -> PlanarPart {
    let rotation = &v["rotation"];
    PlanarPart {
        outline: contour(&v["outline"]),
        holes: contours(&v["holes"]),
        quantity: integer(&v["quantity"], 1) as u32,
        priority: v["priority"].as_i64().unwrap_or(0) as i32,
        value: number(&v["value"], 0.0),
        rotation: if let Some(step) = rotation["step"].as_f64() {
            Rotation::Step(step.to_radians())
        } else if rotation["list"].is_array() {
            Rotation::List(list(&rotation["list"]).iter().map(|a| number(a, 0.0).to_radians()).collect())
        } else if rotation == "free" {
            Rotation::Free
        } else {
            Rotation::Fixed
        },
        mirrorable: v["mirrorable"].as_bool().unwrap_or(false),
        grain: v["grain"].as_f64().map(f64::to_radians),
        material: v["material"].as_str().map(str::to_owned),
        thickness: v["thickness"].as_f64(),
        spacing: number(&v["spacing"], 0.0),
        allowed_stock: v["allowedStock"].as_array().map(|items| items.iter().map(|i| integer(i, 0) as u32).collect()),
        group: v["group"].as_u64().map(|g| g as u32),
        minimum_grade: v["minimumGrade"].as_u64().map(|g| g as u32),
    }
}

fn stock(v: &Value) -> PlanarStock {
    let m = &v["margins"];
    PlanarStock {
        outline: contour(&v["outline"]),
        holes: contours(&v["holes"]),
        defects: contours(&v["defects"]),
        zones: list(&v["zones"]).iter().map(|z| Zone { contour: contour(&z["contour"]), grade: integer(&z["grade"], 0) as u32 }).collect(),
        quantity: if v.get("quantity").is_some_and(Value::is_null) { None } else { Some(integer(&v["quantity"], 1) as u32) },
        cost: number(&v["cost"], 1.0),
        material: v["material"].as_str().map(str::to_owned),
        thickness: v["thickness"].as_f64(),
        grain: v["grain"].as_f64().map(f64::to_radians),
        remnant: v["remnant"].as_bool().unwrap_or(false),
        margins: Margins { left: number(&m["left"], 0.0), right: number(&m["right"], 0.0), bottom: number(&m["bottom"], 0.0), top: number(&m["top"], 0.0) },
    }
}

fn problem(v: &Value) -> PlanarProblem {
    let (r, base) = (&v["rules"], PlanarRules::default());
    let rules = PlanarRules {
        spacing: number(&r["spacing"], base.spacing),
        kerf: number(&r["kerf"], base.kerf),
        objective: match r["objective"].as_str() {
            Some("minimise-extent") => Objective::MinimiseExtent,
            Some("minimise-cost") => Objective::MinimiseCost,
            Some("maximise-value") => Objective::MaximiseValue,
            _ => Objective::MinimiseCount,
        },
        part_in_hole: r["partInHole"].as_bool().unwrap_or(base.part_in_hole),
        common_line: r["commonLine"].as_bool().unwrap_or(false),
        guillotine: r["guillotine"].as_bool().unwrap_or(false),
        corner: match r["corner"].as_str() {
            Some("bottom-right") => Corner::BottomRight,
            Some("top-left") => Corner::TopLeft,
            Some("top-right") => Corner::TopRight,
            _ => Corner::BottomLeft,
        },
        work_limit: Some(integer(&r["workLimit"], WORK_LIMIT)),
        tolerance: number(&r["tolerance"], base.tolerance),
        lanes: integer(&r["lanes"], u64::from(base.lanes)) as u32,
    };
    PlanarProblem { parts: list(&v["parts"]).iter().map(part).collect(), stock: list(&v["stock"]).iter().map(stock).collect(), rules }
}

fn placement(v: &Value) -> PlanarPlacement {
    PlanarPlacement {
        instance: InstanceId::new(integer(&v["part"], 0) as u32, integer(&v["copy"], 0) as u32),
        stock: StockId::new(integer(&v["stock"], 0) as u32, integer(&v["sheet"], 0) as u32),
        pose: PlanarPose { x: number(&v["x"], 0.0), y: number(&v["y"], 0.0), angle: number(&v["angle"], 0.0).to_radians(), mirrored: v["mirrored"].as_bool().unwrap_or(false) },
        hold: match v["hold"].as_str() {
            Some("pinned") => Hold::Pinned,
            Some("dragged") => Hold::Dragged,
            _ => Hold::Free,
        },
    }
}

fn fixtures() -> Vec<(String, Value)> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/🧫️fixtures");
    let mut out: Vec<_> = std::fs::read_dir(root)
        .expect("fixture folder")
        .map(|entry| entry.expect("entry").path())
        .filter(|path| path.join("🔣️.json").is_file())
        .map(|path| {
            let text = std::fs::read_to_string(path.join("🔣️.json")).expect("fixture");
            (path.file_name().expect("name").to_string_lossy().into_owned(), serde_json::from_str(&text).expect("json"))
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn start(v: &Value) -> PlanarNester {
    let warm: Vec<_> = list(&v["warm"]).iter().map(placement).collect();
    PlanarNester::new(problem(v), &warm, integer(&v["seed"], 0)).expect("valid problem")
}

/// ⏭️ Steps until exhausted, yielding after every `cadence` quanta and calling `look` in between.
fn drive(nester: &mut PlanarNester, cadence: usize, mut look: impl FnMut(&PlanarNester)) {
    let mut quanta = 0;
    for _ in 0..STEP_CAP {
        let advance = nester.step(&mut || {
            quanta += 1;
            quanta % cadence == 0
        });
        look(nester);
        if advance == Advance::Exhausted {
            return;
        }
    }
    panic!("never exhausted: {:?}", NestMetrics { history: Vec::new(), ..nester.metrics() });
}

fn finish(nester: &mut PlanarNester) {
    drive(nester, 1, |_| {});
}

fn ids(violations: &[Violation]) -> Vec<&'static str> {
    let mut out: Vec<_> = violations.iter().map(|v| v.kind.id()).collect();
    out.sort_unstable();
    out
}

fn assert_only_held_conflicts(nester: &PlanarNester, context: &str) {
    let held: Vec<_> = nester.best().placements.iter().filter(|p| p.hold.fixed()).map(|p| p.instance).collect();
    for violation in nester.verify(&nester.best().placements) {
        assert!(violation.instances.iter().all(|i| held.contains(i)), "{context}: {violation:?}");
    }
}

fn expectations(name: &str, v: &Value) -> Vec<String> {
    let mut failures = Vec::new();
    let mut check = |label: &str, ok: bool, detail: String| {
        if !ok {
            failures.push(format!("{name}: {label}: {detail}"));
        }
    };
    let (problem, expect) = (problem(v), &v["expect"]);
    let mut nester = start(v);
    let exhausted = (0..STEP_CAP).any(|_| nester.step(&mut || true) == Advance::Exhausted);
    check("exhausts", exhausted, format!("phase {:?} after {} units", nester.metrics().phase, nester.metrics().work_units));
    let best = nester.best().clone();
    let violations = verify(&problem, &best.placements);
    let wanted: Vec<&str> = list(&expect["violations"]).iter().filter_map(Value::as_str).collect();
    check("violations", ids(&violations) == wanted, format!("{violations:?}"));
    let count = |key: &str, actual: usize, check: &mut dyn FnMut(&str, bool, String)| {
        if let Some(n) = expect[key].as_u64() {
            check(key, actual as u64 == n, format!("{actual} != {n}"));
        }
    };
    let mut sheets: Vec<_> = best.placements.iter().map(|p| p.stock).collect();
    sheets.sort_unstable();
    sheets.dedup();
    count("placed", best.placements.len(), &mut check);
    count("unplaced", best.unplaced.len(), &mut check);
    count("usedStock", sheets.len(), &mut check);
    if expect["stockTypes"].is_array() {
        let mut types: Vec<u64> = sheets.iter().map(|s| u64::from(s.stock)).collect();
        types.dedup();
        check("stockTypes", json!(types) == expect["stockTypes"], format!("{types:?}"));
    }
    if expect["placedPerPart"].is_array() {
        let per: Vec<usize> = (0..problem.parts.len()).map(|i| best.placements.iter().filter(|p| p.instance.part as usize == i).count()).collect();
        check("placedPerPart", json!(per) == expect["placedPerPart"], format!("{per:?}"));
    }
    if let Some(most) = expect["maxUsedLength"].as_f64() {
        let used = nester.metrics().used_length;
        check("maxUsedLength", used <= most, format!("{used} > {most}"));
    }
    let plan = cut_plan(&problem, &best.placements);
    for (key, actual) in [("cutLength", plan.length), ("sharedLength", plan.shared_length), ("pierces", f64::from(plan.pierces))] {
        if let Some(n) = expect[key].as_f64() {
            check(key, (actual - n).abs() < 0.01, format!("{actual} != {n}"));
        }
    }
    for warm in list(&v["warm"]).iter().map(placement).filter(|p| p.hold.fixed()) {
        check("pin kept", best.placements.contains(&warm), format!("{warm:?}"));
    }
    for case in list(&v["checks"]) {
        let layout: Vec<_> = list(&case["layout"]).iter().map(placement).collect();
        let found = verify(&problem, &layout);
        let wanted: Vec<&str> = list(&case["violations"]).iter().filter_map(Value::as_str).collect();
        check(case["name"].as_str().unwrap_or("check"), ids(&found) == wanted, format!("{found:?}"));
    }
    failures
}

#[test]
fn every_fixture_meets_its_expectations() {
    let all = fixtures();
    assert!(all.len() >= 20, "fixtures missing: {}", all.len());
    let failures: Vec<String> = all.iter().flat_map(|(name, v)| expectations(name, v)).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// 🎲️ SplitMix64 for reproducible random problems.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn between(&mut self, low: u64, high: u64) -> u64 {
        low + self.below(high - low + 1)
    }
}

fn random_outline(dice: &mut Dice) -> Value {
    let (w, h) = (dice.between(8, 30), dice.between(8, 30));
    match dice.below(5) {
        0 => json!({"rectangle": [w, h]}),
        1 => json!({"polygon": [[0, 0], [w, 0], [0, h]]}),
        2 => json!({"polygon": [[0, 0], [w, 0], [w, h / 3], [w / 3, h / 3], [w / 3, h], [0, h]]}),
        3 => json!({"circle": {"centre": [0, 0], "radius": w / 2}}),
        _ => json!({"start": [0, 0], "edges": [{"line": [w, 0]}, {"arc": {"to": [w, h], "bulge": 0.5}}, {"line": [0, h]}, {"arc": {"to": [0, 0], "bulge": -0.3}}]}),
    }
}

/// 🎲️ A random problem in the fixture schema; every part fits some sheet and sheets are unlimited.
fn random(seed: u64) -> Value {
    let mut dice = Dice(seed);
    let parts: Vec<Value> = (0..dice.between(2, 6))
        .map(|_| {
            let rotation = [json!("fixed"), json!({"step": 90}), json!({"list": [0, 180]}), json!("free")][dice.below(4) as usize].clone();
            json!({"outline": random_outline(&mut dice), "quantity": dice.between(1, 6), "rotation": rotation, "mirrorable": dice.below(3) == 0})
        })
        .collect();
    let mut sheet = json!({"outline": {"rectangle": [dice.between(90, 160), dice.between(70, 120)]}, "quantity": null});
    if dice.below(3) == 0 {
        sheet["defects"] = json!([{"circle": {"centre": [45, 35], "radius": 7}}]);
    }
    if dice.below(3) == 0 {
        let m = dice.between(1, 5);
        sheet["margins"] = json!({"left": m, "right": m, "bottom": m, "top": m});
    }
    json!({"description": "random", "seed": seed, "parts": parts, "stock": [sheet], "rules": {"spacing": dice.below(3), "kerf": dice.below(2), "lanes": dice.between(1, 4)}, "expect": {}})
}

fn best_is_valid_after_every_step_and_complete(rounds: u64) {
    for seed in 0..rounds {
        let v = random(seed);
        let problem = problem(&v);
        let mut nester = start(&v);
        drive(&mut nester, 1, |n| assert_eq!(n.verify(&n.best().placements), Vec::new(), "seed {seed}"));
        assert_eq!(verify(&problem, &nester.best().placements), Vec::new(), "seed {seed}");
        assert!(nester.best().unplaced.is_empty(), "seed {seed}: {:?}", nester.best().unplaced);
    }
}

fn layout_depends_on_neither_yield_cadence_nor_thread_count(rounds: u64) {
    for seed in 0..rounds {
        let v = random(seed);
        let run = |cadence| {
            let mut nester = start(&v);
            drive(&mut nester, cadence, |_| {});
            nester.best().clone()
        };
        let first = run(1);
        for cadence in [1, 7] {
            assert_eq!(run(cadence), first, "seed {seed} cadence {cadence}");
        }
        for threads in [1, 2, 3, 8] {
            let mut nester = start(&v);
            nester.set_threads(threads);
            drive(&mut nester, 3, |_| {});
            assert_eq!(nester.best(), &first, "seed {seed} threads {threads}");
        }
    }
}

/// ✍️ A random user edit on a part of the current best layout.
fn amendment(dice: &mut Dice, nester: &PlanarNester) -> Option<Amendment<PlanarPose>> {
    let placed = &nester.best().placements;
    if let Some(&instance) = nester.best().unplaced.first() {
        if dice.below(2) == 0 {
            return Some(Amendment::Restore(instance));
        }
    }
    let p = *placed.get(dice.below(placed.len().max(1) as u64) as usize)?;
    let pose = PlanarPose { x: p.pose.x + dice.between(0, 40) as f64 - 20.0, y: p.pose.y + dice.between(0, 40) as f64 - 20.0, ..p.pose };
    let (instance, stock) = (p.instance, p.stock);
    Some(match dice.below(6) {
        0 => Amendment::Drag { instance, stock, pose },
        1 => Amendment::Drop { instance, stock, pose, pin: dice.below(2) == 0 },
        2 => Amendment::Pin(instance),
        3 => Amendment::Unpin(instance),
        4 => Amendment::Unplace(instance),
        _ => Amendment::Restore(instance),
    })
}

fn amended_runs_keep_going_and_never_move_held_parts(rounds: u64) {
    for seed in 0..rounds {
        let (v, mut dice) = (random(seed), Dice(seed ^ 0xa5a5));
        let mut nester = start(&v);
        for _ in 0..3 {
            nester.step(&mut || true);
        }
        let mut held: std::collections::BTreeMap<InstanceId, PlanarPlacement> = Default::default();
        for round in 0..16 {
            let Some(edit) = amendment(&mut dice, &nester) else { continue };
            let context = format!("seed {seed} round {round} {edit:?}");
            nester.amend(edit).expect(&context);
            match edit {
                Amendment::Drag { instance, stock, pose } => {
                    held.insert(instance, PlanarPlacement { instance, stock, pose, hold: Hold::Dragged });
                }
                Amendment::Drop { instance, stock, pose, pin } => {
                    held.remove(&instance);
                    if pin {
                        held.insert(instance, PlanarPlacement { instance, stock, pose, hold: Hold::Pinned });
                    }
                }
                Amendment::Pin(instance) => {
                    if let Some(p) = nester.best().placements.iter().find(|p| p.instance == instance) {
                        held.insert(instance, *p);
                    }
                }
                Amendment::Unpin(instance) | Amendment::Unplace(instance) => {
                    held.remove(&instance);
                }
                Amendment::Restore(_) => {}
            }
            drive(&mut nester, 1, |n| {
                for p in held.values() {
                    assert!(n.best().placements.contains(p), "{context}: held part moved: {p:?}");
                }
                assert_only_held_conflicts(n, &context);
            });
            if let Amendment::Unplace(instance) = edit {
                assert!(nester.best().unplaced.contains(&instance), "{context}: came back");
            }
        }
    }
}

fn a_restored_checkpoint_continues_identically(rounds: u64) {
    for seed in 0..rounds {
        let v = random(seed);
        for steps in [0, 1, 5, 20] {
            let mut nester = start(&v);
            for _ in 0..steps {
                nester.step(&mut || true);
            }
            if let Some(&p) = nester.best().placements.first() {
                nester.amend(Amendment::Pin(p.instance)).expect("pin");
                nester.step(&mut || true);
            }
            let mut copy = PlanarNester::restore(problem(&v), &nester.encode()).expect("restore");
            assert_eq!(copy.best(), nester.best(), "seed {seed} steps {steps} at restore");
            finish(&mut nester);
            finish(&mut copy);
            assert_eq!(copy.best(), nester.best(), "seed {seed} steps {steps} at end");
            assert_eq!(copy.encode(), nester.encode(), "seed {seed} steps {steps} checkpoint");
        }
    }
}

fn dropping_a_part_back_restores_it(rounds: u64) {
    for seed in 0..rounds {
        let mut v = random(seed);
        v["rules"]["workLimit"] = json!(100 * WORK_LIMIT);
        let mut nester = start(&v);
        finish(&mut nester);
        let count = nester.best().placements.len();
        let p = nester.best().placements[count / 2];
        let away = PlanarPose { x: p.pose.x + 11.0, y: p.pose.y + 7.0, ..p.pose };
        for pose in [away, p.pose] {
            nester.amend(Amendment::Drop { instance: p.instance, stock: p.stock, pose, pin: true }).expect("drop");
            finish(&mut nester);
        }
        assert!(nester.best().placements.contains(&PlanarPlacement { hold: Hold::Pinned, ..p }), "seed {seed}");
        assert_eq!(nester.best().placements.len(), count, "seed {seed}: {:?} after {} units", nester.best().unplaced, nester.metrics().work_units);
        assert_eq!(nester.verify(&nester.best().placements), Vec::new(), "seed {seed}");
    }
}

/// 🔀️ A changed problem: one part type removed or one added, a new defect and another spacing.
fn changed(v: &Value, dice: &mut Dice) -> (Value, ProblemMapping) {
    let mut next = v.clone();
    let count = list(&v["parts"]).len();
    let mut mapping = ProblemMapping::identity(count, list(&v["stock"]).len());
    let parts = next["parts"].as_array_mut().expect("parts");
    if dice.below(2) == 0 {
        let gone = dice.below(count as u64) as usize;
        parts.remove(gone);
        mapping.parts = (0..count).map(|i| (i != gone).then(|| (i - usize::from(i > gone)) as u32)).collect();
    } else {
        parts.push(json!({"outline": random_outline(dice), "quantity": 2}));
    }
    next["stock"][0]["defects"] = json!([{"rectangle": [9, 9], "at": [dice.between(0, 60), dice.between(0, 50)]}]);
    next["rules"]["spacing"] = json!(dice.below(4));
    (next, mapping)
}

fn a_replaced_problem_keeps_pins_and_continues(rounds: u64) {
    for seed in 0..rounds {
        let (v, mut dice) = (random(seed), Dice(seed ^ 0x5a5a));
        let mut nester = start(&v);
        for _ in 0..4 {
            nester.step(&mut || true);
        }
        if let Some(&p) = nester.best().placements.first() {
            nester.amend(Amendment::Pin(p.instance)).expect("pin");
        }
        let before = nester.best().clone();
        assert!(nester.replace_problem(PlanarProblem::default(), ProblemMapping::default()).is_err(), "seed {seed}");
        assert_eq!(nester.best(), &before, "seed {seed}: refused change altered the run");
        let (next, mapping) = changed(&v, &mut dice);
        let pins: Vec<_> = before.placements.iter().filter(|p| p.hold.fixed()).filter_map(|p| mapping.instance(p.instance).map(|instance| PlanarPlacement { instance, ..*p })).collect();
        nester.replace_problem(problem(&next), mapping).expect("changed problem");
        let mut copy = PlanarNester::restore(problem(&next), &nester.encode()).expect("restore");
        drive(&mut nester, 1, |n| {
            assert!(pins.iter().all(|p| n.best().placements.contains(p)), "seed {seed}: pin moved");
            assert_only_held_conflicts(n, &format!("seed {seed} replaced"));
        });
        finish(&mut copy);
        assert_eq!(copy.best(), nester.best(), "seed {seed}: restored run differs");
        let wanted: u32 = problem(&next).parts.iter().map(|p| p.quantity).sum();
        assert_eq!(nester.best().placements.len() + nester.best().unplaced.len(), wanted as usize, "seed {seed}");
    }
}

/// ⚡️ A few random problems per law, part of the default test level.
mod quick {
    const ROUNDS: u64 = super::QUICK;
    #[test]
    fn best_is_valid_after_every_step_and_complete() {
        super::best_is_valid_after_every_step_and_complete(ROUNDS);
    }
    #[test]
    fn layout_depends_on_neither_yield_cadence_nor_thread_count() {
        super::layout_depends_on_neither_yield_cadence_nor_thread_count(ROUNDS);
    }
    #[test]
    fn amended_runs_keep_going_and_never_move_held_parts() {
        super::amended_runs_keep_going_and_never_move_held_parts(ROUNDS);
    }
    #[test]
    fn a_restored_checkpoint_continues_identically() {
        super::a_restored_checkpoint_continues_identically(ROUNDS);
    }
    #[test]
    fn dropping_a_part_back_restores_it() {
        super::dropping_a_part_back_restores_it(ROUNDS);
    }
    #[test]
    fn a_replaced_problem_keeps_pins_and_continues() {
        super::a_replaced_problem_keeps_pins_and_continues(ROUNDS);
    }
}

/// 🐢️ The same laws over many more random problems.
mod long {
    const ROUNDS: u64 = super::LONG;
    #[test]
    #[ignore = "long"]
    fn best_is_valid_after_every_step_and_complete() {
        super::best_is_valid_after_every_step_and_complete(ROUNDS);
    }
    #[test]
    #[ignore = "long"]
    fn layout_depends_on_neither_yield_cadence_nor_thread_count() {
        super::layout_depends_on_neither_yield_cadence_nor_thread_count(ROUNDS);
    }
    #[test]
    #[ignore = "long"]
    fn amended_runs_keep_going_and_never_move_held_parts() {
        super::amended_runs_keep_going_and_never_move_held_parts(ROUNDS);
    }
    #[test]
    #[ignore = "long"]
    fn a_restored_checkpoint_continues_identically() {
        super::a_restored_checkpoint_continues_identically(ROUNDS);
    }
    #[test]
    #[ignore = "long"]
    fn dropping_a_part_back_restores_it() {
        super::dropping_a_part_back_restores_it(ROUNDS);
    }
    #[test]
    #[ignore = "long"]
    fn a_replaced_problem_keeps_pins_and_continues() {
        super::a_replaced_problem_keeps_pins_and_continues(ROUNDS);
    }
}

#[test]
fn a_run_with_one_pinned_part_exhausts() {
    let v = json!({"parts": [{"outline": {"rectangle": [10, 12]}}], "stock": [{"outline": {"rectangle": [156, 111]}, "quantity": null}], "rules": {"lanes": 1}});
    let mut nester = start(&v);
    nester.step(&mut || true);
    let instance = nester.best().placements[0].instance;
    nester.amend(Amendment::Pin(instance)).expect("pin");
    finish(&mut nester);
}

#[test]
#[ignore = "writes solved layouts for the Shapely oracle to NEST_ORACLE_OUT"]
fn export_layouts_for_the_oracle() {
    let out = PathBuf::from(std::env::var("NEST_ORACLE_OUT").expect("NEST_ORACLE_OUT"));
    std::fs::create_dir_all(&out).expect("output folder");
    let all = fixtures().into_iter().chain((0..LONG).map(|seed| (format!("random-{seed}"), random(seed))));
    for (name, v) in all {
        let mut nester = start(&v);
        for _ in 0..STEP_CAP {
            if nester.step(&mut || true) == Advance::Exhausted {
                break;
            }
        }
        let layout: Vec<Value> = nester
            .best()
            .placements
            .iter()
            .map(|p| json!({"part": p.instance.part, "copy": p.instance.copy, "stock": p.stock.stock, "sheet": p.stock.copy, "x": p.pose.x, "y": p.pose.y, "angle": p.pose.angle.to_degrees(), "mirrored": p.pose.mirrored, "hold": if p.hold.fixed() { "pinned" } else { "free" }}))
            .collect();
        let metrics = nester.metrics();
        let record = json!({"name": name, "problem": v, "layout": layout, "utilization": metrics.utilization, "usedLength": metrics.used_length, "violations": ids(&nester.verify(&nester.best().placements))});
        std::fs::write(out.join(format!("{name}.json")), record.to_string()).expect("write");
    }
}
