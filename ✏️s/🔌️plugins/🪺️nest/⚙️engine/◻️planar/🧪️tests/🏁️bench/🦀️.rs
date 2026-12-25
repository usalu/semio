//! 🏁️ Planar nesting benchmarks: `--release --test bench -- --ignored --nocapture`.
//! `NEST_BENCH_SECONDS` bounds each search (default 60), `NEST_BENCH_DATA` overrides the instance folder.
//! The thresholds are the speed and quality contract; a miss fails the benchmark with the measured value.

use semio_s_plugin_nest_foundation::Rng;
use semio_s_plugin_nest_planar::{verify, Advance, Amendment, Contour, Objective, PlanarNester, PlanarPart, PlanarPlacement, PlanarPose, PlanarProblem, PlanarRules, PlanarStock, Point, Rotation};
use serde_json::Value;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::hint::black_box;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

const QUANTUM: Duration = Duration::from_millis(10);
/// 📜️ Contract: first valid layout of 100 irregular parts.
const FIRST_LAYOUT_LIMIT: Duration = Duration::from_millis(20);
/// 📜️ Contract: one collision query against 1000 placed parts, in microseconds.
const QUERY_LIMIT_MICROS: f64 = 5.0;
/// 📜️ Contract: largest density shortfall from the published best, in percent of it.
const GAP_LIMIT_PERCENT: f64 = 2.0;

/// 🔒️ Runs one measurement at a time so timings do not disturb each other.
fn alone() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock().unwrap_or_else(PoisonError::into_inner)
}

