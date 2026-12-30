use super::*;
use scene::projection::{ProjectionContext, SceneProjector};
use scene::projection_kit::placements_of;
use scene::tessellation::Lod;
use semio_s_artifact_norm_en1994_inferences::En1994Units;
use semio_s_plugin_norm_compliance::incremental_evaluation::{CancelToken, SharedEvaluation};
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

fn full(document: &En1994Snapshot, report: &CheckReport) -> StructuralScene {
    let placements = placements_of(document);
    let mut scene = project(&SceneInput { document, report, placements: &placements, revision: SceneRevision { document_seq: 0, report_seq: 0 } });
    scene.revision = SceneRevision { document_seq: 0, report_seq: 0 };
    scene
}

fn incremental(projector: &mut SceneProjector<Kit<En1994Kit>>, index: &mut norm_index::Held, document: &En1994Snapshot, report: &CheckReport) -> StructuralScene {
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

fn report_of(document: &En1994Snapshot) -> CheckReport {
    semio_s_plugin_norm_compliance::incremental_evaluation::evaluate_units::<semio_s_artifact_norm_en1994_inferences::En1994Units>(document)
}

fn start() -> En1994Snapshot {
    En1994Snapshot::unpropped_building()
}

fn clone_entity(document: &mut En1994Snapshot, id: String) {
    let mut beam = document.beams[0].clone();
    beam.id = id;
    document.beams.push(beam);
}

fn first_id(document: &En1994Snapshot) -> String {
    document.beams[0].id.clone()
}

fn place(document: &mut En1994Snapshot, id: String, x: f64, yaw: f64) {
    match document.placements.iter_mut().find(|p| p.id == id) {
        Some(p) => (p.x, p.yaw) = (x, yaw),
        None => document.placements.push(model::Placement { id, x, y: 0.0, z: 0.0, yaw }),
    }
}


fn edit(document: &mut En1994Snapshot, rng: &mut Rng, counter: &mut usize) {
    match rng.next(8) {
        0 => {
            let i = rng.next(document.beams.len());
            document.beams[i].span_m = 4.0 + rng.next(80) as f64 / 10.0;
        }
        1 => {
            let i = rng.next(document.beams.len());
            document.beams[i].spacing_m = 1.5 + rng.next(30) as f64 / 10.0;
        }
        2 => {
            *counter += 1;
            clone_entity(document, format!("added-{counter}"));
        }
        3 if document.beams.len() > 1 => {
            if let Some(i) = document.beams.iter().position(|b| b.id.starts_with("added-")) {
                document.beams.remove(i);
            }
        }
        4 => {
            let i = rng.next(document.beams.len());
            document.beams[i].construction = if rng.next(2) == 0 { semio_s_artifact_norm_en1994_model::ConstructionMethod::Unpropped } else { En1994Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De).beams[0].construction.clone() };
        }
        5 if !document.slabs.is_empty() => {
            let i = rng.next(document.slabs.len());
            document.slabs[i].concrete_thickness_m = 0.08 + rng.next(20) as f64 / 100.0;
        }
        6 if !document.columns.is_empty() => {
            let i = rng.next(document.columns.len());
            document.columns[i].length_m = 2.5 + rng.next(30) as f64 / 10.0;
        }
        _ => {
            let id = document.beams[rng.next(document.beams.len())].id.clone();
            place(document, id, rng.next(40) as f64, rng.next(6) as f64 / 4.0);
        }
    }
}

#[test]
fn incremental_equals_full_on_random_edit_sequences() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let (mut projector, mut held, mut document, mut counter) = (SceneProjector::new(Kit::<En1994Kit>::default()), norm_index::Held::default(), start(), 0);
    for step in 0..60 {
        edit(&mut document, &mut rng, &mut counter);
        let report = report_of(&document);
        let want = full(&document, &report);
        let got = incremental(&mut projector, &mut held, &document, &report);
        assert_eq!(got, want, "incremental equals full at step {step}");
    }
}

#[test]
fn an_unrelated_edit_rebuilds_only_the_edited_fragment() {
    let mut document = start();
    for i in 0..20 {
        clone_entity(&mut document, format!("many-{i}"));
    }
    let report = report_of(&document);
    let (mut projector, mut held) = (SceneProjector::new(Kit::<En1994Kit>::default()), norm_index::Held::default());
    incremental(&mut projector, &mut held, &document, &report);
    projector.cache_mut().reset_counters();
    place(&mut document, "many-19".into(), 7.0, 0.5);
    incremental(&mut projector, &mut held, &document, &report);
    assert!(projector.cache().misses() <= 4, "misses {}", projector.cache().misses());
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
fn rebuilt(projector: &mut SceneProjector<Kit<En1994Kit>>) -> usize {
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
        let (mut projector, mut held) = (SceneProjector::new(Kit::<En1994Kit>::default()), norm_index::Held::default());
        let started = Instant::now();
        incremental(&mut projector, &mut held, &document, &report);
        (started.elapsed().as_secs_f64() * 1e3, projector, held)
    };
    let (first, ..) = cold();
    let (second, mut projector, mut held) = cold();
    let fragments = rebuilt(&mut projector);
    assert!(fragments > 60, "every beam has a fragment: {fragments}");
    gate_scenario("en1994", "cold", vec![first, second], 1000.0);
    let samples: Vec<f64> = (0..30)
        .map(|step| {
            place(&mut document, "many-10".into(), step as f64 + 1.0, 0.0);
            let started = Instant::now();
            incremental(&mut projector, &mut held, &document, &report);
            let elapsed = started.elapsed().as_secs_f64() * 1e3;
            let built = rebuilt(&mut projector);
            assert!((1..=4).contains(&built), "drag step {step} builds {built} of {fragments} fragments");
            elapsed
        })
        .collect();
    gate_scenario("en1994", "drag", samples, 12.0);
    let (mut rng, mut counter) = (Rng(0x9e37_79b9_7f4a_7c15), 0);
    let session = SharedEvaluation::<En1994Units>::new(document.clone());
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
            eprintln!("[work] en1994/scene-commit built={built} fragments={fragments}");
            (evaluated, elapsed)
        })
        .unzip();
    gate_scenario("en1994", "commit-evaluation", evaluations, 400.0);
    gate_scenario("en1994", "commit", commits, 400.0);
}
