//! 🏁️ Measured speed and fill of the spatial engine. Run in release with
//! `--ignored --nocapture --test-threads=1`.
//!
//! The container-loading cases follow the procedure of the generator of E. E. Bischoff and
//! B. S. W. Ratcliff, "Issues in the development of approaches to container loading", Omega 23(4),
//! 1995 (classes BR1 to BR7, <http://people.brunel.ac.uk/~mastjjb/jeb/orlib/thpackinfo.html>).
//! The random stream is this file's own and every box may stand on any face, so the instances are
//! not those of the OR-Library `thpack` files and fill rates are not comparable to published ones
//! instance by instance.
//!
//! `NEST_BENCH_INSTANCES` and `NEST_BENCH_SECONDS` size the fill benchmark; `NEST_ORACLE_DIR`
//! receives every best layout as a case for the third-party judge in `🔮️oracle`.

use semio_s_plugin_nest_spatial::math::{Quat, V3};
use semio_s_plugin_nest_spatial::problem::{ContainerShape, SpatialContainer, SpatialObjective, SpatialPart, SpatialProblem, SpatialShape};
use semio_s_plugin_nest_spatial::{Amendment, NestPhase, SpatialNester, SpatialPlacement, SpatialPose};
use std::f64::consts::{PI, TAU};
use std::time::{Duration, Instant};

const SEED: u64 = 1;
const GIVE_UP: Duration = Duration::from_secs(60);
const CLASSES: [usize; 7] = [3, 5, 8, 10, 12, 15, 20];
const HOLD_OF_BR: V3 = [587.0, 233.0, 220.0];

/// 🎲️ SplitMix64, so the cases never change with the engine.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn within(&mut self, low: u64, high: u64) -> u64 {
        low + self.next() % (high - low + 1)
    }
}

/// ⏱️ Milliseconds of a duration.
fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1e3
}

/// 🚦️ Verdict of a measurement against its target.
fn verdict(measured: Duration, target_ms: f64) -> &'static str {
    if ms(measured) < target_ms {
        "MET"
    } else {
        "MISSED"
    }
}

/// 🐢️ Warns when the numbers come from an unoptimised build.
fn profile() {
    if cfg!(debug_assertions) {
        println!("WARNING: debug build, these numbers do not count against the targets");
    }
}

/// 🔢️ A positive integer from the environment.
fn setting(name: &str, fallback: u64) -> u64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(fallback)
}

fn one_box(size: V3, objective: SpatialObjective, parts: Vec<SpatialPart>) -> SpatialProblem {
    let mut problem = SpatialProblem { parts, containers: vec![SpatialContainer::new(ContainerShape::Box { size }, 1)], ..SpatialProblem::default() };
    problem.rules.objective = objective;
    problem
}

/// 📦️ 200 distinct random boxes of 40 to 160 mm.
fn boxes() -> SpatialProblem {
    let mut dice = Dice(SEED);
    let parts = (0..200).map(|_| SpatialPart::new(SpatialShape::Box { size: std::array::from_fn(|_| dice.within(40, 160) as f64) }, 1)).collect();
    one_box([1200.0, 800.0, 1500.0], SpatialObjective::MinimiseHeight, parts)
}

/// 🍩️ A closed bumpy torus of 5000 triangles.
fn torus(major: f64, minor: f64) -> SpatialShape {
    const N: u32 = 50;
    let mut vertices = Vec::new();
    for i in 0..N {
        let u = TAU * f64::from(i) / f64::from(N);
        for j in 0..N {
            let v = TAU * f64::from(j) / f64::from(N);
            let tube = minor * (1.0 + 0.08 * (3.0 * u).sin() * (4.0 * v).cos());
            let ring = major + tube * v.cos();
            vertices.push([ring * u.cos(), ring * u.sin(), tube * v.sin()]);
        }
    }
    let at = |i: u32, j: u32| (i % N) * N + j % N;
    let triangles = (0..N).flat_map(|i| (0..N).flat_map(move |j| [[at(i, j), at(i + 1, j), at(i + 1, j + 1)], [at(i, j), at(i + 1, j + 1), at(i, j + 1)]])).collect();
    SpatialShape::Mesh { vertices, triangles }
}

