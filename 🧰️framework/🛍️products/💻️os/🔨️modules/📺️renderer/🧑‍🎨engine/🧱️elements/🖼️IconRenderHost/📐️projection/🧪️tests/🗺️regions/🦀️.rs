//! 🧪️ Shared fill-region fixtures and partition properties of the native region owner.

use std::time::Instant;

use super::{Backing, BackingPaint, Region, RegionStep, Regions};
use serde_json::Value;

type Triangle = [[f64; 3]; 3];

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🗺️regions/🔣️.json")).expect("fill region fixture")
}

struct Scene {
    dimensions: (u32, u32),
    opaque: Vec<(Triangle, u32)>,
    translucent: Vec<(Triangle, u32)>,
    boundaries: Vec<[[f64; 3]; 2]>,
    junctions: Vec<[[f64; 3]; 2]>,
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("fixture number")
}

fn list(value: &Value) -> &[Value] {
    value.as_array().expect("fixture list")
}

fn triangles(polygons: &Value) -> Vec<(Triangle, u32)> {
    list(polygons)
        .iter()
        .flat_map(|polygon| {
            let points: Vec<[f64; 3]> = list(&polygon["points"]).iter().map(|point| std::array::from_fn(|axis| number(&point[axis]))).collect();
            let paint = polygon["paint"].as_u64().expect("paint") as u32;
            (2..points.len()).map(move |index| ([points[0], points[index - 1], points[index]], paint))
        })
        .collect()
}

fn segments(lines: &Value) -> Vec<[[f64; 3]; 2]> {
    list(lines).iter().map(|line| std::array::from_fn(|end| [number(&line[end][0]), number(&line[end][1]), 0.0])).collect()
}

fn scene(case: &Value) -> Scene {
    Scene {
        dimensions: (number(&case["width"]) as u32, number(&case["height"]) as u32),
        opaque: triangles(&case["polygons"]),
        translucent: triangles(&case["translucent"]),
        boundaries: segments(&case["boundaries"]),
        junctions: case["junctions"].as_array().map_or_else(Vec::new, |_| segments(&case["junctions"])),
    }
}

fn expected(case: &Value) -> Vec<Region> {
    list(&case["regions"])
        .iter()
        .map(|region| Region {
            layer: number(&region["layer"]) as u32,
            paint: number(&region["paint"]) as u32,
            loops: list(&region["loops"]).iter().map(|points| list(points).iter().map(|point| [number(&point[0]), number(&point[1])]).collect()).collect(),
        })
        .collect()
}

fn load(scene: &Scene) -> Regions {
    let mut regions = Regions::new(scene.dimensions);
    for &(points, paint) in &scene.opaque {
        regions.add_surface(points, paint);
    }
    for &(points, paint) in &scene.translucent {
        regions.add_translucent(points, paint);
    }
    for &points in &scene.boundaries {
        regions.add_boundary(points, false);
    }
    for &points in &scene.junctions {
        regions.add_boundary(points, true);
    }
    regions
}

fn run(scene: &Scene) -> Vec<Region> {
    let mut regions = load(scene);
    let mut progress = 0.0;
    loop {
        match regions.step() {
            RegionStep::Pending => {
                assert!(regions.progress() >= progress, "progress must not recede");
                progress = regions.progress();
            }
            RegionStep::Finished(output) => {
                while !regions.close_step() {}
                assert!(regions.is_empty());
                return output;
            }
        }
    }
}

struct Random(u64);

impl Random {
    fn below(&mut self, limit: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % limit
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for index in (1..items.len()).rev() {
            items.swap(index, self.below(index as u64 + 1) as usize);
        }
    }

    fn coordinate(&mut self, half: u32) -> f64 {
        self.below(u64::from(half) * 64) as f64 / 32.0 - f64::from(half)
    }
}

fn outline(points: Triangle) -> [[[f64; 3]; 2]; 3] {
    std::array::from_fn(|index| [points[index], points[(index + 1) % 3]])
}

fn random_scene(seed: u64, count: u32, half: u32) -> Scene {
    let mut random = Random(seed);
    let size = f64::from(half);
    let mut opaque: Vec<(Triangle, u32)> = (0..count)
        .map(|index| (std::array::from_fn(|_| [random.coordinate(half), random.coordinate(half), f64::from(index)]), 1 + index % 5))
        .collect();
    let far = f64::from(count) + 1.0;
    opaque.push(([[-size, -size, far], [size, -size, far], [size, size, far]], 0));
    opaque.push(([[-size, -size, far], [size, size, far], [-size, size, far]], 0));
    let boundaries = opaque[..count as usize].iter().flat_map(|&(points, _)| outline(points)).collect();
    Scene { dimensions: (half * 2, half * 2), opaque, translucent: Vec::new(), boundaries, junctions: Vec::new() }
}

