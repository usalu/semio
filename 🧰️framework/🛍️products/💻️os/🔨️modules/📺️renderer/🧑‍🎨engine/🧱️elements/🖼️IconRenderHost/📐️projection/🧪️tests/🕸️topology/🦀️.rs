//! 🧪️ Shared mesh topology fixtures.

use std::collections::BTreeMap;

use super::{MeshTopology, MeshTopologyBuilder, Silhouettes, View};

type Point = [f32; 3];

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🕸️topology/🔣️.json")).expect("mesh topology fixture")
}

fn point(value: &serde_json::Value) -> Point {
    std::array::from_fn(|axis| value[axis].as_f64().expect("fixture coordinate") as f32)
}

fn key(mut segment: [Point; 2]) -> [[u32; 3]; 2] {
    segment.sort_by(|a, b| a.partial_cmp(b).expect("finite fixture point"));
    segment.map(|point| point.map(f32::to_bits))
}

fn sorted(segments: impl Iterator<Item = [Point; 2]>) -> Vec<[[u32; 3]; 2]> {
    let mut keys: Vec<_> = segments.map(key).collect();
    keys.sort_unstable();
    keys
}

fn build(triangles: &[[Point; 3]], normals: bool, budget: usize) -> MeshTopology {
    let mut builder = MeshTopologyBuilder::with_capacity(triangles.len());
    for triangle in triangles {
        builder.add(*triangle, normals.then_some(*triangle));
    }
    loop {
        if let Some(topology) = builder.step(budget) {
            return topology;
        }
    }
}

fn facing(topology: &MeshTopology, view: [f64; 3]) -> Vec<f64> {
    (0..topology.faces()).map(|face| topology.normal(face).iter().zip(view).map(|(a, b)| a * b).sum()).collect()
}

#[test]
fn fixture_meshes_give_creases_boundaries_and_silhouettes_in_any_order() {
    for case in fixture()["cases"].as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        let mut triangles: Vec<[Point; 3]> = case["triangles"].as_array().unwrap().iter().map(|triangle| std::array::from_fn(|corner| point(&triangle[corner]))).collect();
        for budget in [1, 7, 4096] {
            let topology = build(&triangles, false, budget);
            if let Some(edges) = case["edges"].as_u64() {
                assert_eq!(topology.edges() as u64, edges, "{id}");
            }
            let view = std::array::from_fn(|axis| case["view"][axis].as_f64().unwrap());
            let facing = facing(&topology, view);
            let expected = |name: &str| sorted(case[name].as_array().unwrap().iter().map(|edge| [point(&edge[0]), point(&edge[1])]));
            assert_eq!(sorted(topology.creases(case["creaseAngle"].as_f64().unwrap()).map(|edge| topology.points(edge))), expected("creases"), "{id} creases");
            assert_eq!(sorted(topology.boundaries().map(|edge| topology.points(edge))), expected("boundaries"), "{id} boundaries");
            assert_eq!(sorted(topology.silhouettes(Silhouettes::Edges { facing: &facing })), expected("silhouettes"), "{id} silhouettes");
            triangles.reverse();
        }
    }
}

fn sphere(latitudes: usize, longitudes: usize) -> Vec<[Point; 3]> {
    let vertex = |i: usize, j: usize| -> Point {
        if i == 0 || i == latitudes {
            return [0.0, if i == 0 { 1.0 } else { -1.0 }, 0.0];
        }
        let polar = std::f64::consts::PI * i as f64 / latitudes as f64;
        let around = std::f64::consts::TAU * (j % longitudes) as f64 / longitudes as f64;
        [(polar.sin() * around.cos()) as f32, polar.cos() as f32, (polar.sin() * around.sin()) as f32]
    };
    let mut triangles = Vec::new();
    for i in 0..latitudes {
        for j in 0..longitudes {
            let [a, b, c, d] = [vertex(i, j), vertex(i, j + 1), vertex(i + 1, j), vertex(i + 1, j + 1)];
            if i > 0 {
                triangles.push([a, b, d]);
            }
            if i + 1 < latitudes {
                triangles.push([a, d, c]);
            }
        }
    }
    triangles
}

