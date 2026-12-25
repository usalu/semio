use super::*;
use semio_os_kernel::command::ColdMutation;
use semio_os_kernel::{ColdMutationDiff, OpBinary, OpText};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody;
use serde_json::Value;

const FIXTURES: &str = include_str!("../🧫️fixtures/🔣️.json");

fn empty() -> DwgSnapshot {
    DwgSnapshot::from_drawing(&semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::DwgDrawing { layers: Vec::new(), entities: Vec::new(), extmin: [0.0; 3], extmax: [10.0, 10.0, 0.0] }).expect("new document")
}

fn step(snapshot: &mut DwgSnapshot, mutation: &DwgMutation) {
    let outcome = mutation.diff(snapshot);
    *snapshot = semio_os_kernel::apply_diff_cold(outcome.diff(), snapshot).expect("diff applies");
}

fn encodes(snapshot: &DwgSnapshot) {
    let bytes = semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::encode_dwg(snapshot).unwrap_or_else(|error| panic!("the edited drawing encodes: {error}"));
    let decoded = semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::decode_dwg(&bytes).expect("the written file decodes");
    let sorted = |snapshot: &DwgSnapshot| {
        let mut objects = snapshot.drawing.objects.clone();
        objects.sort_by_key(|object| object.handle);
        objects
    };
    let (written, read) = (sorted(snapshot), sorted(&decoded));
    assert_eq!(read.len(), written.len(), "object count survives the file");
    for (read, written) in read.iter().zip(&written) {
        assert_eq!(read, written, "object {:#x} survives the file", written.handle);
    }
    assert_eq!(decoded.drawing.layers, snapshot.drawing.layers);
}

/// ⚖️ Applies an edit and asserts the laws: codecs round-trip its mutations, the inverse restores the original and the result survives the file.
fn committed(before: &DwgSnapshot, edit: DwgEditResult) -> (DwgSnapshot, Vec<u64>) {
    let edit = edit.expect("the operation succeeds");
    let mut after = before.clone();
    let mut inverses = Vec::new();
    for mutation in &edit.mutations {
        assert_eq!(&DwgMutation::parse_op(&mutation.print_op()).expect("text"), mutation);
        assert_eq!(&DwgMutation::decode_op(&mutation.encode_op().expect("binary")).expect("binary"), mutation);
        inverses.push(mutation.inverse(&after).expect("inverse"));
        step(&mut after, mutation);
    }
    let mut undone = after.clone();
    for inverse in inverses.into_iter().rev() {
        for mutation in inverse.into_iter().rev() {
            step(&mut undone, &mutation);
        }
    }
    assert!(undone == *before, "the inverse restores the original drawing");
    encodes(&after);
    (after, edit.selection)
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("number")
}

fn point(value: &Value) -> [f64; 2] {
    [number(&value[0]), number(&value[1])]
}

fn model(snapshot: &DwgSnapshot) -> Vec<u64> {
    let draft = Draft::new(&snapshot.drawing, &snapshot.header);
    draft.members(draft.model_record().expect("model space")).expect("members")
}

fn body(snapshot: &DwgSnapshot, handle: u64) -> DwgEntityBody {
    Draft::new(&snapshot.drawing, &snapshot.header).entity(handle).expect("entity").clone()
}

fn draw(snapshot: &mut DwgSnapshot, shape: &Value) -> u64 {
    let (d, h, space) = (&snapshot.drawing, &snapshot.header, DwgEditSpace::Model);
    let edit = if let Some(line) = shape.get("line") {
        create_line(d, h, space, point(&line[0]), point(&line[1]))
    } else if let Some(circle) = shape.get("circle") {
        create_circle(d, h, space, point(&circle["center"]), number(&circle["radius"]))
    } else if let Some(arc) = shape.get("arc") {
        create_arc(d, h, space, point(&arc["center"]), number(&arc["radius"]), number(&arc["start"]).to_radians(), number(&arc["end"]).to_radians())
    } else {
        let polyline = &shape["polyline"];
        let vertices: Vec<DwgEditVertex> = polyline["points"].as_array().expect("points").iter().map(|vertex| DwgEditVertex { point: point(vertex), bulge: number(&vertex[2]) }).collect();
        create_polyline(d, h, space, &vertices, polyline["closed"].as_bool().expect("closed"))
    };
    let (after, selection) = committed(snapshot, edit);
    *snapshot = after;
    selection[0]
}

