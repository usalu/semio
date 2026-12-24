//! 🎨️ Fillet and chamfer of picked solid edges against the shared session fixture
//! (`🎬️interaction-spec/🧪️tests/🧫️fixtures/🎨️edge-blends`): the record a pick assigns, the outline a size draws, and the
//! commit, whose edges are the drawn ones and whose object keeps its id and place.
//! @see [`super::super::edge_blends`]

use super::*;
use super::super::edge_blends::{analyse, record};
use super::super::results::derived_results;
use super::super::scene::{cross, norm, sub};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle};
use semio_framework_test_fixtures::fixture_path;
use semio_s_artifact_cad_cad_interaction_spec::EdgeBlendShape;

type Point = [f64; 3];

fn fixture() -> DslValue {
    let raw = std::fs::read_to_string(fixture_path!("../../../../../../../../../🎬️interaction-spec/🧪️tests/🧫️fixtures/🎨️edge-blends/🔣️.json")).expect("shared fixture");
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&raw, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("json"))
}

fn rows<'a>(value: &'a DslValue, key: &str) -> &'a [DslValue] {
    value.get(key).and_then(DslValue::as_array).unwrap_or_default()
}

fn text<'a>(value: &'a DslValue, key: &str) -> &'a str {
    value.get(key).and_then(DslValue::as_str).unwrap_or_else(|| panic!("no {key} in {value:?}"))
}

fn number(value: &DslValue, key: &str) -> f64 {
    value.get(key).and_then(DslValue::as_f64).unwrap_or_else(|| panic!("no {key} in {value:?}"))
}

fn at(value: &DslValue) -> Point {
    let axis = |index: usize| value.as_array().and_then(|axes| axes.get(index)).and_then(DslValue::as_f64).unwrap_or(0.0);
    [axis(0), axis(1), axis(2)]
}

fn extruded(kernel: &mut Brep, outline: &DslValue, low: f64, height: f64) -> GeometryHandle {
    let ring: Vec<Point> = outline.as_array().expect("outline").iter().map(|corner| [at(corner)[0], at(corner)[1], low]).collect();
    let face = kernel.planar_face_from_points(&ring).expect("outline face");
    kernel.extrude(&face, [0.0, 0.0, 1.0], height).expect("prism")
}

fn boxed(kernel: &mut Brep, origin: Point, size: Point) -> GeometryHandle {
    let solid = kernel.box_prim(size[0], size[1], size[2]).expect("box");
    kernel.translate(&solid, origin).expect("placed box")
}

fn solid(kernel: &mut Brep, spec: &DslValue) -> GeometryHandle {
    if let Some(without) = spec.get("without") {
        let body = boxed(kernel, [0.0; 3], at(spec.get("size").expect("size")));
        let tool = boxed(kernel, at(without.get("origin").expect("origin")), at(without.get("size").expect("size")).map(|side| side + 1.0));
        return kernel.cut(&body, &tool).expect("notch");
    }
    let height = number(spec, "height");
    let body = extruded(kernel, spec.get("outline").expect("outline"), 0.0, height);
    rows(spec, "holes").iter().fold(body, |body, hole| {
        let tool = extruded(kernel, hole, -1.0, height + 2.0);
        kernel.cut(&body, &tool).expect("opening")
    })
}

fn scene_of(value: &DslValue) -> CommitScene {
    rows(value, "objects").iter().fold(CommitScene::new(Vec::new(), None), |scene, row| {
        let id = text(row, "id").to_string();
        let name = CadObjectName::literal(&id);
        if let Some(points) = row.get("points").and_then(DslValue::as_array) {
            let run = super::super::wires::line_run(&points.iter().map(at).collect::<Vec<_>>(), false);
            return scene.with_created(&[super::super::wires::curve_object(text(row, "typology"), name, &run, &|_| id.clone()).expect("curve")]);
        }
        if let Some(spec) = row.get("solid") {
            let mut kernel = Brep::new();
            let shape = solid(&mut kernel, spec);
            return scene.with_created(&derived_results(&mut kernel, &[shape], text(row, "typology"), &name, &|_| id.clone()).expect("derived solid"));
        }
        let yaw = row.get("yaw").and_then(DslValue::as_f64).unwrap_or(0.0);
        let object = CadObject { id: id.clone(), label: name, typology: text(row, "typology").into(), visible: true, locked: false, origin: at(row.get("origin").expect("origin")), orientation: Some([0.0, 0.0, (yaw * 0.5).sin(), (yaw * 0.5).cos()]), scale: None, mesh_url: None, extent: Some(at(row.get("extent").expect("extent"))), solid_handle: None, primitives: Vec::new(), styling: Default::default() };
        scene.with_created(&[CreatedObject { object, geometry: None, attributes: Vec::new() }])
    })
}

