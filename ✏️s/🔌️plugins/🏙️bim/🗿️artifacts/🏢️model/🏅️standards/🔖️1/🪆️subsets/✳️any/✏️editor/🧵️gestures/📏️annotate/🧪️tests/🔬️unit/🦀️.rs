use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Modifiers, ToolEvent};
use semio_s_artifact_bim_model_bim::editor::bim::fixture::room;
use semio_s_artifact_bim_model_bim::editor::bim::fixture::Rig;
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::annotation_layout::StoreyAnnotations;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{AnchorEnd, AnnotationAnchor, Point2, TagCategory, WallSide};
use semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use protocol::Inference;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::Surface;
use semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::annotation_layout::{dimensions, Inputs};
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::{ViewKind, ViewPlane};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::View;

fn annotations(rig: &Rig) -> StoreyAnnotations {
    ModelInference::infer(&rig.snapshot).expect("infers").annotations.remove("st-ground").expect("the storey is annotated")
}

fn shifted(rig: &mut Rig, x: f64, y: f64) {
    let pointer = rig.pointer(x, y, Modifiers { shift: true, ..Modifiers::default() });
    rig.send(ToolEvent::Down(pointer));
}

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() < 1e-9
}

#[semio_framework_async_macros::async_test]
async fn a_dimension_is_two_anchors_and_a_place_and_the_first_one_creates_the_standard_style() {
    let mut rig = Rig::plan("dimension", room());
    assert!(rig.click(0.0, 0.0).mutations.is_empty() && rig.click(4.0, 0.0).mutations.is_empty(), "picking anchors writes nothing");
    let step = rig.click(4.0, -1.0);
    let [ModelMutation::CreateAnnotationStyle(style), ModelMutation::CreateDimension(create)] = step.mutations.as_slice() else { panic!("the style and the dimension: {:?}", step.mutations) };
    assert_eq!((create.dimension.style.as_str(), create.dimension.on.id(), create.dimension.anchors.len()), (style.id.as_str(), "st-ground", 2));
    assert!(close(create.dimension.angle, 0.0) && close(create.dimension.offset, -1.0), "the line passes the pointer, one metre below the first anchor: {:?}", create.dimension);
    assert!(matches!(create.dimension.anchors[0], AnnotationAnchor::WallEnd { end: AnchorEnd::Start, .. }), "the first click is on a wall end: {:?}", create.dimension.anchors[0]);
    let set = annotations(&rig);
    assert!(close(set.dimensions.values().next().expect("one dimension").total, 4.0), "from the wall end to the point 4 m along the wall");
    rig.click(0.0, 0.0);
    rig.click(8.0, 0.0);
    let second = rig.click(4.0, -1.5);
    assert!(matches!(second.mutations.as_slice(), [ModelMutation::CreateDimension(_)]), "the style exists now: {:?}", second.mutations);
}

#[semio_framework_async_macros::async_test]
async fn two_wall_faces_measure_the_clear_distance_across_them() {
    let mut rig = Rig::plan("dimension", room());
    rig.click(4.0, 0.15);
    rig.click(4.0, 5.85);
    let step = rig.click(6.0, 3.0);
    let Some(ModelMutation::CreateDimension(create)) = step.mutations.last() else { panic!("a dimension: {:?}", step.mutations) };
    assert!(matches!(create.dimension.anchors[0], AnnotationAnchor::WallFace { side: WallSide::Left, .. }) && matches!(create.dimension.anchors[1], AnnotationAnchor::WallFace { side: WallSide::Left, .. }), "{:?}", create.dimension.anchors);
    assert!(close(create.dimension.angle, std::f64::consts::FRAC_PI_2), "across the first face: {}", create.dimension.angle);
    let layout = annotations(&rig).dimensions.values().next().cloned().expect("one dimension");
    assert!(layout.complete && (layout.total - 5.7).abs() < 1e-9, "the clear width of the room: {}", layout.total);
}

#[semio_framework_async_macros::async_test]
async fn shift_chains_more_anchors_onto_one_dimension() {
    let mut rig = Rig::plan("dimension", room());
    rig.click(0.0, 0.0);
    shifted(&mut rig, 2.0, 0.0);
    let waiting = rig.click(8.0, 0.0);
    assert!(waiting.mutations.is_empty(), "the unshifted click ends the picks and waits for the place");
    let step = rig.click(4.0, -1.0);
    let Some(ModelMutation::CreateDimension(create)) = step.mutations.last() else { panic!("a dimension") };
    assert_eq!(create.dimension.anchors.len(), 3, "the shifted click chained one more anchor: {:?}", create.dimension.anchors);
}