fn operate(snapshot: &DwgSnapshot, drawn: &[u64], operation: &Value) -> DwgEditResult {
    let (d, h) = (&snapshot.drawing, &snapshot.header);
    let (name, args) = operation.as_object().and_then(|map| map.iter().next()).expect("operation");
    let one = |key: &str| drawn[args[key].as_u64().expect("index") as usize];
    let many = |key: &str| args[key].as_array().map(|list| list.iter().map(|index| drawn[index.as_u64().expect("index") as usize]).collect::<Vec<_>>()).unwrap_or_default();
    match name.as_str() {
        "rectangle" => create_rectangle(d, h, DwgEditSpace::Model, point(&args[0]), point(&args[1])),
        "arcThrough" => create_arc_three_points(d, h, DwgEditSpace::Model, point(&args[0]), point(&args[1]), point(&args[2])),
        "move" => move_entities(d, h, &many("targets"), point(&args["delta"])),
        "copy" => copy_entities(d, h, &many("targets"), point(&args["delta"])),
        "rotate" => rotate_entities(d, h, &many("targets"), point(&args["center"]), number(&args["angle"]).to_radians()),
        "scale" => scale_entities(d, h, &many("targets"), point(&args["center"]), number(&args["factor"])),
        "mirror" => mirror_entities(d, h, &many("targets"), point(&args["axis"][0]), point(&args["axis"][1]), args["keep"].as_bool().expect("keep")),
        "offset" => offset_entity(d, h, one("target"), number(&args["distance"]), point(&args["side"])),
        "trim" => trim_entity(d, h, one("target"), &many("cutters"), point(&args["pick"])),
        "extend" => extend_entity(d, h, one("target"), &many("boundaries"), point(&args["pick"])),
        "fillet" => fillet_entities(d, h, one("first"), point(&args["firstPick"]), one("second"), point(&args["secondPick"]), number(&args["radius"])),
        "chamfer" => chamfer_entities(d, h, one("first"), point(&args["firstPick"]), one("second"), point(&args["secondPick"]), number(&args["distances"][0]), number(&args["distances"][1])),
        "break" => break_entity(d, h, one("target"), point(&args["first"]), point(&args["second"])),
        "join" => join_entities(d, h, &many("targets")),
        "explode" => explode_entities(d, h, &many("targets")),
        "reverse" => reverse_entities(d, h, &many("targets")),
        "arrayRectangular" => array_rectangular(d, h, &many("targets"), args["rows"].as_u64().expect("rows") as u32, args["columns"].as_u64().expect("columns") as u32, number(&args["spacing"][0]), number(&args["spacing"][1])),
        "arrayPolar" => array_polar(d, h, &many("targets"), point(&args["center"]), args["count"].as_u64().expect("count") as u32, number(&args["angle"]).to_radians(), true),
        "align" => align_entities(d, h, &many("targets"), [point(&args["source"][0]), point(&args["source"][1])], [point(&args["target"][0]), point(&args["target"][1])], args["scale"].as_bool().expect("scale")),
        "grip" => move_grip(d, h, one("target"), DwgEditGrip::Vertex(args["vertex"].as_u64().expect("vertex") as usize), point(&args["to"])),
        "erase" => erase_entities(d, h, &many("targets")),
        "front" => reorder_entities(d, h, &many("targets"), DwgEditOrder::Front),
        other => panic!("unknown operation {other}"),
    }
}

fn close(actual: f64, expected: f64, what: &str) {
    assert!((actual - expected).abs() < 1e-6, "{what}: {actual} != {expected}");
}

fn same_angle(actual: f64, expected: f64, what: &str) {
    let difference = (actual - expected.to_radians()).rem_euclid(std::f64::consts::TAU);
    assert!(difference < 1e-6 || std::f64::consts::TAU - difference < 1e-6, "{what}: {} != {expected}", actual.to_degrees());
}

