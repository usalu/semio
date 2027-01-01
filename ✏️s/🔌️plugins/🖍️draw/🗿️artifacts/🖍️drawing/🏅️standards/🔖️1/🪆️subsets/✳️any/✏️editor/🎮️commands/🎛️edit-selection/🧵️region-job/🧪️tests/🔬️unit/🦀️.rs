//! 🧪️ Shared region commands run as granted jobs: visible progress, one edit at the end, cancellation and refusal.
use semio_framework_job::{Generation, InteractiveJobCloseStep, OperationId, OriginalJobFixtureCaller};
use semio_framework_test_fixtures::fixture_text;
use semio_framework_value::retained_clone::RetainedCloneGrant;
use semio_plugin::retained_command::{ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::NoConfig;
use semio_s_artifact_draw_drawing_editor::region_job::{App, Work};
use semio_s_artifact_draw_drawing_editor::DrawingCommand;
use semio_s_artifact_draw_drawing_editor_commands::{erase_paths, flatten_boolean, offset_path, outline_stroke, simplify_paths};
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, layer_base, snapshot::DrawingSnapshot, DrawingLayerNode, PathSegment};

const TURN: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 18, maximum_capacity_bytes: 1 << 29, maximum_release_bytes: 1 << 29, maximum_depth: 128 };

fn caller(operation: &semio_plugin::AppOperationContext) -> OriginalJobFixtureCaller {
    let stock = RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 30, ..TURN };
    OriginalJobFixtureCaller::admit(OperationId(operation.operation_id), Generation(operation.generation), stock, || Some(0), u64::MAX, 1 << 24)
}

fn close(work: &mut Work, mut caller: OriginalJobFixtureCaller) {
    work.begin_close();
    for _ in 0..1_000_000 {
        let copy = work.next_close_copy_byte_demand().unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: work.next_close_capacity_byte_demand(copy).unwrap(), maximum_release_bytes: work.next_close_release_byte_demand().unwrap(), maximum_depth: work.next_close_depth_demand().unwrap() };
        if let InteractiveJobCloseStep::Complete { .. } = caller.turn(grant, |cx| cx.with_original_retirement(|cx| work.close_step(cx))).expect("close turn") {
            assert!(work.terminal_is_empty());
            caller.retire_exact();
            return;
        }
    }
    panic!("Region job close did not finish");
}

fn command(case: &serde_json::Value) -> (DrawingCommand, &'static str) {
    let ids: Vec<String> = serde_json::from_value(case["ids"].clone()).unwrap();
    match case["command"].as_str().unwrap() {
        "outlineStroke" => (DrawingCommand::OutlineStroke(outline_stroke::OutlineStroke { ids }), "outlineStroke"),
        "erasePaths" => (DrawingCommand::ErasePaths(erase_paths::ErasePaths { trail: serde_json::from_value(case["trail"].clone()).unwrap(), radius: case["radius"].as_f64().unwrap(), ids }), "erasePaths"),
        "simplifyPaths" => (DrawingCommand::SimplifyPaths(simplify_paths::SimplifyPaths { tolerance: case["tolerance"].as_f64().unwrap(), ids }), "simplifyPaths"),
        "offsetPath" => (DrawingCommand::OffsetPath(offset_path::OffsetPath { distance: case["distance"].as_f64().unwrap(), join: case["join"].as_str().unwrap().into(), ids }), "offsetPath"),
        _ => (DrawingCommand::FlattenBoolean(flatten_boolean::FlattenBoolean { ids }), "flattenBoolean"),
    }
}

