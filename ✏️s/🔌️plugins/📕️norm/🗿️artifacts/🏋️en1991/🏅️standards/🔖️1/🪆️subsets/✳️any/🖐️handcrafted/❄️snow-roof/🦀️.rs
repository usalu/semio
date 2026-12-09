//! ❄️ EN 1991-1-3 snow window: the snow zone and altitude with the ground snow load s_k, each roof area with its type, pitch α, the shape coefficients μ₁ and μ₂, the drift obstruction, the exposure and thermal coefficients C_e and C_t and the roof snow load s = μ·C_e·C_t·s_k, and the shape coefficient drawing with its table twin.

use super::{diagram_set, insert_row, number_row, remove_row, row_value, table_row, choice_row, Cx, BODY_SNOW};
use semio_plugin::{BuiltNode, TreeWindows, UiAssemblyResult, UiValue};
use semio_s_artifact_norm_en1991_checks::part_1_3::{design_ground_snow_pa, mu_1, mu_2, roof_snow_pa, shape_mu};
use semio_s_artifact_norm_en1991_model::{En1991Snapshot, RoofArea};
use semio_s_plugin_norm_app_surface::handcrafted_panels::info_row;
use semio_s_plugin_norm_app_surface::{pick_diagrams, render_signature_window, ui_value_text, SignatureGroup, UnitDisplay, UnitId};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckReport};

const ZONES: [&str; 5] = ["1", "1a", "2", "2a", "3"];
const ROOF_TYPES: [(&str, &str, &str); 4] = [("monopitch", "Monopitch", "Pultdach"), ("duopitch", "Duopitch", "Satteldach"), ("flat", "Flat", "Flachdach"), ("cylindrical", "Cylindrical", "Zylindrisch")];
const ROOF_CAP: usize = 4;

/// ❄️ The ground snow load s_k in Pa of the site, `None` for an unknown zone.
pub fn ground_snow(document: &En1991Snapshot) -> Option<f64> {
    design_ground_snow_pa(document.annex, &document.snow_zone, document.altitude, document.en_sk)
}

/// 🏠 The roof snow load s in Pa of one roof area, `None` while s_k is unknown.
pub fn roof_load(document: &En1991Snapshot, roof: &RoofArea) -> Option<f64> {
    let sk = ground_snow(document)?;
    let mu = shape_mu(&roof.roof_type, roof.pitch_deg, roof.has_parapet, roof.parapet_height, roof.drift_obstruction_height, roof.multi_span, sk, document.annex);
    Some(roof_snow_pa(sk, mu, roof.c_e, roof.c_t))
}

fn fresh_id(document: &En1991Snapshot) -> String {
    (1..).map(|n| format!("roof-{n}")).find(|id| !document.roofs.iter().any(|roof| &roof.id == id)).unwrap_or_else(|| "roof".to_owned())
}

fn site_rows(cx: &Cx, document: &En1991Snapshot) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut rows = Vec::new();
    if document.annex == AnnexChoice::De {
        for zone in ZONES {
            rows.push(choice_row(cx, &format!("snow.zone.{zone}"), &format!("{} {zone}", cx.say("Zone", "Zone")), &cx.say("snow load zone of DIN EN 1991-1-3/NA", "Schneelastzone nach DIN EN 1991-1-3/NA"), "snowZone", ui_value_text(zone)?, document.snow_zone == zone)?);
        }
        rows.push(number_row(cx, "snow.altitude", &cx.say("Altitude above sea level [m]", "Geländehöhe über NN [m]"), "altitude", document.altitude, &UnitDisplay::plain(), 0, Some((-100.0, 4000.0)))?);
    } else {
        rows.push(number_row(cx, "snow.sk", "s_k [kN/m²]", "enSk", document.en_sk, &UnitDisplay::between(UnitId::Pascal, UnitId::Kilopascal), 2, Some((0.0, 20000.0)))?);
    }
    let sk = ground_snow(document).map_or_else(|| "–".to_owned(), |pa| format!("{} kN/m²", cx.number(pa / 1e3, 2)));
    rows.push(info_row("snow.sk.value", &cx.say("Ground snow load s_k", "Schneelast auf dem Boden s_k"), Some(sk))?);
    Ok(rows)
}

