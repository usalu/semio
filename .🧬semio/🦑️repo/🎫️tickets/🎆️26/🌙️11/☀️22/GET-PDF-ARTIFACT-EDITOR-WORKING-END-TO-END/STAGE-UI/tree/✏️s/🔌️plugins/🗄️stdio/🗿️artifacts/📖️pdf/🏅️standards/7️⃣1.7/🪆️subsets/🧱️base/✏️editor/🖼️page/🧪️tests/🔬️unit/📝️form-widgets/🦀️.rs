//! 📝️ Presses on form widgets against the neutral fixture, whose names, types and values MuPDF read.

use super::*;

fn click(snapshot: &PdfSnapshot, at: [f64; 2]) -> PointerStep {
    let payload = json!({ "x": at[0], "y": at[1] }).to_string();
    let down = pointer_step(snapshot, &[], &ViewState::default(), PointerMode::Edit, "canvasPointerDown", &payload).unwrap();
    let held = down.view.unwrap_or_default();
    pointer_step(snapshot, &[], &held, PointerMode::Edit, "canvasPointerUp", &payload).unwrap()
}

fn control(widget: &FormWidget) -> Value {
    match &widget.control {
        FormControl::Toggle { checked } => json!({ "toggle": checked }),
        FormControl::Radio { state, checked } => json!({ "radio": state, "checked": checked }),
        FormControl::Text { multiline, .. } => json!({ "text": { "multiline": multiline } }),
        FormControl::Choice => json!("choice"),
    }
}

#[test]
fn a_click_fills_types_or_selects_every_widget_of_the_fixture() {
    use crate::standards::v1_7::subsets::base::io::import::decode_pdf;
    let fixture: Value = serde_json::from_str(include_str!("../🧪️form-widgets.json")).unwrap();
    let objects: Vec<String> = fixture["objects"].as_array().unwrap().iter().map(|object| object.as_str().unwrap().to_string()).collect();
    let snapshot = decode_pdf(pdf_objects_bytes(&objects).as_bytes()).unwrap();
    for case in fixture["widgets"].as_array().unwrap() {
        let id = case["object"].as_str().unwrap();
        let at = [0, 1].map(|axis| case["at"][axis].as_f64().unwrap());
        let Some(widget) = form_widget(&snapshot, id) else {
            assert!(case["control"].is_null(), "{id}: no widget");
            assert!(click(&snapshot, at).placement.is_none(), "{id}: a read-only field takes no value");
            continue;
        };
        assert_eq!((widget.name.as_str(), widget.label.as_str(), control(&widget)), (case["name"].as_str().unwrap(), case["label"].as_str().unwrap(), case["control"].clone()), "{id}");
        let step = click(&snapshot, at);
        let typing = step.view.as_ref().is_some_and(|view| view.editing == id);
        match &case["press"] {
            Value::String(press) if press == "type" => {
                assert!(typing && step.placement.is_none(), "{id}: the field opens on the page");
                let layer = text_edit_layer(&snapshot, &in_column(&snapshot), id, semio_ui_locale::Locale::En, "").unwrap();
                assert_eq!((layer["textEdit"]["label"].as_str(), layer["textEdit"]["value"].as_str()), (case["label"].as_str(), case["value"].as_str()), "{id}");
            }
            Value::String(_) => assert!(!typing && step.placement.is_none(), "{id}: only selected"),
            press => {
                let (action, args) = step.placement.expect("a fill action");
                assert_eq!((action, args), ("fill-form-field", semio_framework_value::DslValue::from(press["fill"].clone())), "{id}");
            }
        }
        let paint = canvas_layers(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En);
        assert!(paint.contains(&format!("{id}.field")), "{id}: marked on the page");
    }
}