fn area(segments: impl IntoIterator<Item = PathSegment>) -> f64 {
    let (mut total, mut start, mut previous) = (0.0, [0.0_f64; 2], [0.0_f64; 2]);
    let cross = |a: [f64; 2], b: [f64; 2]| a[0] * b[1] - b[0] * a[1];
    for segment in segments {
        match segment {
            PathSegment::Move { to } => { total += cross(previous, start); start = to; previous = to; }
            PathSegment::Line { to } => { total += cross(previous, to); previous = to; }
            PathSegment::Close => { total += cross(previous, start); previous = start; }
            PathSegment::Cubic { ctrl1, ctrl2, to } => {
                for (t, weight) in [(0.5 - 0.15_f64.sqrt(), 5.0 / 18.0), (0.5, 4.0 / 9.0), (0.5 + 0.15_f64.sqrt(), 5.0 / 18.0)] {
                    let u = 1.0 - t;
                    let at = |axis: usize| u * u * u * previous[axis] + 3.0 * u * u * t * ctrl1[axis] + 3.0 * u * t * t * ctrl2[axis] + t * t * t * to[axis];
                    let slope = |axis: usize| 3.0 * (u * u * (ctrl1[axis] - previous[axis]) + 2.0 * u * t * (ctrl2[axis] - ctrl1[axis]) + t * t * (to[axis] - ctrl2[axis]));
                    total += weight * (at(0) * slope(1) - at(1) * slope(0));
                }
                previous = to;
            }
            _ => panic!("results stay lines and curves"),
        }
    }
    total += cross(previous, start);
    total.abs() / 2.0
}

#[test]
fn region_commands_shared_cases() {
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🎮️commands/🎛️edit-selection/🧵️region-job/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let layers: Vec<DrawingLayerNode> = serde_json::from_value(case["layers"].clone()).unwrap();
        let snapshot = DrawingSnapshot { layers: layers.into(), ..Default::default() };
        let saved = snapshot.clone();
        let (command, tool) = command(case);
        let config = NoConfig {};
        let history = semio_plugin::HistoryView::empty();
        let interaction = protocol::InteractionState::default();
        let hover = semio_plugin::app::InteractionHoverState::new();
        let operation = semio_s_artifact_draw_drawing_editor::identity_test::operation();
        let input = ArtifactCommandInputs::<App> { command: &command, snapshot: &snapshot, snapshot_owner: None, snapshot_read: semio_plugin::retained_command::ArtifactCommandSnapshotRead::unavailable(&operation), config: &config, history: &history, interaction: &interaction, hover: &hover, context: None, operation: &operation };

        let mut work = Work::new(tool);
        let mut turns = caller(&operation);
        let (mut stages, mut emitted) = (Vec::new(), None);
        for _ in 0..1_000_000 {
            match turns.turn(TURN, |cx| work.step(&input, cx)) {
                Ok(ArtifactCommandWorkStep::Progress { stage, .. }) => stages.push(stage),
                Ok(ArtifactCommandWorkStep::Complete(emit)) => { emitted = Some(emit); break; }
                Ok(_) => panic!("{name}: unexpected step"),
                Err(_) => break,
            }
            assert_eq!(snapshot, saved, "{name}");
        }
        close(&mut work, turns);
        if case["refused"] == true { assert!(emitted.is_none(), "{name}"); assert_eq!(snapshot, saved, "{name}"); continue; }
        let emit = emitted.unwrap_or_else(|| panic!("{name}: no edit"));
        assert_eq!(stages.first().copied(), Some("path-region-gather"), "{name}");
        assert!(stages.iter().any(|stage| *stage == "path-region"), "{name}");

        let mut after = snapshot.clone();
        for mutation in emit.artifact_mutations { semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after, &mutation).unwrap(); }
        let expected = case["expected"]["layers"].as_array().unwrap();
        assert_eq!(after.layers.len(), expected.len(), "{name}");
        for (layer, expected) in after.layers.iter().zip(expected) {
            let DrawingLayerNode::Path(path) = layer else { panic!("{name}: path") };
            let id = layer_base(layer).id.to_string_owner();
            if expected["id"] == "new1" { assert!(find_drawing_layer(&snapshot, &id).is_none(), "{name}"); } else { assert_eq!(id, expected["id"].as_str().unwrap(), "{name}"); }
            assert_eq!(layer_base(layer).attributes.fill.is_some(), expected["fill"].as_bool().unwrap(), "{name}");
            assert_eq!(layer_base(layer).attributes.stroke.is_some(), expected["stroke"].as_bool().unwrap(), "{name}");
            assert!((area(path.segments.iter().cloned()) - expected["area"].as_f64().unwrap()).abs() < 1e-3, "{name}");
        }

        let mut interrupted = Work::new(tool);
        let mut turns = caller(&operation);
        assert!(matches!(turns.turn(TURN, |cx| interrupted.step(&input, cx)), Ok(ArtifactCommandWorkStep::Progress { .. })), "{name}");
        turns.cancel().cancel_now();
        assert!(turns.turn(TURN, |cx| interrupted.step(&input, cx)).is_err(), "{name}");
        close(&mut interrupted, turns);
        assert_eq!(snapshot, saved, "{name}");
    }
}

