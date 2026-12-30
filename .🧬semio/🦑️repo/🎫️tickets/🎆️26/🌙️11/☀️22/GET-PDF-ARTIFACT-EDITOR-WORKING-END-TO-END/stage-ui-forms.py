"""Form fields visible and fillable on the page (defect 13)."""
exec(open(__import__("pathlib").Path(__file__).with_name("stage-ui-edit.py")).read())
P = "✏️editor/🖼️page/"

def create(path, text):
    file = tree / (B + path)
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(text)

create(P + "📝️form-widgets/🦀️.rs", '''//! 📝️ Form widgets on the page: what a placed widget fills, how a press on it fills it and what it is called.
//! [PDF 32000-1 12.7](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf)

use super::*;
use semio_s_artifact_stdio_pdf_snapshot_2::standards::v1_7::subsets::base::schema::snapshot::{PdfAnnotationKind, PdfAppearanceEntry, PdfFormFieldKind};
use semio_s_artifact_stdio_pdf_page_editor_view::page_number;

//#region 📝️FormWidgets
/// 🎛️ What one widget lets a reader change.
#[derive(Clone, Debug, PartialEq)]
pub enum FormControl {
    Toggle { checked: bool },
    Radio { state: String, checked: bool },
    Text { value: String, multiline: bool, password: bool },
    Choice,
}

/// 🧾️ A visible widget of a form field that accepts a value.
#[derive(Clone, Debug, PartialEq)]
pub struct FormWidget {
    pub page: usize,
    pub slot: usize,
    pub name: String,
    pub label: String,
    pub rect: [f64; 4],
    pub control: FormControl,
}

/// 👆️ What a click on a widget does.
#[derive(Clone, Debug, PartialEq)]
pub enum FormPress {
    Fill(Value),
    Type,
    Select,
}

/// 🔎️ The widget object `id` (`p{page}:a{slot}`) stands for, unless it is hidden, read only or no value field.
pub fn form_widget(snapshot: &PdfSnapshot, id: &str) -> Option<FormWidget> {
    let (page, slot) = id.strip_prefix('p')?.split_once(":a")?;
    let (page, slot): (usize, usize) = (page.parse().ok()?, slot.parse().ok()?);
    let annotation = snapshot.pages.get(page)?.annotations.get(slot)?;
    let PdfAnnotationKind::Widget { field: Some(name), .. } = &annotation.kind else { return None };
    if annotation.flags & (2 | 32 | 64) != 0 { return None; }
    let address = [u32::try_from(page).ok()?, u32::try_from(slot).ok()?];
    let field = snapshot.acro_form.as_ref()?.field(name).filter(|field| field.widgets.contains(&address) && !field.is_read_only())?;
    let shown = annotation.appearance_state.as_deref().filter(|state| *state != "Off" && !state.is_empty());
    let control = match &field.kind {
        PdfFormFieldKind::Text { value, .. } => FormControl::Text { value: value.clone().unwrap_or_default(), multiline: field.flags & (1 << 12) != 0, password: field.is_password() },
        PdfFormFieldKind::Choice { .. } => FormControl::Choice,
        PdfFormFieldKind::Button { .. } if field.flags & (1 << 16) != 0 => return None,
        PdfFormFieldKind::Button { .. } if field.flags & (1 << 15) != 0 => {
            let PdfAppearanceEntry::States { states } = &annotation.appearance.as_ref()?.normal else { return None };
            let state = states.iter().find(|entry| entry.state != "Off")?.state.clone();
            FormControl::Radio { checked: shown == Some(state.as_str()), state }
        }
        PdfFormFieldKind::Button { .. } => FormControl::Toggle { checked: shown.is_some() },
        _ => return None,
    };
    let [x0, y0, x1, y1] = annotation.rect;
    let label = field.alternate_name.clone().filter(|label| !label.is_empty()).unwrap_or_else(|| name.clone());
    Some(FormWidget { page, slot, name: name.clone(), label, rect: [x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)], control })
}

/// 🧾️ The `fill-form-field` arguments that give the widget's field the value `text`.
pub fn widget_fill_args(widget: &FormWidget, text: &str) -> Value {
    let mut args = json!({ "page": page_number(widget.page), "object": widget.name, "text": text });
    if matches!(widget.control, FormControl::Radio { .. }) { args["widget"] = json!(format!("p{}:a{}", widget.page, widget.slot)); }
    args
}

/// 👆️ A checkbox toggles, a radio button picks its state, a single-line text field takes the keyboard; every other widget is selected so the inspector offers its values.
pub fn widget_press(widget: &FormWidget) -> FormPress {
    match &widget.control {
        FormControl::Toggle { checked } => FormPress::Fill(widget_fill_args(widget, if *checked { "Off" } else { "Yes" })),
        FormControl::Radio { state, checked: false } => FormPress::Fill(widget_fill_args(widget, state)),
        FormControl::Text { multiline: false, password: false, .. } => FormPress::Type,
        _ => FormPress::Select,
    }
}
//#endregion 📝️FormWidgets
''')