fn signed_area(points: &[[f64; 2]]) -> f64 {
    (0..points.len()).map(|index| points[index][0] * points[(index + 1) % points.len()][1] - points[(index + 1) % points.len()][0] * points[index][1]).sum::<f64>() * 0.5
}

fn assert_shared_vertices(regions: &[Region]) {
    for layer in 0..=regions.iter().map(|region| region.layer).max().unwrap_or(0) {
        let loops: Vec<&Vec<[f64; 2]>> = regions.iter().filter(|region| region.layer == layer).flat_map(|region| &region.loops).collect();
        for &at in loops.iter().copied().flatten() {
            for points in &loops {
                for index in 0..points.len() {
                    let [a, b] = [points[index], points[(index + 1) % points.len()]];
                    let [u, v] = [[b[0] - a[0], b[1] - a[1]], [at[0] - a[0], at[1] - a[1]]];
                    let along = u[0] * v[0] + u[1] * v[1];
                    let inside = u[0] * v[1] == u[1] * v[0] && along > 0.0 && along < u[0] * u[0] + u[1] * u[1];
                    assert!(!inside, "vertex {at:?} splits the edge {a:?} {b:?} of a neighbour");
                }
            }
        }
    }
}

#[test]
fn match_shared_fixture_backings() {
    let cases: Vec<Value> = list(&fixture()["cases"]).iter().filter(|case| case.get("paints").is_some()).cloned().collect();
    assert!(!cases.is_empty());
    for case in &cases {
        let mut regions = load(&scene(case));
        let paints = list(&case["paints"]).iter().map(|paint| (!paint.is_null()).then(|| BackingPaint { target: number(&paint["target"]) as u32, color: number(&paint["color"]) as u32 })).collect();
        regions.back(paints, case["acrossTargets"].as_bool().expect("flag"));
        while matches!(regions.step(), RegionStep::Pending) {}
        let expected: Vec<Backing> = list(&case["backings"])
            .iter()
            .map(|backing| Backing { target: number(&backing["target"]) as u32, color: number(&backing["color"]) as u32, loops: serde_json::from_value(backing["loops"].clone()).expect("loops") })
            .collect();
        assert_eq!(regions.take_backings(), expected, "{}", case["id"]);
    }
}

#[test]
fn match_shared_fixture_regions() {
    for case in list(&fixture()["cases"]) {
        let regions = run(&scene(case));
        assert_eq!(regions, expected(case), "{}", case["id"]);
        assert_shared_vertices(&regions);
        for region in &regions {
            assert!(signed_area(&region.loops[0]) > 0.0, "{}", case["id"]);
            assert!(region.loops[1..].iter().all(|points| signed_area(points) < 0.0), "{}", case["id"]);
        }
    }
}

#[test]
fn ignore_insertion_order_without_equal_depths_and_segment_direction() {
    let mut scenes: Vec<Scene> = list(&fixture()["cases"]).iter().filter(|case| case["id"] != "coincident-paints" && case["id"] != "coplanar-tessellations").map(scene).collect();
    scenes.extend((0..4).map(|seed| random_scene(seed, 40, 32)));
    let mut random = Random(11);
    for mut scene in scenes {
        let reference = run(&scene);
        for _ in 0..3 {
            random.shuffle(&mut scene.opaque);
            random.shuffle(&mut scene.translucent);
            random.shuffle(&mut scene.boundaries);
            for line in scene.boundaries.iter_mut().step_by(2) {
                line.swap(0, 1);
            }
            assert_eq!(run(&scene), reference);
        }
    }
}

#[test]
fn partition_the_covered_viewport() {
    for seed in 0..60 {
        let regions = run(&random_scene(seed, 3 + seed as u32, 16 + seed as u32 % 3 * 500));
        let side = f64::from(16 + seed as u32 % 3 * 500) * 2.0;
        let total: f64 = regions.iter().flat_map(|region| &region.loops).map(|points| signed_area(points)).sum();
        assert!((total - side * side).abs() < 1e-6, "seed {seed}: {total}");
        assert_shared_vertices(&regions);
    }
}

#[test]
fn survive_arbitrary_boundaries_on_a_tiny_grid() {
    let mut random = Random(5);
    for _ in 0..400 {
        let mut point = || [random.below(9) as f64 / 1024.0, random.below(9) as f64 / 1024.0, 0.0];
        let boundaries = (0..12).map(|_| [point(), point()]).collect();
        let cover = [[[-8.0, -8.0, 0.0], [24.0, -8.0, 0.0], [-8.0, 24.0, 0.0]]].map(|points| (points, 1));
        let regions = run(&Scene { dimensions: (16, 16), opaque: cover.to_vec(), translucent: Vec::new(), boundaries, junctions: Vec::new() });
        let total: f64 = regions.iter().flat_map(|region| &region.loops).map(|points| signed_area(points)).sum();
        assert_eq!(total, 256.0);
    }
}