/// 🏃️ Runs one command to its edit, returning the stages shown on the way and the edited document.
fn run(snapshot: &DrawingSnapshot, command: &DrawingCommand, tool: &'static str) -> (Vec<&'static str>, DrawingSnapshot) {
    let (config, history, interaction, hover) = (NoConfig {}, semio_plugin::HistoryView::empty(), protocol::InteractionState::default(), semio_plugin::app::InteractionHoverState::new());
    let operation = semio_s_artifact_draw_drawing_editor::identity_test::operation();
    let input = ArtifactCommandInputs::<App> { command, snapshot, snapshot_owner: None, snapshot_read: semio_plugin::retained_command::ArtifactCommandSnapshotRead::unavailable(&operation), config: &config, history: &history, interaction: &interaction, hover: &hover, context: None, operation: &operation };
    let (mut work, mut turns, mut stages) = (Work::new(tool), caller(&operation), Vec::new());
    for _ in 0..1_000_000 {
        match turns.turn(TURN, |cx| work.step(&input, cx)).expect("granted turn") {
            ArtifactCommandWorkStep::Progress { stage, .. } => stages.push(stage),
            ArtifactCommandWorkStep::Complete(emit) => {
                close(&mut work, turns);
                let mut after = snapshot.clone();
                for mutation in emit.artifact_mutations { semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut after, &mutation).unwrap(); }
                return (stages, after);
            }
            _ => panic!("unexpected step"),
        }
    }
    panic!("the job did not finish");
}

#[test]
fn flatten_keeps_transitive_operands_of_a_shared_boolean() {
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🎮️commands/🎛️edit-selection/🧵️region-job/🧪️tests/🧫️fixtures/♻️shared.json")).unwrap();
    let layers: Vec<DrawingLayerNode> = serde_json::from_value(law["layers"].clone()).unwrap();
    let ids: Vec<String> = serde_json::from_value(law["selected"].clone()).unwrap();
    let snapshot = DrawingSnapshot { layers: layers.into(), ..Default::default() };
    let (_, after) = run(&snapshot, &DrawingCommand::FlattenBoolean(flatten_boolean::FlattenBoolean { ids }), "flattenBoolean");
    for id in law["expectedPresent"].as_array().unwrap() { assert!(find_drawing_layer(&after, id.as_str().unwrap()).is_some(), "{id}"); }
    for id in law["expectedAbsent"].as_array().unwrap() { assert!(find_drawing_layer(&after, id.as_str().unwrap()).is_none(), "{id}"); }
    for (id, children) in law["expectedExternal"].as_object().unwrap() {
        let Some(DrawingLayerNode::Boolean(boolean)) = find_drawing_layer(&after, id) else { panic!("shared Boolean {id} is missing") };
        let actual: Vec<String> = boolean.children.iter().map(|child| child.to_string_owner()).collect();
        let expected: Vec<String> = serde_json::from_value(children.clone()).unwrap();
        assert_eq!(actual, expected);
    }
    assert!(matches!(find_drawing_layer(&after, "target"), Some(DrawingLayerNode::Path(_))));
    let replacement = &law["replacement"];
    let ids: Vec<String> = serde_json::from_value(replacement["selected"].clone()).unwrap();
    let (_, after) = run(&snapshot, &DrawingCommand::FlattenBoolean(flatten_boolean::FlattenBoolean { ids }), "flattenBoolean");
    for id in replacement["expectedPresent"].as_array().unwrap() { assert!(find_drawing_layer(&after, id.as_str().unwrap()).is_some(), "{id}"); }
    for id in replacement["expectedAbsent"].as_array().unwrap() { assert!(find_drawing_layer(&after, id.as_str().unwrap()).is_none(), "{id}"); }
    assert!(matches!(find_drawing_layer(&after, "middle"), Some(DrawingLayerNode::Path(_))));
}

