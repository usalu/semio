//! 🎯️ Every bundled example against its COMMITTED expected outcome — the problem's shape and the
//! solve's verdict, plus the live engine actually reaching that verdict for the declared seed.
//!
//! 🔁️ The solve IS run here (unlike `s.assembly`'s own outcome test, which could only check a
//! committed assignment): the engine crate's close ladder is production, so a `WfcJob` driven through
//! `BatchJobSession` retires cleanly instead of aborting the process on a leaked payload page.

use crate::host::inferences::solve;
use crate::schema::snapshot::Grid3dSnapshot;
use semio_framework_test_fixtures::fixture_text;

const OUTCOME_SCHEMA: &str = "s.wfc.grid3d.example-outcome/v1";

struct Committed {
    example: &'static str,
    json: &'static str,
    snapshot: fn() -> Grid3dSnapshot,
}

fn committed() -> Vec<Committed> {
    vec![
        Committed { example: crate::examples::blocks::ID, json: fixture_text!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🧱️blocks/🧪️tests/🧫️fixtures/🧩️example/🔣️.json"), snapshot: crate::examples::blocks::snapshot },
        Committed { example: crate::examples::pipes_3d::ID, json: fixture_text!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🪠️pipes-3d/🧪️tests/🧫️fixtures/🧩️example/🔣️.json"), snapshot: crate::examples::pipes_3d::snapshot },
    ]
}

fn expected(case: &Committed) -> semio_framework_value::DslValue {
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(case.json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("committed outcome is json"))
}

fn field<'a>(value: &'a semio_framework_value::DslValue, key: &str) -> &'a semio_framework_value::DslValue {
    value.get(key).unwrap_or_else(|| panic!("committed outcome declares '{key}'"))
}

#[test]
fn every_example_matches_its_committed_shape() {
    for case in committed() {
        let snapshot = (case.snapshot)();
        let expected = expected(&case);
        assert_eq!(field(&expected, "schema").as_str(), Some(OUTCOME_SCHEMA), "{}", case.example);
        assert_eq!(field(&expected, "example").as_str(), Some(case.example));
        assert_eq!(field(&expected, "seed").as_u64(), Some(snapshot.seed), "{} seed", case.example);
        assert_eq!(field(&expected, "width").as_u64(), Some(snapshot.width as u64), "{} width", case.example);
        assert_eq!(field(&expected, "height").as_u64(), Some(snapshot.height as u64), "{} height", case.example);
        assert_eq!(field(&expected, "depth").as_u64(), Some(snapshot.depth as u64), "{} depth", case.example);
        assert_eq!(field(&expected, "tiles").as_u64(), Some(snapshot.tiles.len() as u64), "{} tiles", case.example);
        assert_eq!(field(&expected, "rules").as_u64(), Some(snapshot.rules.len() as u64), "{} rules", case.example);
        assert_eq!(field(&expected, "pinned").as_u64(), Some(snapshot.pinned.len() as u64), "{} pinned", case.example);
        assert_eq!(field(&expected, "masked").as_u64(), Some(snapshot.masked.len() as u64), "{} masked", case.example);
    }
}

#[test]
fn every_example_solves_to_its_committed_verdict() {
    for case in committed() {
        let snapshot = (case.snapshot)();
        let expected = expected(&case);
        let solved = solve(&snapshot).expect("the solve answers");
        assert_eq!(solved.satisfiable, field(&expected, "satisfiable").as_bool() == Some(true), "{} satisfiability", case.example);
        if solved.satisfiable {
            let commit = solved;
            let cells = (snapshot.width as usize) * (snapshot.height as usize) * (snapshot.depth as usize) - snapshot.masked.len();
            assert_eq!(commit.assignments.len(), cells, "{} assigns exactly its unmasked cells", case.example);
            assert_eq!(field(&expected, "assigned").as_u64(), Some(commit.assignments.len() as u64), "{} assigned", case.example);
        }
    }
}

fn pair_is_admitted(snapshot: &Grid3dSnapshot, direction: crate::schema::snapshot::Grid3dDirection, a: &str, b: &str) -> bool {
    use crate::schema::snapshot::Grid3dDirection::*;
    let inverse = match direction { Left => Right, Right => Left, Front => Back, Back => Front, Bottom => Top, Top => Bottom };
    let applies = |rule: &&crate::schema::snapshot::Grid3dRule| {
        (rule.direction == direction && rule.tile_a_id == a && rule.tile_b_id == b)
            || (rule.direction == inverse && rule.tile_a_id == b && rule.tile_b_id == a)
    };
    snapshot.rules.iter().filter(applies).any(|rule| rule.allowed)
        && !snapshot.rules.iter().filter(applies).any(|rule| !rule.allowed)
}

fn neighbour(value: u32, delta: i64, size: u32, periodic: bool) -> Option<u32> {
    let next = i64::from(value) + delta;
    if (0..i64::from(size)).contains(&next) {
        Some(next as u32)
    } else if periodic && size > 0 {
        Some(next.rem_euclid(i64::from(size)) as u32)
    } else {
        None
    }
}

