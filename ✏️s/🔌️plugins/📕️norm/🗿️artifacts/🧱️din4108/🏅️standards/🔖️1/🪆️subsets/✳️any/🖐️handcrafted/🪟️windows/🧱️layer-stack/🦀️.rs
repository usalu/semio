//! 🧱️ The layer stack: the layers of one envelope element from the interior to the exterior surface as hatched blocks with draggable interface markers, its U-value against the limit, and one editable group per layer (thickness, λ, μ) with insert and remove of layers.
//!
//! 🔗️ EN ISO 6946 (Wärmedurchgangskoeffizient), DIN 4108-2 (Mindestwärmeschutz), DIN 4108-4 (Bemessungswerte).

use crate::handcrafted::Cx;
use semio_framework_value::DslValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din4108_model::{EnvelopeElement, LayerDocument};
use semio_s_artifact_norm_din4108_scene::{insulation_check, layer_stack, u_value_of};
use semio_s_plugin_norm_compliance::CheckStatus;
use semio_s_plugin_norm_app_surface::{named_entries, remedy_chip_rows, render_signature_window, signature_table_row, SignatureEntry, SignatureGroup, SignatureSection};

pub use semio_s_artifact_norm_din4108_scene::DRAWN_LAYERS;

/// 🖼️ The sentence that says why an element of `layers` layers is not drawn, empty while it is.
pub fn undrawn(cx: &Cx<'_>, layers: usize) -> String {
    if layers <= DRAWN_LAYERS {
        return String::new();
    }
    cx.say(&format!(" Not drawn: the drawing holds up to {DRAWN_LAYERS} layers, this element has {layers}; all {layers} are in the list."), &format!(" Nicht gezeichnet: Die Zeichnung fasst bis zu {DRAWN_LAYERS} Schichten, dieses Bauteil hat {layers}; alle {layers} stehen in der Liste."))
}

/// 📐️ The path of a field of the layer `layer` of the element `element`.
pub fn layer_path(element: &str, layer: &str, field: &str) -> String {
    format!("elements[id={element}].layers[id={layer}].{field}")
}

/// 📐️ The path of the layer list of the element `element`.
pub fn layers_path(element: &str) -> String {
    format!("elements[id={element}].layers")
}

/// 📏️ A thickness in millimetres, with one decimal only where it is needed: a foil of 0.2 mm is not 0 mm.
fn millimetres(cx: &Cx<'_>, thickness_m: f64) -> String {
    let value = thickness_m * 1000.0;
    cx.num(value, if (value - value.round()).abs() < 0.05 { 0 } else { 1 })
}

/// 🌡️ The insulation line of an element: its U-value, then the check that judges it with value, limit and status. That is the U-value with corrections where it applies, else the thermal resistance of the layers against Table 3.
pub fn u_value_line(cx: &Cx<'_>, element: &EnvelopeElement) -> String {
    let value = u_value_of(element).map_or_else(|| cx.say("no layers", "keine Schichten"), |u| format!("{} W/(m²·K)", cx.num(u, 3)));
    match insulation_check(cx.report, &element.id) {
        None => format!("U = {value}"),
        Some(check) if check.status == CheckStatus::NotApplicable || check.limit.value <= 0.0 => format!("U = {value} · {}", cx.check_line(check)),
        Some(check) if check.id.starts_with("din4108-6.") => format!("U = {value} · {} {} W/(m²·K) · {}", cx.say("limit", "Grenzwert"), cx.num(check.limit.value, 3), cx.check_line(check)),
        Some(check) => format!("U = {value} · R = {} m²·K/W · {} {} m²·K/W · {}", cx.num(check.computed.value, 3), cx.say("minimum", "Mindestwert"), cx.num(check.limit.value, 2), cx.check_line(check)),
    }
}

