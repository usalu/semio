//! 🧪️ Linear nesting contract and boundary cases.
use super::*;
use serde_json::Value;

fn point(value: &Value) -> Point { Point { x: value["x"].as_f64().unwrap(), y: value["y"].as_f64().unwrap() } }
fn problem(value: &Value) -> Problem {
    Problem {
        curve: value["curve"].as_array().unwrap().iter().map(point).collect(),
        elements: value["elements"].as_array().unwrap().iter().map(|e| Element { instance: InstanceId::new(e["part"].as_u64().unwrap() as u32, e["copy"].as_u64().unwrap() as u32), start: point(&e["start"]), end: point(&e["end"]) }).collect(),
        gap: value["gap"].as_f64().unwrap(),
    }
}

#[test]
fn shared_fixture_places_elements_and_reports_remainder() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let mut nester = Nester::new(problem(&fixture["problem"])).unwrap();
    for expected in fixture["expected"].as_array().unwrap() {
        if expected["part"] == 3 { assert_eq!(nester.advance(), Step::Unplaced(InstanceId::new(2, 0))); }
        let Step::Placed(actual) = nester.advance() else { panic!("expected placement") };
        assert_eq!(actual.instance, InstanceId::new(expected["part"].as_u64().unwrap() as u32, expected["copy"].as_u64().unwrap() as u32));
        assert!((actual.distance - expected["distance"].as_f64().unwrap()).abs() < 1e-10);
        assert!((actual.center.x - expected["center"]["x"].as_f64().unwrap()).abs() < 1e-10);
        assert!((actual.center.y - expected["center"]["y"].as_f64().unwrap()).abs() < 1e-10);
        assert!((actual.angle - expected["angle"].as_f64().unwrap()).abs() < 1e-10);
    }
    assert_eq!(nester.advance(), Step::Done);
}

#[test]
fn rejects_invalid_geometry_and_duplicate_instances() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let mut p = problem(&fixture["problem"]);
    p.curve[1] = p.curve[0];
    assert!(matches!(Nester::new(p), Err(Refusal::Curve)));
    let mut p = problem(&fixture["problem"]);
    p.elements[1].instance = p.elements[0].instance;
    assert!(matches!(Nester::new(p), Err(Refusal::Duplicate)));
}

#[test]
fn oversized_element_does_not_consume_curve_or_gap() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let mut p = problem(&fixture["problem"]);
    p.elements[0].end.x = 20.0;
    let mut n = Nester::new(p).unwrap();
    assert!(matches!(n.advance(), Step::Unplaced(_)));
    let Step::Placed(placement) = n.advance() else { panic!("expected placement") };
    assert_eq!(placement.distance, 1.0);
}

#[test]
fn rigid_pose_maps_source_endpoints_onto_a_single_target_run() {
    let mut n = Nester::new(Problem {
        curve: vec![Point { x: 4.0, y: 1.0 }, Point { x: 4.0, y: 5.0 }],
        elements: vec![Element { instance: InstanceId::new(0, 0), start: Point { x: 2.0, y: 3.0 }, end: Point { x: 4.0, y: 3.0 } }], gap: 0.0,
    }).unwrap();
    let Step::Placed(p) = n.advance() else { panic!("expected placement") };
    let transform = |point: Point| { let (s, c) = p.angle.sin_cos(); Point { x: c * point.x - s * point.y + p.translation.x, y: s * point.x + c * point.y + p.translation.y } };
    let start = transform(Point { x: 2.0, y: 3.0 });
    let end = transform(Point { x: 4.0, y: 3.0 });
    assert!((start.x - 4.0).abs() < 1e-10 && (start.y - 1.0).abs() < 1e-10);
    assert!((end.x - 4.0).abs() < 1e-10 && (end.y - 3.0).abs() < 1e-10);
}