#[semio_framework_async_macros::async_test]
async fn enter_ends_the_picks_and_escape_forgets_them() {
    let mut rig = Rig::plan("dimension", room());
    rig.click(0.0, 0.0);
    shifted(&mut rig, 3.0, 3.0);
    rig.finish();
    let step = rig.click(1.0, 4.0);
    assert!(matches!(step.mutations.last(), Some(ModelMutation::CreateDimension(_))), "Enter fixed the anchors, the next click placed the line");
    rig.click(0.0, 0.0);
    rig.escape();
    rig.click(8.0, 0.0);
    assert!(rig.click(4.0, 1.0).mutations.is_empty(), "escape dropped the first anchor, so this click is a first pick again");
}

#[semio_framework_async_macros::async_test]
async fn the_preview_reads_the_value_the_dimension_will_print() {
    let mut rig = Rig::plan("dimension", room());
    rig.click(0.0, 0.0);
    rig.mv(8.0, 0.0);
    assert!(rig.preview.marks.iter().any(|mark| mark.text == "8.00"), "the live value follows the pointer: {:?}", rig.preview.marks);
}

#[semio_framework_async_macros::async_test]
async fn a_tag_names_the_element_under_the_pointer_and_stays_beside_it() {
    let mut rig = Rig::plan("tag", room());
    let step = rig.click(3.0, 0.05);
    let [ModelMutation::CreateAnnotationStyle(_), ModelMutation::CreateTag(create)] = step.mutations.as_slice() else { panic!("a style and a tag: {:?}", step.mutations) };
    assert_eq!((create.tag.element.as_str(), create.tag.category), ("w-south", TagCategory::Name));
    assert!(close(create.tag.offset.x, -1.0) && close(create.tag.offset.y, 0.05), "the offset is measured from the middle of the wall: {:?}", create.tag.offset);
    assert!(rig.click(50.0, 50.0).mutations.is_empty(), "nothing under the pointer, nothing tagged");
    assert_eq!(annotations(&rig).tags.values().next().expect("one tag").text, "South");
}

#[semio_framework_async_macros::async_test]
async fn a_note_is_written_where_it_is_clicked() {
    let mut rig = Rig::plan("text-note", room());
    let step = rig.click(2.0, 2.0);
    let Some(ModelMutation::CreateTextNote(create)) = step.mutations.last() else { panic!("a note: {:?}", step.mutations) };
    assert_eq!((create.text_note.position, create.text_note.text.as_str(), create.text_note.rotation), (Point2 { x: 2.0, y: 2.0 }, "Text note 1", 0.0));
}

#[semio_framework_async_macros::async_test]
async fn a_leader_points_at_a_face_and_places_its_text_beside_the_tip() {
    let mut rig = Rig::plan("leader", room());
    assert!(rig.click(4.0, -0.15).mutations.is_empty(), "the first click only picks what to point at");
    let step = rig.click(5.0, -1.15);
    let Some(ModelMutation::CreateLeader(create)) = step.mutations.last() else { panic!("a leader: {:?}", step.mutations) };
    assert!(matches!(create.leader.anchor, AnnotationAnchor::WallFace { side: WallSide::Right, .. }), "{:?}", create.leader.anchor);
    assert!(close(create.leader.offset.x, 1.0) && close(create.leader.offset.y, -1.0), "{:?}", create.leader.offset);
    let leader = annotations(&rig).leaders.values().next().cloned().expect("one leader");
    assert!(leader.reason.is_none() && close(leader.at.at.x, 5.0) && close(leader.at.at.y, -1.15));
}

#[semio_framework_async_macros::async_test]
async fn in_a_section_the_annotations_belong_to_the_view_and_anchor_at_free_points() {
    let table: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("the section table");
    let view = table["view"].as_str().expect("a view");
    let point = |value: &serde_json::Value| Point2 { x: value["x"].as_f64().expect("x"), y: value["y"].as_f64().expect("y") };
    let plane = ViewPlane { start: point(&table["plane"]["start"]), end: point(&table["plane"]["end"]) };
    for case in table["cases"].as_array().expect("cases") {
        let utility = case["utility"].as_str().expect("a utility");
        let mut model = room();
        let building = model.storeys.get("st-ground").expect("the ground storey").building.clone();
        model.views.cold_insert(view.into(), View::through(&building, "South", ViewKind::Section, plane));
        let mut rig = Rig::on(utility, model, Surface::Section { start: [plane.start.x, plane.start.y], end: [plane.end.x, plane.end.y] });
        rig.on_view = Some(view.into());
        for click in case["clicks"].as_array().expect("clicks") {
            rig.click(click[0].as_f64().expect("u"), click[1].as_f64().expect("v"));
        }
        let hosts: Vec<&str> = rig.snapshot.dimensions.values().map(|row| row.on.id()).chain(rig.snapshot.text_notes.values().map(|row| row.on.id())).chain(rig.snapshot.leaders.values().map(|row| row.on.id())).collect();
        assert_eq!(hosts, [view], "{utility}: one annotation of the view");
        if let Some(total) = case["total"].as_f64() {
            let row = rig.snapshot.dimensions.values().next().expect("a dimension");
            assert!(row.anchors.iter().all(|anchor| matches!(anchor, AnnotationAnchor::Point { .. })), "{:?}", row.anchors);
            let layout = dimensions::layout_of(&rig.snapshot, &Inputs { layouts: Default::default() }, row, 100);
            assert!(close(layout.total, total), "{utility}: {}", layout.total);
        }
    }
}

