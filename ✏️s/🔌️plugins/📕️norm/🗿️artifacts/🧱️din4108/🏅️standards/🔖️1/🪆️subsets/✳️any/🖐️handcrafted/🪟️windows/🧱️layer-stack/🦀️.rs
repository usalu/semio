//! 🧱️ The layer stack: the layers of one envelope element from the interior to the exterior surface as hatched blocks with draggable interface markers, its U-value against the limit, and one editable group per layer (thickness, λ, μ) with insert and remove of layers.
//!
//! 🔗️ EN ISO 6946 (Wärmedurchgangskoeffizient), DIN 4108-2 (Mindestwärmeschutz), DIN 4108-4 (Bemessungswerte).

use crate::handcrafted::Cx;
use semio_s_plugin_norm_app_surface::blocks::{add_row, group_row};
use semio_framework_value::DslValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din4108_model::{EnvelopeElement, LayerDocument};
use semio_s_artifact_norm_din4108_scene::{layer_stack, u_value_of};
use semio_s_plugin_norm_app_surface::{render_signature_window, signature_field_rows, signature_remove_row, signature_table_row, SignatureGroup};

/// 🔢️ The layers shown as editable groups; the outliner lists every layer.
pub const LAYER_ROWS: usize = 8;

/// 📐️ The path of a field of the layer `layer` of the element `element`.
pub fn layer_path(element: &str, layer: &str, field: &str) -> String {
    format!("elements[id={element}].layers[id={layer}].{field}")
}

/// 📐️ The path of the layer list of the element `element`.
pub fn layers_path(element: &str) -> String {
    format!("elements[id={element}].layers")
}

/// 🌡️ The U-value line of an element: value, limit and the status of its verification.
pub fn u_value_line(cx: &Cx<'_>, element: &EnvelopeElement) -> String {
    let value = u_value_of(element).map_or_else(|| cx.say("no layers", "keine Schichten"), |u| format!("{} W/(m²·K)", cx.num(u, 3)));
    match cx.check(&format!("din4108-6.u.{}", element.id)) {
        Some(check) => format!("U = {value} · {} {} W/(m²·K) · {}", cx.say("limit", "Grenzwert"), cx.num(check.limit.value, 3), cx.check_line(check)),
        None => format!("U = {value}"),
    }
}

/// 📝️ The text alternative of the drawing: the layers in words, the thickness and the U-value.
pub fn alternative(cx: &Cx<'_>) -> String {
    let Some(element) = cx.element() else { return cx.say("The model has no envelope element yet.", "Das Modell hat noch kein Bauteil.") };
    let total: f64 = element.layers.iter().map(|layer| layer.thickness_m).sum();
    let layers: Vec<String> = element.layers.iter().map(|layer| format!("{} {} mm", cx.material(&layer.material_id), cx.num(layer.thickness_m * 1000.0, 0))).collect();
    format!(
        "{} {}: {} {}, {} {} mm, {}. {}",
        cx.kind(&element.kind),
        element.id,
        element.layers.len(),
        cx.say("layers from the interior to the exterior surface", "Schichten von der Innen- zur Außenoberfläche"),
        cx.say("total thickness", "Gesamtdicke"),
        cx.num(total * 1000.0, 0),
        u_value_line(cx, element),
        layers.join(", ")
    )
}

fn layer_group(cx: &Cx<'_>, sig: &semio_s_plugin_norm_app_surface::SignatureContext<'_>, base: &str, element: &EnvelopeElement, index: usize, layer: &LayerDocument) -> UiAssemblyResult<BuiltNode> {
    let paths: Vec<String> = ["thicknessM", "lambda", "mu"].iter().map(|field| layer_path(&element.id, &layer.id, field)).collect();
    let mut rows = vec![signature_table_row(
        format!("{base}.twin.{}", layer.id),
        &cx.say("Characteristic values", "Kennwerte"),
        &[format!("d {} mm", cx.num(layer.thickness_m * 1000.0, 0)), format!("λ {} W/(m·K)", cx.num(layer.lambda, 3)), format!("μ {}", cx.num(layer.mu, 0)), format!("R {} m²·K/W", cx.num(if layer.lambda > 0.0 { layer.thickness_m / layer.lambda } else { 0.0 }, 3))],
    )?];
    rows.extend(signature_field_rows(base, sig, &paths)?);
    rows.extend(signature_remove_row(base, sig, &layers_path(&element.id), index, "Remove layer", "Schicht entfernen")?);
    group_row(format!("{base}.layer.{}", layer.id), format!("{} · {} · {} mm", index + 1, cx.material(&layer.material_id), cx.num(layer.thickness_m * 1000.0, 0)), index == 0, rows)
}

fn overview(cx: &Cx<'_>, base: &str) -> UiAssemblyResult<Vec<BuiltNode>> {
    cx.document
        .elements
        .iter()
        .map(|element| signature_table_row(format!("{base}.element.{}", element.id), &format!("{} {}", cx.kind(&element.kind), element.id), &[format!("{} m²", cx.num(element.area_m2, 1)), u_value_line(cx, element)]))
        .collect()
}

/// 🪟️ The layer stack window: the drawing, its text alternative and table twin, the overview of the elements and the layer groups of the followed element.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree);
    let mut groups = vec![SignatureGroup { key: format!("{body_key}.elements"), title: cx.say(&format!("Envelope elements ({})", cx.document.elements.len()), &format!("Bauteile ({})", cx.document.elements.len())), rows: overview(cx, body_key)? }];
    let mut drawings = Vec::new();
    if let Some(element) = cx.element() {
        let mut rows = Vec::new();
        for (index, layer) in element.layers.iter().enumerate().take(LAYER_ROWS) {
            rows.push(layer_group(cx, &sig, body_key, element, index, layer)?);
        }
        rows.extend(add_row(cx.controller, cx.locale, body_key, &layers_path(&element.id), element.layers.len(), "Add layer", "Schicht hinzufügen")?);
        groups.push(SignatureGroup { key: format!("{body_key}.layers"), title: cx.say(&format!("Layers of {} ({})", element.id, element.layers.len()), &format!("Schichten von {} ({})", element.id, element.layers.len())), rows });
        drawings.extend(layer_stack(cx.report, element));
    }
    render_signature_window(body_key, &cx.say("Layer build-up with U-value", "Bauteilaufbau mit U-Wert"), &alternative(cx), groups, &drawings, cx.controller, windows, cx.locale)
}
