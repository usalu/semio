//! 🌡️ The adaptive comfort chart: the operative temperature of the followed room against the running-mean outdoor temperature with the category bands I to IV, the comfort model and the temperatures that drive it as inputs, and the verdicts of the room with their remedies.
//!
//! 🔗️ DIN EN 16798-1 Anhang B.2 (adaptives Modell), Tabelle B.2 (Auslegungstemperaturen).

use crate::handcrafted::{verdict_rows, zone_path, Cx};
use super::room_name;
use semio_framework_value::DslValue;
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din16798_scene::{category_name, category_number, diagrams};
use semio_s_plugin_norm_app_surface::{render_signature_window, shortened_row, signature_field_rows, signature_table_row, SignatureGroup};
use semio_s_plugin_norm_structural_scene::Diagram2d;

/// 🔢️ The verifications shown for the room; the checks list holds every one.
pub const CHECK_ROWS: usize = 4;

/// 📈️ The drawings of the window: the adaptive chart and the operative-temperature chart of the room.
pub fn drawings(cx: &Cx<'_>, zone_id: &str) -> Vec<Diagram2d> {
    diagrams(cx.document, cx.report, Some(zone_id)).into_iter().filter(|diagram| diagram.id.starts_with("adaptive:") || diagram.id.starts_with("operative:")).collect()
}

/// 📝️ The text alternative of the chart: the room, its category and model, the running-mean temperature and the operative temperatures.
pub fn alternative(cx: &Cx<'_>) -> String {
    let Some(zone) = cx.zone() else { return cx.say("The model has no room yet.", "Das Modell hat noch keinen Raum.") };
    format!(
        "{} {} {}, {}: θ_rm {} °C, {} {} °C, {} {} °C.",
        room_name(cx, zone),
        cx.say("category", "Kategorie"),
        category_name(category_number(zone)),
        match zone.comfort_model.as_str() {
            "adaptive" => cx.say("adaptive model", "adaptives Modell"),
            "fixed_hvac" => cx.say("fixed HVAC model (PMV/PPD)", "festes Modell (PMV/PPD)"),
            "fixed_hvac_seasonal_operating" => cx.say("fixed HVAC, winter heating and summer mechanical cooling confirmed", "festes HVAC-Modell, Winterheizung und mechanische Sommerkühlung bestätigt"),
            "fixed_hvac_personal_fan" => cx.say("fixed HVAC, workplace fan control and adjustable clothing confirmed", "festes HVAC-Modell, Ventilatorregelung am Arbeitsplatz und anpassbare Bekleidung bestätigt"),
            other => other.to_owned(),
        },
        cx.num(cx.document.theta_rm_c, 1),
        cx.say("winter operative", "Operative Temperatur Winter"),
        cx.num(zone.t_op_winter_c, 1),
        cx.say("summer operative", "Operative Temperatur Sommer"),
        cx.num(zone.t_op_summer_c, 1)
    )
}

/// 🪟️ The comfort chart window: inputs, verdicts and the two drawings of the followed room.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree, windows);
    let mut groups = vec![SignatureGroup { key: format!("{body_key}.climate"), title: cx.say("Outdoor climate (Annex B.2)", "Außenklima (Anhang B.2)"), rows: signature_field_rows(body_key, &sig, &["thetaRmC".to_owned()])? }];
    let mut drawn = Vec::new();
    if let Some(zone) = cx.zone() {
        let paths: Vec<String> = ["comfortCategory", "comfortModel", "mechanicalCooling", "tOpWinterC", "tOpSummerC"].iter().map(|field| zone_path(&zone.id, field)).collect();
        groups.push(SignatureGroup { key: format!("{body_key}.room"), title: format!("{} {}", cx.say("Room", "Raum"), room_name(cx, zone)), rows: signature_field_rows(body_key, &sig, &paths)? });
        let mut verdicts = Vec::new();
        let checks = cx.checks_of(zone);
        for (index, check) in checks.iter().copied().take(CHECK_ROWS).enumerate() {
            if index == 0 {
                verdicts.extend(verdict_rows(cx, body_key, check)?);
            } else {
                verdicts.push(signature_table_row(format!("{body_key}.check.{index}"), &check.title.resolve(&cx.locale), &[cx.check_line(check)])?);
            }
        }
        verdicts.extend(shortened_row(&format!("{body_key}.verdicts"), checks.len().min(CHECK_ROWS), checks.len(), ("Verifications shown", "Gezeigte Nachweise"), Some(("in the checks list", "in der Nachweisliste")), cx.locale)?);
        groups.push(SignatureGroup { key: format!("{body_key}.verdicts"), title: cx.say("Verifications of the room", "Nachweise des Raums"), rows: verdicts });
        drawn = drawings(cx, &zone.id);
    }
    render_signature_window(body_key, &cx.say("Adaptive comfort chart", "Adaptives Komfortdiagramm"), &alternative(cx), groups, &drawn, cx.controller, windows, cx.locale)
}