#[test]
fn pinned_intervals_reserve_space_and_reject_conflicts() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let contract: Value = serde_json::from_str(include_str!("🧫️fixtures/📌️pins.json")).unwrap();
    let mut p = problem(&fixture["problem"]);
    p.curve = vec![Point { x: 0.0, y: 0.0 }, Point { x: contract["curve"][1][0].as_f64().unwrap(), y: 0.0 }];
    p.elements.truncate(2);
    p.gap = 1.0;
    let pin = Pin { instance: p.elements[1].instance, distance: contract["pinned"]["distance"].as_f64().unwrap() };
    let mut n = Nester::with_pins(p.clone(), vec![pin]).unwrap();
    let Step::Placed(first) = n.advance() else { panic!("expected placement") };
    assert_eq!(first.distance, contract["expectedDistances"][0].as_f64().unwrap());
    let Step::Placed(held) = n.advance() else { panic!("expected pin") };
    assert_eq!(held.distance, contract["expectedDistances"][1].as_f64().unwrap());
    assert!(matches!(Nester::with_pins(p.clone(), vec![Pin { instance: p.elements[0].instance, distance: contract["conflictingDistance"].as_f64().unwrap() }, pin]), Err(Refusal::Pin)));
    assert!(matches!(Nester::with_pins(p, vec![Pin { distance: contract["invalidDistance"].as_f64().unwrap(), ..pin }]), Err(Refusal::Pin)));
}

#[test]
fn prepared_curve_projects_fixture_and_enforces_run_boundaries() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🧭️pose.json")).unwrap();
    let curve: Vec<Point> = fixture["curve"].as_array().unwrap().iter().map(point).collect();
    let prepared = PreparedCurve::new(curve.clone()).unwrap();
    let value = &fixture["element"];
    let element = Element { instance: InstanceId::new(0, 0), start: point(&value["start"]), end: point(&value["end"]) };
    for case in fixture["cases"].as_array().unwrap() {
        let actual = prepared.placement(element, case["distance"].as_f64().unwrap()).unwrap();
        let mut nester = Nester::with_pins(Problem { curve: curve.clone(), elements: vec![element], gap: 0.0 }, vec![Pin { instance: element.instance, distance: actual.distance }]).unwrap();
        assert_eq!(nester.advance(), Step::Placed(actual));
        for (a, b) in [(actual.center.x, case["center"]["x"].as_f64().unwrap()), (actual.center.y, case["center"]["y"].as_f64().unwrap()), (actual.angle, case["angle"].as_f64().unwrap()), (actual.translation.x, case["translation"]["x"].as_f64().unwrap()), (actual.translation.y, case["translation"]["y"].as_f64().unwrap())] { assert!((a - b).abs() < 1e-10); }
    }
    for distance in fixture["invalidDistances"].as_array().unwrap() { assert_eq!(prepared.placement(element, distance.as_f64().unwrap()), Err(Refusal::Pin)); }
    assert_eq!(prepared.placement(element, f64::NAN), Err(Refusal::Pin));
    assert_eq!(prepared.placement(Element { end: element.start, ..element }, 2.0), Err(Refusal::Element));
}

#[test]
fn warm_fill_keeps_accepted_poses_and_places_remaining_elements() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("warm-fill.json")).unwrap();
    let distances = |key: &str| serde_json::from_value::<Vec<f64>>(fixture[key].clone()).unwrap();
    let make = |length| Problem {
        curve: vec![Point { x: 0.0, y: 0.0 }, Point { x: length, y: 0.0 }],
        elements: fixture["sizes"].as_array().unwrap().iter().enumerate().map(|(copy, size)| Element {
            instance: InstanceId { part: 0, copy: copy as u32 },
            start: Point { x: 0.0, y: 0.0 },
            end: Point { x: size.as_f64().unwrap(), y: 0.0 },
        }).collect(),
        gap: 0.0,
    };
    let placements = |mut run: Nester| {
        let mut rows = Vec::new();
        loop {
            match run.advance() {
                Step::Placed(row) => rows.push(row),
                Step::Unplaced(_) => {}
                Step::Done => return rows,
            }
        }
    };
    let accepted = placements(Nester::new(make(fixture["oldLength"].as_f64().unwrap())).unwrap());
    assert_eq!(accepted.iter().map(|p| p.distance).collect::<Vec<_>>(), distances("warmDistances"));
    let next = make(fixture["newLength"].as_f64().unwrap());
    let warm: Vec<_> = accepted.iter().map(|row| WarmPlacement { instance: row.instance, distance: row.distance, angle: row.angle, translation: row.translation }).collect();
    let filled = placements(Nester::with_pins_and_warm(next.clone(), Vec::new(), &warm).unwrap());
    for budget in [1, 2, 7] {
        let mut preparation = Nester::prepare_warm(next.clone(), Vec::new(), warm.iter().copied()).unwrap();
        assert!(preparation.advance(0).is_none());
        let nester = loop {
            let before = preparation.progress();
            let ready = preparation.advance(budget);
            assert!(preparation.progress() - before <= budget);
            if let Some(nester) = ready { break nester; }
        };
        assert_eq!(placements(nester), filled);
    }
    for cut in 0..warm.len() {
        let mut preparation = Nester::prepare_warm(next.clone(), Vec::new(), warm.iter().copied()).unwrap();
        for _ in 0..cut { assert!(preparation.advance(1).is_none()); }
        drop(preparation);
    }
    let regular = placements(Nester::new(next).unwrap());
    assert_eq!(filled.iter().map(|p| p.distance).collect::<Vec<_>>(), distances("filledDistances"));
    assert_eq!(regular.iter().map(|p| p.distance).collect::<Vec<_>>(), distances("regularDistances"));
    assert_eq!(filled[0], accepted[0]);
    assert_eq!(filled[2], accepted[1]);
}

