use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::view_linework::frame::Frame;
use semio_s_artifact_bim_model_spaces::standards::v1::subsets::any::schema::inferences::view_linework::hidden_lines::{bodies, faces, feature_edges, joined, pieces, Edge, Piece, MIN_STROKE};
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::view_linework::ViewLinework;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::element_solids::ElementSolid;
use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanKind, PlanLinework, PlanStyle};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{DetailLevel, ViewKind};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{AnnotationStyle, ModelSnapshot, TextNote, View};
use semio_framework_2d::regions::Region;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::inferences::element_solids::{SolidBuilder, SolidFamily};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::{Building, Material, Sheet, Site, Storey, Viewport, Wall, WallType};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Layer, LayerFunction, MaterialCategory, Phase, Point2, Rgb, ViewCategory, ViewCrop, ViewPlane};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{Axis, LocationLine, TopConstraint};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use protocol::Inference;
use semio_framework_geometry::mesh::TriMesh;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{AnnotationHost, DimensionUnit, Terminator};

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() <= 1e-6 * right.abs().max(1.0)
}

fn room() -> ModelSnapshot {
    let mut snapshot = ModelSnapshot::default();
    snapshot.materials.cold_insert("m".into(), Material { name: "Brick".into(), category: MaterialCategory::Masonry, color: Rgb { r: 0.7, g: 0.3, b: 0.2 }, density: 1800.0, conductivity: 0.8, specific_heat: 900.0 });
    snapshot.wall_types.cold_insert("wt".into(), WallType { name: "Brick 300".into(), layers: vec![Layer { material: "m".into(), thickness: 0.3, function: LayerFunction::Structure }] });
    snapshot.sites.cold_insert("site".into(), Site { name: "Plot".into(), latitude: 47.0, longitude: 8.0, elevation: 0.0, true_north: 0.0, boundary: Vec::new() });
    snapshot.buildings.cold_insert("b".into(), Building { site: "site".into(), name: "House".into(), origin: Point2 { x: 0.0, y: 0.0 }, rotation: 0.0, elevation: 0.0 });
    snapshot.storeys.cold_insert("g".into(), Storey { building: "b".into(), name: "Ground".into(), level: 0, height: 3.0, cut_height: None });
    let corners = [(0.0, 0.0), (6.0, 0.0), (6.0, 4.0), (0.0, 4.0)];
    for (index, start) in corners.iter().enumerate() {
        let end = corners[(index + 1) % 4];
        snapshot.walls.cold_insert(format!("w{index}"), Wall { storey: "g".into(), wall_type: "wt".into(), axis: Axis::Line { start: Point2 { x: start.0, y: start.1 }, end: Point2 { x: end.0, y: end.1 } }, location: LocationLine::Center, base_offset: 0.0, top: TopConstraint::StoreyTop { offset: 0.0 }, phase: if index == 3 { Phase::Existing } else { Phase::New }, start_join: None, end_join: None, name: format!("Wall {index}"), base_slab: None });
    }
    snapshot
}

fn plane(a: (f64, f64), b: (f64, f64)) -> ViewPlane {
    ViewPlane { start: Point2 { x: a.0, y: a.1 }, end: Point2 { x: b.0, y: b.1 } }
}

fn with(mut snapshot: ModelSnapshot, id: &str, view: View) -> ModelSnapshot {
    snapshot.views.cold_insert(id.into(), view);
    snapshot
}

fn drawn(snapshot: &ModelSnapshot, id: &str) -> ViewLinework {
    ModelInference::infer(snapshot).expect("infers").view_linework.remove(id).expect("the view is drawn")
}

fn south() -> View {
    View::through("b", "South", ViewKind::Elevation, plane((-2.0, -2.0), (8.0, -2.0)))
}