fn gap(point: Point, from: Point, to: Point) -> f64 {
    let span = sub(to, from);
    let squared = span.iter().map(|side| side * side).sum::<f64>();
    let share = if squared > 0.0 { (0..3).map(|axis| (point[axis] - from[axis]) * span[axis]).sum::<f64>() / squared } else { 0.0 }.clamp(0.0, 1.0);
    norm(sub(point, std::array::from_fn(|axis| from[axis] + span[axis] * share)))
}

/// 🎯️ The id this engine gives the edge or face the fixture names by a point on it.
fn picked(scene: &CommitScene, pick: &DslValue) -> String {
    let (object, kind) = (text(pick, "object"), text(pick, "kind"));
    if kind == "object" || scene.object(object).is_some_and(|object| super::super::scene::operand_kind(object) == super::super::scene::OperandKind::Curve) {
        return object.to_string();
    }
    let point = at(pick.get("at").expect("at"));
    let inside = |triangle: &[Point]| {
        let area = |a: Point, b: Point, c: Point| norm(cross(sub(b, a), sub(c, a)));
        (area(point, triangle[0], triangle[1]) + area(point, triangle[1], triangle[2]) + area(point, triangle[2], triangle[0]) - area(triangle[0], triangle[1], triangle[2])).abs() < 1e-3
    };
    (0..256)
        .map(|index| format!("{object}.{kind}.{index}"))
        .find(|id| scene.component(id).is_some_and(|component| if kind == "face" { component.points.chunks_exact(3).any(inside) } else { component.points.chunks_exact(2).any(|pair| gap(point, pair[0], pair[1]) < 1e-3) }))
        .unwrap_or_else(|| panic!("nothing picked by {pick:?}"))
}

fn near(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1e-5, "{what}: {got}, expected {want}");
}

fn shape_of(case: &DslValue) -> EdgeBlendShape {
    if text(case, "shape") == "fillet" { EdgeBlendShape::Fillet } else { EdgeBlendShape::Chamfer }
}

#[semio_framework_async_macros::async_test]
async fn picked_edges_answer_what_their_blend_allows() {
    let fixture = fixture();
    let scenes = fixture.get("scenes").expect("scenes");
    for case in rows(&fixture, "cases") {
        let name = text(case, "name");
        let scene = scene_of(scenes.get(text(case, "scene")).expect("scene"));
        let ids: Vec<String> = rows(case, "picks").iter().map(|pick| picked(&scene, pick)).collect();
        let expect = case.get("expect").filter(|expect| !expect.is_null());
        let Some(expect) = expect else {
            assert!(ids.is_empty(), "{name}: only an empty pick answers nothing");
            continue;
        };
        let analysis = analyse(&scene, &ids, shape_of(case));
        let assigned = record(&ids, &analysis);
        if let Some(code) = expect.get("refused").and_then(DslValue::as_str) {
            assert_eq!(assigned.get("refused").and_then(DslValue::as_str), Some(code), "{name}");
            assert!(assigned.get("reason").and_then(|reason| reason.get("de")).and_then(DslValue::as_str).is_some_and(|reason| !reason.is_empty()), "{name}: a localized reason");
            continue;
        }
        let blend = analysis.unwrap_or_else(|refused| panic!("{name}: {refused:?}"));
        for figure in ["count", "length", "outward", "inward", "largest"] {
            near(number(&assigned, figure), number(expect, figure), &format!("{name}: {figure}"));
        }
        let (grip, wanted) = (assigned.get("grip").expect("grip"), expect.get("grip").expect("expected grip"));
        near(number(grip, "perSize"), number(wanted, "perSize"), name);
        for part in ["origin", "direction"] {
            assert!(norm(sub(at(grip.get(part).expect(part)), at(wanted.get(part).expect(part)))) < 1e-5, "{name}: grip {part} {grip:?}, expected {wanted:?}");
        }
        let lines = blend.outline(number(case, "size")).unwrap_or_default();
        assert_eq!(lines.is_empty(), rows(expect, "lines").is_empty(), "{name}: an outline only for an allowed size");
        for line in rows(expect, "lines") {
            let ends = line.as_array().map(|ends| [at(&ends[0]), at(&ends[1])]).expect("line");
            let same = |drawn: &Vec<Point>| [(0, 1), (1, 0)].iter().any(|(from, to)| norm(sub(drawn[0], ends[*from])) < 1e-5 && norm(sub(drawn[drawn.len() - 1], ends[*to])) < 1e-5);
            assert!(lines.iter().any(same), "{name}: the line {ends:?} is drawn");
        }
    }
}

