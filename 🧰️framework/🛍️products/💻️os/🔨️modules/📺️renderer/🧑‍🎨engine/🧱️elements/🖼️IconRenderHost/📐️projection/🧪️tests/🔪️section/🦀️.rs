//! 🧪️ The shared section cut fixture for the native kernel.

use super::*;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔪️section-cut/🔣️.json")).expect("section cut fixture")
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("number")
}

fn point(value: &Value) -> Point {
    [number(&value[0]), number(&value[1]), number(&value[2])]
}

const SIDES: [(&str, [usize; 4]); 6] = [("-z", [0, 2, 3, 1]), ("+z", [4, 5, 7, 6]), ("-y", [0, 1, 5, 4]), ("+y", [2, 6, 7, 3]), ("-x", [0, 4, 6, 2]), ("+x", [1, 3, 7, 5])];

fn cuboid(low: Point, high: Point, omit: &[&str]) -> Vec<[Point; 3]> {
    let corner = |index: usize| std::array::from_fn(|axis| if (index >> axis) & 1 == 1 { high[axis] } else { low[axis] });
    SIDES.iter().filter(|(name, _)| !omit.contains(name)).flat_map(|(_, [a, b, c, d])| [[corner(*a), corner(*b), corner(*c)], [corner(*a), corner(*c), corner(*d)]]).collect()
}

fn sphere(segments: usize, rings: usize, radius: f64) -> Vec<[Point; 3]> {
    let ring = |k: usize, j: usize| {
        let t = std::f64::consts::PI * k as f64 / rings as f64;
        let p = std::f64::consts::TAU * (j % segments) as f64 / segments as f64;
        if k == 0 {
            [0.0, 0.0, radius]
        } else if k == rings {
            [0.0, 0.0, -radius]
        } else {
            [radius * t.sin() * p.cos(), radius * t.sin() * p.sin(), radius * t.cos()]
        }
    };
    let mut triangles = Vec::new();
    for j in 0..segments {
        for k in 0..rings {
            if k > 0 {
                triangles.push([ring(k, j), ring(k + 1, j), ring(k, j + 1)]);
            }
            if k + 1 < rings {
                triangles.push([ring(k, j + 1), ring(k + 1, j), ring(k + 1, j + 1)]);
            }
        }
    }
    triangles
}

fn mesh(parts: &Value) -> (Vec<[Point; 3]>, Vec<u32>) {
    let (mut triangles, mut bodies) = (Vec::new(), Vec::new());
    for part in parts.as_array().expect("parts") {
        let mut list: Vec<[Point; 3]> = if let Some(rows) = part["triangles"].as_array() {
            rows.iter().map(|row| [point(&row[0]), point(&row[1]), point(&row[2])]).collect()
        } else if let Some(sizes) = part["sphere"].as_array() {
            sphere(number(&sizes[0]) as usize, number(&sizes[1]) as usize, number(&sizes[2]))
        } else {
            let omit: Vec<&str> = part["omit"].as_array().into_iter().flatten().map(|name| name.as_str().expect("side")).collect();
            cuboid(point(&part["box"][0]), point(&part["box"][1]), &omit)
        };
        if part["flip"].as_bool() == Some(true) {
            list.iter_mut().for_each(|triangle| triangle.swap(1, 2));
        }
        bodies.extend(std::iter::repeat_n(number(&part["body"]) as u32, list.len()));
        triangles.extend(list);
    }
    (triangles, bodies)
}

fn area(triangle: &[Point; 3]) -> f64 {
    length(cross(subtract(triangle[1], triangle[0]), subtract(triangle[2], triangle[0]))) / 2.0
}

fn close(found: f64, expected: f64, name: &str) {
    assert!((found - expected).abs() < 1e-4, "{name}: {found} != {expected}");
}

#[test]
fn shared_cases_match() {
    for example in fixture()["cases"].as_array().expect("cases") {
        let name = example["name"].as_str().expect("name");
        let (triangles, bodies) = mesh(&example["mesh"]);
        let plane = Plane { origin: point(&example["origin"]), normal: point(&example["normal"]) };
        let section = cut(plane, triangles.clone(), bodies.clone()).expect("plane");
        let expected = example["bodies"].as_array().expect("bodies");
        assert_eq!(section.bodies.len(), expected.len(), "{name}");
        for (body, expected) in section.bodies.iter().zip(expected) {
            assert_eq!((body.body as f64, body.loops.len() as f64), (number(&expected["body"]), number(&expected["loops"])), "{name}");
            close(body.triangles.iter().map(area).sum(), number(&expected["area"]), name);
            close(body.loops.iter().map(|ring| (0..ring.len()).map(|at| length(subtract(ring[at], ring[(at + 1) % ring.len()]))).sum::<f64>()).sum(), number(&expected["perimeter"]), name);
            close(body.lines.iter().map(|[a, b]| length(subtract(*a, *b))).sum(), number(&expected["lines"]), name);
        }
        if let Some(kept) = example["keptArea"].as_f64() {
            close(section.corners.iter().map(area).sum(), kept, name);
        }
        for ((&source, weights), corners) in section.sources.iter().zip(&section.weights).zip(&section.corners) {
            for (weight, corner) in weights.iter().zip(corners) {
                for axis in 0..3 {
                    let value: f64 = (0..3).map(|k| weight[k] * triangles[source][k][axis]).sum();
                    assert!((value - corner[axis]).abs() < 1e-6, "{name}: weights");
                }
            }
        }
        let mut order: Vec<usize> = (0..triangles.len()).collect();
        order.sort_by_key(|&face| (face * 7919) % 104_729);
        let again = cut(plane, order.iter().map(|&face| triangles[face]).collect(), order.iter().map(|&face| bodies[face]).collect()).expect("plane");
        for (a, b) in again.bodies.iter().zip(&section.bodies) {
            assert_eq!((&a.loops, &a.lines), (&b.loops, &b.lines), "{name}: order");
        }
    }
}