fn cuboid(family: SolidFamily, low: [f64; 3], high: [f64; 3]) -> ElementSolid {
    let mut mesh = TriMesh::new();
    let at = |x: usize, y: usize, z: usize| [[low[0], high[0]][x], [low[1], high[1]][y], [low[2], high[2]][z]];
    mesh.push_quad(at(0, 0, 0), at(0, 1, 0), at(1, 1, 0), at(1, 0, 0));
    mesh.push_quad(at(0, 0, 1), at(1, 0, 1), at(1, 1, 1), at(0, 1, 1));
    mesh.push_quad(at(0, 0, 0), at(1, 0, 0), at(1, 0, 1), at(0, 0, 1));
    mesh.push_quad(at(1, 0, 0), at(1, 1, 0), at(1, 1, 1), at(1, 0, 1));
    mesh.push_quad(at(1, 1, 0), at(0, 1, 0), at(0, 1, 1), at(1, 1, 1));
    mesh.push_quad(at(0, 1, 0), at(0, 0, 0), at(0, 0, 1), at(0, 1, 1));
    let mut builder = SolidBuilder::new(family);
    builder.add("body", "m", 0, &mesh);
    builder.build()
}

#[semio_framework_async_macros::async_test]
async fn a_frame_measures_along_and_behind_the_plane() {
    let frame = Frame::of(&plane((-2.0, -2.0), (8.0, -2.0))).expect("a frame");
    assert!(close(frame.length, 10.0));
    assert_eq!(frame.draw([1.0, 3.0, 2.5]), [3.0, 2.5, 5.0], "u along the line, z up, w behind the plane toward +y");
    assert!(Frame::of(&plane((1.0, 1.0), (1.0, 1.0))).is_none());
    let reversed = Frame::of(&plane((8.0, -2.0), (-2.0, -2.0))).expect("a frame");
    assert!(close(reversed.w([0.0, -3.0, 0.0]), 1.0), "the viewer of the reversed line looks toward -y");
}

#[semio_framework_async_macros::async_test]
async fn the_elevation_of_a_room_is_its_outer_rectangle() {
    let view = drawn(&with(room(), "v", south()), "v");
    assert_eq!(view.kind, ViewKind::Elevation);
    assert!(close(view.union_area_of(PlanKind::Silhouette), 6.3 * 3.0), "the four mitred walls project to the outer rectangle: {}", view.union_area_of(PlanKind::Silhouette));
    assert_eq!(view.lines.area_of(PlanKind::SectionCut), 0.0, "an elevation cuts nothing");
    assert!(close(view.length_in(PlanKind::Edge, PlanStyle::Projection), 2.0 * (6.3 + 3.0)), "the outline of the front face: {}", view.length_in(PlanKind::Edge, PlanStyle::Projection));
    assert_eq!(view.length_in(PlanKind::Edge, PlanStyle::Hidden), 0.0, "a medium view draws no hidden edge");
}

#[semio_framework_async_macros::async_test]
async fn a_fine_elevation_dashes_the_edges_it_hides() {
    let view = drawn(&with(room(), "v", View { detail: DetailLevel::Fine, ..south() }), "v");
    assert!(view.length_in(PlanKind::Edge, PlanStyle::Hidden) > 0.0, "the far wall's edges are behind the near wall");
    let coarse = drawn(&with(room(), "v", View { detail: DetailLevel::Coarse, ..south() }), "v");
    assert!(close(coarse.length_in(PlanKind::Edge, PlanStyle::Projection), 2.0 * (6.3 + 3.0)), "a coarse elevation strokes the silhouette: {}", coarse.length_in(PlanKind::Edge, PlanStyle::Projection));
}

#[semio_framework_async_macros::async_test]
async fn a_section_cuts_the_walls_the_plane_passes_through() {
    let view = drawn(&with(room(), "v", View::through("b", "A", ViewKind::Section, plane((-2.0, 2.0), (8.0, 2.0)))), "v");
    assert!(close(view.lines.area_of(PlanKind::SectionCut), 2.0 * 0.3 * 3.0), "the east and west walls are cut {} by 3: {}", 0.3, view.lines.area_of(PlanKind::SectionCut));
    assert!(view.lines.regions.iter().filter(|region| region.kind == PlanKind::SectionCut).all(|region| region.style == PlanStyle::Cut));
    let datums: Vec<_> = view.lines.polylines.iter().filter(|line| line.kind == PlanKind::Datum).collect();
    assert_eq!(datums.len(), 2, "the floor and the top of the storey");
    assert!(close(view.lines.length_of(PlanKind::Datum), 2.0 * 10.0));
}

