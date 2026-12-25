use semio_s_artifact_layout_layout_editor_commands::canvas::gesture::{step, FrameDraw, GestureCache, GestureContext, GestureStep, LayoutPointerGesture, PointerDevice, PointerPhase, PointerSample};
use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::config::LayoutWindowConfig;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, LayoutBounds, LayoutRect};
use semio_s_artifact_layout_layout_mutations::LayoutMutation;

fn number(value: &serde_json::Value) -> f64 {
    value.as_f64().unwrap()
}

fn rect(id: &str, [x, y, width, height]: [f64; 4], locked: Option<bool>) -> Frame {
    Frame::Rect { id: id.into(), layer_id: "layer".into(), bounds: LayoutBounds { x, y, width, height, rotation: 0.0 }, locked, visible: None, fill: None, stroke: None }
}

/// 🧱️ A one-page document without margins or columns holding `frames`.
fn document(width: f64, height: f64, frames: Vec<Frame>) -> LayoutSnapshot {
    let mut document = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    document.pages.truncate(1);
    let page = &mut document.pages[0];
    (page.width, page.height, page.parent_page_id) = (width, height, None);
    (page.margins.top, page.margins.right, page.margins.bottom, page.margins.left, page.columns.count) = (0.0, 0.0, 0.0, 0.0, 1);
    page.guides.clear();
    page.layers.clear();
    page.frames = frames;
    document.grid.snap_to_baseline = false;
    document
}

/// ▶️ Runs one event of a gesture on the document's first page.
fn event(document: &LayoutSnapshot, selected: &[String], phase: PointerPhase, sample: PointerSample, open: Option<&LayoutPointerGesture>, cache: &mut GestureCache) -> GestureStep {
    let config = LayoutWindowConfig::default();
    let context = GestureContext { document, page: &document.pages[0], config: &config, selected, serial: "gesture", revision: "revision", resizable: true, draw: None };
    step(&context, phase, sample, open, cache)
}

fn apply(document: &mut LayoutSnapshot, mutation: &LayoutMutation) {
    let page = &mut document.pages[0];
    let bounds = |frame: &mut Frame, change: &dyn Fn(&LayoutBounds) -> LayoutBounds| match frame {
        Frame::Rect { bounds, .. } | Frame::Text { bounds, .. } | Frame::Image { bounds, .. } | Frame::Card { bounds, .. } => *bounds = change(bounds),
    };
    match mutation {
        LayoutMutation::DragFrames(leaf) => page.frames.iter_mut().filter(|frame| leaf.targets.iter().any(|id| id == frame.id())).for_each(|frame| bounds(frame, &|b| leaf.moved(b))),
        LayoutMutation::ScaleFrames(leaf) => page.frames.iter_mut().filter(|frame| leaf.targets.iter().any(|id| id == frame.id())).for_each(|frame| bounds(frame, &|b| leaf.scaled(b))),
        LayoutMutation::ResizeFrame(leaf) => page.frames.iter_mut().filter(|frame| frame.id() == leaf.frame_id).for_each(|frame| bounds(frame, &|b| LayoutBounds { width: leaf.new_width, height: leaf.new_height, ..b.clone() })),
        LayoutMutation::MoveFrame(leaf) => page.frames.iter_mut().filter(|frame| frame.id() == leaf.frame_id).for_each(|frame| bounds(frame, &|b| LayoutBounds { x: leaf.new_x, y: leaf.new_y, ..b.clone() })),
        LayoutMutation::CreateFrame(leaf) => page.frames.push(leaf.frame.clone()),
        LayoutMutation::SetPageGuides(leaf) => page.guides = leaf.guides.clone(),
        other => panic!("unexpected gesture mutation {other:?}"),
    }
}

fn kind(mutation: &LayoutMutation) -> &'static str {
    match mutation {
        LayoutMutation::DragFrames(_) => "drag-frames",
        LayoutMutation::ScaleFrames(_) => "scale-frames",
        LayoutMutation::ResizeFrame(_) => "resize-frame",
        LayoutMutation::MoveFrame(_) => "move-frame",
        LayoutMutation::CreateFrame(_) => "create-frame",
        LayoutMutation::SetPageGuides(_) => "set-page-guides",
        _ => "other",
    }
}

fn selection_of(effect: &semio_framework::kernel::Effect) -> Option<(String, String)> {
    let semio_framework::kernel::Effect::DispatchAction { args, .. } = effect else { return None };
    let args = args.as_ref().map(semio_framework_pack_json::to_json_string).unwrap_or_default();
    Some((effect_name(effect), args))
}