#[test]
fn interpolated_sphere_silhouettes_are_closed_chains_without_branches() {
    let fixture = fixture();
    let case = &fixture["sphere"];
    let triangles = sphere(case["latitudes"].as_u64().unwrap() as usize, case["longitudes"].as_u64().unwrap() as usize);
    let topology = build(&triangles, true, 64);
    assert_eq!(topology.boundaries().count(), 0);
    let direction: [f64; 3] = std::array::from_fn(|axis| case["view"][axis].as_f64().unwrap());
    let eye: [f64; 3] = std::array::from_fn(|axis| case["eye"][axis].as_f64().unwrap());
    for view in [View::Direction(direction), View::Eye(eye)] {
        let facing = facing(&topology, direction);
        let segments: Vec<_> = topology.silhouettes(Silhouettes::Interpolated { facing: &facing, view }).collect();
        assert!(segments.len() > 16, "{view:?}");
        let mut degree = BTreeMap::<[u32; 3], usize>::new();
        for segment in &segments {
            for end in segment {
                *degree.entry(end.map(f32::to_bits)).or_default() += 1;
                let towards: [f64; 3] = match view {
                    View::Direction(direction) => direction,
                    View::Eye(eye) => std::array::from_fn(|axis| eye[axis] - f64::from(end[axis])),
                };
                let length = towards.iter().map(|part| part * part).sum::<f64>().sqrt();
                let cosine: f64 = end.iter().zip(towards).map(|(a, b)| f64::from(*a) * b / length).sum();
                assert!(cosine.abs() < 0.03, "{view:?} {cosine}");
            }
        }
        assert!(degree.values().all(|count| *count == 2), "{view:?} {degree:?}");
    }
}

#[test]
fn edge_silhouettes_of_a_closed_mesh_form_cycles() {
    let triangles = sphere(16, 24);
    let topology = build(&triangles, false, 64);
    let facing = facing(&topology, [0.3, 0.5, 1.0]);
    let mut degree = BTreeMap::<[u32; 3], usize>::new();
    for segment in topology.silhouettes(Silhouettes::Edges { facing: &facing }) {
        for end in segment {
            *degree.entry(end.map(f32::to_bits)).or_default() += 1;
        }
    }
    assert!(!degree.is_empty() && degree.values().all(|count| count % 2 == 0));
}