/// 🪨️ A closed bumpy sphere of 5000 triangles.
fn rock(radius: f64) -> SpatialShape {
    const SLICES: u32 = 50;
    const RINGS: u32 = 50;
    let mut vertices = vec![[0.0, 0.0, radius]];
    for i in 1..=RINGS {
        let polar = PI * f64::from(i) / f64::from(RINGS + 1);
        for j in 0..SLICES {
            let azimuth = TAU * f64::from(j) / f64::from(SLICES);
            let r = radius * (1.0 + 0.1 * (3.0 * polar).sin() * (5.0 * azimuth).cos());
            vertices.push([r * polar.sin() * azimuth.cos(), r * polar.sin() * azimuth.sin(), r * polar.cos()]);
        }
    }
    let south = vertices.len() as u32;
    vertices.push([0.0, 0.0, -radius]);
    let at = |i: u32, j: u32| 1 + (i - 1) * SLICES + j % SLICES;
    let mut triangles = Vec::new();
    for j in 0..SLICES {
        triangles.push([0, at(1, j), at(1, j + 1)]);
        triangles.push([south, at(RINGS, j + 1), at(RINGS, j)]);
        for i in 1..RINGS {
            triangles.push([at(i, j), at(i + 1, j), at(i + 1, j + 1)]);
            triangles.push([at(i, j), at(i + 1, j + 1), at(i, j + 1)]);
        }
    }
    SpatialShape::Mesh { vertices, triangles }
}

/// 🗿️ 50 distinct meshes of 5000 triangles each.
fn meshes() -> SpatialProblem {
    let mut dice = Dice(SEED);
    let parts = (0..50)
        .map(|i| {
            let shape = if i % 2 == 0 { rock(dice.within(40, 90) as f64) } else { torus(dice.within(50, 80) as f64, dice.within(15, 30) as f64) };
            SpatialPart::new(shape, 1)
        })
        .collect();
    one_box([1000.0, 1000.0, 1500.0], SpatialObjective::MinimiseHeight, parts)
}

/// 🚢️ One BR-style case: box types of 30–120 × 25–100 × 20–80 cm with side ratios below 2, whose
/// quantities grow at random until the next box would exceed the 20 ft container's volume.
fn loading(types: usize, instance: u64) -> SpatialProblem {
    let mut dice = Dice(types as u64 * 1000 + instance);
    let mut sizes: Vec<V3> = Vec::new();
    while sizes.len() < types {
        let size = [dice.within(30, 120) as f64, dice.within(25, 100) as f64, dice.within(20, 80) as f64];
        if size.iter().copied().fold(0.0, f64::max) / size.iter().copied().fold(f64::INFINITY, f64::min) < 2.0 {
            sizes.push(size);
        }
    }
    let volume = |s: V3| s[0] * s[1] * s[2];
    let mut quantities = vec![1u32; types];
    let mut cargo: f64 = sizes.iter().map(|&s| volume(s)).sum();
    loop {
        let k = dice.within(0, types as u64 - 1) as usize;
        if cargo + volume(sizes[k]) > volume(HOLD_OF_BR) {
            break;
        }
        cargo += volume(sizes[k]);
        quantities[k] += 1;
    }
    let parts = sizes
        .iter()
        .zip(&quantities)
        .map(|(&size, &quantity)| {
            let mut part = SpatialPart::new(SpatialShape::Box { size }, quantity);
            part.value = volume(size);
            part
        })
        .collect();
    one_box(HOLD_OF_BR, SpatialObjective::MaximiseValue, parts)
}

/// 🏗️ Steps one work unit at a time until `done`, the run is exhausted or the deadline passes.
fn run(nester: &mut SpatialNester, started: Instant, budget: Duration, done: impl Fn(&SpatialNester) -> bool) -> Duration {
    while !done(nester) && started.elapsed() < budget {
        if nester.step(&mut || true) == semio_s_plugin_nest_spatial::Advance::Exhausted {
            break;
        }
    }
    started.elapsed()
}

