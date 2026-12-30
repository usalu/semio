use super::*;
use crate::standards::v1_7::subsets::base::io::{export::encode_pdf, import::decode_pdf};
use semio_framework_value::DslValue;

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧪️visual-signature.json")).expect("visual signature fixture")
}

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().expect("numbers").iter().map(|number| number.as_f64().expect("number")).collect()
}

fn close(left: &[f64], right: &[f64], context: &str) {
    assert!(left.len() == right.len() && left.iter().zip(right).all(|(left, right)| (left - right).abs() < 0.01), "{context}: {left:?} {right:?}");
}

fn blank() -> PdfSnapshot {
    let mut snapshot = PdfSnapshot::default();
    snapshot.pages.push(PdfPage::new(200.0, 300.0));
    snapshot
}

fn run(snapshot: &mut PdfSnapshot, action: &str, arguments: Vec<(&str, DslValue)>) -> Result<(), Fault> {
    let edit = edit_from_action(action, Some(&args(arguments)))?;
    for mutation in apply_payload(snapshot, &edit.action, &edit.payload)? {
        apply_pdf_mutation(snapshot, &mutation);
    }
    Ok(())
}

fn text(value: &str) -> DslValue {
    DslValue::String(value.to_string())
}

fn geometry(kind: &str, points: &[f64]) -> PdfAnnotationKind {
    match kind {
        "ink" => PdfAnnotationKind::Ink { paths: vec![points.to_vec()] },
        "line" => PdfAnnotationKind::Line { points: points.try_into().expect("two ends"), line_endings: None, interior_color: None, leader_length: None, caption: false },
        "highlight" => PdfAnnotationKind::Highlight { quad_points: points.to_vec() },
        "polyline" => PdfAnnotationKind::PolyLine { vertices: points.to_vec(), line_endings: None, interior_color: None },
        other => panic!("fixture kind {other}"),
    }
}

fn points_of(annotation: &PdfAnnotation) -> Vec<f64> {
    match &annotation.kind {
        PdfAnnotationKind::Ink { paths } => paths.concat(),
        PdfAnnotationKind::Line { points, .. } => points.to_vec(),
        PdfAnnotationKind::Highlight { quad_points } => quad_points.clone(),
        PdfAnnotationKind::PolyLine { vertices, .. } => vertices.clone(),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn moving_and_resizing_an_annotation_carries_its_geometry() {
    for case in fixture()["reshape"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut snapshot = blank();
        let rect = <[f64; 4]>::try_from(numbers(&case["rect"])).unwrap();
        snapshot.pages[0].annotations.push(PdfAnnotation::new(rect, geometry(case["kind"].as_str().unwrap(), &numbers(&case["points"]))));
        let object = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Annotation).expect("annotation object");
        let to = numbers(&case["to"]);
        let mut arguments = vec![("page", DslValue::float(1.0)), ("object", text(&object.id)), ("x", DslValue::float(to[0])), ("y", DslValue::float(to[1]))];
        if case["action"] == "resize" {
            arguments.extend([("width", DslValue::float(to[2] - to[0])), ("height", DslValue::float(to[3] - to[1]))]);
        }
        run(&mut snapshot, case["action"].as_str().unwrap(), arguments).expect(name);
        let annotation = &snapshot.pages[0].annotations[0];
        close(&annotation.rect, &to, name);
        close(&points_of(annotation), &numbers(&case["expected"]), name);
    }
}

#[test]
fn drawn_strokes_collect_into_one_ink_signature_that_survives_a_saved_file() {
    for case in fixture()["drawn"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut snapshot = blank();
        for stroke in case["strokes"].as_array().unwrap() {
            let red = stroke["red"].as_f64().unwrap_or(0.0);
            run(&mut snapshot, "create-annotation", vec![("page", DslValue::float(1.0)), ("object", text("signature")), ("extra", text(stroke["extra"].as_str().unwrap())), ("red", DslValue::float(red)), ("green", DslValue::float(0.0)), ("blue", DslValue::float(0.0))]).expect(name);
        }
        let saved = decode_pdf(&encode_pdf(&snapshot).expect(name)).expect(name);
        let expected = case["signatures"].as_array().unwrap();
        for document in [&snapshot, &saved] {
            let annotations = &document.pages[0].annotations;
            assert_eq!(annotations.len(), expected.len(), "{name}");
            for (annotation, signature) in annotations.iter().zip(expected) {
                assert_eq!(annotation.name.as_deref(), signature["name"].as_str(), "{name}");
                close(&annotation.rect, &numbers(&signature["rect"]), name);
                let PdfAnnotationKind::Ink { paths } = &annotation.kind else { panic!("{name}: ink") };
                let wanted: Vec<Vec<f64>> = signature["paths"].as_array().unwrap().iter().map(numbers).collect();
                assert_eq!(paths.len(), wanted.len(), "{name}");
                paths.iter().zip(&wanted).for_each(|(path, wanted)| close(path, wanted, name));
                assert!(annotation.appearance.is_some(), "{name}: readers need an appearance");
            }
        }
    }
}

#[test]
fn a_typed_signature_is_an_italic_free_text_and_an_empty_one_is_refused() {
    for case in fixture()["typed"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let mut snapshot = blank();
        run(&mut snapshot, "create-annotation", vec![("page", DslValue::float(1.0)), ("object", text("signature")), ("text", text(case["text"].as_str().unwrap())), ("x", DslValue::float(36.0)), ("y", DslValue::float(36.0))]).expect(name);
        let saved = decode_pdf(&encode_pdf(&snapshot).expect(name)).expect(name);
        let annotation = &saved.pages[0].annotations[0];
        assert_eq!(annotation.contents.as_deref(), case["contents"].as_str(), "{name}");
        assert!(matches!(annotation.kind, PdfAnnotationKind::FreeText { .. }) && annotation.appearance.is_some(), "{name}");
        assert!(saved.fonts.iter().any(|font| font.base_font() == case["face"].as_str().unwrap()), "{name}");
    }
    for empty in fixture()["refused"].as_array().unwrap() {
        let mut snapshot = blank();
        assert!(run(&mut snapshot, "create-annotation", vec![("page", DslValue::float(1.0)), ("object", text("signature")), ("text", text(empty.as_str().unwrap()))]).is_err());
        assert!(snapshot.pages[0].annotations.is_empty());
    }
}

#[test]
fn the_armed_signature_pen_commits_signature_strokes() {
    let snapshot = blank();
    let mut view = ViewState { placement: SIGNATURE_MODE.into(), tools: ToolSettings::default().encode(), ..Default::default() };
    let pointer = |tool: &str, at: f64| {
        let number = DslValue::float;
        edit_from_action(tool, Some(&args(vec![("worldX", number(at)), ("worldY", number(at)), ("x", number(at)), ("y", number(at)), ("zoom", number(1.0)), ("button", number(0.0)), ("cancelled", DslValue::Bool(false)), ("pointerType", text("pen"))]))).expect("pointer action").payload
    };
    let mut released = None;
    for (tool, at) in [("canvasPointerDown", 40.0), ("canvasPointerMove", 60.0), ("canvasPointerUp", 60.0)] {
        let step = pointer_step(&snapshot, &[], &view, PointerMode::Edit, tool, &pointer(tool, at)).expect("pointer step");
        if let Some(next) = &step.view {
            view.clone_from(next);
        }
        released = step.placement.or(released);
    }
    let (action, arguments) = released.expect("a finished stroke");
    assert_eq!(action, "create-annotation");
    assert!(arguments.as_object().unwrap_or_default().iter().any(|(key, value)| key == "object" && *value == text("signature")));
}
