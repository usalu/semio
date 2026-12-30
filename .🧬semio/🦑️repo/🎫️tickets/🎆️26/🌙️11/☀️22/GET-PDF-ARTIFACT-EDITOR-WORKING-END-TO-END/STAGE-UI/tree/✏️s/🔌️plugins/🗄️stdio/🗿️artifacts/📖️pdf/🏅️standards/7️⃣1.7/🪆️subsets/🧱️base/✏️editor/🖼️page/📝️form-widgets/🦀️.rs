//! 📝️ Form widgets on the page: what a placed widget fills, how a press on it fills it and what it is called.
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