#[test]
fn text_layers_outline_and_align_by_exact_glyph_bounds() {
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🎮️commands/🎛️edit-selection/🔤️glyph-outline/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let layers: Vec<DrawingLayerNode> = vec![serde_json::from_value(law["text"].clone()).unwrap(), serde_json::from_value(law["rectangle"].clone()).unwrap()];
    let snapshot = DrawingSnapshot { layers: layers.into(), ..Default::default() };
    let bounds: Vec<f64> = serde_json::from_value(law["bounds"].clone()).unwrap();
    let tolerance = law["tolerance"].as_f64().unwrap();

    let (_, outlined) = run(&snapshot, &DrawingCommand::OutlineStroke(outline_stroke::OutlineStroke { ids: vec!["t".into()] }), "outlineStroke");
    let DrawingLayerNode::Path(path) = &outlined.layers[0] else { panic!("the text becomes a path in place") };
    assert_eq!(path.base.id.to_string_owner(), "t");
    let segments: Vec<PathSegment> = path.segments.iter().cloned().collect();
    let (x, y, width, height) = semio_s_artifact_draw_drawing_geometry::path_segments_bounds_with_matrix(&segments, [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]).unwrap();
    for (actual, expected) in [x, y, width, height].into_iter().zip(&bounds) { assert!((actual - expected).abs() <= tolerance, "{actual} {expected}"); }

    let align = DrawingCommand::EditSelection(semio_s_artifact_draw_drawing_editor_commands::edit_selection::EditSelection { operation: "alignLeft".into(), ids: vec!["t".into(), "r".into()], value: String::new() });
    let (stages, aligned) = run(&snapshot, &align, "editSelection");
    assert_eq!(stages.first().copied(), Some("text-measure-gather"));
    assert!(stages.contains(&"text-measure"), "measuring shows progress");
    assert!((layer_base(&aligned.layers[0]).transform.x - law["alignLeftTextX"].as_f64().unwrap()).abs() <= tolerance);
    assert_eq!(layer_base(&aligned.layers[1]).transform.x, 0.0);
}

#[test]
fn erasing_over_text_measures_its_glyph_layout_and_leaves_the_text_alone() {
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🎮️commands/🎛️edit-selection/🔤️glyph-outline/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let layers: Vec<DrawingLayerNode> = vec![serde_json::from_value(law["text"].clone()).unwrap(), serde_json::from_value(law["rectangle"].clone()).unwrap()];
    let ink: Vec<f64> = serde_json::from_value(law["bounds"].clone()).unwrap();
    let (x, y, width, height) = semio_s_artifact_draw_drawing_geometry::drawing_layer_bounds_with_parent(&layers[1], [1.0, 0.0, 0.0, 1.0, 0.0, 0.0]).unwrap();
    let snapshot = DrawingSnapshot { layers: layers.into(), ..Default::default() };
    let trail = vec![[ink[0] + ink[2] / 2.0, ink[1] + ink[3] / 2.0], [x + width / 2.0, y + height / 2.0]];
    let erase = DrawingCommand::ErasePaths(erase_paths::ErasePaths { trail, radius: 1.0, ids: Vec::new() });

    let (stages, after) = run(&snapshot, &erase, "erasePaths");
    assert_eq!(stages.first().copied(), Some("text-measure-gather"));
    assert!(stages.contains(&"path-region-gather"));
    assert_eq!(after.layers[0], snapshot.layers[0]);
    assert!(matches!(after.layers[1], DrawingLayerNode::Path(_)), "the rectangle under the trail is cut as a path");
}

/// ⏱️ Runs one command on turns as the mounted worker lends them: ample grants, the registered work quantum as the only fuel; answers the turns it took.
fn quanta(snapshot: &DrawingSnapshot, command: &DrawingCommand, tool: &'static str) -> usize {
    let (config, history, interaction, hover) = (NoConfig {}, semio_plugin::HistoryView::empty(), protocol::InteractionState::default(), semio_plugin::app::InteractionHoverState::new());
    let operation = semio_s_artifact_draw_drawing_editor::identity_test::operation();
    let input = ArtifactCommandInputs::<App> { command, snapshot, snapshot_owner: None, snapshot_read: semio_plugin::retained_command::ArtifactCommandSnapshotRead::unavailable(&operation), config: &config, history: &history, interaction: &interaction, hover: &hover, context: None, operation: &operation };
    let ample = RetainedCloneGrant { maximum_items: 1 << 24, maximum_copy_bytes: 1 << 29, ..TURN };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(operation.operation_id), Generation(operation.generation), RetainedCloneGrant { maximum_copy_bytes: 1 << 31, ..ample }, || Some(0), u64::MAX, 1 << 30);
    let mut work = Work::new(tool);
    for turn in 1..=256 {
        let mut completed = false;
        caller.turn(ample, |cx| cx.with_original_work_loan(semio_s_artifact_draw_drawing_editor::region_job::CONTRACT.max_work_units_per_step, u64::MAX, |cx| { completed = matches!(work.step(&input, cx)?, ArtifactCommandWorkStep::Complete(_)); Ok(()) })).unwrap();
        if completed {
            close(&mut work, caller);
            return turn;
        }
    }
    panic!("{tool} still runs after 256 work quanta");
}