#[test]
fn shared_hatches_match() {
    for example in fixture()["hatches"].as_array().expect("hatches") {
        let name = example["name"].as_str().expect("name");
        let loops = example["loops"].as_array().expect("loops").iter().map(|ring| ring.as_array().expect("ring").iter().map(|p| [number(&p[0]), number(&p[1])]).collect()).collect();
        let bounds = std::array::from_fn(|index| number(&example["bounds"][index]));
        let segments = Hatching::new(loops, number(&example["spacing"]), number(&example["degrees"]), bounds).finish();
        assert_eq!(segments.len() as f64, number(&example["count"]), "{name}");
        close(segments.iter().map(|[a, b]| (a[0] - b[0]).hypot(a[1] - b[1])).sum(), number(&example["length"]), name);
    }
}

#[test]
fn shared_pieces_match() {
    for example in fixture()["pieces"].as_array().expect("pieces") {
        let name = example["name"].as_str().expect("name");
        let loops: Vec<Vec<Point2>> = example["loops"].as_array().expect("loops").iter().map(|ring| ring.as_array().expect("ring").iter().map(|p| [number(&p[0]), number(&p[1])]).collect()).collect();
        let found = pieces(&loops);
        let expected = example["pieces"].as_array().expect("expected");
        assert_eq!(found.len(), expected.len(), "{name}");
        for ((rings, width), piece) in found.into_iter().zip(expected) {
            assert_eq!(rings, piece["loops"].as_array().expect("rings").iter().map(|ring| number(ring) as usize).collect::<Vec<_>>(), "{name}");
            close(width, number(&piece["width"]), name);
        }
    }
}

#[test]
fn segments_and_planes() {
    let frame = Frame::new(Plane { origin: [0.0; 3], normal: [0.0, 0.0, 2.0] }).expect("plane");
    assert_eq!(frame.clip_segment(1e-6, [0.0, 0.0, -1.0], [0.0, 0.0, 1.0]), Some([[0.0, 0.0, -1.0], [0.0, 0.0, 0.0]]));
    assert_eq!(frame.clip_segment(1e-6, [0.0, 0.0, 1.0], [2.0, 0.0, -1.0]), Some([[1.0, 0.0, 0.0], [2.0, 0.0, -1.0]]));
    assert_eq!(frame.clip_segment(1e-6, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]), None);
    assert!(Frame::new(Plane { origin: [0.0; 3], normal: [0.0; 3] }).is_none());
    assert!(cut(Plane { origin: [0.0; 3], normal: [0.0, 0.0, 1.0] }, Vec::new(), Vec::new()).expect("empty").bodies.is_empty());
}

#[test]
#[ignore = "timing"]
fn benchmark() {
    let ball = sphere(320, 160, 1.0);
    let mut houses = Vec::new();
    let mut owners = Vec::new();
    for index in 0..8333u32 {
        let (x, y) = (f64::from(index % 91) * 1.5, f64::from(index / 91) * 1.5);
        houses.extend(cuboid([x, y, -1.0], [x + 1.0, y + 1.0, 1.0], &[]));
        owners.extend([index; 12]);
    }
    let count = ball.len();
    for (name, triangles, bodies) in [("sphere", ball, vec![0; count]), ("boxes", houses, owners)] {
        let total = triangles.len();
        let mut job = SectionCut::new(Plane { origin: [0.0, 0.0, 0.01], normal: [0.0, 0.0, 1.0] }, triangles, bodies).expect("plane");
        let start = std::time::Instant::now();
        let mut longest = std::time::Duration::ZERO;
        loop {
            let before = std::time::Instant::now();
            let done = job.step();
            longest = longest.max(before.elapsed());
            if done {
                break;
            }
        }
        println!("section {name}: {total} triangles, {:?}, longest step {longest:?}", start.elapsed());
    }
}

#[test]
fn extreme_normal_scales_match_shared_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../../../../🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/✂️section-cut/🧪️tests/normal-scale.json")).unwrap();
    let origin = point(&fixture["origin"]);
    let triangle = [point(&fixture["triangle"][0]), point(&fixture["triangle"][1]), point(&fixture["triangle"][2])];
    let segment = [point(&fixture["segment"][0]), point(&fixture["segment"][1])];
    let reference = Plane { origin, normal: point(&fixture["direction"]) };
    let expected = cut(reference, vec![triangle], vec![0]).unwrap();
    let clipped = Frame::new(reference).unwrap().clip_segment(1e-12, segment[0], segment[1]).unwrap();
    for value in fixture["normals"].as_array().unwrap() {
        let plane = Plane { origin, normal: point(value) };
        let actual = cut(plane, vec![triangle], vec![0]).unwrap();
        assert_eq!(actual.corners, expected.corners);
        assert_eq!(Frame::new(plane).unwrap().clip_segment(1e-12, segment[0], segment[1]).unwrap(), clipped);
    }
    for normal in [[0.0; 3], [f64::INFINITY, 0.0, 0.0], [f64::NAN, 1.0, 0.0]] {
        assert!(Frame::new(Plane { origin, normal }).is_none());
    }
}