#[semio_framework_async_macros::async_test]
async fn the_depth_of_a_section_limits_what_lies_behind_the_cut() {
    let deep = drawn(&with(room(), "v", View::through("b", "A", ViewKind::Section, plane((-2.0, 2.0), (8.0, 2.0)))), "v");
    let shallow = drawn(&with(room(), "v", View { depth: 1.0, ..View::through("b", "A", ViewKind::Section, plane((-2.0, 2.0), (8.0, 2.0))) }), "v");
    assert!(deep.union_area_of(PlanKind::Silhouette) > shallow.union_area_of(PlanKind::Silhouette), "the north wall lies 1.85 m behind the plane");
    assert!(close(shallow.lines.area_of(PlanKind::SectionCut), deep.lines.area_of(PlanKind::SectionCut)), "the cut is the same");
}

#[semio_framework_async_macros::async_test]
async fn a_hidden_category_and_a_phase_filter_drop_their_elements() {
    let hidden = drawn(&with(room(), "v", View { hidden: vec![ViewCategory::Walls], ..south() }), "v");
    assert!(hidden.lines.regions.is_empty() && hidden.lines.polylines.iter().all(|line| line.kind == PlanKind::Datum), "no wall remains, only the datums");
    let phased = drawn(&with(room(), "v", View { phase: Some(Phase::Existing), ..south() }), "v");
    assert!(close(phased.union_area_of(PlanKind::Silhouette), 0.3 * 3.0), "only the west wall is existing: {}", phased.union_area_of(PlanKind::Silhouette));
}

#[semio_framework_async_macros::async_test]
async fn a_crop_clips_a_vertical_view_to_its_rectangle() {
    let crop = ViewCrop { min: Point2 { x: 2.0, y: 0.0 }, max: Point2 { x: 5.0, y: 2.0 } };
    let view = drawn(&with(room(), "v", View { crop: Some(crop), ..south() }), "v");
    assert!(close(view.union_area_of(PlanKind::Silhouette), 3.0 * 2.0), "the silhouette is cut to the crop: {}", view.union_area_of(PlanKind::Silhouette));
    assert_eq!((view.lines.bounds.min_x, view.lines.bounds.max_x, view.lines.bounds.min_y, view.lines.bounds.max_y), (2.0, 5.0, 0.0, 2.0));
}

#[semio_framework_async_macros::async_test]
async fn a_plan_view_cuts_at_the_height_it_resolves() {
    let snapshot = with(room(), "v", View::of_storey("b", "Ground plan", ViewKind::Plan, "g"));
    let view = drawn(&snapshot, "v");
    let plan = ModelInference::infer(&snapshot).expect("infers").plan_linework.remove("g").expect("the storey plan");
    assert!(close(view.lines.area_of(PlanKind::WallCut), plan.area_of(PlanKind::WallCut)), "the default cut is the plan convention");
    assert!(view.lines.area_of(PlanKind::WallCut) > 0.0);
    assert_eq!(view.lines.storey, "g");
    let high = drawn(&with(room(), "v", View { cut_height: Some(3.5), ..View::of_storey("b", "Ground plan", ViewKind::Plan, "g") }), "v");
    assert_eq!(high.lines.area_of(PlanKind::WallCut), 0.0, "a cut above the walls cuts nothing");
    assert!(high.lines.length_of(PlanKind::WallOutline) > 0.0, "the walls below it are projection");
}

#[semio_framework_async_macros::async_test]
async fn a_ceiling_plan_looks_up_and_swaps_projection_and_hidden() {
    let plan = drawn(&with(room(), "v", View { cut_height: Some(3.5), ..View::of_storey("b", "Ground plan", ViewKind::Plan, "g") }), "v");
    let ceiling = drawn(&with(room(), "v", View { cut_height: Some(3.5), ..View::of_storey("b", "Ground ceiling", ViewKind::CeilingPlan, "g") }), "v");
    assert!(plan.lines.polylines.iter().any(|line| line.kind == PlanKind::WallOutline && line.style == PlanStyle::Projection));
    assert!(ceiling.lines.polylines.iter().any(|line| line.kind == PlanKind::WallOutline && line.style == PlanStyle::Hidden), "what lies below a ceiling cut is dashed");
}

