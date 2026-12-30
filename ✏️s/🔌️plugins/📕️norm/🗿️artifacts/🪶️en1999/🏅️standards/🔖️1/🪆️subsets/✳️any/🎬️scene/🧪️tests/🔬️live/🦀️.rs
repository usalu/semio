use super::*;
use super::unit::filed;
use scene::projection::{ProjectionContext, SceneProjector};
use scene::projection_kit::placements_of;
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

fn full(document: &En1999Snapshot, report: &CheckReport) -> StructuralScene {
    let placements = placements_of(document);
    let mut scene = project(&SceneInput { document, report, placements: &placements, revision: SceneRevision { document_seq: 0, report_seq: 0 } });
    scene.revision = SceneRevision { document_seq: 0, report_seq: 0 };
    scene
}

fn incremental(projector: &mut SceneProjector<Kit<En1999Kit>>, index: &mut norm_index::Held, document: &En1999Snapshot, report: &CheckReport) -> StructuralScene {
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

fn report_of(document: &En1999Snapshot) -> CheckReport {
    filed(document)
}

fn start() -> En1999Snapshot {
    En1999Snapshot::compliant_roof_purlin()
}

fn clone_entity(document: &mut En1999Snapshot, id: String) {
    let mut member = document.members[0].clone();
    member.id = id;
    document.members.push(member);
}

fn first_id(document: &En1999Snapshot) -> String {
    document.members[0].id.clone()
}

fn place(document: &mut En1999Snapshot, id: String, x: f64, yaw: f64) {
    match document.placements.iter_mut().find(|p| p.id == id) {
        Some(p) => (p.x, p.yaw) = (x, yaw),
        None => document.placements.push(model::Placement { id, x, y: 0.0, z: 0.0, yaw }),
    }
}


fn edit(document: &mut En1999Snapshot, rng: &mut Rng, counter: &mut usize) {
    match rng.next(9) {
        0 => {
            let i = rng.next(document.members.len());
            document.members[i].length = 2.0 + rng.next(80) as f64 / 10.0;
        }
        1 if !document.cold_formed.is_empty() => {
            let i = rng.next(document.cold_formed.len());
            document.cold_formed[i].span = 1.0 + rng.next(60) as f64 / 10.0;
        }
        2 => {
            *counter += 1;
            clone_entity(document, format!("added-{counter}"));
        }
        3 if document.members.len() > 1 => {
            if let Some(i) = document.members.iter().position(|m| m.id.starts_with("added-")) {
                document.members.remove(i);
            }
        }
        4 if !document.fire_scenarios.is_empty() => {
            let i = rng.next(document.fire_scenarios.len());
            document.fire_scenarios[i].duration_s = [900.0, 1800.0, 3600.0][rng.next(3)];
        }
        5 if !document.shells.is_empty() => {
            let i = rng.next(document.shells.len());
            document.shells[i].radius += 0.1;
        }
        6 if !document.sections.is_empty() && !document.sections[0].elements.is_empty() => {
            let section = &mut document.sections[0];
            let i = rng.next(section.elements.len());
            section.elements[i].thickness = (4 + rng.next(12)) as f64 / 1000.0;
        }
        7 if !document.transverse_stiffeners.is_empty() => {
            let i = rng.next(document.transverse_stiffeners.len());
            document.transverse_stiffeners[i].thickness = (3 + rng.next(10)) as f64 / 1000.0;
            document.transverse_stiffeners[i].position = 0.5 + rng.next(60) as f64 / 10.0;
        }
        _ => {
            let id = document.members[rng.next(document.members.len())].id.clone();
            place(document, id, rng.next(40) as f64, rng.next(6) as f64 / 4.0);
        }
    }
}

#[test]
fn incremental_equals_full_on_random_edit_sequences() {
    for mut document in [start(), En1999Snapshot::default()] {
        let (mut rng, mut projector, mut held, mut counter) = (Rng(0x9e37_79b9_7f4a_7c15), SceneProjector::new(Kit::<En1999Kit>::default()), norm_index::Held::default(), 0);
        for step in 0..60 {
            edit(&mut document, &mut rng, &mut counter);
            let report = report_of(&document);
            let want = full(&document, &report);
            let got = incremental(&mut projector, &mut held, &document, &report);
            assert_eq!(got, want, "incremental equals full at step {step}");
        }
    }
}

#[test]
fn an_unrelated_edit_rebuilds_only_the_edited_fragment() {
    let mut document = start();
    for i in 0..20 {
        clone_entity(&mut document, format!("many-{i}"));
    }
    let report = report_of(&document);
    let (mut projector, mut held) = (SceneProjector::new(Kit::<En1999Kit>::default()), norm_index::Held::default());
    incremental(&mut projector, &mut held, &document, &report);
    projector.cache_mut().reset_counters();
    place(&mut document, "many-19".into(), 7.0, 0.5);
    incremental(&mut projector, &mut held, &document, &report);
    assert!(projector.cache().misses() <= 4, "misses {}", projector.cache().misses());
}

/// ⏱️ Sorts one scenario's timings, prints its `[latency] <code>/scene-<scenario>` line (p50, p95 and the budget; debug builds get 20 times) and asserts the p95 against it; `cold` is the first projection of a fresh projector (one sample, its own budget), `drag` a placement that changes every step, `commit` a real edit followed by its checks and projection.
fn gate_scenario(code: &str, scenario: &str, mut samples: Vec<f64>, release_ms: f64) {
    samples.sort_by(f64::total_cmp);
    let at = |percent: usize| samples[(samples.len() * percent / 100).min(samples.len() - 1)];
    let (p50, p95) = (at(50), at(95));
    let budget = if cfg!(debug_assertions) { release_ms * 20.0 } else { release_ms };
    eprintln!("[latency] {code}/scene-{scenario} p50_ms={p50:.3} p95_ms={p95:.3} budget_ms={budget:.1}");
    assert!(p95 < budget, "{code}/scene-{scenario}: p95 {p95:.1} ms exceeds {budget} ms");
}

#[test]
fn a_drag_preview_stays_within_the_budget_on_a_large_document() {
    let mut document = start();
    for i in 0..100 {
        clone_entity(&mut document, format!("many-{i}"));
    }
    let report = report_of(&document);
    let (mut projector, mut held) = (SceneProjector::new(Kit::<En1999Kit>::default()), norm_index::Held::default());
    let started = Instant::now();
    incremental(&mut projector, &mut held, &document, &report);
    gate_scenario("en1999", "cold", vec![started.elapsed().as_secs_f64() * 1e3], 1000.0);
    let samples: Vec<f64> = (0..30)
        .map(|step| {
            place(&mut document, "many-10".into(), step as f64 + 1.0, 0.0);
            let started = Instant::now();
            incremental(&mut projector, &mut held, &document, &report);
            started.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    gate_scenario("en1999", "drag", samples, 12.0);
    let (mut rng, mut counter) = (Rng(0x9e37_79b9_7f4a_7c15), 0);
    let commits: Vec<f64> = (0..12)
        .map(|_| {
            edit(&mut document, &mut rng, &mut counter);
            let started = Instant::now();
            let report = report_of(&document);
            incremental(&mut projector, &mut held, &document, &report);
            started.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    gate_scenario("en1999", "commit", commits, 400.0);
}

fn haz_sizes(scene: &StructuralScene, member: &str) -> Vec<String> {
    let prefix = format!("{member}:haz");
    scene.entities.iter().filter(|e| e.entity.id.starts_with(&prefix)).map(|e| format!("{}={:?}", e.entity.id, e.geometry)).collect()
}

#[test]
fn a_plate_thickness_drag_updates_haz_zones_and_class_colouring_through_the_incremental_path() {
    let (mut projector, mut held, mut document) = (SceneProjector::new(Kit::<En1999Kit>::default()), norm_index::Held::default(), start());
    let member = first_id(&document);
    let report = report_of(&document);
    let before = incremental(&mut projector, &mut held, &document, &report);
    let section_id = document.members[0].section_id.clone();
    let mut previous = haz_sizes(&before, &member);
    assert!(!previous.is_empty(), "the purlin has welded plates");
    let mut changed = 0;
    for step in 1..=6 {
        document.sections.iter_mut().find(|s| s.id == section_id).expect("section").elements.iter_mut().find(|e| e.id == "web").expect("web").thickness += 0.001 * step as f64;
        let report = report_of(&document);
        let got = incremental(&mut projector, &mut held, &document, &report);
        assert_eq!(got, full(&document, &report), "incremental equals full after thickness step {step}");
        let now = haz_sizes(&got, &member);
        changed += usize::from(now != previous);
        previous = now;
    }
    assert!(changed > 0, "a thickness drag must change the HAZ zones");
}

#[test]
fn a_stiffener_drag_reprojects_the_stiffener_and_its_girder_incrementally() {
    let (mut projector, mut held, mut document) = (SceneProjector::new(Kit::<En1999Kit>::default()), norm_index::Held::default(), En1999Snapshot::default());
    let stiffener = document.transverse_stiffeners.first().expect("the new document has a stiffener").id.clone();
    let shape = |scene: &StructuralScene| scene.entities.iter().find(|e| e.entity.id == stiffener).expect("the stiffener is drawn").geometry.clone();
    let report = report_of(&document);
    let mut previous = shape(&incremental(&mut projector, &mut held, &document, &report));
    for step in 1..=5 {
        let row = document.transverse_stiffeners.iter_mut().find(|s| s.id == stiffener).expect("stiffener");
        row.thickness += 0.001;
        row.position += 0.1 * step as f64;
        let report = report_of(&document);
        let got = incremental(&mut projector, &mut held, &document, &report);
        assert_eq!(got, full(&document, &report), "incremental equals full after stiffener step {step}");
        let now = shape(&got);
        assert_ne!(now, previous, "the drawn stiffener follows step {step}");
        previous = now;
    }
}