/// ⭕️ A closed polygon of `nodes` corners on a circle of `radius` around `(centre, 0)`, styled as the first shared case.
fn ring(id: &str, centre: f64, radius: f64, nodes: usize) -> DrawingLayerNode {
    let point = |at: usize| { let angle = at as f64 / nodes as f64 * std::f64::consts::TAU; [centre + radius * angle.cos(), radius * angle.sin()] };
    let segments: Vec<serde_json::Value> = (0..nodes).map(|at| serde_json::json!({ "kind": if at == 0 { "move" } else { "line" }, "to": point(at) })).chain(std::iter::once(serde_json::json!({ "kind": "close" }))).collect();
    let cases: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🎮️commands/🎛️edit-selection/🧵️region-job/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let mut layer = cases[0]["layers"][0].clone();
    (layer["id"], layer["segments"]) = (id.into(), segments.into());
    serde_json::from_value(layer).unwrap()
}

#[test]
fn uniting_two_paths_of_a_thousand_nodes_takes_few_work_quanta() {
    let snapshot = DrawingSnapshot { layers: vec![ring("a", 0.0, 200.0, 1000), ring("b", 150.0, 200.0, 1000)].into(), ..Default::default() };
    let turns = quanta(&snapshot, &DrawingCommand::FlattenBoolean(flatten_boolean::FlattenBoolean { ids: vec!["a".into(), "b".into()] }), "flattenBoolean");
    assert!(turns <= 32, "{turns} work quanta");
}

#[test]
fn erasing_across_two_hundred_shapes_takes_few_work_quanta() {
    let layers: Vec<DrawingLayerNode> = (0..200).map(|at| ring(&format!("s{at}"), f64::from(at) * 500.0, 200.0, 4)).collect();
    let snapshot = DrawingSnapshot { layers: layers.into(), ..Default::default() };
    let turns = quanta(&snapshot, &DrawingCommand::ErasePaths(erase_paths::ErasePaths { trail: vec![[0.0, 0.0], [99_500.0, 0.0]], radius: 4.0, ids: Vec::new() }), "erasePaths");
    assert!(turns <= 32, "{turns} work quanta");
}


#[test]
fn mixed_boolean_and_path_preview_and_apply_are_supported() {
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🎮️commands/🎛️edit-selection/🧵️region-job/🧪️tests/🧫️fixtures/♻️shared.json")).unwrap();
    let layers: Vec<DrawingLayerNode> = serde_json::from_value(law["layers"].clone()).unwrap();
    let document = DrawingSnapshot { layers: layers.into(), ..Default::default() };
    let ids = vec!["middle".to_owned(), "d".to_owned()];
    let preview = semio_s_artifact_draw_drawing_editor_tool::region_preview::PreviewRequest { operation: "union".into(), ids: ids.clone(), distance: 0.0, join: "miter".into() };
    assert_eq!(semio_s_artifact_draw_drawing_editor_region_jobs::preview_regions(&document, &preview).unwrap().len(), 1);
    let operation = semio_s_artifact_draw_drawing_editor::identity_test::operation();
    let mut observer = |_| true;
    let mut control = semio_framework_value::NativeEncodeControl::new(1 << 20, &mut observer);
    let (mutations, _) = semio_s_artifact_draw_drawing_editor_commands::combine_boolean::plan(&document, &ids, "union", &operation, &mut control).unwrap();
    assert_eq!(mutations.len(), 1);
}