#[test]
fn triangle_input_preserves_faces_and_rejects_open_or_reversed_meshes() {
    use super::{TriangleInput, TriangleInputStep};
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🕸️topology/🔺️triangle-input.json")).unwrap();
    let triangles: Vec<[Point; 3]> = law["triangles"].as_array().unwrap().iter().map(|row| std::array::from_fn(|i| point(&row[i]))).collect();
    let closed = build(&triangles, false, 1);
    let mut cursor = TriangleInput::new(&closed);
    let input = loop { match cursor.step() { TriangleInputStep::Working => {}, TriangleInputStep::Done(input) => break input, _ => panic!("closed source refused") } };
    assert_eq!(input.vertices.len() as u64, law["vertices"].as_u64().unwrap());
    for (face, expected) in triangles.iter().enumerate() {
        assert_eq!(input.faces[face].iter().map(|&id| input.vertices[id as usize]).collect::<Vec<_>>(), expected.to_vec());
        assert_eq!(input.source_faces[face] as u64, law["sourceFaces"][face].as_u64().unwrap());
    }
    let open = build(&triangles[..3], false, 1);
    let mut cursor = TriangleInput::new(&open);
    assert!(loop { match cursor.step() { TriangleInputStep::Working => {}, TriangleInputStep::Invalid => break true, _ => break false } });
    let mut reversed = triangles.clone();
    reversed[0].swap(1,2);
    let inconsistent = build(&reversed, false, 1);
    let mut cursor = TriangleInput::new(&inconsistent);
    assert!(loop { match cursor.step() { TriangleInputStep::Working => {}, TriangleInputStep::Invalid => break true, _ => break false } });
    let mut degenerate = triangles.clone();
    degenerate.push([triangles[0][0]; 3]);
    let bad = build(&degenerate, false, 1);
    let mut cursor = TriangleInput::new(&bad);
    assert!(loop { match cursor.step() { TriangleInputStep::Working => {}, TriangleInputStep::Invalid => break true, _ => break false } });
    let mut cursor = TriangleInput::new(&closed);
    let mut last = cursor.progress().0;
    loop {
        let step = cursor.step();
        let (done, total) = cursor.progress();
        assert!(done >= last && done <= total);
        last = done;
        if matches!(&step, TriangleInputStep::Done(_)) { assert_eq!(done, total); break; }
        assert!(matches!(step, TriangleInputStep::Working));
    }
    let mut cursor = TriangleInput::new(&closed);
    cursor.cancel();
    assert!(matches!(cursor.step(), TriangleInputStep::Cancelled));
    let mut owned = TriangleInput::new(build(&triangles, false, 1));
    for _ in 0..10 { assert!(matches!(owned.step(), TriangleInputStep::Working)); }
    let mut turns = 0;
    while !owned.close_step() { turns += 1; assert!(turns < 100); }
    assert!(matches!(owned.step(), TriangleInputStep::Cancelled));
}

#[test]
fn builder_cancellation_retires_incremental_state_at_each_phase() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🕸️topology/🔺️triangle-input.json")).unwrap();
    let case = &law["cancellation"];
    let mut triangles = sphere(case["latitudes"].as_u64().unwrap() as usize, case["longitudes"].as_u64().unwrap() as usize);
    triangles.remove(0);
    for phase in 0..3 {
        let mut builder = MeshTopologyBuilder::with_capacity(triangles.len());
        for triangle in &triangles { builder.add(*triangle, None); }
        if phase > 0 {
            for _ in 0..case["preparationStepLimit"].as_u64().unwrap() {
                assert!(builder.step(1).is_none(), "finished before cancellation phase");
                if phase == 1 && builder.filled > 0 { break; }
                if phase == 2 && !builder.grid.cells.is_empty() { break; }
            }
            assert!(if phase == 1 { builder.filled > 0 } else { !builder.grid.cells.is_empty() });
        }
        let mut turns = 0;
        while !builder.close_step() { turns += 1; assert!(turns < case["closeStepLimit"].as_u64().unwrap()); }
        assert!(builder.step(1).is_none());
        assert!(builder.welded.is_empty() && builder.lookup.is_empty() && builder.grid.cells.is_empty() && builder.grid.levels.is_empty());
    }
}

