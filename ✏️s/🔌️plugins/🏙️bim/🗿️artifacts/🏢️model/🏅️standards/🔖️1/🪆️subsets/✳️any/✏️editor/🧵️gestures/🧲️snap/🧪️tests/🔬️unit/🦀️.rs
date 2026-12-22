use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
#[allow(unused_imports)]
use semio_s_artifact_bim_model_storey_levels::editor::bim::gestures::plane::{angle, axis_ends, dist, from_point2, polar, pt, P};
#[allow(unused_imports)]
use semio_s_artifact_bim_model_formula::standards::v1::subsets::any::schema::authored::plan::segment_of;
#[allow(unused_imports)]
use semio_framework_geometry::bulge::{intersect, BulgeSeg, Extent};
#[allow(unused_imports)]
use std::f64::consts::FRAC_PI_4;
#[allow(unused_imports)]
use value_derive::{FromValue, ToValue};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::snap::{SnapCache, SnapHit, SnapRequest, snap, SnapKind};
use semio_s_artifact_bim_model_bim::editor::bim::fixture::{lattice, room};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::GridLine;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Point2;

/// 🎚️ A request with only the kinds the brute-force oracle and the numpy table enumerate.
fn classic() -> SnapRequest<'static> {
    let off = [SnapKind::Face, SnapKind::Opening, SnapKind::Underlay, SnapKind::Perpendicular, SnapKind::Extension].iter().fold(0, |mask, kind| mask | kind.bit());
    SnapRequest { off, ..SnapRequest::default() }
}

fn request(tolerance: f64) -> SnapRequest<'static> {
    SnapRequest { storey: Some("st-ground"), tolerance, ..classic() }
}

#[semio_framework_async_macros::async_test]
async fn an_endpoint_beats_a_midpoint_beats_the_edge_and_nothing_in_reach_is_free() {
    let snapshot = room();
    let hit = snap(&snapshot, [0.05, 0.04], &request(0.1));
    assert_eq!((hit.point, hit.kind), ([0.0, 0.0], SnapKind::Endpoint));
    let hit = snap(&snapshot, [4.03, 0.02], &request(0.1));
    assert_eq!((hit.point, hit.kind, hit.source.as_str()), ([4.0, 0.0], SnapKind::Midpoint, "w-south"));
    let hit = snap(&snapshot, [2.0, 0.05], &request(0.1));
    assert_eq!((hit.point, hit.kind), ([2.0, 0.0], SnapKind::Edge));
    let hit = snap(&snapshot, [4.0, 3.0], &request(0.1));
    assert_eq!((hit.point, hit.kind), ([4.0, 3.0], SnapKind::Free));
}

#[semio_framework_async_macros::async_test]
async fn grid_lines_snap_along_themselves_and_at_their_intersections() {
    let mut snapshot = room();
    for (id, label, start, end) in [("g-a", "A", (-1.0, 3.0), (9.0, 3.0)), ("g-1", "1", (2.0, -1.0), (2.0, 7.0))] {
        snapshot.grids.cold_insert(id.into(), GridLine { building: "bldg-1".into(), label: label.into(), start: Point2 { x: start.0, y: start.1 }, end: Point2 { x: end.0, y: end.1 } });
    }
    let hit = snap(&snapshot, [2.05, 3.04], &request(0.1));
    assert_eq!((hit.point, hit.kind), ([2.0, 3.0], SnapKind::Intersection));
    let hit = snap(&snapshot, [5.0, 3.05], &request(0.1));
    assert_eq!((hit.point, hit.kind), ([5.0, 3.0], SnapKind::Grid));
    let hit = snap(&snapshot, [2.0, 3.0], &SnapRequest { storey: Some("st-first"), ..request(0.1) });
    assert_eq!(hit.kind, SnapKind::Intersection, "grid lines belong to the building, every storey sees them");
}

#[semio_framework_async_macros::async_test]
async fn a_direction_near_the_orthogonal_snaps_onto_it_and_shift_locks_it() {
    let snapshot = ModelSnapshot::default();
    let anchor = Some([1.0, 1.0]);
    let near = snap(&snapshot, [4.0, 1.04], &SnapRequest { anchor, tolerance: 0.1, ..classic() });
    assert_eq!(near.kind, SnapKind::Orthogonal);
    assert!((near.point[1] - 1.0).abs() < 1e-9);
    let far = snap(&snapshot, [4.0, 1.9], &SnapRequest { anchor, tolerance: 0.1, ..classic() });
    assert_eq!((far.kind, far.point), (SnapKind::Free, [4.0, 1.9]));
    let locked = snap(&snapshot, [4.0, 1.9], &SnapRequest { anchor, tolerance: 0.1, lock_orthogonal: true, ..classic() });
    assert_eq!(locked.kind, SnapKind::Orthogonal, "with shift the nearest 45 degree direction wins however far the pointer is");
    assert!((locked.point[1] - 1.0).abs() < 1e-9 && locked.point[0] > 1.0, "locked onto the horizontal through the anchor");
}