#[test]
fn warm_indexes_are_built_and_retired_one_row_per_credit() {
    let fixture: Value = serde_json::from_str(include_str!("warm-fill.json")).unwrap();
    let input = Problem {
        curve: vec![Point { x: 0.0, y: 0.0 }, Point { x: fixture["newLength"].as_f64().unwrap(), y: 0.0 }],
        elements: fixture["sizes"].as_array().unwrap().iter().enumerate().map(|(copy, size)| Element {
            instance: InstanceId { part: 0, copy: copy as u32 },
            start: Point { x: 0.0, y: 0.0 }, end: Point { x: size.as_f64().unwrap(), y: 0.0 },
        }).collect(), gap: 0.0,
    };
    for cut in 0..=input.elements.len() {
        let mut work = Nester::prepare_warm(input.clone(), Vec::new(), std::iter::empty()).unwrap();
        assert_eq!(work.index_total(), input.elements.len());
        for step in 0..cut {
            assert!(work.advance(1).is_none());
            assert_eq!(work.progress(), step + 1);
        }
        assert!(!work.retire(0));
        while !work.retire(1) {}
    }
}

#[test]
fn retirement_drains_cancelled_warm_and_live_solver_in_credits() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let input = problem(&fixture["problem"]);
    let mut initial = Nester::new(input.clone()).unwrap();
    let Step::Placed(placed) = initial.advance() else { panic!("expected placement") };
    let seeds = vec![WarmPlacement { instance: placed.instance, distance: placed.distance, angle: placed.angle, translation: placed.translation }];
    let mut warm = Nester::prepare_warm(input.clone(), Vec::new(), seeds.into_iter()).unwrap();
    assert!(warm.advance(1).is_none());
    assert!(!warm.retire(0));
    let mut turns = 0;
    while !warm.retire(1) { turns += 1; assert!(turns < 1000); }
    assert!(turns >= input.elements.len());
    let mut solve = Nester::new(input.clone()).unwrap();
    assert!(!solve.retire(0));
    let mut turns = 0;
    while !solve.retire(1) { turns += 1; assert!(turns < 1000); }
    assert!(turns >= input.elements.len());
}

#[test]
fn priority_fixture_orders_stably_and_preserves_pins() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/priority.json")).unwrap();
    let make = || Problem { curve: vec![Point { x: 0.0, y: 0.0 }, Point { x: fixture["curveLength"].as_f64().unwrap(), y: 0.0 }], elements: fixture["elements"].as_array().unwrap().iter().map(|e| Element { instance: InstanceId::new(0, e["copy"].as_u64().unwrap() as u32), start: Point { x: 0.0, y: 0.0 }, end: Point { x: e["length"].as_f64().unwrap(), y: 0.0 } }).collect(), gap: fixture["gap"].as_f64().unwrap() };
    for case in fixture["cases"].as_array().unwrap() {
        let priority = match case["priority"].as_str().unwrap() { "input" => Priority::Input, "shortest" => Priority::ShortestFirst, _ => Priority::LongestFirst };
        let mut nester = Nester::new(make()).unwrap();
        nester.start_order(priority);
        while !nester.advance_order(1) {}
        let mut placed = Vec::new(); let mut unplaced = Vec::new();
        loop { match nester.advance() { Step::Placed(p) => placed.push(p.instance.copy), Step::Unplaced(id) => unplaced.push(id.copy), Step::Done => break } }
        placed.sort(); unplaced.sort();
        assert_eq!(serde_json::json!(placed), case["placed"]); assert_eq!(serde_json::json!(unplaced), case["unplaced"]);
    }
    let pin = Pin { instance: InstanceId::new(0, 2), distance: fixture["pinned"]["distance"].as_f64().unwrap() };
    let mut nester = Nester::with_pins(make(), vec![pin]).unwrap();
    nester.start_order(Priority::ShortestFirst); while !nester.advance_order(1) {}
    let mut placed = Vec::new();
    loop { match nester.advance() { Step::Placed(p) => { if p.instance == pin.instance { assert_eq!(p.distance, pin.distance); } placed.push(p.instance.copy); }, Step::Unplaced(_) => {}, Step::Done => break } }
    placed.sort(); assert_eq!(serde_json::json!(placed), fixture["pinned"]["placed"]);
}

