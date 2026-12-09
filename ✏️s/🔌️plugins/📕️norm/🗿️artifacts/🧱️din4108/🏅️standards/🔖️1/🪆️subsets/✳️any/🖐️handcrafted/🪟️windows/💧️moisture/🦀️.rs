//! 💧️ The moisture window: the winter temperature profile and the Glaser vapour-pressure diagram of the followed element with their table twins, the verifications of DIN 4108-3 and the inputs that drive the diagram (indoor climate and the vapour resistance of each layer).
//!
//! 🔗️ DIN 4108-3 (Klimabedingter Feuchteschutz), EN ISO 13788, DIN 4108 Beiblatt 2.

use crate::handcrafted::windows::layer_stack::{layer_path, LAYER_ROWS};
use crate::handcrafted::Cx;
use semio_s_plugin_norm_app_surface::blocks::group_row;
use semio_framework_value::DslValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din4108_model::EnvelopeElement;
use semio_s_artifact_norm_din4108_scene::diagrams;
use semio_s_plugin_norm_app_surface::{render_signature_window, signature_field_rows, signature_table_row, SignatureGroup};
use semio_s_plugin_norm_structural_scene::Diagram2d;

/// 💧️ The verifications of DIN 4108-3 of an element: every check whose id names the part and the element.
pub fn checks_of<'a>(cx: &Cx<'a>, element: &EnvelopeElement) -> Vec<&'a semio_s_plugin_norm_compliance::CheckResult> {
    cx.report.checks.iter().filter(|check| check.id.starts_with("din4108-3.") && check.id.ends_with(&format!(".{}", element.id))).collect()
}

/// 📈️ The drawings of the window: temperature profile and Glaser diagram of the element.
pub fn drawings(cx: &Cx<'_>, element: &EnvelopeElement) -> Vec<Diagram2d> {
    diagrams(cx.document, cx.report, Some(&element.id)).into_iter().filter(|diagram| diagram.id.starts_with("temperature:") || diagram.id.starts_with("glaser:")).collect()
}

/// 📝️ The text alternative of the drawings: the verdict of the Glaser verification in words.
pub fn alternative(cx: &Cx<'_>) -> String {
    let Some(element) = cx.element() else { return cx.say("The model has no envelope element yet.", "Das Modell hat noch kein Bauteil.") };
    let verdicts: Vec<String> = checks_of(cx, element).into_iter().map(|check| cx.check_line(check)).collect();
    let climate = format!("{} °C, {} %", cx.num(cx.document.t_int_c, 1), cx.num(cx.document.rh_int * 100.0, 0));
    let head = cx.say(&format!("{} {}: temperature and vapour pressure from the interior to the exterior surface at indoor climate {climate}.", cx.kind(&element.kind), element.id), &format!("{} {}: Temperatur und Dampfdruck von der Innen- zur Außenoberfläche bei Raumklima {climate}.", cx.kind(&element.kind), element.id));
    if verdicts.is_empty() { format!("{head} {}", cx.say("The Glaser verification does not apply to this element.", "Das Glaser-Verfahren ist für dieses Bauteil nicht anwendbar.")) } else { format!("{head} {}", verdicts.join("; ")) }
}

/// 🪟️ The moisture window: verdicts, inputs and the two drawings of the followed element.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree);
    let climate: Vec<String> = ["tIntC", "rhInt", "hasMechanicalVentilation"].iter().map(|path| (*path).to_owned()).collect();
    let mut groups = vec![SignatureGroup { key: format!("{body_key}.climate"), title: cx.say("Indoor climate (DIN 4108-3)", "Raumklima (DIN 4108-3)"), rows: signature_field_rows(body_key, &sig, &climate)? }];
    let mut drawn = Vec::new();
    if let Some(element) = cx.element() {
        let verdicts = checks_of(cx, element).into_iter().enumerate().map(|(index, check)| signature_table_row(format!("{body_key}.check.{index}"), &check.title.resolve(&cx.locale), &[cx.check_line(check), format!("{} {}", cx.say("computed", "berechnet"), cx.num(check.computed.value, 3)), format!("{} {}", cx.say("limit", "Grenzwert"), cx.num(check.limit.value, 3))])).collect::<UiAssemblyResult<Vec<_>>>()?;
        groups.push(SignatureGroup { key: format!("{body_key}.verdicts"), title: cx.say(&format!("Verifications of {}", element.id), &format!("Nachweise von {}", element.id)), rows: verdicts });
        let mut layer_rows = Vec::new();
        for (index, layer) in element.layers.iter().enumerate().take(LAYER_ROWS) {
            let paths = vec![layer_path(&element.id, &layer.id, "mu"), layer_path(&element.id, &layer.id, "thicknessM")];
            let mut rows = vec![signature_table_row(format!("{body_key}.sd.{}", layer.id), &cx.say("Diffusion-equivalent air layer thickness s_d", "Wasserdampfdiffusionsäquivalente Luftschichtdicke s_d"), &[format!("{} m", cx.num(layer.mu * layer.thickness_m, 2))])?];
            rows.extend(signature_field_rows(body_key, &sig, &paths)?);
            layer_rows.push(group_row(format!("{body_key}.layer.{}", layer.id), format!("{} · {}", index + 1, cx.material(&layer.material_id)), index == 0, rows)?);
        }
        groups.push(SignatureGroup { key: format!("{body_key}.layers"), title: cx.say("Vapour resistance of the layers", "Dampfdiffusionswiderstand der Schichten"), rows: layer_rows });
        drawn = drawings(cx, element);
    }
    render_signature_window(body_key, &cx.say("Moisture protection (Glaser)", "Feuchteschutz (Glaser-Verfahren)"), &alternative(cx), groups, &drawn, cx.controller, windows, cx.locale)
}