#[cfg(feature = "solid-source")]
#[test]
fn funded_triangle_source_accounts_copies_and_refuses_short_grants() {
    use super::{FundedTriangleInput, FundedTriangleStep};
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🕸️topology/🔺️triangle-input.json")).unwrap();
    let triangles: Vec<[Point; 3]> = law["triangles"].as_array().unwrap().iter().map(|row| std::array::from_fn(|i| point(&row[i]))).collect();
    let mut source = FundedTriangleInput::new(build(&triangles, false, 1));
    let stock = RetainedCloneGrant { maximum_items: 10_000, maximum_copy_bytes: 1<<20, maximum_capacity_bytes: 1<<20, maximum_release_bytes: 1<<20, maximum_depth: 64 };
    let mut wallet = AuthoringWallet::new(stock, 1<<24);
    let mut denied = false;
    let mut denied_copy = false;
    let output = (0..1000).find_map(|_| {
        let d = source.demand().unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
        if !denied && d.capacity_bytes > 0 {
            let short = RetainedCloneGrant { maximum_capacity_bytes: d.capacity_bytes - 1, ..grant };
            let before = source.progress();
            assert!(matches!(wallet.run(short, 32, |effect| source.step(effect)).unwrap().unwrap().output.unwrap(), FundedTriangleStep::Working));
            assert_eq!(source.progress(), before);
            wallet.post(source.take_progress()).unwrap();
            denied = true;
        }
        if !denied_copy && d.copy_bytes > 0 {
            let short = RetainedCloneGrant { maximum_copy_bytes: d.copy_bytes - 1, ..grant };
            let before = source.progress();
            assert!(matches!(wallet.run(short, 32, |effect| source.step(effect)).unwrap().unwrap().output.unwrap(), FundedTriangleStep::Working));
            assert_eq!(source.progress(), before);
            wallet.post(source.take_progress()).unwrap();
            denied_copy = true;
        }
        let turn = wallet.run(grant, 32, |effect| source.step(effect)).unwrap().unwrap().output.unwrap();
        let receipt = source.take_progress();
        assert!(receipt.fits(grant));
        wallet.post(receipt).unwrap();
        match turn { FundedTriangleStep::Working => None, FundedTriangleStep::Done(input) => Some(input) }
    }).expect("funded source settles");
    assert!(denied && denied_copy);
    assert_eq!(output.source_faces, vec![0,1,2,3]);
    for (face, expected) in triangles.iter().enumerate() {
        assert_eq!(output.faces[face].iter().map(|&id| output.vertices[id as usize]).collect::<Vec<_>>(), expected.to_vec());
    }
    let (mut topology, mut unpublished, mut ring) = source.into_parts();
    while !topology.close_step() {}
    while !unpublished.close_step() {}
    ring.clear();
    let mut open = FundedTriangleInput::new(build(&triangles[..3], false, 1));
    let mut rejected = false;
    for _ in 0..100 {
        let d = open.demand().unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
        let turn = wallet.run(grant, 32, |effect| open.step(effect)).unwrap().unwrap().output;
        wallet.post(open.take_progress()).unwrap();
        match turn { Err(_) => { rejected = true; break; }, Ok(FundedTriangleStep::Working) => {}, Ok(FundedTriangleStep::Done(_)) => panic!("open source published") }
    }
    assert!(rejected);
    let (mut topology, mut unpublished, _) = open.into_parts();
    while !topology.close_step() {}
    while !unpublished.close_step() {}
    let mut cancelled = FundedTriangleInput::new(build(&triangles, false, 1));
    loop {
        let d = cancelled.demand().unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth };
        assert!(matches!(wallet.run(grant, 32, |effect| cancelled.step(effect)).unwrap().unwrap().output.unwrap(), FundedTriangleStep::Working));
        wallet.post(cancelled.take_progress()).unwrap();
        if cancelled.progress().0 == 5 { break; }
    }
    cancelled.cancel();
    let grant = RetainedCloneGrant { maximum_items: 1, ..wallet.remaining() };
    assert!(wallet.run(grant, 32, |effect| cancelled.step(effect)).unwrap().unwrap().output.is_err());
    let (mut topology, mut unpublished, ring) = cancelled.into_parts();
    assert_eq!(ring.capacity(), 3);
    while !topology.close_step() {}
    while !unpublished.close_step() {}
}