#[test]
fn directional_rules_are_closed_inverse_and_deny_precedes_allow() {
    use crate::schema::snapshot::{Grid3dDirection::*, Grid3dRule};
    let mut snapshot = crate::examples::blocks::snapshot();
    snapshot.rules = vec![Grid3dRule { id: "allow".into(), tile_a_id: "a".into(), tile_b_id: "b".into(), direction: Right, allowed: true }];
    assert!(pair_is_admitted(&snapshot, Right, "a", "b"));
    assert!(pair_is_admitted(&snapshot, Left, "b", "a"));
    assert!(!pair_is_admitted(&snapshot, Left, "a", "b"));
    assert!(!pair_is_admitted(&snapshot, Top, "a", "b"));
    snapshot.rules.push(Grid3dRule { id: "deny".into(), tile_a_id: "b".into(), tile_b_id: "a".into(), direction: Left, allowed: false });
    assert!(!pair_is_admitted(&snapshot, Right, "a", "b"));
    assert!(!pair_is_admitted(&snapshot, Left, "b", "a"));
    snapshot.rules.reverse();
    assert!(!pair_is_admitted(&snapshot, Right, "a", "b"));
    assert_eq!(neighbour(0, -1, 3, true), Some(2));
    assert_eq!(neighbour(2, 1, 3, true), Some(0));
    assert_eq!(neighbour(0, -1, 3, false), None);
}

#[test]
fn every_committed_assignment_respects_the_pins_the_mask_and_the_rules() {
    for case in committed() {
        let snapshot = (case.snapshot)();
        let commit = solve(&snapshot).expect("the solve answers");
        assert!(commit.satisfiable, "{}: the bundled example must solve", case.example);
        for row in &commit.assignments {
            assert!(!snapshot.masked.iter().any(|cell| (cell.x, cell.y, cell.z) == (row.x, row.y, row.z)), "{}: a masked cell was assigned", case.example);
            assert!(snapshot.tiles.iter().any(|candidate| candidate.id == row.tile_id), "{}: cell {}:{}:{} got an undeclared tile", case.example, row.x, row.y, row.z);
        }
        for pin in &snapshot.pinned {
            let assigned = commit.assignments.iter().find(|row| (row.x, row.y, row.z) == (pin.x, pin.y, pin.z)).map(|row| row.tile_id.as_str());
            assert_eq!(assigned, Some(pin.tile_id.as_str()), "{}: pin {}:{}:{} was overwritten", case.example, pin.x, pin.y, pin.z);
        }
        use crate::schema::snapshot::Grid3dDirection::*;
        let assigned: std::collections::BTreeMap<_, _> = commit.assignments.iter().map(|row| ((row.x, row.y, row.z), row.tile_id.as_str())).collect();
        assert_eq!(assigned.len(), commit.assignments.len(), "{}: duplicate assigned coordinates", case.example);
        let cells = snapshot.width as usize * snapshot.height as usize * snapshot.depth as usize - snapshot.masked.len();
        assert_eq!(assigned.len(), cells, "{}: assignment must cover exactly the open cells", case.example);
        let directions = [(1, 0, 0, Right), (-1, 0, 0, Left), (0, 1, 0, Top), (0, -1, 0, Bottom), (0, 0, 1, Back), (0, 0, -1, Front)];
        let mut edges = 0usize;
        for z in 0..snapshot.depth {
            for y in 0..snapshot.height {
                for x in 0..snapshot.width {
                    if snapshot.masked.iter().any(|cell| (cell.x, cell.y, cell.z) == (x, y, z)) {
                        continue;
                    }
                    let a = assigned.get(&(x, y, z)).unwrap_or_else(|| panic!("{}: missing cell {x}:{y}:{z}", case.example));
                    for &(dx, dy, dz, direction) in &directions {
                        let (Some(nx), Some(ny), Some(nz)) = (neighbour(x, dx, snapshot.width, snapshot.periodic_x), neighbour(y, dy, snapshot.height, snapshot.periodic_y), neighbour(z, dz, snapshot.depth, snapshot.periodic_z)) else { continue };
                        if snapshot.masked.iter().any(|cell| (cell.x, cell.y, cell.z) == (nx, ny, nz)) {
                            continue;
                        }
                        let b = assigned.get(&(nx, ny, nz)).unwrap_or_else(|| panic!("{}: missing neighbour {nx}:{ny}:{nz}", case.example));
                        edges += 1;
                        assert!(pair_is_admitted(&snapshot, direction, a, b), "{}: forbidden {direction:?} pair {a}/{b} at {x}:{y}:{z} -> {nx}:{ny}:{nz}", case.example);
                    }
                }
            }
        }
        let expected_edges = if case.example == crate::examples::blocks::ID { 202 } else { 126 };
        assert_eq!(edges, expected_edges, "{}: all open directed faces must be checked", case.example);
    }
}

#[test]
fn the_bundled_roster_is_exactly_the_committed_set() {
    let ids: Vec<String> = crate::examples::sources().iter().map(|source| source.id().to_string()).collect();
    assert_eq!(ids, vec![crate::examples::blocks::ID.to_string(), crate::examples::pipes_3d::ID.to_string()]);
}