#[semio_framework_async_macros::async_test]
async fn a_plan_view_hides_categories_filters_phases_and_crops() {
    let base = View::of_storey("b", "Ground plan", ViewKind::Plan, "g");
    let hidden = drawn(&with(room(), "v", View { hidden: vec![ViewCategory::Walls], ..base.clone() }), "v");
    assert_eq!(hidden.lines.area_of(PlanKind::WallCut), 0.0);
    let existing = drawn(&with(room(), "v", View { phase: Some(Phase::Existing), ..base.clone() }), "v");
    let all = drawn(&with(room(), "v", base.clone()), "v");
    assert!(existing.lines.area_of(PlanKind::WallCut) > 0.0 && existing.lines.area_of(PlanKind::WallCut) < all.lines.area_of(PlanKind::WallCut) / 2.0, "one of four walls is existing");
    let crop = ViewCrop { min: Point2 { x: -1.0, y: -1.0 }, max: Point2 { x: 3.0, y: 1.0 } };
    let cropped = drawn(&with(room(), "v", View { crop: Some(crop), ..base.clone() }), "v");
    assert!(cropped.lines.regions.len() < all.lines.regions.len());
    assert_eq!((cropped.lines.bounds.min_x, cropped.lines.bounds.max_x), (-1.0, 3.0));
    let coarse = drawn(&with(room(), "v", View { detail: DetailLevel::Coarse, ..base }), "v");
    assert_eq!(coarse.lines.count_of(PlanKind::WallLayer), 0, "a coarse plan draws no layer lines");
}