fn budget() -> Duration {
    Duration::from_secs(std::env::var("NEST_BENCH_SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(60))
}

fn setting(name: &str, fallback: u32) -> u32 {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(fallback)
}

fn advance(nester: &mut PlanarNester) -> Advance {
    let start = Instant::now();
    nester.step(&mut || start.elapsed() >= QUANTUM)
}

/// 🥇️ Steps until every part has a place or nothing is left to do.
fn first_layout(problem: &PlanarProblem, started: Instant) -> (PlanarNester, Duration) {
    let mut nester = PlanarNester::new(problem.clone(), &[], 1).expect("problem compiles");
    nester.set_threads(1);
    while nester.metrics().unplaced > 0 || nester.live().placements.is_empty() {
        if nester.step(&mut || true) == Advance::Exhausted {
            break;
        }
    }
    let elapsed = started.elapsed();
    assert_eq!(nester.metrics().unplaced, 0, "parts left unplaced");
    (nester, elapsed)
}

fn strip(parts: Vec<PlanarPart>, height: f64, length: f64) -> PlanarProblem {
    PlanarProblem { parts, stock: vec![PlanarStock::rectangle(length, height)], rules: PlanarRules { objective: Objective::MinimiseExtent, ..PlanarRules::default() } }
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("number")
}

fn instance(name: &str, folder_name: &str, contracted: bool) {
    let _alone = alone();
    let folder = std::env::var_os("NEST_BENCH_DATA").map_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../🧪️tests/🧫️fixtures/🏅️esicup"), PathBuf::from);
    let text = std::fs::read_to_string(folder.join(folder_name).join("🔣️.json")).expect("instance file");
    let data: Value = serde_json::from_str(&text).expect("instance json");
    let parts = data["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| {
            let outline: Vec<Point> = item["outline"].as_array().expect("outline").iter().map(|p| [number(&p[0]), number(&p[1])]).collect();
            let angles = item["orientationsDegrees"].as_array().expect("orientations").iter().map(|a| number(a).to_radians()).collect();
            PlanarPart { outline: Contour::polygon(&outline), quantity: number(&item["quantity"]) as u32, rotation: Rotation::List(angles), ..PlanarPart::default() }
        })
        .collect();
    let (best_density, best_length) = (number(&data["publishedBestDensity"]), number(&data["publishedBestLength"]));
    let threads = setting("NEST_BENCH_THREADS", 1);
    let mut problem = strip(parts, number(&data["stripHeight"]), 4.0 * best_length);
    problem.rules.lanes = setting("NEST_BENCH_LANES", threads);
    let started = Instant::now();
    let (mut nester, first) = first_layout(&problem, started);
    nester.set_threads(threads as usize);
    println!("{name}: {threads} thread(s), {} lane(s)", problem.rules.lanes);
    let initial = nester.metrics();
    println!("{name}: first layout {:.3} s, density {:.2} %, length {:.3}", first.as_secs_f64(), 100.0 * initial.utilization, initial.used_length);
    while started.elapsed() < budget() {
        if advance(&mut nester) == Advance::Exhausted {
            break;
        }
    }
    let spent = started.elapsed();
    let metrics = nester.metrics();
    let density = 100.0 * metrics.utilization;
    let gap = 100.0 * (best_density - density) / best_density;
    println!("{name}: {:.0} thousand evaluations per second", metrics.work_units as f64 / spent.as_secs_f64() / 1e3);
    println!("{name}: after {:.1} s density {density:.2} % (published {best_density:.2} %, gap {gap:.2} %), length {:.3} (published {best_length:.3}, gap {:.2} %)", spent.as_secs_f64(), metrics.used_length, 100.0 * (metrics.used_length - best_length) / best_length);
    assert!(nester.best().unplaced.is_empty(), "parts left unplaced");
    assert_eq!(verify(&problem, &nester.best().placements), Vec::new());
    assert!(!contracted || gap <= GAP_LIMIT_PERCENT, "{name}: {density:.2} % is {gap:.2} % short of the published {best_density:.2} %, limit {GAP_LIMIT_PERCENT} %");
}

macro_rules! instances {
    ($($name:ident in $folder:literal, contracted $contracted:literal);* $(;)?) => {$(
        #[test]
        #[ignore = "benchmark"]
        fn $name() {
            instance(stringify!($name), $folder, $contracted);
        }
    )*};
}

instances! {
    swim in "🏊️swim", contracted true;
    shirts in "👕️shirts", contracted true;
    trousers in "👖️trousers", contracted true;
    albano in "👗️albano", contracted false;
    jakobs1 in "🧩️jakobs1", contracted false;
    shapes0 in "🔷️shapes0", contracted false;
}

/// 🎲️ Deterministic star-shaped polygons of 5 to 12 corners.
fn irregular(count: usize, seed: u64) -> Vec<PlanarPart> {
    let mut rng = Rng::from_seed(seed);
    (0..count)
        .map(|_| {
            let corners = rng.next_range(5, 13);
            let radius = 20.0 + 60.0 * rng.next_f64();
            let points: Vec<Point> = (0..corners)
                .map(|k| {
                    let angle = TAU * (k as f64 + 0.8 * rng.next_f64()) / corners as f64;
                    let reach = radius * (0.45 + 0.55 * rng.next_f64());
                    [reach * angle.cos(), reach * angle.sin()]
                })
                .collect();
            PlanarPart { outline: Contour::polygon(&points), rotation: Rotation::Step(FRAC_PI_2), ..PlanarPart::default() }
        })
        .collect()
}

#[test]
#[ignore = "benchmark"]
fn hundred_irregular_parts() {
    let _alone = alone();
    let problem = strip(irregular(100, 100), 1000.0, 20_000.0);
    let (nester, first) = first_layout(&problem, Instant::now());
    let metrics = nester.metrics();
    println!("100 irregular parts: first layout {:.3} s, density {:.2} %, length {:.1}", first.as_secs_f64(), 100.0 * metrics.utilization, metrics.used_length);
    assert_eq!(verify(&problem, &nester.best().placements), Vec::new());
    assert!(first < FIRST_LAYOUT_LIMIT, "first layout took {first:?}, limit {FIRST_LAYOUT_LIMIT:?}");
}

/// ⏱️ Times the engine's collision query (grid, discs, edges) against 1000 placed parts.
#[test]
#[ignore = "benchmark"]
fn collision_queries_against_thousand_parts() {
    const PLACED: usize = 1000;
    const QUERIES: usize = 100_000;
    let _alone = alone();
    let problem = strip(irregular(PLACED, 1000), 2000.0, 100_000.0);
    let (nester, first) = first_layout(&problem, Instant::now());
    let layout = nester.best().placements.clone();
    let far = nester.metrics().used_length;
    let mut rng = Rng::from_seed(7);
    let queries: Vec<PlanarPlacement> = (0..QUERIES)
        .map(|q| {
            let other = layout[q % layout.len()];
            PlanarPlacement { pose: PlanarPose { x: far * rng.next_f64(), y: 2000.0 * rng.next_f64(), ..other.pose }, ..other }
        })
        .collect();
    let started = Instant::now();
    let hits: usize = queries.iter().map(|&q| nester.collisions(black_box(q)).len()).sum();
    let per_query = started.elapsed().as_secs_f64() * 1e6 / QUERIES as f64;
    println!("collision: {per_query:.3} µs per query against {PLACED} placed parts ({:.2} hits per query); first layout of them took {:.3} s", hits as f64 / QUERIES as f64, first.as_secs_f64());
    assert!(per_query < QUERY_LIMIT_MICROS, "query took {per_query:.3} µs, limit {QUERY_LIMIT_MICROS} µs");
}

/// 📜️ Contract: from a user edit to the next live frame.
const AMEND_LIMIT: Duration = Duration::from_millis(16);

/// ✋️ Times a drag amendment followed by one solver step, on 100 parts and on 1000.
#[test]
#[ignore = "benchmark"]
fn amendment_to_next_frame() {
    let _alone = alone();
    let mut worst_of_all = Duration::ZERO;
    for count in [100, 1000] {
        let problem = strip(irregular(count, count as u64), 1000.0, 200_000.0);
        let (mut nester, _) = first_layout(&problem, Instant::now());
        for _ in 0..20 {
            nester.step(&mut || true);
        }
        let held = nester.best().placements[0];
        let mut worst = Duration::ZERO;
        for drag in 0..30 {
            let pose = PlanarPose { x: held.pose.x + 7.0 * f64::from(drag), y: held.pose.y + 3.0 * f64::from(drag), ..held.pose };
            let started = Instant::now();
            nester.amend(Amendment::Drag { instance: held.instance, stock: held.stock, pose }).expect("known part");
            nester.step(&mut || true);
            black_box(nester.live().placements.len());
            worst = worst.max(started.elapsed());
        }
        println!("amendment with {count} parts: worst {:.2} ms to the next live frame", worst.as_secs_f64() * 1e3);
        worst_of_all = worst_of_all.max(worst);
    }
    assert!(worst_of_all < AMEND_LIMIT, "{worst_of_all:?}, limit {AMEND_LIMIT:?}");
}