#[test]
fn round_to_an_arrangement_without_crossings_or_touched_vertices() {
    let mut random = Random(17);
    for round in 0..4000 {
        let size = 4 + round % 40;
        let mut point = || [random.below(size) as f64 / 1024.0, random.below(size) as f64 / 1024.0, 0.0];
        let boundaries: Vec<_> = (0..10).map(|_| [point(), point()]).collect();
        let mut regions = load(&Scene { dimensions: (2, 2), opaque: Vec::new(), translucent: Vec::new(), boundaries, junctions: Vec::new() });
        while regions.step() == RegionStep::Pending {}
        for &[u, v] in &regions.edges {
            let [a, b] = [u, v].map(|id| regions.vertices[id as usize]);
            let cross = |p: [i64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
            for &p in &regions.vertices {
                let inside = cross(p) == 0 && p != a && p != b && (p[0] - a[0]) * (p[0] - b[0]) <= 0 && (p[1] - a[1]) * (p[1] - b[1]) <= 0;
                assert!(!inside, "round {round}: vertex {p:?} on edge {a:?} {b:?}");
            }
            for &[w, x] in &regions.edges {
                let [c, d] = [w, x].map(|id| regions.vertices[id as usize]);
                assert!(super::crossing([a, b], [c, d]).is_none(), "round {round}: {a:?} {b:?} crosses {c:?} {d:?}");
            }
        }
    }
}

#[test]
fn retire_after_cancellation_at_any_step() {
    let scene = random_scene(3, 200, 400);
    for steps in [0, 1, 2, 5, 20] {
        let mut regions = load(&scene);
        for _ in 0..steps {
            let _ = regions.step();
        }
        while !regions.close_step() {}
        assert!(regions.is_empty());
    }
}

fn report(name: &str, scene: &Scene) {
    let started = Instant::now();
    let mut regions = load(scene);
    let loaded = started.elapsed();
    let mut steps = 0;
    let mut longest = std::time::Duration::ZERO;
    let output = loop {
        let begun = Instant::now();
        let step = regions.step();
        longest = longest.max(begun.elapsed());
        steps += 1;
        if let RegionStep::Finished(output) = step {
            break output;
        }
    };
    println!("{name}: {} surfaces, {} boundaries, {} regions, load {loaded:?}, total {:?}, {steps} steps, longest {longest:?}", scene.opaque.len(), scene.boundaries.len(), output.len(), started.elapsed());
}

#[test]
#[ignore = "timing report"]
fn report_timings() {
    let mut random = Random(9);
    let (columns, rows) = (250u32, 200u32);
    let at = |x: u32, y: u32| [f64::from(x) * 6.4 - 800.0 + f64::from((x * 7 + y * 3) % 5) * 0.3, f64::from(y) * 6.0 - 600.0 + f64::from((x * 3 + y * 11) % 7) * 0.2, 1.0];
    let mut opaque = Vec::new();
    let mut boundaries = Vec::new();
    for y in 0..rows {
        for x in 0..columns {
            let paint = 1 + (x / 5 + y / 5 * 3) % 7;
            opaque.push(([at(x, y), at(x + 1, y), at(x + 1, y + 1)], paint));
            opaque.push(([at(x, y), at(x + 1, y + 1), at(x, y + 1)], paint));
            if y % 5 == 0 {
                boundaries.push([at(x, y), at(x + 1, y)]);
            }
            if x % 5 == 0 {
                boundaries.push([at(x, y), at(x, y + 1)]);
            }
        }
    }
    report("mesh", &Scene { dimensions: (1600, 1200), opaque, translucent: Vec::new(), boundaries, junctions: Vec::new() });
    let mut near = |spread: u64| {
        let center = [random.coordinate(780), random.coordinate(580)];
        let depth = random.below(1000) as f64;
        std::array::from_fn::<[f64; 3], 3, _>(|_| [center[0] + random.below(spread) as f64 / 16.0, center[1] + random.below(spread) as f64 / 16.0, depth])
    };
    let opaque: Vec<(Triangle, u32)> = (0..100_000).map(|index| (near(256), index % 9)).collect();
    let boundaries = (0..20_000).map(|_| { let points = near(512); [points[0], points[1]] }).collect();
    report("scatter", &Scene { dimensions: (1600, 1200), opaque, translucent: Vec::new(), boundaries, junctions: Vec::new() });
}