L = P + "🧱️model/📦️packages/🦀️rust/🦀️.rs"
edit(L, '#[path = "../../../🖌️graphics/🦀️.rs"]', '#[path = "../../../📝️form-widgets/🦀️.rs"]\nmod form_widgets;\npub use self::form_widgets::*;\n#[path = "../../../🖌️graphics/🦀️.rs"]')

S = P + "🗺️scene/🦀️.rs"
edit(S, '''        for object in painted.objects.iter() {
            layers.extend_from_slice(&object.layers);
''', '''        for object in painted.objects.iter() {
            layers.extend_from_slice(&object.layers);
            if form_widget(snapshot, &object.id).is_some() {
                let [x, y, width, height] = object.frame;
                let mut mark = json!({ "id": format!("{}.field", object.id), "segments": rect_segments(x, y, width, height), "fill": { "color": [0.2, 0.45, 0.95, 0.14] }, "stroke": { "color": [0.15, 0.35, 0.75, 0.9], "width": 1.0, "screenSpace": true } });
                constrain_clip(&mut mark, object.clip);
                layers.push(mark);
            }
''')

M = P + "🖐️manipulation/🦀️.rs"
edit(M, '''        "canvasPointerUp" => match open() {
            Some(gesture) => {''', '''        "canvasPointerUp" => match open() {
            Some(gesture) if !gesture.travelled && pointer.button == 0.0 && !pointer.cancelled && !pointer.shift && !pointer.toggle && filled(snapshot, sheet(), &pointer, &view.layers).is_some() => {
                let (id, widget) = filled(snapshot, sheet(), &pointer, &view.layers).expect("a fillable widget under the pointer");
                form_step(view, &id, &widget)
            }
            Some(gesture) => {''')
edit(M, '''/// 🎯️ What a menu request at a canvas position is about,''', '''/// 📝️ The fillable widget under the pointer, when pressing it does more than select it.
fn filled(snapshot: &PdfSnapshot, sheet: &PageSheet, pointer: &Pointer, toggled: &str) -> Option<(String, FormWidget)> {
    let id = hit_test_layers(snapshot, sheet, pointer.x, pointer.y, toggled)?;
    let widget = form_widget(snapshot, &id).filter(|widget| widget_press(widget) != FormPress::Select)?;
    Some((id, widget))
}

/// 👆️ Selects the clicked widget and either fills it or opens its field on the page.
fn form_step(view: &ViewState, id: &str, widget: &FormWidget) -> PointerStep {
    let mut next = ViewState { gesture: String::new(), editing: String::new(), ..view.clone() };
    let press = widget_press(widget);
    if press == FormPress::Type { next.editing = id.to_owned(); }
    let placement = match press {
        FormPress::Fill(args) => Some(("fill-form-field", semio_framework_value::DslValue::from(args))),
        FormPress::Type | FormPress::Select => None,
    };
    PointerStep { effects: vec![select_effect(id, "replace")], placement, view: (next != *view).then_some(next), ..Default::default() }
}

/// 🎯️ What a menu request at a canvas position is about,''')
edit(M, "    targets(snapshot, sheet, selected, toggled).first().filter(|target| target.kind == ObjectKind::Text).map(|_| only.clone())", "    targets(snapshot, sheet, selected, toggled).first().filter(|target| target.kind == ObjectKind::Text || form_widget(snapshot, &target.id).is_some_and(|widget| widget_press(&widget) == FormPress::Type)).map(|_| only.clone())")
edit(M, '''pub fn text_edit_layer(snapshot: &PdfSnapshot, sheet: &PageSheet, id: &str, locale: Locale, toggled: &str) -> Option<Value> {
    let target''', '''pub fn text_edit_layer(snapshot: &PdfSnapshot, sheet: &PageSheet, id: &str, locale: Locale, toggled: &str) -> Option<Value> {
    if let Some(widget) = form_widget(snapshot, id) {
        return widget_edit_layer(snapshot, sheet, id, &widget);
    }
    let target''')