/// 📤️ Writes a case for the third-party judge when `NEST_ORACLE_DIR` is set.
fn export(name: &str, problem: &SpatialProblem, layout: &[SpatialPlacement]) {
    let Some(dir) = std::env::var_os("NEST_ORACLE_DIR") else { return };
    let shape = |s: &SpatialShape| match s {
        SpatialShape::Box { size } => serde_json::json!({ "box": { "size": size } }),
        SpatialShape::Mesh { vertices, triangles } => serde_json::json!({ "mesh": { "vertices": vertices, "triangles": triangles } }),
    };
    let parts: Vec<_> = problem.parts.iter().map(|p| serde_json::json!({ "shape": shape(&p.shape), "quantity": p.quantity, "clearance": p.clearance, "mass": p.mass })).collect();
    let containers: Vec<_> = problem
        .containers
        .iter()
        .map(|c| {
            let hull = match &c.shape {
                ContainerShape::Box { size } => serde_json::json!({ "box": { "size": size } }),
                ContainerShape::Cylinder { radius, height } => serde_json::json!({ "cylinder": { "radius": radius, "height": height } }),
                ContainerShape::Mesh { vertices, triangles } => serde_json::json!({ "mesh": { "vertices": vertices, "triangles": triangles } }),
            };
            let obstacles: Vec<_> = c.obstacles.iter().map(|o| serde_json::json!({ "shape": shape(&o.shape), "position": o.position, "rotation": o.rotation })).collect();
            serde_json::json!({ "shape": hull, "quantity": c.quantity, "obstacles": obstacles, "wallClearance": c.wall_clearance })
        })
        .collect();
    let placed: Vec<_> = layout
        .iter()
        .map(|p| {
            let (position, rotation): (V3, Quat) = (p.pose.position, p.pose.rotation);
            serde_json::json!({ "part": p.instance.part, "copy": p.instance.copy, "container": p.stock.stock, "containerCopy": p.stock.copy, "position": position, "rotation": rotation })
        })
        .collect();
    let case = serde_json::json!({ "problem": { "parts": parts, "containers": containers, "rules": { "clearance": problem.rules.clearance } }, "layout": placed });
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).expect("oracle directory");
    std::fs::write(dir.join(format!("{name}.json")), case.to_string()).expect("oracle case");
}

/// 📉️ No layout of one box container can be lower than the cargo volume over the floor area, nor
/// than the smallest extent of the thickest part.
fn height_bound(problem: &SpatialProblem) -> Option<f64> {
    let ContainerShape::Box { size } = &problem.containers[0].shape else { return None };
    let (mut volume, mut thickest) = (0.0, 0.0f64);
    for part in &problem.parts {
        let SpatialShape::Box { size } = &part.shape else { return None };
        volume += size[0] * size[1] * size[2] * f64::from(part.quantity);
        thickest = thickest.max(size.iter().copied().fold(f64::INFINITY, f64::min));
    }
    Some((volume / (size[0] * size[1])).max(thickest))
}

fn valid(problem: &SpatialProblem, layout: &[SpatialPlacement]) {
    let faults = semio_s_plugin_nest_spatial::verify(problem, layout);
    assert!(faults.is_empty(), "best layout is invalid: {:?}", &faults[..faults.len().min(5)]);
}

fn first_layout(name: &str, problem: SpatialProblem, target_ms: f64) {
    profile();
    let count = problem.instances().count();
    let started = Instant::now();
    let mut nester = SpatialNester::new(problem.clone(), &[], SEED).expect("valid problem");
    let built = started.elapsed();
    let elapsed = run(&mut nester, started, GIVE_UP, |n| n.best().unplaced.is_empty());
    let placed = nester.best().placements.len();
    let outcome = if placed == count { verdict(elapsed, target_ms) } else { "MISSED (not all placed)" };
    let metrics = nester.metrics();
    println!("{name}: {placed}/{count} placed in {:.2} ms (new {:.2} ms), target < {target_ms} ms: {outcome}", ms(elapsed), ms(built));
    println!("{name}: height {:.1} mm, fill {:.1}%, work units {}", metrics.used_length, metrics.utilization * 100.0, metrics.work_units);
    if let Some(bound) = height_bound(&problem) {
        println!("{name}: height lower bound {bound:.1} mm, ratio {:.2}", metrics.used_length / bound);
    }
    valid(&problem, &nester.best().placements);
    export(name, &problem, &nester.best().placements);
}