fn scanned_anchor(ctx: &semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::ToolContext<'_>, at: [f64; 2], reach: f64) -> Option<(AnnotationAnchor, [f64; 2])> {
    use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::Axis;
    let mut best: Option<(u8, f64, AnnotationAnchor, [f64; 2])> = None;
    let d = |a: [f64; 2], b: [f64; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    let seg = |a: [f64; 2], b: [f64; 2], p: [f64; 2]| {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx * dx + dy * dy;
        let t = if l == 0.0 { 0.0 } else { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l).clamp(0.0, 1.0) };
        d(p, [a[0] + t * dx, a[1] + t * dy])
    };
    let mut offer = |rank: u8, distance: f64, anchor: AnnotationAnchor, marked: [f64; 2]| {
        if distance <= reach && best.as_ref().is_none_or(|(held, nearest, ..)| rank < *held || (rank == *held && distance < *nearest)) {
            best = Some((rank, distance, anchor, marked));
        }
    };
    let storey = ctx.storey()?;
    let snapshot = ctx.snapshot;
    let p2 = |p: Point2| [p.x, p.y];
    for (id, wall) in snapshot.walls.iter().filter(|(_, wall)| wall.storey == storey) {
        let (Axis::Line { start, end } | Axis::Arc { start, end, .. }) = &wall.axis;
        offer(0, d(at, p2(*start)), AnnotationAnchor::WallEnd { wall: id.clone(), end: AnchorEnd::Start }, p2(*start));
        offer(0, d(at, p2(*end)), AnnotationAnchor::WallEnd { wall: id.clone(), end: AnchorEnd::End }, p2(*end));
    }
    for (id, column) in snapshot.columns.iter().filter(|(_, column)| column.storey == storey) {
        offer(1, d(at, p2(column.position)), AnnotationAnchor::ColumnCentre { column: id.clone() }, p2(column.position));
    }
    for (id, frame) in ctx.inference.opening_frames.iter().filter(|(id, frame)| frame.host_length > 0.0 && semio_s_artifact_bim_model_entities::editor::bim::entities::storey_of(snapshot, id).as_deref() == Some(storey)) {
        offer(2, d(at, p2(frame.point)), AnnotationAnchor::OpeningCentre { opening: id.clone() }, p2(frame.point));
    }
    let building = snapshot.storeys.get(storey).map(|row| row.building.as_str());
    for (id, grid) in snapshot.grids.iter().filter(|(_, grid)| Some(grid.building.as_str()) == building) {
        offer(3, seg(p2(grid.start), p2(grid.end), at), AnnotationAnchor::Grid { grid: id.clone() }, at);
    }
    for (id, wall) in snapshot.walls.iter().filter(|(_, wall)| wall.storey == storey) {
        let Some(layout) = ctx.inference.wall_layout.get(id).filter(|layout| !layout.footprint.is_empty()) else { continue };
        for (side, face) in [(WallSide::Left, layout.left_face), (WallSide::Right, layout.right_face)] {
            if face.bulge == 0.0 && !matches!(wall.axis, Axis::Arc { .. }) {
                offer(4, seg([face.start.x, face.start.y], [face.end.x, face.end.y], at), AnnotationAnchor::WallFace { wall: id.clone(), side }, at);
            }
        }
    }
    best.map(|(_, _, anchor, marked)| (anchor, marked))
}

#[semio_framework_async_macros::async_test]
async fn the_anchor_index_anchors_where_the_scan_of_the_storey_anchors() {
    use semio_s_artifact_bim_model_coordination::editor::bim::gestures::annotate::AnchorIndex;
    use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::{Surface, ToolContext};
    let mut snapshot = room();
    snapshot.grids.cold_insert("g-a".into(), semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::GridLine { building: "bldg-1".into(), label: "A".into(), start: Point2 { x: -1.0, y: 3.0 }, end: Point2 { x: 9.0, y: 3.0 } });
    let inference = semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::with_inference(None, &snapshot, |inference| inference.clone());
    let context = ToolContext::new(&snapshot, &inference, Surface::Plan { storey: "st-ground".into() }, "seed");
    let index = AnchorIndex::of(&context, "st-ground");
    for reach in [0.02, 0.1, 0.6, 2.0] {
        for step_x in -6..=40 {
            for step_y in -6..=30 {
                let at = [step_x as f64 * 0.25 + 0.009, step_y as f64 * 0.25 - 0.006];
                assert_eq!(index.best(at, reach).0, scanned_anchor(&context, at, reach), "reach {reach} at {at:?}");
            }
        }
    }
}