#[test]
fn incremental_construction_preserves_fixed_order_and_refusals() {
    let law: Value = serde_json::from_str(include_str!("🧫️fixtures/incremental-construction.json")).unwrap();
    let make = || Problem {
        curve: vec![Point { x: 0.0, y: 0.0 }, Point { x: law["curveLength"].as_f64().unwrap(), y: 0.0 }],
        elements: law["sizes"].as_array().unwrap().iter().enumerate().map(|(i, size)| Element { instance: InstanceId::new(i as u32, 0), start: Point { x: 0.0, y: 0.0 }, end: Point { x: size.as_f64().unwrap(), y: 0.0 } }).collect(),
        gap: law["gap"].as_f64().unwrap(),
    };
    let pins: Vec<_> = law["pinDistances"].as_array().unwrap().iter().enumerate().map(|(i, distance)| Pin { instance: InstanceId::new(i as u32, 0), distance: distance.as_f64().unwrap() }).collect();
    for credit in law["credits"].as_array().unwrap() {
        let mut preparation = NesterPreparation::new(make(), pins.clone());
        assert!(preparation.advance(0).unwrap().is_none());
        let credit = credit.as_u64().unwrap() as usize;
        let mut steps = 0;
        let mut nester = loop {
            let (before, total) = preparation.progress();
            let ready = preparation.advance(credit).unwrap();
            let (after, current_total) = preparation.progress();
            assert_eq!(current_total, total);
            assert!((1..=credit).contains(&(after - before)));
            if let Some(nester) = ready {
                assert_eq!(after, total);
                break nester;
            }
            steps += 1;
            assert!(steps < total);
        };
        for expected in law["expectedDistances"].as_array().unwrap() { let Step::Placed(actual) = nester.advance() else { panic!("expected placement") }; assert_eq!(actual.distance, expected.as_f64().unwrap()); }
        assert_eq!(nester.advance(), Step::Done);
    }
    let mut invalid = make(); invalid.gap = f64::NAN; invalid.curve.clear(); invalid.elements[0].end = invalid.elements[0].start;
    assert!(matches!(Nester::with_pins(invalid, pins.clone()), Err(Refusal::Gap)));
    let mut invalid = make(); invalid.curve.clear(); invalid.elements[0].end = invalid.elements[0].start;
    assert!(matches!(Nester::with_pins(invalid, pins.clone()), Err(Refusal::Curve)));
    let mut invalid = make(); invalid.elements[0].end = invalid.elements[0].start; invalid.elements[1].instance = invalid.elements[0].instance;
    assert!(matches!(Nester::with_pins(invalid, pins.clone()), Err(Refusal::Element)));
    let mut invalid = make(); invalid.elements[1].instance = invalid.elements[0].instance;
    assert!(matches!(Nester::with_pins(invalid, pins.clone()), Err(Refusal::Duplicate)));
    let invalid_pins = vec![pins[0], pins[0]];
    let mut preparation = NesterPreparation::new(make(), invalid_pins);
    assert!(matches!(preparation.advance(usize::MAX), Err(Refusal::Pin)));
    assert!(matches!(preparation.advance(1), Err(Refusal::Pin)));
    while !preparation.retire(1) {}
    assert!(preparation.advance(usize::MAX).unwrap().is_none());
    assert!(matches!(Nester::with_pins(make(), vec![pins[0], Pin { distance: 2.0, ..pins[1] }]), Err(Refusal::Pin)));
}