fn matches(body: &DwgEntityBody, shape: &Value, what: &str) {
    let near = |actual: &[f64], expected: &Value| {
        close(actual[0], number(&expected[0]), what);
        close(actual[1], number(&expected[1]), what);
    };
    match body {
        DwgEntityBody::Line(line) => {
            near(&line.start, &shape["line"][0]);
            near(&line.end, &shape["line"][1]);
        }
        DwgEntityBody::Circle(circle) => {
            near(&circle.center, &shape["circle"]["center"]);
            close(circle.radius, number(&shape["circle"]["radius"]), what);
        }
        DwgEntityBody::Arc(arc) => {
            near(&arc.center, &shape["arc"]["center"]);
            close(arc.radius, number(&shape["arc"]["radius"]), what);
            same_angle(arc.start_angle, number(&shape["arc"]["start"]), what);
            same_angle(arc.end_angle, number(&shape["arc"]["end"]), what);
        }
        DwgEntityBody::LwPolyline(polyline) => {
            let expected = shape["polyline"]["points"].as_array().unwrap_or_else(|| panic!("{what}: an unexpected polyline {polyline:?}"));
            assert_eq!(polyline.vertices.len(), expected.len(), "{what}: {polyline:?}");
            assert_eq!(polyline.closed, shape["polyline"]["closed"].as_bool().expect("closed"), "{what}");
            for (vertex, expected) in polyline.vertices.iter().zip(expected) {
                near(&vertex.point, expected);
                close(vertex.bulge, number(&expected[2]), what);
            }
        }
        other => panic!("{what}: unexpected {other:?}"),
    }
}

#[test]
fn every_fixture_case_yields_its_geometry() {
    let fixtures: Value = serde_json::from_str(FIXTURES).expect("fixtures");
    for case in fixtures["cases"].as_array().expect("cases") {
        let name = case["name"].as_str().expect("name");
        let mut snapshot = empty();
        let drawn: Vec<u64> = case["draw"].as_array().expect("draw").iter().map(|shape| draw(&mut snapshot, shape)).collect();
        let (after, _) = committed(&snapshot, operate(&snapshot, &drawn, &case["operation"]));
        let members = model(&after);
        let expected = case["expected"].as_array().expect("expected");
        assert_eq!(members.len(), expected.len(), "{name}: entity count");
        for (handle, shape) in members.iter().zip(expected) {
            matches(&body(&after, *handle), shape, name);
        }
    }
}

#[test]
fn every_fixture_fault_is_refused_in_both_languages() {
    let fixtures: Value = serde_json::from_str(FIXTURES).expect("fixtures");
    for case in fixtures["faults"].as_array().expect("faults") {
        let mut snapshot = empty();
        let drawn: Vec<u64> = case["draw"].as_array().expect("draw").iter().map(|shape| draw(&mut snapshot, shape)).collect();
        let fault = operate(&snapshot, &drawn, &case["operation"]).expect_err("refused");
        assert_eq!(fault.code(), case["fault"].as_str().expect("fault"));
        assert!(!fault.label().has_blank_cell());
    }
}

#[test]
fn non_finite_input_is_refused() {
    let snapshot = empty();
    let (d, h) = (&snapshot.drawing, &snapshot.header);
    assert_eq!(create_line(d, h, DwgEditSpace::Model, [f64::NAN, 0.0], [1.0, 0.0]), Err(DwgEditFault::NonFinite));
    assert_eq!(create_circle(d, h, DwgEditSpace::Model, [0.0, 0.0], f64::INFINITY), Err(DwgEditFault::NonFinite));
    assert_eq!(create_circle(d, h, DwgEditSpace::Model, [0.0, 0.0], -1.0), Err(DwgEditFault::Degenerate));
}

