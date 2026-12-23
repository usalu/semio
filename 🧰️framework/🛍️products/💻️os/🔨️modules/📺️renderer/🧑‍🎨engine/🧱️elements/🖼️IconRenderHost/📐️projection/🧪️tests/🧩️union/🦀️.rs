//! 🧪️ The shared united cut faces for the native kernel.

use super::*;
use crate::section::{cut, Plane};
use serde_json::Value;

fn number(value: &Value) -> f64 {
    value.as_f64().expect("number")
}

fn point(value: &Value) -> Point {
    [number(&value[0]), number(&value[1]), number(&value[2])]
}

fn cuboid(low: Point, high: Point) -> Vec<[Point; 3]> {
    let corner = |index: usize| std::array::from_fn(|axis| if (index >> axis) & 1 == 1 { high[axis] } else { low[axis] });
    [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]].iter().flat_map(|&[a, b, c, d]| [[corner(a), corner(b), corner(c)], [corner(a), corner(c), corner(d)]]).collect()
}

fn sections(plane: Plane, boxes: &[[Point; 2]], bodies: &[u32]) -> (Frame, f64, Vec<Body>) {
    let triangles: Vec<_> = boxes.iter().flat_map(|&[low, high]| cuboid(low, high)).collect();
    let owners = (0..triangles.len()).map(|face| bodies[face / 12]).collect();
    let section = cut(plane, triangles, owners).expect("plane");
    (Frame::new(plane).expect("plane"), section.tolerance, section.bodies)
}

fn grouped(frame: &Frame, tolerance: f64, faces: &[(&Body, u32)]) -> Vec<Vec<usize>> {
    let mut touching = Touching::new(frame, tolerance, faces.iter().copied());
    loop {
        if let Some(groups) = touching.step() {
            return groups;
        }
    }
}

fn united(frame: Frame, tolerance: f64, faces: &[&Body]) -> (Vec<Area>, usize) {
    let mut union = SectionUnion::new(frame, tolerance, faces.iter().copied());
    for steps in 1.. {
        if let Some(areas) = union.step() {
            return (areas, steps);
        }
    }
    unreachable!()
}

fn flat(frame: &Frame, area: &Area) -> Vec<Vec<[f64; 2]>> {
    area.iter().map(|ring| ring.iter().map(|&point| [dot(point, frame.u) - dot(frame.origin, frame.u), dot(point, frame.v) - dot(frame.origin, frame.v)]).collect()).collect()
}

fn enclosed(ring: &[[f64; 2]]) -> f64 {
    (0..ring.len()).map(|at| {
        let (a, b) = (ring[at], ring[(at + 1) % ring.len()]);
        a[0] * b[1] - a[1] * b[0]
    }).sum::<f64>().abs() / 2.0
}

fn covered(area: &[Vec<[f64; 2]>]) -> f64 {
    enclosed(&area[0]) - area[1..].iter().map(|ring| enclosed(ring)).sum::<f64>()
}

fn contour(area: &[Vec<[f64; 2]>]) -> f64 {
    area.iter().flat_map(|ring| (0..ring.len()).map(|at| {
        let (a, b) = (ring[at], ring[(at + 1) % ring.len()]);
        (b[0] - a[0]).hypot(b[1] - a[1])
    })).sum()
}

#[test]
fn shared_unions_match() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🔪️section-cut/🔣️.json")).expect("section cut fixture");
    for example in fixture["unions"].as_array().expect("unions") {
        let name = example["name"].as_str().expect("name");
        let members = example["members"].as_array().expect("members");
        let looks: Vec<u32> = members.iter().map(|member| members.iter().position(|other| other["look"] == member["look"]).expect("look") as u32).collect();
        let boxes: Vec<[Point; 2]> = members.iter().map(|member| [point(&member["box"][0]), point(&member["box"][1])]).collect();
        let owners: Vec<u32> = members.iter().enumerate().map(|(index, member)| member["body"].as_u64().map_or(index as u32, |body| body as u32)).collect();
        let (frame, tolerance, bodies) = sections(Plane { origin: point(&example["origin"]), normal: point(&example["normal"]) }, &boxes, &owners);
        assert!(bodies.iter().all(|body| body.open.is_empty()), "{name}: open lines");
        let run = |faces: Vec<&Body>| {
            let keyed: Vec<_> = faces.iter().map(|&body| (body, looks[body.body as usize])).collect();
            let groups = grouped(&frame, tolerance, &keyed);
            let areas: Vec<Vec<Vec<[f64; 2]>>> = groups.iter().flat_map(|group| united(frame, tolerance, &group.iter().map(|&index| faces[index]).collect::<Vec<_>>()).0).map(|area| flat(&frame, &area)).collect();
            (groups.iter().map(|group| group.iter().map(|&index| faces[index].body).collect::<Vec<_>>()).collect::<Vec<_>>(), areas)
        };
        let (groups, mut areas) = run(bodies.iter().collect());
        assert_eq!(serde_json::json!(groups), example["groups"], "{name}");
        areas.sort_by(|a, b| covered(b).total_cmp(&covered(a)));
        let expected = example["areas"].as_array().expect("areas");
        assert_eq!(areas.len(), expected.len(), "{name}");
        let slack = 40.0 * tolerance;
        for (area, expected) in areas.iter().zip(expected) {
            assert_eq!(area.len() as f64, number(&expected[0]), "{name}: loops");
            assert!((covered(area) - number(&expected[1])).abs() < slack, "{name}: area {}", covered(area));
            assert!((contour(area) - number(&expected[2])).abs() < slack, "{name}: contour {}", contour(area));
        }
        let (_, mut again) = run(bodies.iter().rev().collect());
        again.sort_by(|a, b| covered(b).total_cmp(&covered(a)));
        assert!(areas.iter().zip(&again).all(|(a, b)| (covered(a) - covered(b)).abs() < slack) && areas.len() == again.len(), "{name}: order");
    }
}

#[test]
fn a_thousand_cut_walls_unite_in_short_steps() {
    let boxes: Vec<[Point; 2]> = (0..1000).map(|index| {
        let (x, y) = (f64::from(index % 40) * 0.9, f64::from(index / 40) * 0.9);
        [[x, y, -1.0], [x + 1.0, y + 1.0, 1.0]]
    }).collect();
    let (frame, tolerance, bodies) = sections(Plane { origin: [0.0; 3], normal: [0.0, 0.0, 1.0] }, &boxes, &(0..1000).collect::<Vec<_>>());
    assert_eq!(grouped(&frame, tolerance, &bodies.iter().map(|body| (body, 0)).collect::<Vec<_>>()).len(), 1);
    let (areas, steps) = united(frame, tolerance, &bodies.iter().collect::<Vec<_>>());
    assert_eq!(areas.iter().map(Vec::len).collect::<Vec<_>>(), [1]);
    assert!((covered(&flat(&frame, &areas[0])) - (39.0 * 0.9 + 1.0) * (24.0 * 0.9 + 1.0)).abs() < 1e-3);
    assert!(steps > 20, "{steps}");
}