fn roof_rows(cx: &Cx, document: &En1991Snapshot, index: usize, roof: &RoofArea) -> UiAssemblyResult<Vec<BuiltNode>> {
    let plain = UnitDisplay::plain();
    let id = format!("snow.roof.{}", roof.id);
    let path = format!("roofs[id={}]", roof.id);
    let mut rows = Vec::new();
    for (value, en, de) in ROOF_TYPES {
        rows.push(choice_row(cx, &format!("{id}.type.{value}"), &cx.say(en, de), &cx.say("roof type", "Dachform"), &format!("{path}.roofType"), ui_value_text(value)?, roof.roof_type == value)?);
    }
    rows.push(number_row(cx, &format!("{id}.pitch"), &format!("α [°] — {}", roof.id), &format!("{path}.pitchDeg"), roof.pitch_deg, &plain, 1, Some((0.0, 90.0)))?);
    rows.push(table_row(format!("{id}.mu"), "μ₁(α), μ₂(α)", &[format!("μ₁ = {}", cx.number(mu_1(roof.pitch_deg), 2)), format!("μ₂ = {}", cx.number(mu_2(roof.pitch_deg), 2))])?);
    rows.push(number_row(cx, &format!("{id}.obstruction"), &cx.say("Drift obstruction height [m]", "Verwehungshindernis Höhe [m]"), &format!("{path}.driftObstructionHeight"), roof.drift_obstruction_height, &plain, 2, Some((0.0, 20.0)))?);
    rows.push(number_row(cx, &format!("{id}.ce"), "C_e", &format!("{path}.cE"), roof.c_e, &plain, 2, Some((0.5, 1.5)))?);
    rows.push(number_row(cx, &format!("{id}.ct"), "C_t", &format!("{path}.cT"), roof.c_t, &plain, 2, Some((0.5, 1.5)))?);
    let load = roof_load(document, roof).map_or_else(|| "–".to_owned(), |pa| format!("{} kN/m²", cx.number(pa / 1e3, 2)));
    rows.push(info_row(&format!("{id}.s"), "s = μ·C_e·C_t·s_k", Some(load))?);
    rows.extend(remove_row(cx, &format!("{id}.remove"), &format!("{} {}", cx.say("Remove", "Entfernen"), roof.id), "roofs", index)?);
    Ok(rows)
}

/// 🧱️ The groups of the window: site and ground snow load, then one group per roof area.
pub fn groups(cx: &Cx, document: &En1991Snapshot) -> UiAssemblyResult<Vec<SignatureGroup>> {
    let mut groups = vec![SignatureGroup { key: "snow.site".into(), title: cx.say("Site and ground snow load (4)", "Standort und Bodenschneelast (4)"), rows: site_rows(cx, document)? }];
    for (index, roof) in document.roofs.iter().enumerate().take(ROOF_CAP) {
        groups.push(SignatureGroup { key: format!("snow.roof.{}", roof.id), title: format!("{} {}", cx.say("Roof", "Dach"), roof.id), rows: roof_rows(cx, document, index, roof)? });
    }
    let new = row_value(vec![("id", ui_value_text(&fresh_id(document))?), ("roofType", ui_value_text("duopitch")?), ("pitchDeg", UiValue::Number(0.0)), ("cE", UiValue::Number(1.0)), ("cT", UiValue::Number(1.0)), ("hasParapet", UiValue::Bool(false)), ("parapetHeight", UiValue::Number(0.0)), ("driftObstructionHeight", UiValue::Number(0.0)), ("multiSpan", UiValue::Bool(false)), ("assumedSk", UiValue::Number(0.0))])?;
    let add = insert_row(cx, "snow.roof.add", &cx.say("Add roof area", "Dachfläche hinzufügen"), "roofs", document.roofs.len(), Some(new))?;
    groups.push(SignatureGroup { key: "snow.add".into(), title: cx.say("Roof areas", "Dachflächen"), rows: add.into_iter().collect() });
    Ok(groups)
}

/// 🪟️ The snow window body.
pub fn render(cx: &Cx, document: &En1991Snapshot, report: &CheckReport, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sk = ground_snow(document).map_or_else(|| "–".to_owned(), |pa| cx.number(pa / 1e3, 2));
    let roofs: Vec<String> = document.roofs.iter().take(ROOF_CAP).map(|roof| format!("{} α = {}°, μ₁ = {}, μ₂ = {}", roof.id, cx.number(roof.pitch_deg, 1), cx.number(mu_1(roof.pitch_deg), 2), cx.number(mu_2(roof.pitch_deg), 2))).collect();
    let listing = if roofs.is_empty() { "–".to_owned() } else { roofs.join("; ") };
    let alternative = cx.say(&format!("Snow zone {} with ground snow load s_k = {sk} kN/m²; roofs: {listing}.", document.snow_zone), &format!("Schneelastzone {} mit Bodenschneelast s_k = {sk} kN/m²; Dächer: {listing}.", document.snow_zone));
    let drawings = pick_diagrams(&diagram_set(document, report), &["snow:"]);
    render_signature_window(BODY_SNOW, &cx.say("Snow: zone, roof shape and μ₁, μ₂", "Schnee: Zone, Dachform und μ₁, μ₂"), &alternative, groups(cx, document)?, &drawings, cx.controller, windows, cx.locale)
}