fn effect_name(effect: &semio_framework::kernel::Effect) -> String {
    match effect {
        semio_framework::kernel::Effect::DispatchAction { action, .. } => action.clone(),
        _ => String::new(),
    }
}

#[test]
fn gestures_publish_what_the_fixture_names_on_release_only() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let guides = |value: &serde_json::Value| value.as_array().map(|rows| rows.iter().map(|row| LayoutRect { x: number(&row[0]), y: number(&row[1]), width: number(&row[2]), height: number(&row[3]) }).collect::<Vec<_>>()).unwrap_or_default();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let frames = fixture["frames"].as_array().unwrap().iter().map(|frame| rect(frame["id"].as_str().unwrap(), [number(&frame["x"]), number(&frame["y"]), number(&frame["w"]), number(&frame["h"])], frame["locked"].as_bool())).collect();
        let mut document = document(number(&fixture["page"]["width"]), number(&fixture["page"]["height"]), frames);
        document.pages[0].guides = guides(&case["guides"]).into_iter().filter(|_| case["ruler"].is_null()).collect();
        let selected: Vec<String> = case["selected"].as_array().into_iter().flatten().map(|id| id.as_str().unwrap().into()).collect();
        let key = |wanted: &str| case["keys"].as_array().into_iter().flatten().any(|key| key == wanted);
        let mut cache = GestureCache::default();
        let mut open = None;
        let (mut mutations, mut effects) = (Vec::new(), Vec::new());
        for row in case["events"].as_array().unwrap() {
            let at = [number(&row[1]), number(&row[2])];
            let phase = match row[0].as_str().unwrap() { "press" => PointerPhase::Press, "drag" => PointerPhase::Drag, "release" => PointerPhase::Release, _ => PointerPhase::Cancel };
            let ruler = case["ruler"].as_str().filter(|_| phase == PointerPhase::Press).and_then(semio_framework_surface_paint_snapping::GuideAxis::from_name);
            let sample = PointerSample { screen: at, world: at, extend: key("shift"), duplicate: key("alt"), free: key("free"), ruler, device: PointerDevice::from_name(["touch", "pen"].into_iter().find(|device| key(device))) };
            let step = event(&document, &selected, phase, sample, open.as_deref(), &mut cache);
            if phase != PointerPhase::Release {
                assert!(step.mutations.is_empty(), "{name}: only a release edits the document");
            }
            mutations.extend(step.mutations);
            effects.extend(step.effects);
            open = step.gesture;
        }
        assert!(open.is_none(), "{name}: the gesture ends with the release");
        let expected: Vec<&str> = case["mutations"].as_array().into_iter().flatten().map(|kind| kind.as_str().unwrap()).collect();
        assert_eq!(mutations.iter().map(kind).collect::<Vec<_>>(), expected, "{name}");
        mutations.iter().for_each(|mutation| apply(&mut document, mutation));
        for id in ["a", "b", "rule", "a-copy"] {
            if let Some(bounds) = case[id].as_array() {
                let frame = document.pages[0].frames.iter().find(|frame| frame.id() == id).unwrap_or_else(|| panic!("{name}: {id}"));
                let found = frame.bounds();
                for (found, expected) in [found.x, found.y, found.width, found.height].into_iter().zip(bounds) {
                    assert!((found - number(expected)).abs() < 1e-9, "{name}: {id} {:?}", frame.bounds());
                }
            }
        }
        let expected_guides = if case["ruler"].is_null() { case.get("guidesAfter") } else { case.get("guides") };
        if let Some(expected) = expected_guides {
            let found: Vec<_> = document.pages[0].guides.iter().map(|guide| [guide.x, guide.y, guide.width, guide.height]).collect();
            assert_eq!(found, guides(expected).iter().map(|guide| [guide.x, guide.y, guide.width, guide.height]).collect::<Vec<_>>(), "{name}");
        }
        let last = effects.iter().rev().find_map(selection_of);
        if case["clears"] == true {
            assert_eq!(last.map(|effect| effect.0).as_deref(), Some("clearSelection"), "{name}");
        } else if let Some(ids) = case["selects"].as_array() {
            let (_, args) = last.unwrap_or_else(|| panic!("{name}: no selection"));
            for id in ids {
                assert!(args.contains(&format!("{}", id.as_str().unwrap())), "{name}: {args}");
            }
        } else {
            assert!(last.is_none(), "{name}");
        }
    }
}