#[semio_framework_async_macros::async_test]
async fn a_camera_view_and_a_view_of_a_missing_storey_draw_nothing() {
    let camera = View { camera: Some(semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::ViewCamera { target: Point2 { x: 0.0, y: 0.0 }, target_height: 1.0, azimuth: 0.0, pitch: 0.3, distance: 10.0 }), ..View::standard("b", "Iso", ViewKind::Orthographic) };
    let view = drawn(&with(room(), "v", camera), "v");
    assert!(view.lines.regions.is_empty() && view.lines.polylines.is_empty() && view.lines.texts.is_empty());
    let lost = drawn(&with(room(), "v", View::of_storey("b", "Lost", ViewKind::Plan, "nowhere")), "v");
    assert!(lost.lines.regions.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn a_nearer_element_hides_the_edges_behind_it() {
    let frame = Frame::of(&plane((-2.0, -5.0), (8.0, -5.0))).expect("a frame");
    let near = cuboid(SolidFamily::Column, [2.0, -1.0, 0.0], [4.0, 0.0, 2.0]);
    let far = cuboid(SolidFamily::Wall, [0.0, 1.0, 0.0], [6.0, 2.0, 1.0]);
    let solids = [("near", &near), ("far", &far)];
    let seen = bodies(&frame, 100.0, solids);
    assert_eq!(seen.len(), 2);
    let edges: Vec<_> = seen.iter().flat_map(|body| feature_edges(body, &frame, 100.0)).collect();
    let all = pieces(&edges, &seen, &[]);
    let visible: f64 = all.iter().filter(|piece| piece.visible).map(|piece| (piece.b[0] - piece.a[0]).hypot(piece.b[1] - piece.a[1])).sum();
    let hidden: f64 = all.iter().filter(|piece| !piece.visible).map(|piece| (piece.b[0] - piece.a[0]).hypot(piece.b[1] - piece.a[1])).sum();
    assert!(close(visible, 8.0 + 10.0), "the column's 2 x 2 outline plus the wall's outline without the 2 m behind the column on both long edges: {visible}");
    assert!(close(hidden, 2.0), "the hidden top edge spans 2 m; the coincident bottom edge is already stroked visibly: {hidden}");
    assert!(faces(&seen[0]).len() == 1 && faces(&seen[1]).len() == 1, "each prism projects to one face");
    let area = |body: &semio_s_artifact_bim_model_spaces::standards::v1::subsets::any::schema::inferences::view_linework::hidden_lines::Body| faces(body).iter().map(|cut| Region::new(&cut.outer, &cut.holes).area()).sum::<f64>();
    assert!(close(area(&seen[0]), 4.0) && close(area(&seen[1]), 6.0), "the faces are the exact rectangles");
}

#[test]
fn projected_faces_match_independent_union_and_coverage() {
    use semio_s_artifact_bim_model_spaces::standards::v1::subsets::any::schema::inferences::view_linework::hidden_lines::{Body, Facing, Tri};
    fn inside(ring: &[[f64; 2]], point: [f64; 2]) -> bool {
        let mut result = false;
        for index in 0..ring.len() {
            let (a, b) = (ring[index], ring[(index + 1) % ring.len()]);
            if (a[1] > point[1]) != (b[1] > point[1]) && point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0] { result = !result; }
        }
        result
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔺️projected-faces.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let tris = case["triangles"].as_array().unwrap().iter().map(|triangle| {
            let vertices = triangle.as_array().unwrap();
            let world: [[f64; 3]; 3] = std::array::from_fn(|i| std::array::from_fn(|j| vertices[i][j].as_f64().unwrap()));
            let u = std::array::from_fn::<_, 3, _>(|i| world[1][i] - world[0][i]);
            let v = std::array::from_fn::<_, 3, _>(|i| world[2][i] - world[0][i]);
            let n = [u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0]];
            let length = (n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt();
            Tri { world, drawn: world, normal: n.map(|value| value / length), facing: Facing::Front }
        }).collect();
        let body = Body { element: case["name"].as_str().unwrap().into(), family: SolidFamily::Wall, tris };
        let result = faces(&body);
        let area: f64 = result.iter().map(|cut| Region::new(&cut.outer, &cut.holes).area()).sum();
        assert!(close(area, case["area"].as_f64().unwrap()), "{}: {area}", body.element);
        assert_eq!(result.len(), case["components"].as_u64().unwrap() as usize, "{}", body.element);
        assert_eq!(result.iter().map(|cut| cut.holes.len()).sum::<usize>(), case["holes"].as_u64().unwrap() as usize, "{}", body.element);
        for probe in case["probes"].as_array().unwrap() {
            let point = [probe[0].as_f64().unwrap(), probe[1].as_f64().unwrap()];
            let covered = result.iter().any(|cut| inside(&cut.outer, point) && !cut.holes.iter().any(|hole| inside(hole, point)));
            assert_eq!(covered, probe[2].as_bool().unwrap(), "{}: {point:?}", body.element);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn editing_one_view_computes_that_view_only() {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::ModelInferenceSession;
    let first = with(room(), "v-south", south());
    let second = with(first.clone(), "v-plan", View::of_storey("b", "Ground plan", ViewKind::Plan, "g"));
    let mut session = ModelInferenceSession::new();
    session.refresh(&second);
    assert_eq!(session.inference().view_linework.len(), 2);
    let mut changed = second.clone();
    changed.views.get_mut("v-south").expect("the view").scale = 50;
    let diff = semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff::views("v-south", semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Entry::Patched(semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::documentation::ViewPatch { scale: Some(50), ..Default::default() }));
    session.update(&changed, &diff);
    let report = session.report();
    assert!(!report.gated, "a view edit touches the graph");
    assert_eq!(report.computed_by_kind.get("view").copied(), Some(1), "only the edited view is recomputed: {:?}", report.computed_by_kind);
    assert_eq!(report.computed_by_kind.values().sum::<usize>(), 1, "nothing else is recomputed: {:?}", report.computed_by_kind);
    assert_eq!(session.inference().view_linework["v-south"].scale, 50);
    assert_eq!(session.inference(), &ModelInference::infer(&changed).expect("infers"), "the session agrees with a fresh inference");
}

#[semio_framework_async_macros::async_test]
async fn renaming_a_view_recomputes_nothing_and_moving_a_wall_redraws_the_views_that_see_it() {
    use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::ModelInferenceSession;
    let first = with(room(), "v-south", south());
    let mut session = ModelInferenceSession::new();
    session.refresh(&first);
    let mut renamed = first.clone();
    renamed.views.get_mut("v-south").expect("the view").name = "Front".into();
    let diff = semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff::views("v-south", semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Entry::Patched(semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::documentation::ViewPatch { name: Some("Front".into()), ..Default::default() }));
    session.update(&renamed, &diff);
    assert_eq!(session.report().computed_by_kind.values().sum::<usize>(), 0, "a name is never read by the drawing: {:?}", session.report().computed_by_kind);
    let mut moved = renamed.clone();
    moved.storeys.get_mut("g").expect("the storey").height = 3.5;
    let diff = semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff::storeys("g", semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Entry::Patched(semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::site_and_spaces::StoreyPatch { height: Some(3.5), ..Default::default() }));
    session.update(&moved, &diff);
    assert_eq!(session.report().computed_by_kind.get("view").copied(), Some(1), "{:?}", session.report().computed_by_kind);
    assert!(close(session.inference().view_linework["v-south"].union_area_of(PlanKind::Silhouette), 6.3 * 3.5));
}

#[semio_framework_async_macros::async_test]
async fn the_inference_default_and_determinism_laws_hold_for_views() {
    assert_eq!(ModelInference::infer(&ModelSnapshot::default()).expect("infers").view_linework, std::collections::BTreeMap::new());
    let snapshot = with(with(room(), "v-south", south()), "v-plan", View::of_storey("b", "Ground plan", ViewKind::Plan, "g"));
    assert_eq!(ModelInference::infer(&snapshot).expect("infers"), ModelInference::infer(&snapshot).expect("infers"));
}


#[test]
fn projected_edges_match_geos_visibility_and_coincident_stroke_lengths() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("../🧫️fixtures/📏️projected-edges.json")).unwrap();
    let frame = Frame::of(&plane((-10.0, -10.0), (20.0, -10.0))).unwrap();
    for case in cases {
        let rectangles: Vec<[f64; 4]> = serde_json::from_value(case["rectangles"].clone()).unwrap();
        let models: Vec<_> = rectangles.iter().enumerate().map(|(depth, &[x0, z0, x1, z1])| {
            let y = depth as f64 * 2.0;
            (depth.to_string(), cuboid(SolidFamily::Wall, [x0, y, z0], [x1, y + 1.0, z1]))
        }).collect();
        let drawn = bodies(&frame, 100.0, models.iter().map(|(id, solid)| (id.as_str(), solid)));
        let edges = drawn.iter().flat_map(|body| feature_edges(body, &frame, 100.0)).collect::<Vec<_>>();
        let strokes = pieces(&edges, &drawn, &[]);
        for (visible, field) in [(true, "visible"), (false, "hidden")] {
            let length: f64 = strokes.iter().filter(|s| s.visible == visible).map(|s| (s.b[0]-s.a[0]).hypot(s.b[1]-s.a[1])).sum();
            assert!(close(length, case[field].as_f64().unwrap()), "{} {field}: {length}", case["name"]);
        }
    }
}

#[test]
fn a_remnant_shorter_than_a_piece_is_not_a_stroke() {
    let edge = |a: f64, b: f64| Edge { element: "e".into(), a: [a, 0.0, 0.0], b: [b, 0.0, 0.0] };
    let strokes = pieces(&[edge(0.0, 1.0), edge(0.5, 1.0000004), edge(2.0, 2.000000001)], &[], &[]);
    assert!(strokes.iter().all(|stroke| (stroke.b[0] - stroke.a[0]).hypot(stroke.b[1] - stroke.a[1]) >= 1e-5), "{strokes:?}");
    assert_eq!(strokes.len(), 1, "the second edge adds nothing but a sliver, the third is no stroke");
}

#[semio_framework_async_macros::async_test]
async fn a_sliver_at_the_end_of_an_outline_joins_its_neighbour_and_an_isolated_one_is_dropped() {
    let piece = |a: f64, b: f64, element: &str| Piece { element: element.into(), a: [a, 0.0], b: [b, 0.0], visible: true };
    let strokes = joined(vec![piece(0.0, 1.0, "long"), piece(1.0, 1.00003, "other"), piece(2.0, 2.00003, "alone")], MIN_STROKE);
    assert_eq!(strokes.len(), 1, "{strokes:?}");
    assert_eq!((strokes[0].element.as_str(), strokes[0].a, strokes[0].b), ("long", [0.0, 0.0], [1.00003, 0.0]));
    let tiny = joined(vec![piece(0.0, 1.0, "long"), piece(1.0, 1.00005, "other")], MIN_STROKE);
    assert_eq!((tiny.len(), tiny[0].b), (1, [1.00005, 0.0]), "the sliver lengthens the stroke it touches");
}

#[semio_framework_async_macros::async_test]
async fn no_stroke_of_a_view_is_shorter_than_the_shortest_stroke_whatever_its_scale() {
    for scale in [50, 100, 1000] {
        for view in [south(), View::through("b", "A", ViewKind::Section, plane((-2.0, 2.0), (8.0, 2.0)))] {
            let drawing = drawn(&with(room(), "v", View { detail: DetailLevel::Fine, scale, ..view }), "v");
            for line in drawing.lines.polylines.iter().filter(|line| line.kind == PlanKind::Edge) {
                let length: f64 = line.vertices.windows(2).map(|pair| (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y)).sum();
                assert!(length >= MIN_STROKE, "{length} m at 1:{scale}");
            }
        }
    }
}

fn detail_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🔍️detail.json")).expect("fixture")
}

fn detailed() -> ModelSnapshot {
    let [x0, y0, x1, y1]: [f64; 4] = serde_json::from_value(detail_fixture()["frame"].clone()).expect("frame");
    let plan = View::of_storey("b", "Ground", ViewKind::Plan, "g");
    let detail = View { detail_of: Some("p".into()), scale: 20, crop: Some(ViewCrop { min: Point2 { x: x0, y: y0 }, max: Point2 { x: x1, y: y1 } }), ..View::standard("b", "Corner", ViewKind::Plan) };
    with(with(with(room(), "p", plan), "d", detail), "v", south())
}

#[semio_framework_async_macros::async_test]
async fn a_detail_view_draws_its_parent_cut_at_its_crop() {
    let [x0, y0, x1, y1]: [f64; 4] = serde_json::from_value(detail_fixture()["frame"].clone()).expect("frame");
    let lines = drawn(&detailed(), "d").lines;
    let inside = |x: f64, y: f64| x >= x0 - 1e-6 && x <= x1 + 1e-6 && y >= y0 - 1e-6 && y <= y1 + 1e-6;
    assert!(!lines.regions.is_empty() && lines.storey == "g", "the detail takes the storey of its parent");
    assert!(lines.regions.iter().all(|region| region.outer.iter().all(|vertex| inside(vertex.x, vertex.y))), "nothing of a cut region leaves the frame");
}

#[semio_framework_async_macros::async_test]
async fn paper_millimetres_follow_the_scale_of_the_view() {
    let fixture = detail_fixture();
    let paper = fixture["paper_mm"].as_f64().expect("paper");
    for case in fixture["text_heights"].as_array().expect("cases") {
        let scale = u32::try_from(case["scale"].as_u64().expect("scale")).expect("scale");
        assert!(close(semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::annotation_layout::paper_metres(paper, scale), case["metres"].as_f64().expect("metres")), "{case}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_marker_reads_the_name_of_its_view_or_its_place_on_a_sheet() {
    let fixture = detail_fixture();
    let mut snapshot = detailed();
    let read = |snapshot: &ModelSnapshot| drawn(snapshot, "p").lines.texts.into_iter().find(|text| text.kind == PlanKind::ViewMarker && text.element == "v").map(|text| text.label);
    assert_eq!(read(&snapshot).as_deref(), fixture["labels"]["unplaced"].as_str());
    let number = fixture["sheet"].as_str().expect("sheet");
    snapshot.sheets.cold_insert("sh".into(), Sheet::standard(number, "Plans"));
    snapshot.viewports.cold_insert("vp".into(), Viewport::standard("sh", "v", Point2 { x: 10.0, y: 10.0 }));
    assert_eq!(read(&snapshot).as_deref(), fixture["labels"]["placed"].as_str());
    assert!(drawn(&snapshot, "p").lines.polylines.iter().any(|line| line.kind == PlanKind::ViewMarker && line.element == "d"), "the frame of the detail is drawn in its parent");
}

#[semio_framework_async_macros::async_test]
async fn a_window_of_a_sheet_holds_the_view_notes_at_every_scale_it_is_printed_at() {
    let fixture = detail_fixture();
    let note = &fixture["note"];
    let at = |key: &str| note[key].as_f64().expect("a number");
    let mut snapshot = detailed();
    snapshot.annotation_styles.cold_insert("s".into(), AnnotationStyle { name: "Plan".into(), text_height: fixture["paper_mm"].as_f64().expect("paper"), terminator: Terminator::Tick, unit: DimensionUnit::Metre, precision: 2, mark_size: 1.5, gap: 1.0, overshoot: 2.0 });
    snapshot.text_notes.cold_insert("n".into(), TextNote { on: AnnotationHost::View { view: "d".into() }, position: Point2 { x: at("x"), y: at("y") }, text: "Far note".into(), rotation: 0.0, style: "s".into() });
    let printed = u32::try_from(note["printed"].as_u64().expect("a scale")).expect("a scale");
    snapshot.sheets.cold_insert("sh".into(), Sheet::standard("A-101", "Plans"));
    snapshot.viewports.cold_insert("vp".into(), Viewport { scale: printed, ..Viewport::standard("sh", "d", Point2 { x: 10.0, y: 10.0 }) });
    let drawing = drawn(&snapshot, "d");
    let height = |lines: &PlanLinework| lines.texts.iter().find(|text| text.element == "n").expect("the note").height;
    for (lines, scale) in [(&drawing.lines, drawing.scale), (drawing.at(printed), printed)] {
        assert!(close(height(lines), f64::from(scale) * fixture["paper_mm"].as_f64().expect("paper") / 1000.0), "1:{scale}");
        assert!(lines.bounds.max_x > at("x") && lines.bounds.max_y >= at("y") + height(lines) - 1e-9, "the note lies inside the bounds at 1:{scale}");
    }
}

#[semio_framework_async_macros::async_test]
async fn crop_keeps_the_extent_of_curved_paths_and_regions() {
    use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::plan_linework::{PlanBounds, PlanPolyline, PlanRegion, PlanVertex};
    use semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::view_linework::filters::crop_plan;
    use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::view_linework::clip::Rect;

    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("curved-crop.json")).unwrap();
    for case in cases {
        let frame: [f64; 4] = serde_json::from_value(case["frame"].clone()).unwrap();
        let vertices: Vec<[f64; 3]> = serde_json::from_value(case["vertices"].clone()).unwrap();
        let vertices: Vec<_> = vertices.into_iter().map(|[x, y, bulge]| PlanVertex { x, y, bulge }).collect();
        let keep = case["visible"].as_bool().unwrap();
        let id = case["name"].as_str().unwrap();
        let mut lines = PlanLinework { storey: "s".into(), cut_height: 1.0, cut_elevation: 1.0, regions: Vec::new(), polylines: Vec::new(), texts: Vec::new(), bounds: PlanBounds::default() };
        if case["kind"].as_str() == Some("region") {
            lines.regions.push(PlanRegion { id: id.into(), element: id.into(), kind: PlanKind::WallCut, style: PlanStyle::Cut, outer: vertices, holes: Vec::new() });
        } else {
            let closed = case["closed"].as_bool().unwrap();
            lines.polylines.push(PlanPolyline { id: id.into(), element: id.into(), kind: PlanKind::WallOutline, style: PlanStyle::Projection, closed, vertices });
        }
        let [x0, y0, x1, y1] = frame;
        let result = crop_plan(lines, &Rect { x0, y0, x1, y1 });
        assert_eq!(result.regions.len() + result.polylines.len(), usize::from(keep), "{id}");
    }
}