#[semio_framework_async_macros::async_test]
async fn excluded_elements_and_extra_corners_are_honoured() {
    let snapshot = room();
    let excluded = vec!["w-south".to_string(), "w-west".to_string()];
    let hit = snap(&snapshot, [0.02, 0.02], &SnapRequest { exclude: &excluded, ..request(0.1) });
    assert_ne!(hit.source, "w-south", "a wall never snaps to itself");
    let hit = snap(&ModelSnapshot::default(), [5.02, 5.0], &SnapRequest { extra: &[[5.0, 5.0]], tolerance: 0.1, ..classic() });
    assert_eq!((hit.point, hit.kind), ([5.0, 5.0], SnapKind::Endpoint));
}

/// 🧲️ The enumeration the index replaced, kept as the oracle: every candidate of the storey is generated per query, the pairs of carriers intersected, and the strongest nearest earliest one wins.
fn brute(snapshot: &ModelSnapshot, raw: [f64; 2], request: &SnapRequest<'_>) -> SnapHit {
    struct Found {
        point: [f64; 2],
        kind: SnapKind,
        source: String,
    }
    let found = |point: [f64; 2], kind: SnapKind, source: &str| Found { point, kind, source: source.to_string() };
    let mut all: Vec<Found> = request.extra.iter().map(|point| found(*point, SnapKind::Endpoint, "")).collect();
    if let Some(storey) = request.storey {
        let mut rows: Vec<(String, Vec<[f64; 2]>, Option<BulgeSeg>)> = Vec::new();
        for (id, wall) in snapshot.walls.iter().filter(|(_, wall)| wall.storey == storey) {
            let (start, end) = axis_ends(&wall.axis);
            rows.push((id.clone(), vec![start, end], Some(segment_of(&wall.axis))));
        }
        for (id, wall) in snapshot.curtain_walls.iter().filter(|(_, wall)| wall.storey == storey) {
            let (start, end) = axis_ends(&wall.axis);
            rows.push((id.clone(), vec![start, end], Some(segment_of(&wall.axis))));
        }
        for (id, column) in snapshot.columns.iter().filter(|(_, column)| column.storey == storey) {
            rows.push((id.clone(), vec![from_point2(column.position)], None));
        }
        for (id, beam) in snapshot.beams.iter().filter(|(_, beam)| beam.storey == storey) {
            let (start, end) = axis_ends(&beam.axis);
            rows.push((id.clone(), vec![start, end], Some(segment_of(&beam.axis))));
        }
        for (id, slab) in snapshot.slabs.iter().filter(|(_, slab)| slab.storey == storey) {
            rows.push((id.clone(), slab.boundary.iter().map(|vertex| from_point2(vertex.point)).collect(), None));
        }
        for (id, roof) in snapshot.roofs.iter().filter(|(_, roof)| roof.storey == storey) {
            rows.push((id.clone(), roof.footprint.iter().map(|vertex| from_point2(vertex.point)).collect(), None));
        }
        for (id, stair) in snapshot.stairs.iter().filter(|(_, stair)| stair.storey == storey) {
            rows.push((id.clone(), vec![from_point2(stair.start)], None));
        }
        rows.retain(|(id, ..)| !request.exclude.contains(id));
        for (id, corners, segment) in &rows {
            all.extend(corners.iter().map(|corner| found(*corner, SnapKind::Endpoint, id)));
            if let Some(segment) = segment {
                let middle = segment.point_at(0.5);
                all.push(found([middle.x, middle.y], SnapKind::Midpoint, id));
                let closest = segment.closest(pt(raw));
                all.push(found([closest.point.x, closest.point.y], SnapKind::Edge, id));
            }
        }
        let building = snapshot.storeys.get(storey).map(|row| row.building.clone());
        let grids: Vec<(String, BulgeSeg)> = building.map_or_else(Vec::new, |building| snapshot.grids.iter().filter(|(_, grid)| grid.building == building).map(|(id, grid)| (id.clone(), BulgeSeg::line(pt(from_point2(grid.start)), pt(from_point2(grid.end))))).collect());
        for (id, segment) in &grids {
            all.extend([segment.start, segment.end].map(|end| found([end.x, end.y], SnapKind::Endpoint, id)));
            let closest = segment.closest(pt(raw));
            all.push(found([closest.point.x, closest.point.y], SnapKind::Grid, id));
        }
        let carriers: Vec<(&str, BulgeSeg, Extent)> = grids.iter().map(|(id, segment)| (id.as_str(), *segment, Extent::Unbounded)).chain(rows.iter().filter_map(|(id, _, segment)| segment.map(|segment| (id.as_str(), segment, Extent::Bounded)))).collect();
        for (index, (left_id, left, left_extent)) in carriers.iter().enumerate() {
            for (right_id, right, right_extent) in carriers.iter().skip(index + 1) {
                let extent = if *left_extent == Extent::Unbounded || *right_extent == Extent::Unbounded { Extent::Unbounded } else { Extent::Bounded };
                for hit in intersect(left, right, extent) {
                    let inside = (*left_extent == Extent::Unbounded || (-1e-9..=1.0 + 1e-9).contains(&hit.ta)) && (*right_extent == Extent::Unbounded || (-1e-9..=1.0 + 1e-9).contains(&hit.tb));
                    if inside {
                        all.push(found([hit.point.x, hit.point.y], SnapKind::Intersection, &format!("{left_id}+{right_id}")));
                    }
                }
            }
        }
    }
    all.into_iter()
        .filter(|candidate| dist(candidate.point, raw) <= request.tolerance)
        .min_by(|a, b| a.kind.cmp(&b.kind).then(dist(a.point, raw).total_cmp(&dist(b.point, raw))))
        .map_or(SnapHit { point: raw, kind: SnapKind::Free, source: String::new() }, |best| SnapHit { point: best.point, kind: best.kind, source: best.source })
}

