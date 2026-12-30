use super::*;
use scene::projection::{ProjectionContext, SceneProjector};
use scene::projection_kit::placements_of;
use norm::incremental_evaluation::{CancelToken, SharedEvaluation};
use scene::tessellation::Lod;
use std::time::Instant;

struct Rng(u64);

impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

fn full(document: &En1997Snapshot, report: &CheckReport) -> StructuralScene {
    let placements = placements_of(document);
    let mut scene = project(&SceneInput { document, report, placements: &placements, revision: SceneRevision { document_seq: 0, report_seq: 0 } });
    scene.revision = SceneRevision { document_seq: 0, report_seq: 0 };
    scene
}

fn incremental(projector: &mut SceneProjector<Kit<En1997Kit>>, index: &mut norm_index::Held, document: &En1997Snapshot, report: &CheckReport) -> StructuralScene {
    let placements = placements_of(document);
    let evaluation = index.follow(report);
    let mut scene = projector.project(&KitDoc { snapshot: document, placements: &placements, view: scene::projection::ViewOptions::none() }, &evaluation, &ProjectionContext::new(1, Lod::Lod1)).expect("scene");
    scene.revision = SceneRevision { document_seq: 0, report_seq: 0 };
    scene
}

mod norm_index {
    use scene::projection::{Evaluation, ReportIndex};
    use super::CheckReport;

    #[derive(Default)]
    pub struct Held(ReportIndex, u64);

    impl Held {
        pub fn follow(&mut self, report: &CheckReport) -> Evaluation {
            self.0.follow(report);
            self.1 += 1;
            Evaluation { report_seq: self.1, reports: self.0.clone(), ..Evaluation::default() }
        }
    }
}

fn report_of(document: &En1997Snapshot) -> CheckReport {
    norm::incremental_evaluation::owned::<checks::En1997Units>(document, checks::check_project(document))
}

fn start() -> En1997Snapshot {
    En1997Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De)
}

fn clone_entity(document: &mut En1997Snapshot, id: String) {
    let mut footing = document.footings[0].clone();
    footing.id = id;
    document.footings.push(footing);
}

fn first_id(document: &En1997Snapshot) -> String {
    document.footings[0].id.clone()
}

fn place(document: &mut En1997Snapshot, id: String, x: f64, yaw: f64) {
    match document.placements.iter_mut().find(|p| p.id == id) {
        Some(p) => (p.x, p.yaw) = (x, yaw),
        None => document.placements.push(model::Placement { id, x, y: 0.0, z: 0.0, yaw }),
    }
}


/// ✏️ One random edit of the document; returns its description so a failing sequence can be replayed by hand.
fn edit(document: &mut En1997Snapshot, rng: &mut Rng, counter: &mut usize) -> String {
    match rng.next(7) {
        0 => {
            let i = rng.next(document.footings.len());
            document.footings[i].width = 1.0 + rng.next(30) as f64 / 10.0;
            format!("footings[{i}].width = {}", document.footings[i].width)
        }
        1 if !document.layers.is_empty() => {
            let i = rng.next(document.layers.len());
            document.layers[i].depth_bottom += 0.5;
            format!("layers[{i}].depthBottom += 0.5")
        }
        2 => {
            *counter += 1;
            clone_entity(document, format!("added-{counter}"));
            format!("clone_entity added-{counter}")
        }
        3 if document.footings.len() > 1 => {
            let removed = document.footings.iter().position(|f| f.id.starts_with("added-"));
            if let Some(i) = removed {
                document.footings.remove(i);
            }
            format!("remove first added footing {removed:?}")
        }
        4 => {
            document.groundwater_level = rng.next(40) as f64 / 10.0;
            format!("groundwaterLevel = {}", document.groundwater_level)
        }
        5 => {
            let i = rng.next(document.footings.len());
            document.footings[i].length = 1.0 + rng.next(40) as f64 / 10.0;
            format!("footings[{i}].length = {}", document.footings[i].length)
        }
        _ => {
            let id = document.footings[rng.next(document.footings.len())].id.clone();
            let (x, yaw) = (rng.next(40) as f64, rng.next(6) as f64 / 4.0);
            place(document, id.clone(), x, yaw);
            format!("place {id} x = {x} yaw = {yaw}")
        }
    }
}

#[test]
fn incremental_equals_full_on_random_edit_sequences() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let (mut projector, mut held, mut document, mut counter) = (SceneProjector::new(Kit::<En1997Kit>::default()), norm_index::Held::default(), start(), 0);
    let mut log: Vec<String> = Vec::new();
    for step in 0..60 {
        let what = edit(&mut document, &mut rng, &mut counter);
        log.push(what);
        let report = report_of(&document);
        let want = full(&document, &report);
        let got = incremental(&mut projector, &mut held, &document, &report);
        if got != want {
            let hash = |scene: &scene::StructuralScene| scene.entities.iter().map(|e| (e.entity.id.clone(), e.content_hash.clone())).collect::<std::collections::BTreeMap<_, _>>();
            let (g, w) = (hash(&got), hash(&want));
            let differing: Vec<&String> = g.keys().filter(|id| g.get(*id) != w.get(*id)).chain(w.keys().filter(|id| !g.contains_key(*id))).collect();
            panic!("incremental equals full at step {step}: edits {log:?}; fragments with a different hash {differing:?}; layers equal {}, annotations equal {}, legends equal {}", got.layers == want.layers, got.annotations == want.annotations, got.legends == want.legends);
        }
    }
}