/// 🏁️ Picks, sizes and commits through the shipped tool: the solid keeps its id and frame, loses the volume of the rounded edge,
/// and every drawn point lies on an edge of what was built.
#[semio_framework_async_macros::async_test]
async fn a_solid_is_blended_in_place_by_the_shipped_tools() {
    for (interaction, shape, removed) in [("edit.fillet", EdgeBlendShape::Fillet, 0.04 * (1.0 - std::f64::consts::FRAC_PI_4) * 4.0), ("edit.chamfer", EdgeBlendShape::Chamfer, 0.04 * 0.5 * 4.0)] {
        let yaw: f64 = 0.5;
        let object = CadObject { id: "block".into(), label: CadObjectName::literal("block"), typology: "building.building.slab".into(), visible: true, locked: false, origin: [1.0, 2.0, 3.0], orientation: Some([0.0, 0.0, (yaw * 0.5).sin(), (yaw * 0.5).cos()]), scale: None, mesh_url: None, extent: Some([4.0, 3.0, 2.0]), solid_handle: None, primitives: Vec::new(), styling: Default::default() };
        let scene = CommitScene::new(vec![object.clone()], None);
        let local = [2.0, 0.0, 2.0];
        let world: Point = [1.0 + local[0] * yaw.cos() - local[1] * yaw.sin(), 2.0 + local[0] * yaw.sin() + local[1] * yaw.cos(), 3.0 + local[2]];
        let pick = DslValue::object([("object".to_string(), DslValue::String("block".into())), ("kind".to_string(), DslValue::String("edge".into())), ("at".to_string(), vec3_json(world))]);
        let id = picked(&scene, &pick);
        let mut session = start_session(interaction, CadPaneId::Shape).expect("session");
        attach_scene(&mut session, std::sync::Arc::new(SceneIndex::build(&scene)));
        assert!(apply_event(&mut session, "start", None));
        pick_for_tool(&mut session, &scene, &id, None);
        assert!(apply_event(&mut session, "confirm", None), "{interaction}: an allowed edge can be sized");
        let field = if shape == EdgeBlendShape::Fillet { "set.radius" } else { "set.distance" };
        assert!(apply_event(&mut session, field, Some(&DslValue::float(0.2))));
        let drawn: Vec<Point> = preview_display_items(&session, Terminology::Native, Locale::En).iter().filter(|item| item.get("kind").and_then(DslValue::as_str) == Some("blend-outline")).flat_map(|item| rows(item, "lines")).flat_map(|line| line.as_array().unwrap_or_default()).map(at).collect();
        assert!(!drawn.is_empty(), "{interaction}: the new edges are drawn");
        assert!(apply_event(&mut session, "confirm", None), "{interaction}: the size fits");
        let Some(CommitOutcome::Replace(replacement)) = commit_session(&mut Brep::new(), &session, &scene, 0, |prefix| format!("{prefix}-new")) else { panic!("{interaction}: a replacement") };
        assert_eq!(replacement.consumed, vec!["block".to_string()]);
        let built = &replacement.created[0];
        assert_eq!((built.object.id.as_str(), built.object.typology.as_str(), built.object.orientation), ("block", object.typology.as_str(), object.orientation), "{interaction}");
        assert!(norm(sub(built.object.origin, object.origin)) < 1e-6 && built.object.extent.is_some_and(|extent| norm(sub(extent, [4.0, 3.0, 2.0])) < 1e-5), "{interaction}: {:?}", built.object);
        let after = scene.with_created(&replacement.created);
        let mut kernel = Brep::new();
        let solid = after.solid_operands(&mut kernel, &["block".to_string()]).expect("one solid").remove(0);
        let volume = kernel.volume(&solid).expect("volume");
        assert!((volume - (24.0 - removed)).abs() < 1e-4, "{interaction}: volume {volume}");
        let edges = kernel.deconstruct_sync(&solid).expect("topology").edges;
        for point in drawn {
            let apart = edges.iter().map(|edge| kernel.closest_point_sync(edge, point).expect("edge distance").distance).fold(f64::INFINITY, f64::min);
            assert!(apart < 1e-5, "{interaction}: the drawn point {point:?} is {apart} from the built edges");
        }
    }
}

/// 🔙 Going back forgets the picks, so the next click starts a new set.
#[semio_framework_async_macros::async_test]
async fn going_back_while_picking_forgets_the_picks() {
    let mut session = start_session("edit.trim", CadPaneId::Shape).expect("session");
    assert!(apply_event(&mut session, "start", None));
    pick_for_tool(&mut session, &CommitScene::default(), "a", None);
    assert!(apply_event(&mut session, "undo.pick", None));
    assert!(picks_operands(&session), "the document selection stays out");
    pick_for_tool(&mut session, &CommitScene::default(), "b", None);
    assert_eq!(tool_pick(&session).map(|(_, picked)| picked), Some(vec!["b".to_string()]));
}