fn assert_same(snapshot: &ModelSnapshot, request: &SnapRequest<'_>, label: &str) {
    let mut cache = SnapCache::default();
    for step_x in -12..=44 {
        for step_y in -12..=30 {
            let raw = [step_x as f64 * 0.25 + 0.013, step_y as f64 * 0.25 - 0.007];
            let expected = brute(snapshot, raw, request);
            assert_eq!(snap(snapshot, raw, request), expected, "{label} one-shot at {raw:?}");
            assert_eq!(cache.snap(snapshot, None, raw, request), expected, "{label} cached at {raw:?}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn the_index_snaps_exactly_as_the_brute_force_enumeration_does() {
    let mut gridded = room();
    for (id, label, start, end) in [("g-a", "A", (-1.0, 3.0), (9.0, 3.0)), ("g-1", "1", (2.0, -1.0), (2.0, 7.0)), ("g-2", "2", (-1.0, -1.0), (9.0, 7.0))] {
        gridded.grids.cold_insert(id.into(), GridLine { building: "bldg-1".into(), label: label.into(), start: Point2 { x: start.0, y: start.1 }, end: Point2 { x: end.0, y: end.1 } });
    }
    let excluded = vec!["w-south".to_string(), "g-1".to_string()];
    for (name, snapshot) in [("room", room()), ("gridded", gridded), ("lattice", lattice(8, 6))] {
        for storey in ["st-ground", "st-first", "gone"] {
            for tolerance in [0.05, 0.1, 0.4, 1.5] {
                for (exclude, extra) in [(&[][..], &[][..]), (&excluded[..], &[[2.0, 3.0], [4.02, 0.0]][..])] {
                    assert_same(&snapshot, &SnapRequest { storey: Some(storey), tolerance, exclude, extra, ..classic() }, &format!("{name} {storey} {tolerance}"));
                }
            }
        }
        assert_same(&snapshot, &SnapRequest { storey: None, tolerance: 0.3, extra: &[[1.0, 1.0]], ..classic() }, "no storey");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_move_visits_the_same_few_candidates_whatever_the_size_of_the_storey() {
    let request = SnapRequest { storey: Some("st-ground"), tolerance: 0.1, ..classic() };
    let visits = |columns: usize, rows: usize| {
        let snapshot = lattice(columns, rows);
        let mut cache = SnapCache::default();
        let mut worst = 0;
        for at in [[4.02, 0.03], [8.5, 8.0], [12.95, 4.0], [0.0, 0.0], [20.0, 12.0]] {
            let hit = cache.snap(&snapshot, Some(1), at, &request);
            assert_eq!(hit, brute(&snapshot, at, &request), "{columns}x{rows} at {at:?}");
            worst = worst.max(cache.last_cost().visited);
        }
        (snapshot.walls.len(), worst)
    };
    let (small_walls, small) = visits(10, 5);
    let (large_walls, large) = visits(100, 50);
    assert_eq!((small_walls, large_walls), (50, 5000));
    assert!(large <= small + 8 && large <= 64, "visited {small} candidates among 50 walls and {large} among 5000");
}

#[semio_framework_async_macros::async_test]
async fn a_cached_index_is_rebuilt_when_the_model_or_its_identity_changes() {
    let mut snapshot = room();
    let request = SnapRequest { storey: Some("st-ground"), tolerance: 0.1, ..classic() };
    let mut cache = SnapCache::default();
    let before = cache.snap(&snapshot, None, [0.02, 0.0], &request);
    assert_eq!((before.point, before.kind), ([0.0, 0.0], SnapKind::Endpoint));
    let id = snapshot.walls.keys().next().cloned().expect("a wall");
    snapshot.walls.cold_remove(&id);
    let after = cache.snap(&snapshot, None, [0.02, 0.0], &request);
    assert_eq!(after, brute(&snapshot, [0.02, 0.0], &request), "a changed model is read again without an identity");
    let mut stamped = SnapCache::default();
    let first = stamped.snap(&room(), Some(7), [4.03, 0.0], &request);
    assert_eq!(first.kind, SnapKind::Midpoint);
    assert_eq!(stamped.snap(&snapshot, Some(7), [4.03, 0.0], &request), first, "the same identity keeps the index it built");
    assert_eq!(stamped.snap(&snapshot, Some(8), [4.03, 0.0], &request), brute(&snapshot, [4.03, 0.0], &request), "a new identity builds it again");
}

/// 🎯️ Precision against the numpy and shapely oracle: every pointer of the committed table snaps to the exact point and kind the oracle computed, to 1e-9.
#[semio_framework_async_macros::async_test]
async fn every_snap_target_of_the_room_lands_on_the_point_the_oracle_computed() {
    let table: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).expect("the oracle table");
    let tolerance = table["tolerance"].as_f64().expect("tolerance");
    let anchor = table["anchor"].as_array().map(|pair| [pair[0].as_f64().unwrap(), pair[1].as_f64().unwrap()]);
    let pair = |value: &serde_json::Value| [value[0].as_f64().expect("x"), value[1].as_f64().expect("y")];
    let mut gridded = room();
    for (id, label, start, end) in [("g-a", "A", (-1.0, 3.0), (9.0, 3.0)), ("g-1", "1", (2.0, -1.0), (2.0, 7.0))] {
        gridded.grids.cold_insert(id.into(), GridLine { building: "bldg-1".into(), label: label.into(), start: Point2 { x: start.0, y: start.1 }, end: Point2 { x: end.0, y: end.1 } });
    }
    let (bare, plain) = (ModelSnapshot::default(), room());
    let queries = table["queries"].as_array().expect("queries");
    assert!(queries.len() >= 20);
    for query in queries {
        let (name, kind) = (query["name"].as_str().expect("name"), query["kind"].as_str().expect("kind"));
        let (snapshot, request) = match kind {
            "Intersection" | "Grid" => (&gridded, request(tolerance)),
            "Orthogonal" => (&bare, SnapRequest { anchor, tolerance, ..classic() }),
            _ => (&plain, request(tolerance)),
        };
        let (hit, expected) = (snap(snapshot, pair(&query["raw"]), &request), pair(&query["point"]));
        assert_eq!(format!("{:?}", hit.kind), kind, "{name}: kind");
        assert!(dist(hit.point, expected) < 1e-9, "{name}: {:?} is not {:?}", hit.point, expected);
    }
}

#[semio_framework_async_macros::async_test]
async fn the_foot_of_a_perpendicular_and_the_extension_of_a_wall_snap_and_a_switched_off_kind_does_not() {
    let snapshot = room();
    let base = SnapRequest { storey: Some("st-ground"), tolerance: 0.04, ..SnapRequest::default() };
    let square = SnapRequest { anchor: Some([3.0, 2.0]), ..base };
    let hit = snap(&snapshot, [3.02, 0.01], &square);
    assert_eq!((hit.point, hit.kind), ([3.0, 0.0], SnapKind::Perpendicular));
    let off = snap(&snapshot, [3.02, 0.01], &SnapRequest { off: SnapKind::Perpendicular.bit(), ..square });
    assert_ne!(off.kind, SnapKind::Perpendicular);
    let hit = snap(&snapshot, [9.5, 0.01], &SnapRequest { storey: Some("st-ground"), tolerance: 0.04, ..SnapRequest::default() });
    assert_eq!((hit.point, hit.kind), ([9.5, 0.0], SnapKind::Extension));
}
