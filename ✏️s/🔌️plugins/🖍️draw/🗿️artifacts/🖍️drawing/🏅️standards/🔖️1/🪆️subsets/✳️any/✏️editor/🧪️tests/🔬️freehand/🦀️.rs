//! 🖌️ Brush and eraser gestures through the drawing session: pen pressure, a mouse without pressure, speed thinning and Escape.
use super::*;
use semio_plugin::Effect;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🖌️freehand-gestures/🔣️.json")).unwrap()
}

fn session(utility: &str, fixture: &serde_json::Value) -> DrawingSession {
    let mut session = admitted_session(utility, "freehand");
    session.window_config.viewport = store::Viewport2d { x: 0.0, y: 0.0, zoom: fixture["zoom"].as_f64().unwrap() };
    session.window_config.brush_size = fixture["size"].as_f64().unwrap();
    session.window_config.brush_smoothing = 0.0;
    session
}

fn trail(fixture: &serde_json::Value) -> Vec<[f64; 2]> {
    let (length, step) = (fixture["length"].as_f64().unwrap(), fixture["step"].as_f64().unwrap());
    (0..=(length / step) as usize).map(|at| [at as f64 * step, 0.0]).collect()
}

fn press_and_drag(session: &mut DrawingSession, utility: &str, points: &[[f64; 2]], pressure: Option<f64>) {
    session.press(pointer(utility, points[0])).unwrap();
    session.paint(vec![(points[0], pressure)]).unwrap();
    session.paint(points[1..].iter().map(|&point| (point, pressure)).collect()).unwrap();
}

fn width_at(segments: &[PathSegment], x: f64) -> f64 {
    let (mut pen, mut start, mut crossings) = ([0.0, 0.0], [0.0, 0.0], Vec::new());
    let mut edge = |from: [f64; 2], to: [f64; 2]| if (from[0] - x) * (to[0] - x) <= 0.0 && from[0] != to[0] { crossings.push(from[1] + (to[1] - from[1]) * (x - from[0]) / (to[0] - from[0])) };
    for segment in segments {
        match *segment {
            PathSegment::Move { to } => { pen = to; start = to; }
            PathSegment::Line { to } => { edge(pen, to); pen = to; }
            PathSegment::Cubic { ctrl1, ctrl2, to } => {
                let mut previous = pen;
                for step in 1..=64 {
                    let (t, u) = (f64::from(step) / 64.0, 1.0 - f64::from(step) / 64.0);
                    let next = std::array::from_fn(|axis| u * u * u * pen[axis] + 3.0 * u * u * t * ctrl1[axis] + 3.0 * u * t * t * ctrl2[axis] + t * t * t * to[axis]);
                    edge(previous, next);
                    previous = next;
                }
                pen = to;
            }
            PathSegment::Close => { edge(pen, start); pen = start; }
            _ => panic!("brush outlines are lines and curves"),
        }
    }
    crossings.iter().copied().fold(f64::MIN, f64::max) - crossings.iter().copied().fold(f64::MAX, f64::min)
}

#[test]
fn brush_width_follows_pen_pressure_and_falls_back_to_speed_for_a_mouse() {
    let fixture = fixture();
    let points = trail(&fixture);
    for case in fixture["brush"].as_array().unwrap() {
        let mut session = session("brush", &fixture);
        session.window_config.brush_thinning = case["thinning"].as_f64().unwrap();
        press_and_drag(&mut session, "brush", &points, case["pressure"].as_f64());
        let layer = created_layer(session.release("canvasPointerUp", pointer("brush", *points.last().unwrap()), base(&DrawingSnapshot::default())).unwrap());
        let width = width_at(&path_segments(&layer), fixture["length"].as_f64().unwrap() / 2.0);
        assert!((width - case["width"].as_f64().unwrap()).abs() < 0.6, "{}: {width}", case["name"]);
    }
}

#[test]
fn a_stationary_pen_dab_keeps_its_widest_pressure() {
    let fixture = fixture();
    let case = &fixture["stationary"];
    let mut session = session("brush", &fixture);
    let point = [0.0, 0.0];
    session.press(pointer("brush", point)).unwrap();
    for pressure in case["pressures"].as_array().unwrap() {
        session.paint(vec![(point, pressure.as_f64())]).unwrap();
    }
    let layer = created_layer(session.release("canvasPointerUp", pointer("brush", point), base(&DrawingSnapshot::default())).unwrap());
    let width = width_at(&path_segments(&layer), 0.0);
    assert!((width - case["width"].as_f64().unwrap()).abs() < 0.6, "{width}");
}

#[test]
fn a_short_pen_stroke_keeps_the_last_sampled_pressure() {
    let fixture = fixture();
    let case = &fixture["short"];
    let mut session = session("brush", &fixture);
    let points = case["points"].as_array().unwrap().iter().map(|point| [point[0].as_f64().unwrap(), point[1].as_f64().unwrap()]).collect::<Vec<_>>();
    session.press(pointer("brush", points[0])).unwrap();
    for (point, pressure) in points.iter().zip(case["pressures"].as_array().unwrap()) {
        session.paint(vec![(*point, pressure.as_f64())]).unwrap();
    }
    let layer = created_layer(session.release("canvasPointerUp", pointer("brush", points[1]), base(&DrawingSnapshot::default())).unwrap());
    let width = width_at(&path_segments(&layer), points[1][0]);
    assert!((width - case["endWidth"].as_f64().unwrap()).abs() < 0.6, "{width}");
}

#[test]
fn eraser_leaves_no_layer_and_asks_for_one_erase_whatever_the_pressure() {
    let fixture = fixture();
    let points = trail(&fixture);
    let size = fixture["eraser"]["size"].as_f64().unwrap();
    for pressure in fixture["eraser"]["pressures"].as_array().unwrap() {
        let mut session = session("eraser", &fixture);
        session.window_config.eraser_size = size;
        press_and_drag(&mut session, "eraser", &points, pressure.as_f64());
        let emit = session.release("canvasPointerUp", pointer("eraser", *points.last().unwrap()), base(&DrawingSnapshot::default())).unwrap().expect("the release answers");
        assert!(emit.artifact_mutations.is_empty());
        let expected = semio_framework_value::DslValue::object([("trail".to_string(), semio_framework_value::ToValue::to_value(&points)), ("radius".to_string(), semio_framework_value::ToValue::to_value(&(size / 2.0)))]);
        let asked = emit.effects.iter().filter_map(|effect| match effect { Effect::DispatchAction { action, args, .. } if action.as_str() == "erasePaths" => args.clone(), _ => None }).collect::<Vec<_>>();
        assert_eq!(asked, vec![expected]);
    }
}

#[test]
fn escape_drops_a_brush_stroke_without_a_trace() {
    let fixture = fixture();
    let points = trail(&fixture);
    let mut session = session("brush", &fixture);
    press_and_drag(&mut session, "brush", &points, None);
    assert!(session.escape().unwrap().artifact_mutations.is_empty());
    assert_eq!(session.preview().phase, DrawingGesturePreviewPhase::Idle);
}