#[test]
fn moving_one_line_of_many_serializes_small() {
    let mut snapshot = empty();
    let handles: Vec<u64> = (0..200).map(|row| {
        let (after, selection) = committed_unchecked(&snapshot, create_line(&snapshot.drawing, &snapshot.header, DwgEditSpace::Model, [0.0, f64::from(row)], [10.0, f64::from(row)]));
        snapshot = after;
        selection[0]
    }).collect();
    let edit = move_entities(&snapshot.drawing, &snapshot.header, &handles[..1], [1.0, 1.0]).expect("move");
    assert_eq!(edit.changed_handles(), vec![handles[0]]);
    let text: usize = edit.mutations.iter().map(|mutation| mutation.print_op().len()).sum();
    let binary: usize = edit.mutations.iter().map(|mutation| mutation.encode_op().expect("binary").len()).sum();
    assert!(text < 2048 && binary < 2048, "text {text} bytes, binary {binary} bytes");
    let appended = create_line(&snapshot.drawing, &snapshot.header, DwgEditSpace::Model, [0.0, 0.0], [1.0, 1.0]).expect("line");
    assert!(appended.mutations[0].print_op().len() < 2048);
}

fn committed_unchecked(before: &DwgSnapshot, edit: DwgEditResult) -> (DwgSnapshot, Vec<u64>) {
    let edit = edit.expect("the operation succeeds");
    let mut after = before.clone();
    edit.mutations.iter().for_each(|mutation| step(&mut after, mutation));
    (after, edit.selection)
}

#[test]
fn absorbed_diffs_equal_sequential_application() {
    let base = empty();
    let (one, line) = committed_unchecked(&base, create_line(&base.drawing, &base.header, DwgEditSpace::Model, [0.0, 0.0], [1.0, 0.0]));
    let steps: [&dyn Fn(&DwgSnapshot) -> DwgEditResult; 5] = [
        &|s| create_circle(&s.drawing, &s.header, DwgEditSpace::Model, [0.0, 0.0], 1.0),
        &|s| move_entities(&s.drawing, &s.header, &line, [1.0, 1.0]),
        &|s| reorder_entities(&s.drawing, &s.header, &line, DwgEditOrder::Front),
        &|s| add_layer(&s.drawing, &s.header, "Walls", DwgEditColor::Aci(1)),
        &|s| erase_entities(&s.drawing, &s.header, &line),
    ];
    let mut current = one.clone();
    let mut total = semio_s_artifact_stdio_dwg_diff::standards::v_ac1024::subsets::any::schema::diff::DwgDiff::default();
    for operation in steps {
        for mutation in &operation(&current).expect("step").mutations {
            total.absorb(mutation.diff(&current).diff().clone());
            step(&mut current, mutation);
        }
        assert!(semio_os_kernel::apply_diff_cold(&total, &one).expect("composed diff") == current);
    }
}

#[test]
fn locked_layers_refuse_edits() {
    let base = empty();
    let (drawn, line) = committed(&base, create_line(&base.drawing, &base.header, DwgEditSpace::Model, [0.0, 0.0], [1.0, 0.0]));
    let (layered, layer) = committed(&drawn, add_layer(&drawn.drawing, &drawn.header, "Walls", DwgEditColor::Aci(1)));
    let (moved, _) = committed(&layered, set_layer(&layered.drawing, &layered.header, &line, layer[0]));
    let (locked, _) = committed(&moved, set_layer_locked(&moved.drawing, &moved.header, layer[0], true));
    assert_eq!(move_entities(&locked.drawing, &locked.header, &line, [1.0, 0.0]), Err(DwgEditFault::LockedLayer));
    assert_eq!(erase_entities(&locked.drawing, &locked.header, &line), Err(DwgEditFault::LockedLayer));
}