/// 🗂️ The kept shares of the settlement dish are never stale: after every edit the scene equals the one of a new thread, which has kept nothing.
#[test]
fn the_kept_settlement_shares_equal_a_fresh_calculation() {
    let mut document = start();
    clone_entity(&mut document, "second".into());
    let edits: [(&str, fn(&mut En1997Snapshot)); 7] = [
        ("move", |d| place(d, "second".into(), 5.0, 0.0)),
        ("turn", |d| place(d, "second".into(), 5.0, 0.5)),
        ("load", |d| d.footings[1].load_cases[0].vertical_permanent *= 1.5),
        ("width", |d| d.footings[1].width = 1.8),
        ("embedment", |d| d.footings[1].embedment = 2.0),
        ("ground", |d| d.layers[0].oedometric_modulus *= 0.5),
        ("water", |d| d.groundwater_level = 1.0),
    ];
    for (name, change) in edits {
        change(&mut document);
        let report = report_of(&document);
        let fresh = std::thread::scope(|scope| scope.spawn(|| full(&document, &report)).join().expect("fresh scene"));
        assert!(full(&document, &report) == fresh, "{name}");
    }
}

#[test]
fn an_unrelated_edit_rebuilds_only_the_edited_fragment() {
    let mut document = start();
    for i in 0..20 {
        clone_entity(&mut document, format!("many-{i}"));
    }
    let report = report_of(&document);
    let (mut projector, mut held) = (SceneProjector::new(Kit::<En1997Kit>::default()), norm_index::Held::default());
    incremental(&mut projector, &mut held, &document, &report);
    projector.cache_mut().reset_counters();
    place(&mut document, "many-19".into(), 7.0, 0.5);
    incremental(&mut projector, &mut held, &document, &report);
    assert!(projector.cache().misses() <= 8, "misses {}", projector.cache().misses());
}

/// ⏱️ Prints the `[latency] <code>/scene-<scenario>` line of one scenario (p50, p95 and the budget; debug builds get 20 times) and holds the p50 against the budget: a projection that is slow in most steps fails, a few steps slowed by other work on the machine do not. The p95 is printed and judged in a run with nothing beside it. How much is rebuilt is counted, not timed.
fn gate_scenario(code: &str, scenario: &str, mut samples: Vec<f64>, release_ms: f64) {
    samples.sort_by(f64::total_cmp);
    let at = |percent: usize| samples[(samples.len() * percent / 100).min(samples.len() - 1)];
    let (p50, p95) = (at(50), at(95));
    let budget = if cfg!(debug_assertions) { release_ms * 20.0 } else { release_ms };
    eprintln!("[latency] {code}/scene-{scenario} p50_ms={p50:.3} p95_ms={p95:.3} budget_ms={budget:.1}");
    assert!(p50 < budget, "{code}/scene-{scenario}: p50 {p50:.1} ms exceeds {budget} ms");
}

/// 🧩️ The fragments the projector built since the last call.
fn rebuilt(projector: &mut SceneProjector<Kit<En1997Kit>>) -> usize {
    let misses = projector.cache().misses();
    projector.cache_mut().reset_counters();
    misses
}

#[test]
fn a_drag_preview_stays_within_the_budget_on_a_large_document() {
    let mut document = start();
    for i in 0..60 {
        clone_entity(&mut document, format!("many-{i}"));
    }
    let report = report_of(&document);
    let cold = || {
        let (mut projector, mut held) = (SceneProjector::new(Kit::<En1997Kit>::default()), norm_index::Held::default());
        let started = Instant::now();
        incremental(&mut projector, &mut held, &document, &report);
        (started.elapsed().as_secs_f64() * 1e3, projector, held)
    };
    let (first, ..) = cold();
    let (second, mut projector, mut held) = cold();
    let fragments = rebuilt(&mut projector);
    assert!(fragments > 60, "every footing has a fragment: {fragments}");
    gate_scenario("en1997", "cold", vec![first, second], 1000.0);
    let samples: Vec<f64> = (0..30)
        .map(|step| {
            place(&mut document, "many-10".into(), step as f64 + 1.0, 0.0);
            let started = Instant::now();
            incremental(&mut projector, &mut held, &document, &report);
            let elapsed = started.elapsed().as_secs_f64() * 1e3;
            let built = rebuilt(&mut projector);
            assert!((1..=8).contains(&built), "drag step {step} builds {built} of {fragments} fragments");
            elapsed
        })
        .collect();
    gate_scenario("en1997", "drag", samples, 12.0);
    let (mut rng, mut counter) = (Rng(0x9e37_79b9_7f4a_7c15), 0);
    let session = SharedEvaluation::<checks::En1997Units>::new(document.clone());
    session.report_for(&document, &CancelToken::never());
    let (evaluations, commits): (Vec<f64>, Vec<f64>) = (0..12)
        .map(|_| {
            edit(&mut document, &mut rng, &mut counter);
            let started = Instant::now();
            let report = session.report_for(&document, &CancelToken::never());
            let evaluated = started.elapsed().as_secs_f64() * 1e3;
            incremental(&mut projector, &mut held, &document, &report);
            let elapsed = started.elapsed().as_secs_f64() * 1e3;
            let built = rebuilt(&mut projector);
            eprintln!("[work] en1997/scene-commit built={built} fragments={fragments}");
            (evaluated, elapsed)
        })
        .unzip();
    gate_scenario("en1997", "commit-evaluation", evaluations, 400.0);
    gate_scenario("en1997", "commit", commits, 400.0);
}