/// 📝️ The text alternative of the drawing: the first layers in words and how many more the list holds, the thickness and the U-value.
pub fn alternative(cx: &Cx<'_>) -> String {
    let Some(element) = cx.element() else { return cx.say("The model has no envelope element yet.", "Das Modell hat noch kein Bauteil.") };
    let total: f64 = element.layers.iter().map(|layer| layer.thickness_m).sum();
    let layers = named_entries(element.layers.len(), ", ", ("in the list below", "in der Liste unten"), cx.locale, |index| {
        let layer = &element.layers[index];
        format!("{} {} mm", cx.material(&layer.material_id), millimetres(cx, layer.thickness_m))
    });
    format!(
        "{} {}: {} {}, {} {} mm, {}. {}.{}",
        cx.kind(&element.kind),
        element.id,
        element.layers.len(),
        cx.say("layers from the interior to the exterior surface", "Schichten von der Innen- zur Außenoberfläche"),
        cx.say("total thickness", "Gesamtdicke"),
        cx.num(total * 1000.0, 0),
        u_value_line(cx, element),
        layers,
        undrawn(cx, element.layers.len())
    )
}

fn layer_entry<'e>(cx: &Cx<'_>, base: &str, element: &EnvelopeElement, list: &'e str, index: usize, layer: &LayerDocument) -> SignatureEntry<'e> {
    let resistance = if layer.lambda > 0.0 { layer.thickness_m / layer.lambda } else { 0.0 };
    SignatureEntry {
        id: format!("{base}.layer.{}", layer.id),
        title: format!("{} · {} · {} mm", index + 1, cx.material(&layer.material_id), millimetres(cx, layer.thickness_m)),
        open: index == 0,
        values: Some((
            format!("{base}.twin.{}", layer.id),
            cx.say("Characteristic values", "Kennwerte"),
            vec![format!("d {} mm", millimetres(cx, layer.thickness_m)), format!("λ {} W/(m·K)", cx.num(layer.lambda, 3)), format!("μ {}", cx.num(layer.mu, if layer.mu.fract() == 0.0 { 0 } else { 1 })), format!("R {} m²·K/W", cx.num(resistance, 3))],
        )),
        paths: ["thicknessM", "lambda", "mu"].iter().map(|field| layer_path(&element.id, &layer.id, field)).collect(),
        remove: Some((list, index, ("Remove layer", "Schicht entfernen"))),
    }
}

/// 🪟️ The layer stack window: the overview of the elements, the insulation verification of the followed element with its remedies, every layer of the followed element as an editable entry, the drawing, its text alternative and table twin.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree, windows);
    let elements = &cx.document.elements;
    let element = cx.element();
    let list = element.map_or_else(String::new, |element| layers_path(&element.id));
    let mut sections = vec![SignatureSection::overview(format!("{body_key}.elements"), cx.say(&format!("Envelope elements ({})", elements.len()), &format!("Bauteile ({})", elements.len())), elements.len(), |index| {
        let element = &elements[index];
        signature_table_row(format!("{body_key}.element.{}", element.id), &format!("{} {}", cx.kind(&element.kind), element.id), &[format!("{} m²", cx.num(element.area_m2, 1)), u_value_line(cx, element)])
    })];
    if let Some(check) = element.and_then(|element| insulation_check(cx.report, &element.id)) {
        let id = format!("{body_key}.verdict");
        let mut rows = vec![signature_table_row(id.clone(), &check.title.resolve(&cx.locale), &[cx.check_line(check)])?];
        rows.extend(remedy_chip_rows(&id, check, cx.locale, cx.controller, cx.meta_fn)?);
        sections.push(SignatureGroup { key: format!("{id}.group"), title: cx.say("Verification of the insulation and its remedies", "Nachweis der Dämmung und seine Abhilfen"), rows }.into());
    }
    if let Some(element) = element {
        let title = cx.say(&format!("Layers of {} ({})", element.id, element.layers.len()), &format!("Schichten von {} ({})", element.id, element.layers.len()));
        let list = list.as_str();
        let row = move |index: usize| layer_entry(cx, body_key, element, list, index, &element.layers[index]).build(body_key, &sig);
        sections.push(SignatureSection::entries(sig, body_key, format!("{body_key}.layers"), title, element.layers.len(), Some((list.to_owned(), ("Add layer", "Schicht hinzufügen"))), row));
    }
    let drawing: Vec<_> = element.and_then(|element| layer_stack(cx.report, element)).into_iter().collect();
    render_signature_window(body_key, &cx.say("Layer build-up with U-value", "Bauteilaufbau mit U-Wert"), &alternative(cx), sections, &drawing, cx.controller, windows, cx.locale)
}