#[test]
fn layer_table_stays_consistent() {
    let base = empty();
    let (one, layer) = committed(&base, add_layer(&base.drawing, &base.header, "Walls", DwgEditColor::Aci(3)));
    assert_eq!(add_layer(&one.drawing, &one.header, "walls", DwgEditColor::Aci(1)), Err(DwgEditFault::DuplicateName));
    let (current, _) = committed(&one, set_current_layer(&one.drawing, &one.header, layer[0]));
    assert_eq!(set_layer_frozen(&current.drawing, &current.header, layer[0], true), Err(DwgEditFault::CurrentLayer));
    let (drawn, line) = committed(&current, create_line(&current.drawing, &current.header, DwgEditSpace::Model, [0.0, 0.0], [1.0, 0.0]));
    assert_eq!(body(&drawn, line[0]).common().layer_handle, layer[0]);
    let (renamed, _) = committed(&drawn, rename_layer(&drawn.drawing, &drawn.header, layer[0], "Doors"));
    let (recoloured, _) = committed(&renamed, set_layer_color(&renamed.drawing, &renamed.header, layer[0], DwgEditColor::Aci(5)));
    assert!(recoloured.drawing.layers.iter().any(|entry| entry.name == "Doors" && entry.color == 5));
    let zero = Draft::new(&recoloured.drawing, &recoloured.header).layer_zero().expect("layer 0");
    let (back, _) = committed(&recoloured, set_current_layer(&recoloured.drawing, &recoloured.header, zero));
    let (deleted, _) = committed(&back, delete_layer(&back.drawing, &back.header, layer[0], zero));
    assert_eq!(body(&deleted, line[0]).common().layer_handle, zero);
    assert_eq!(deleted.drawing.layers.len(), 1);
    assert_eq!(delete_layer(&deleted.drawing, &deleted.header, zero, zero), Err(DwgEditFault::LayerZero));
}

#[test]
fn entity_properties_change() {
    let base = empty();
    let (drawn, text) = committed(&base, create_text(&base.drawing, &base.header, DwgEditSpace::Model, [1.0, 1.0], 2.5, 0.0, "A"));
    let (one, _) = committed(&drawn, set_property(&drawn.drawing, &drawn.header, &text, DwgEditProperty::Value("Raum".into())));
    let (two, _) = committed(&one, set_color(&one.drawing, &one.header, &text, DwgEditColor::True(0x123456)));
    let (three, _) = committed(&two, set_lineweight(&two.drawing, &two.header, &text, DwgEditLineweight::Millimetres(0.5)));
    let (four, _) = committed(&three, set_visibility(&three.drawing, &three.header, &text, false));
    let DwgEntityBody::Text(value) = body(&four, text[0]) else { panic!("text") };
    assert_eq!((value.value.as_str(), value.common.color.rgb, value.common.lineweight, value.common.invisible), ("Raum", 0xc212_3456, 11, 1));
}

#[test]
fn every_entity_kind_is_created_and_survives_the_file() {
    let mut snapshot = empty();
    let space = DwgEditSpace::Model;
    let mut add = |create: &dyn Fn(&DwgSnapshot) -> DwgEditResult| {
        let (after, selection) = committed(&snapshot, create(&snapshot));
        snapshot = after;
        selection[0]
    };
    let circle = add(&|s| create_circle(&s.drawing, &s.header, space, [0.0, 0.0], 2.0));
    add(&|s| create_polygon(&s.drawing, &s.header, space, [0.0, 0.0], 2.0, 6, true, 0.0));
    add(&|s| create_ellipse(&s.drawing, &s.header, space, [0.0, 0.0], [3.0, 0.0], 0.5, 0.0, std::f64::consts::TAU));
    add(&|s| create_spline(&s.drawing, &s.header, space, &[[0.0, 0.0], [1.0, 2.0], [3.0, 2.0], [4.0, 0.0]], 3, false));
    add(&|s| create_point(&s.drawing, &s.header, space, [1.0, 1.0]));
    add(&|s| create_mtext(&s.drawing, &s.header, space, [1.0, 1.0], 10.0, 1.0, 0.0, "a\nb"));
    add(&|s| create_hatch(&s.drawing, &s.header, space, &[vec![DwgEditVertex { point: [0.0, 0.0], bulge: 0.0 }, DwgEditVertex { point: [1.0, 0.0], bulge: 0.0 }, DwgEditVertex { point: [1.0, 1.0], bulge: 0.0 }]], None));
    add(&|s| create_leader(&s.drawing, &s.header, space, &[[0.0, 0.0], [2.0, 2.0]]));
    add(&|s| create_linear_dimension(&s.drawing, &s.header, space, [0.0, 0.0], [4.0, 1.0], [2.0, 3.0], 0.0));
    add(&|s| create_aligned_dimension(&s.drawing, &s.header, space, [0.0, 0.0], [3.0, 4.0], [0.0, 3.0]));
    add(&|s| create_radius_dimension(&s.drawing, &s.header, space, circle, [3.0, 0.0]));
    add(&|s| create_diameter_dimension(&s.drawing, &s.header, space, circle, [0.0, 3.0]));
    add(&|s| create_angular_dimension(&s.drawing, &s.header, space, [0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]));
}