#[cfg(feature = "solid-source")]
#[test]
fn funded_solid_builder_admits_tables_and_rejects_open_input() {
    use super::{FundedSolidStep, FundedSolidTopology};
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🕸️topology/🔺️triangle-input.json")).unwrap();
    let triangles: Vec<[Point; 3]> = law["triangles"].as_array().unwrap().iter().map(|row| std::array::from_fn(|i| point(&row[i]))).collect();
    fn retirable<T: semio_framework_value::RetireOwned>() {}
    retirable::<FundedSolidTopology>();
    let stock = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1<<24, maximum_capacity_bytes: 1<<24, maximum_release_bytes: 1<<24, maximum_depth: 128 };
    for (count, closed) in [(triangles.len(), true), (triangles.len()-1, false)] {
        let mut builder = FundedSolidTopology::new(count).unwrap();
        let mut wallet = AuthoringWallet::new(stock, 1<<28);
        let mut cursor = 0;
        let mut short_capacity = false;
        let mut short_index = false;
        let mut short_copy = false;
        let mut result = None;
        for _ in 0..10_000 {
            let demand = if builder.needs_triangle() { FundedSolidTopology::offer_demand() } else { builder.demand(256).unwrap() };
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            if !builder.needs_triangle() && !short_capacity && demand.capacity_bytes > 0 {
                let before = builder.progress();
                let short = RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes-1, ..grant };
                let turn = wallet.run(short, 32, |effect| builder.step(effect)).unwrap().unwrap().output.unwrap();
                assert!(matches!(turn, FundedSolidStep::Working));
                assert_eq!(builder.progress(), before);
                wallet.post(builder.take_progress()).unwrap();
                short_capacity = true;
            }
            if !short_index && matches!(builder.progress().0, 4 | 8) && demand.capacity_bytes > 0 {
                let before = builder.progress();
                let short = RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes-1, ..grant };
                let turn = wallet.run(short, 32, |effect| builder.step(effect)).unwrap().unwrap().output.unwrap();
                assert!(matches!(turn, FundedSolidStep::Working));
                assert_eq!(builder.progress(), before);
                wallet.post(builder.take_progress()).unwrap();
                short_index = true;
            }
            if builder.needs_triangle() {
                if !short_copy {
                    let short = RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes-1, ..grant };
                    assert!(!wallet.run(short, 32, |effect| builder.offer(triangles[cursor], effect)).unwrap().unwrap().output.unwrap());
                    wallet.post(builder.take_progress()).unwrap();
                    short_copy = true;
                }
                assert!(wallet.run(grant, 32, |effect| builder.offer(triangles[cursor], effect)).unwrap().unwrap().output.unwrap());
                cursor += 1;
                wallet.post(builder.take_progress()).unwrap();
            } else {
                let turn = wallet.run(grant, 32, |effect| builder.step(effect)).unwrap().unwrap().output;
                let receipt = builder.take_progress();
                assert!(receipt.fits(grant));
                wallet.post(receipt).unwrap();
                match turn { Ok(FundedSolidStep::Working) => {}, Ok(FundedSolidStep::Done(input)) => { result = Some(input); break; }, Err(error) => { assert!(error.to_string().contains("not closed")); break; } }
            }
        }
        assert!(short_capacity && short_index && short_copy);
        assert_eq!(result.is_some(), closed);
        if let Some(output) = result {
            assert_eq!(output.source_faces, vec![0,1,2,3]);
            for (face, expected) in triangles.iter().enumerate() {
                assert_eq!(output.faces[face].iter().map(|&id| output.vertices[id as usize]).collect::<Vec<_>>(), expected.to_vec());
            }
        }
    }
    let mut builder = FundedSolidTopology::new(triangles.len()).unwrap();
    let mut wallet = AuthoringWallet::new(stock, 1<<28);
    for _ in 0..1000 {
        let demand = if builder.needs_triangle() { FundedSolidTopology::offer_demand() } else { builder.demand(256).unwrap() };
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
        if builder.needs_triangle() {
            assert!(wallet.run(grant, 32, |effect| builder.offer(triangles[0], effect)).unwrap().unwrap().output.unwrap());
        } else {
            assert!(matches!(wallet.run(grant, 32, |effect| builder.step(effect)).unwrap().unwrap().output.unwrap(), FundedSolidStep::Working));
        }
        wallet.post(builder.take_progress()).unwrap();
        if builder.progress().0 == 8 { break; }
    }
    assert_eq!(builder.progress().0, 8);
    builder.cancel();
    let grant = RetainedCloneGrant { maximum_items: 1, ..wallet.remaining() };
    assert!(wallet.run(grant, 32, |effect| builder.step(effect)).unwrap().unwrap().output.is_err());

}