/// ⚖️ The candidates of a gesture are indexed once: a hundred moves over a thousand frames read the document no further.
#[test]
fn a_gesture_over_a_thousand_frames_indexes_its_candidates_once() {
    let frames: Vec<Frame> = (0..1_000).map(|index| rect(&format!("f{index}"), [f64::from(index % 40) * 30.0, f64::from(index / 40) * 30.0, 20.0, 20.0], None)).collect();
    let document = document(1_200.0, 900.0, frames);
    for (press, kind) in [([5.0, 5.0], "move"), ([1_195.0, 895.0], "marquee")] {
        let mut cache = GestureCache::default();
        let sample = |world: [f64; 2]| PointerSample { screen: world, world, ..PointerSample::default() };
        let mut open = event(&document, &[], PointerPhase::Press, sample(press), None, &mut cache).gesture;
        assert_eq!(open.as_ref().map(|gesture| gesture.kind.as_str()), Some(kind));
        for tick in 1..=100 {
            let at = [press[0] - f64::from(tick) * 4.0, press[1] - f64::from(tick) * 3.0];
            open = event(&document, &[], PointerPhase::Drag, sample(at), open.as_deref(), &mut cache).gesture;
            if kind == "marquee" {
                let gesture = open.as_deref().unwrap();
                assert!(!semio_s_artifact_layout_layout_editor_commands::canvas::gesture::marquee_selection(&document, &document.pages[0], gesture, &mut cache).is_empty() || tick < 3);
            }
        }
        assert_eq!(cache.builds, 1, "{kind}");
    }
}

/// ⚖️ A draw tool creates exactly the fixture's box on release, selects it, returns to Select and opens drawn text.
#[test]
fn draw_gestures_create_the_box_the_fixture_names() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️draw.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let document = document(number(&fixture["page"]["width"]), number(&fixture["page"]["height"]), Vec::new());
        let config = LayoutWindowConfig::default();
        let kind = case["kind"].as_str().unwrap();
        let context = GestureContext { document: &document, page: &document.pages[0], config: &config, selected: &[], serial: "gesture", revision: "revision", resizable: false, draw: Some(FrameDraw { kind, frame_id: "drawn", story_id: "drawn-story" }) };
        let key = |wanted: &str| case["keys"].as_array().unwrap().iter().any(|key| key == wanted);
        let sample = |at: &serde_json::Value| { let at = [number(&at[0]), number(&at[1])]; PointerSample { screen: at, world: at, extend: key("shift"), duplicate: key("alt"), free: key("free"), ..PointerSample::default() } };
        let mut cache = GestureCache::default();
        let pressed = step(&context, PointerPhase::Press, sample(&case["press"]), None, &mut cache);
        assert!(pressed.mutations.is_empty() && pressed.effects.is_empty(), "{name}");
        let dragged = step(&context, PointerPhase::Drag, sample(&case["release"]), pressed.gesture.as_deref(), &mut cache);
        assert!(dragged.mutations.is_empty(), "{name}: the preview edits nothing");
        let phase = if case["cancel"] == true { PointerPhase::Cancel } else { PointerPhase::Release };
        let done = step(&context, phase, sample(&case["release"]), dragged.gesture.as_deref(), &mut cache);
        assert!(done.gesture.is_none(), "{name}");
        if case["box"].is_null() {
            assert!(done.mutations.is_empty() && done.effects.is_empty(), "{name}");
            continue;
        }
        let kinds: Vec<_> = done.mutations.iter().map(|mutation| match mutation { LayoutMutation::CreateLayer(_) => "create-layer", LayoutMutation::CreateStory(_) => "create-story", LayoutMutation::CreateFrame(_) => "create-frame", _ => "other" }).collect();
        let expected: &[&str] = if kind == "text" { &["create-layer", "create-story", "create-frame"] } else { &["create-layer", "create-frame"] };
        assert_eq!(kinds, expected, "{name}");
        let Some(LayoutMutation::CreateFrame(created)) = done.mutations.last() else { panic!("{name}") };
        let found = created.frame.bounds();
        for (at, found) in [found.x, found.y, found.width, found.height].into_iter().enumerate() {
            assert!((found - number(&case["box"][at])).abs() < 1e-9, "{name}: {:?}", created.frame.bounds());
        }
        assert_eq!(done.edit.is_some(), kind == "text", "{name}");
        assert!(done.effects.iter().any(|effect| matches!(effect, semio_framework::kernel::Effect::SetActiveTool { tool_id } if tool_id == "select")), "{name}");
    }
}