fn amendments(name: &str, problem: SpatialProblem) {
    profile();
    let started = Instant::now();
    let mut nester = SpatialNester::new(problem.clone(), &[], SEED).expect("valid problem");
    run(&mut nester, started, GIVE_UP, |n| n.metrics().phase != NestPhase::Constructing);
    assert!(!nester.best().placements.is_empty(), "nothing to drag");
    let mut dice = Dice(SEED);
    let (mut drags, mut drops) = (Vec::new(), Vec::new());
    let (mut steps, mut repairs, mut unrepaired) = (Vec::new(), Vec::new(), 0);
    for _ in 0..20 {
        let grabbed = nester.best().placements[dice.next() as usize % nester.best().placements.len()];
        let mut pose: SpatialPose = grabbed.pose;
        pose.position[0] += 15.0;
        pose.position[2] += 5.0;
        for (samples, amendment) in [(&mut drags, Amendment::Drag { instance: grabbed.instance, stock: grabbed.stock, pose }), (&mut drops, Amendment::Drop { instance: grabbed.instance, stock: grabbed.stock, pose, pin: false })] {
            let from = Instant::now();
            nester.amend(amendment).expect("known instance");
            nester.step(&mut || true);
            std::hint::black_box(nester.live().placements.len());
            samples.push(from.elapsed());
        }
        let from = Instant::now();
        while !nester.best().unplaced.is_empty() && from.elapsed() < Duration::from_secs(2) {
            let step = Instant::now();
            nester.step(&mut || true);
            steps.push(step.elapsed());
        }
        if nester.best().unplaced.is_empty() {
            repairs.push(from.elapsed());
        } else {
            unrepaired += 1;
        }
        for _ in 0..200 {
            let step = Instant::now();
            nester.step(&mut || true);
            steps.push(step.elapsed());
        }
    }
    for (kind, mut samples) in [("drag", drags), ("drop", drops)] {
        samples.sort();
        let (median, worst) = (samples[samples.len() / 2], samples[samples.len() - 1]);
        println!("{name} {kind} to next live frame: median {:.2} ms, worst {:.2} ms, target < 16 ms: {}", ms(median), ms(worst), verdict(worst, 16.0));
    }
    for (kind, mut samples) in [("one work unit", steps), ("drop to all parts placed", repairs)] {
        samples.sort();
        let at = |share: usize| samples.get((samples.len() * share / 100).min(samples.len().saturating_sub(1))).copied().unwrap_or_default();
        println!("{name} {kind}: median {:.2} ms, 99th {:.2} ms, worst {:.2} ms of {}", ms(at(50)), ms(at(99)), ms(at(100)), samples.len());
    }
    println!("{name} drops not repaired within 2 s: {unrepaired}");
    valid(&problem, &nester.best().placements);
}

#[test]
#[ignore]
fn first_valid_layout_of_200_boxes() {
    first_layout("200-boxes", boxes(), 10.0);
}

#[test]
#[ignore]
fn first_valid_layout_of_50_meshes() {
    first_layout("50-meshes", meshes(), 500.0);
}

#[test]
#[ignore]
fn amendment_to_next_live_frame_with_boxes() {
    amendments("200-boxes", boxes());
}

#[test]
#[ignore]
fn amendment_to_next_live_frame_with_meshes() {
    amendments("50-meshes", meshes());
}

#[test]
#[ignore]
fn fill_rate_of_br_style_container_loading() {
    profile();
    let instances = setting("NEST_BENCH_INSTANCES", 3).max(1);
    let budget = Duration::from_secs(setting("NEST_BENCH_SECONDS", 5));
    println!("BR-style (own instances, all orientations, gravity, no support minimum): {instances} per class, {} s each", budget.as_secs());
    let mut overall = 0.0;
    for (class, &types) in CLASSES.iter().enumerate() {
        let (mut first, mut last, mut bound, mut first_ms) = (0.0, 0.0, 0.0, 0.0);
        for instance in 0..instances {
            let problem = loading(types, instance);
            let cargo: f64 = problem.parts.iter().map(|p| p.value * f64::from(p.quantity)).sum();
            bound += cargo / (HOLD_OF_BR[0] * HOLD_OF_BR[1] * HOLD_OF_BR[2]);
            let started = Instant::now();
            let mut nester = SpatialNester::new(problem.clone(), &[], SEED).expect("valid problem");
            first_ms += ms(run(&mut nester, started, budget, |n| n.metrics().phase != NestPhase::Constructing));
            first += nester.metrics().utilization;
            run(&mut nester, started, budget, |_| false);
            last += nester.metrics().utilization;
            valid(&problem, &nester.best().placements);
            export(&format!("br{}-{instance}", class + 1), &problem, &nester.best().placements);
        }
        let n = instances as f64;
        overall += last / n;
        println!("BR{} ({types} types): construction {:.1}% after {:.0} ms, final {:.1}%, volume bound {:.1}%", class + 1, first / n * 100.0, first_ms / n, last / n * 100.0, bound / n * 100.0);
    }
    println!("BR-style mean final fill {:.1}%", overall / CLASSES.len() as f64 * 100.0);
}
