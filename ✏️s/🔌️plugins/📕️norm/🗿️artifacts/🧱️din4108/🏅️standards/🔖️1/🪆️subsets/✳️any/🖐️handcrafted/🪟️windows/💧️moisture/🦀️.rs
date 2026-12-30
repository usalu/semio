//! 💧️ The moisture window: the winter temperature profile and the Glaser vapour-pressure diagram of the followed element with their table twins, the verifications of DIN 4108-3 with the vapour resistance of each layer that drives them, and the mould check of DIN 4108-2 with the indoor climate that drives it.
//!
//! 🔗️ DIN 4108-3 (Klimabedingter Feuchteschutz), EN ISO 13788, DIN 4108 Beiblatt 2.

use crate::handcrafted::windows::layer_stack::layer_path;
use crate::handcrafted::windows::layer_stack::{undrawn, DRAWN_LAYERS};
use crate::handcrafted::Cx;
use semio_framework_value::DslValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din4108_model::EnvelopeElement;
use semio_s_artifact_norm_din4108_scene::diagrams;
use semio_s_plugin_norm_app_surface::{render_signature_window, signature_field_rows, signature_table_row, SignatureEntry, SignatureGroup, SignatureSection};
use semio_s_plugin_norm_structural_scene::Diagram2d;

/// 💧️ The moisture verifications of an element: every check of DIN 4108-3 whose id names the element, and its mould check of DIN 4108-2.
pub fn checks_of<'a>(cx: &Cx<'a>, element: &EnvelopeElement) -> Vec<&'a semio_s_plugin_norm_compliance::CheckResult> {
    cx.report.checks.iter().filter(|check| (check.id.starts_with("din4108-3.") || check.id.starts_with("din4108-2.frsi.")) && check.id.ends_with(&format!(".{}", element.id))).collect()
}

/// 📈️ The drawings of the window: temperature profile and Glaser diagram of the element, none beyond [`DRAWN_LAYERS`] layers.
pub fn drawings(cx: &Cx<'_>, element: &EnvelopeElement) -> Vec<Diagram2d> {
    if element.layers.len() > DRAWN_LAYERS {
        return Vec::new();
    }
    diagrams(cx.document, cx.report, Some(&element.id)).into_iter().filter(|diagram| diagram.id.starts_with("temperature:") || diagram.id.starts_with("glaser:")).collect()
}

/// 📝️ The text alternative of the drawings: the verdict of the Glaser verification in words.
pub fn alternative(cx: &Cx<'_>) -> String {
    let Some(element) = cx.element() else { return cx.say("The model has no envelope element yet.", "Das Modell hat noch kein Bauteil.") };
    let verdicts: Vec<String> = checks_of(cx, element).into_iter().map(|check| cx.check_line(check)).collect();
    let climate = format!("{} °C, {} %", cx.num(cx.document.t_int_c, 1), cx.num(cx.document.rh_int * 100.0, 0));
    let glaser = checks_of(cx, element).iter().any(|check| check.id.starts_with("din4108-3."));
    let head = cx.say(&format!("{} {}: temperature and vapour pressure from the interior to the exterior surface at the fixed winter climate of DIN 4108-3 Annex A (20 °C and 50 % inside, -5 °C and 80 % outside). The indoor climate entered, {climate}, decides the mould check.", cx.kind(&element.kind), element.id), &format!("{} {}: Temperatur und Dampfdruck von der Innen- zur Außenoberfläche beim festen Winterklima nach DIN 4108-3 Anhang A (innen 20 °C und 50 %, außen -5 °C und 80 %). Das eingegebene Raumklima, {climate}, entscheidet über den Schimmelnachweis.", cx.kind(&element.kind), element.id));
    let head = head + &undrawn(cx, element.layers.len());
    let verdicts = verdicts.join("; ");
    if glaser { format!("{head} {verdicts}") } else { format!("{head} {} {verdicts}", cx.say("The Glaser verification does not apply to this element.", "Das Glaser-Verfahren ist für dieses Bauteil nicht anwendbar.")).trim_end().to_owned() }
}

fn verdict_cells(cx: &Cx<'_>, check: &semio_s_plugin_norm_compliance::CheckResult) -> Vec<String> {
    let unit = if check.id.starts_with("din4108-3.") { " kg/m²" } else { "" };
    let numbers = check.rated_utilisation().map(|_| [format!("{} {}{unit}", cx.say("computed", "berechnet"), cx.num(check.computed.value, 3)), format!("{} {}{unit}", cx.say("limit", "Grenzwert"), cx.num(check.limit.value, 3))]);
    std::iter::once(cx.check_line(check)).chain(numbers.into_iter().flatten()).collect()
}

fn layer_entry(cx: &Cx<'_>, base: &str, element: &EnvelopeElement, index: usize) -> SignatureEntry<'static> {
    let layer = &element.layers[index];
    SignatureEntry {
        id: format!("{base}.layer.{}", layer.id),
        title: format!("{} · {}", index + 1, cx.material(&layer.material_id)),
        open: index == 0,
        values: Some((format!("{base}.sd.{}", layer.id), cx.say("Diffusion-equivalent air layer thickness s_d", "Wasserdampfdiffusionsäquivalente Luftschichtdicke s_d"), vec![format!("{} m", cx.num(layer.mu * layer.thickness_m, 2))])),
        paths: vec![layer_path(&element.id, &layer.id, "mu"), layer_path(&element.id, &layer.id, "thicknessM")],
        remove: None,
    }
}

/// 🪟️ The moisture window: verdicts, inputs and the two drawings of the followed element.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree, windows);
    let climate: Vec<String> = ["tIntC", "rhInt"].iter().map(|path| (*path).to_owned()).collect();
    let mut sections = vec![SignatureGroup { key: format!("{body_key}.climate"), title: cx.say("Indoor climate (mould check, DIN 4108-2)", "Raumklima (Schimmelnachweis, DIN 4108-2)"), rows: signature_field_rows(body_key, &sig, &climate)? }.into()];
    let mut drawn = Vec::new();
    if let Some(element) = cx.element() {
        let verdicts = checks_of(cx, element).into_iter().enumerate().map(|(index, check)| signature_table_row(format!("{body_key}.check.{index}"), &check.title.resolve(&cx.locale), &verdict_cells(cx, check))).collect::<UiAssemblyResult<Vec<_>>>()?;
        sections.push(SignatureGroup { key: format!("{body_key}.verdicts"), title: cx.say(&format!("Verifications of {}", element.id), &format!("Nachweise von {}", element.id)), rows: verdicts }.into());
        let count = element.layers.len();
        let title = cx.say(&format!("Vapour resistance of the layers ({count})"), &format!("Dampfdiffusionswiderstand der Schichten ({count})"));
        sections.push(SignatureSection::entries(sig, body_key, format!("{body_key}.layers"), title, count, None, move |index| layer_entry(cx, body_key, element, index).build(body_key, &sig)));
        drawn = drawings(cx, element);
    }
    render_signature_window(body_key, &cx.say("Moisture protection (Glaser)", "Feuchteschutz (Glaser-Verfahren)"), &alternative(cx), sections, &drawn, cx.controller, windows, cx.locale)
}