edit(M, '''/// 🫧️ The whole overlay lane of the page window''', '''/// ⌨️ The in-place field over a single-line text widget, named after its form field.
fn widget_edit_layer(snapshot: &PdfSnapshot, sheet: &PageSheet, id: &str, widget: &FormWidget) -> Option<Value> {
    let FormControl::Text { value, multiline: false, password: false } = &widget.control else { return None };
    let viewport = sheet.viewport(widget.page)?;
    let [left, bottom, right, top] = widget.rect;
    let (origin, along, down) = (viewport.point(left, top), viewport.point(right, top), viewport.point(left, bottom));
    let (width, height) = ((along.0 - origin.0).hypot(along.1 - origin.1), (down.0 - origin.0).hypot(down.1 - origin.1));
    let size = (height * 0.65).clamp(4.0, 14.0);
    Some(json!({ "id": "text-edit", "role": "meta", "textEdit": {
        "id": id, "x": origin.0, "y": origin.1, "width": width, "height": height, "angle": (along.1 - origin.1).atan2(along.0 - origin.0).to_degrees(), "fontSize": size, "fontFamily": "Anta", "value": value, "label": widget.label,
        "commit": { "action": "commit-text-edit", "args": { "object": id } },
        "cancel": { "action": "cancel-text-edit", "args": {} },
    } }))
}

/// 🫧️ The whole overlay lane of the page window''')

W = "✏️editor/🫧️transient/🧵️work/🦀️.rs"
edit(W, '''                if let Some(found) = page::find_object(&page_model, object).filter(|found| found.text != text) {''', '''                if let Some(widget) = page::form_widget(&page_model, object) {
                    if matches!(&widget.control, page::FormControl::Text { value, .. } if value != text) {
                        effects.push(window_action(PAGE_EDIT_REQUEST, page::WINDOW_KIND_ID, "fill-form-field", semio_framework_value::DslValue::from(page::widget_fill_args(&widget, text))));
                    }
                } else if let Some(found) = page::find_object(&page_model, object).filter(|found| found.text != text) {''')

T_ = P + "♿️text-layer/🦀️.rs"
edit(T_, '''        let label = if object.text.is_empty() {
            kind.to_owned()''', '''        let label = if let Some(widget) = form_widget(snapshot, &object.id) {
            UiText::clipped_parts(&[pick_label(locale, "Form field", "Formularfeld"), ": ", &widget.label]).as_str().to_owned()
        } else if object.text.is_empty() {
            kind.to_owned()''')

N = P + "🪟️windows/🦀️.rs"
edit(N, '''        Some(object) => match object.kind {
            ObjectKind::Text => label("Text", "Text"),''', '''        Some(object) if form_widget(snapshot, &object.id).is_some() => label("Form field", "Formularfeld").to_string(),
        Some(object) => match object.kind {
            ObjectKind::Text => label("Text", "Text"),''')
edit(N, '''        let fields = inspector_fields(snapshot, &object);
        let replacement''', '''        let widget = form_widget(snapshot, &object.id);
        let fields = inspector_fields(snapshot, &object);
        let replacement''')
edit(N, '''        let extras = object_actions(snapshot, &object, selected.unwrap_or_default(), locale);
        sections.push''', '''        let mut extras = object_actions(snapshot, &object, selected.unwrap_or_default(), locale);
        let values = if widget.is_some() { std::mem::take(&mut extras) } else { Vec::new() };
        if let (Some(widget), false) = (&widget, values.is_empty()) {
            sections.push(inspector_section(windows, "pdf-object-field", UiText::clipped(&widget.label).as_str(), true, values.len(), |index| match values.get(index) {
                Some(ObjectRow::Action(row)) => action_row(row, controller_id),
                Some(ObjectRow::Field(field)) => field_row(object.page, &object.id, field, controller_id, publication_revision, locale),
                Some(ObjectRow::Choice(choice)) => choice_row(object.page, choice, controller_id, locale),
                Some(ObjectRow::Value { id, label, value }) => value_row(id, label, value.as_str()),
                None => Err(inspector_error("pdf.object.field")),
            })?);
        }
        sections.push''')

U = P + "🧪️tests/🔬️unit/🦀️.rs"
edit(U, '#[path = "🌈️paint-fidelity/🦀️.rs"]', '#[path = "📝️form-widgets/🦀️.rs"]\nmod form_widget_presses;\n\n#[path = "🌈️paint-fidelity/🦀️.rs"]')
create(P + "🧪️tests/🔬️unit/📝️form-widgets/🦀️.rs", '''//! 📝️ Presses on form widgets against the neutral fixture, whose names, types and values MuPDF read.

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
''')