#[test]
fn blocks_are_created_inserted_exploded_and_purged() {
    let base = empty();
    let (drawn, line) = committed(&base, create_line(&base.drawing, &base.header, DwgEditSpace::Model, [1.0, 1.0], [3.0, 1.0]));
    let (converted, insert) = committed(&drawn, create_block(&drawn.drawing, &drawn.header, "Door", &line, [1.0, 1.0], DwgBlockSource::Convert));
    let DwgEntityBody::Insert(reference) = body(&converted, insert[0]) else { panic!("insert") };
    let block = reference.block_header_handle;
    assert_eq!(delete_block(&converted.drawing, &converted.header, block), Err(DwgEditFault::InUse));
    let (rotated, _) = committed(&converted, rotate_entities(&converted.drawing, &converted.header, &insert, [1.0, 1.0], std::f64::consts::FRAC_PI_2));
    let (exploded, parts) = committed(&rotated, explode_entities(&rotated.drawing, &rotated.header, &insert));
    let DwgEntityBody::Line(part) = body(&exploded, parts[0]) else { panic!("line") };
    close(part.end[0], 1.0, "exploded x");
    close(part.end[1], 3.0, "exploded y");
    let (renamed, _) = committed(&exploded, rename_block(&exploded.drawing, &exploded.header, block, "Window"));
    let (purged, _) = committed(&renamed, purge_unused(&renamed.drawing, &renamed.header));
    assert!(Draft::new(&purged.drawing, &purged.header).get(block).is_none());
}

#[test]
fn layouts_are_added_renamed_reordered_and_deleted() {
    let base = empty();
    let (one, added) = committed(&base, add_layout(&base.drawing, &base.header, "Plan"));
    assert_eq!(add_layout(&one.drawing, &one.header, "plan"), Err(DwgEditFault::DuplicateName));
    let (two, _) = committed(&one, rename_layout(&one.drawing, &one.header, added[0], "Site"));
    let first = new_document_handles::PAPER_LAYOUT;
    let (three, _) = committed(&two, reorder_layouts(&two.drawing, &two.header, &[added[0], first]));
    let (four, line) = committed(&three, create_line(&three.drawing, &three.header, DwgEditSpace::Layout(added[0]), [0.0, 0.0], [1.0, 1.0]));
    let (five, _) = committed(&four, delete_layout(&four.drawing, &four.header, added[0]));
    assert!(Draft::new(&five.drawing, &five.header).get(line[0]).is_none());
    assert_eq!(delete_layout(&five.drawing, &five.header, first), Err(DwgEditFault::InUse));
}

#[test]
fn clipboard_carries_layers_and_blocks_into_another_drawing() {
    let base = empty();
    let (one, layer) = committed(&base, add_layer(&base.drawing, &base.header, "Walls", DwgEditColor::Aci(1)));
    let (two, _) = committed(&one, set_current_layer(&one.drawing, &one.header, layer[0]));
    let (three, line) = committed(&two, create_line(&two.drawing, &two.header, DwgEditSpace::Model, [1.0, 1.0], [3.0, 1.0]));
    let (four, insert) = committed(&three, create_block(&three.drawing, &three.header, "Door", &line, [1.0, 1.0], DwgBlockSource::Convert));
    let content = copy_to_clipboard(&four.drawing, &four.header, &insert, [1.0, 1.0]).expect("copy");
    let target = empty();
    let (pasted, selection) = committed(&target, paste_clipboard(&target.drawing, &target.header, &content, DwgEditSpace::Model, [5.0, 5.0]));
    let DwgEntityBody::Insert(reference) = body(&pasted, selection[0]) else { panic!("insert") };
    assert_eq!(&reference.insertion[..2], &[5.0, 5.0]);
    assert!(pasted.drawing.layers.iter().any(|entry| entry.name == "Walls"));
    assert_eq!(paste_clipboard(&target.drawing, &target.header, "nonsense", DwgEditSpace::Model, [0.0, 0.0]), Err(DwgEditFault::InvalidClipboard));
}
