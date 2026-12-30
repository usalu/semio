//! 📈️ Diagrams: the layer-section temperature profile and the Glaser vapour-pressure profile of every envelope element (DIN 4108-3, EN ISO 6946, EN ISO 13788) and the U-value bars of the building (DIN 4108-2 and -6). Every diagram has a table twin; markers bind to checks and to document leaves.

use super::checks::{self, part_3};
use super::elements::DRAWN_LAYERS;
use super::model::{Din4108Snapshot, EnvelopeElement};
use super::norm::{CheckReport, CheckResult, CheckStatus};
use super::scene::projection_kit::diagram_parts::{column, stroke};
use super::scene::projection_kit::diagram_parts;
use super::scene::*;

const FREEZING_C: f64 = 0.0;
/// 📊️ The elements the U-value bars show at most: the followed one and the highest U-values.
pub const U_VALUE_BARS: usize = 64;

fn loc(en: &str, de: &str) -> LocalizedCopy {
    LocalizedCopy::new(en, de)
}

fn axis(en: &str, de: &str, quantity: QuantityKind, unit: &str) -> Axis {
    diagram_parts::axis(en, de, quantity, unit, AxisScale::Linear, None)
}

fn p(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

fn check_tone(report: &CheckReport, id: &str) -> Tone {
    report.checks.iter().find(|c| c.id == id && c.status != CheckStatus::NotApplicable).map_or(Tone::Neutral, |c| verdict_tone(c.status, c.utilization))
}

/// 🧭️ The check that judges the insulation of an element: a failed minimum thermal resistance of Table 3 first, then the U-value with corrections where it applies, else the resistance of Table 3 that covers a homogeneous stack.
pub fn insulation_check<'r>(report: &'r CheckReport, element: &str) -> Option<&'r CheckResult> {
    let of = |family: &str| {
        let id = format!("{family}.{element}");
        report.checks.iter().find(|check| check.id == id)
    };
    let (resistance, corrected) = (of("din4108-2.table3"), of("din4108-6.u"));
    resistance.filter(|check| check.status == CheckStatus::Fail).or(corrected.filter(|check| check.status != CheckStatus::NotApplicable)).or(resistance).or(corrected)
}

fn insulation_id(report: &CheckReport, element: &str) -> String {
    insulation_check(report, element).map_or_else(|| format!("din4108-2.table3.{element}"), |check| check.id.clone())
}

fn focus_of(element: &EnvelopeElement) -> EntityRef {
    EntityRef::new(EntityKind::Solid, element.id.clone(), format!("elements[id={}]", element.id))
}

/// 📍️ The cumulative depth of the layer interfaces from the interior surface in metres, `layers + 1` values starting at zero.
pub fn depths(element: &EnvelopeElement) -> Vec<f64> {
    let mut depth = vec![0.0];
    for layer in &element.layers {
        depth.push(depth.last().copied().unwrap_or(0.0) + layer.thickness_m);
    }
    depth
}

/// 🌡️ Temperature profile using the element's own geometry and surface resistances.
pub fn winter_profile(element: &EnvelopeElement) -> part_3::VapourProfile {
    let (r_si, r_se) = checks::surface_resistances_inclined(&element.kind, &element.adjacent, element.inclination_deg);
    part_3::vapour_profile(&element.layers, r_si, r_se, part_3::GLASER_WINTER)
}

fn interface_marker(element: &EnvelopeElement, depths: &[f64], at: usize, y: f64, check: &str, report: &CheckReport) -> Option<Marker> {
    let layer = element.layers.get(at.checked_sub(1)?)?;
    Some(Marker {
        id: format!("interface:{}:{}", element.id, layer.id),
        at: p(depths[at], y),
        shape: MarkerShape::Diamond,
        tone: check_tone(report, check),
        label: loc(&format!("Outer face of layer {}", layer.id), &format!("Außenseite der Schicht {}", layer.id)),
        utilisation: None,
        bound_check: Some(check.to_owned()),
        binding: (layer.thickness_m >= crate::handles::MIN_THICKNESS).then(|| projection_kit_binding(element, &layer.id, depths[at - 1])),
    })
}

fn projection_kit_binding(element: &EnvelopeElement, layer: &str, before: f64) -> FieldBinding {
    FieldBinding { path: format!("elements[id={}].layers[id={layer}].thicknessM", element.id), map: Affine { base: -before, k: 1.0 }, unit: "m".into(), quantise: Some(Quantise::Round { step: 0.001 }) }
}

fn temperature(report: &CheckReport, element: &EnvelopeElement) -> Option<Diagram2d> {
    if element.layers.is_empty() || element.layers.len() > DRAWN_LAYERS {
        return None;
    }
    let depth = depths(element);
    let profile = winter_profile(element);
    let check = insulation_id(report, &element.id);
    let points: Vec<Vec2> = depth.iter().zip(&profile.t_c).map(|(x, t)| p(*x, *t)).collect();
    let markers = (1..depth.len()).filter_map(|i| interface_marker(element, &depth, i, profile.t_c[i], &check, report)).collect();
    Some(Diagram2d {
        id: format!("temperature:{}", element.id),
        title: loc(&format!("Temperature profile of {}", element.id), &format!("Temperaturverlauf von {}", element.id)),
        description: loc("Temperature at the layer interfaces from the interior to the exterior surface at the fixed winter climate of 20 °C inside and -5 °C outside, whatever indoor climate is entered; dragging an interface changes the layer thickness.", "Temperatur an den Schichtgrenzen von der Innen- zur Außenoberfläche beim festen Winterklima von 20 °C innen und -5 °C außen, unabhängig vom eingegebenen Raumklima; das Ziehen einer Schichtgrenze ändert die Schichtdicke."),
        axes: vec![axis("Depth from the interior surface", "Tiefe ab der Rauminnenoberfläche", QuantityKind::Length, "m"), axis("Temperature", "Temperatur", QuantityKind::Temperature, "°C")],
        series: vec![
            Series::Polyline { id: "temperature".into(), label: loc("Temperature", "Temperatur"), points, style: stroke(check_tone(report, &check), 2.0, Dash::Solid) },
            Series::Limit { id: "freezing".into(), label: loc("Freezing point", "Gefrierpunkt"), axis: AxisRef::Y, value: FREEZING_C, style: stroke(Tone::Info, 1.0, Dash::Dashed) },
        ],
        markers,
        annotations: Vec::new(),
        focus: Some(focus_of(element)),
        legend: true,
        table_twin: DataTable { columns: vec![column("Depth", "Tiefe", "m", depth), column("Temperature", "Temperatur", "°C", profile.t_c)] },
    })
}

fn glaser(report: &CheckReport, element: &EnvelopeElement) -> Option<Diagram2d> {
    if element.layers.is_empty() || element.layers.len() > DRAWN_LAYERS || matches!(element.kind.as_str(), "window" | "door") {
        return None;
    }
    let check = format!("din4108-3.glaser.{}", element.id);
    if report.checks.iter().any(|result| result.id == check && result.limit.value == 0.0) {
        return None;
    }
    let profile = part_3::annex_a_winter_profile(&part_3::annex_a_wettest_section(&element.layers)?)?;
    let vapour: Vec<Vec2> = profile.sd_m.iter().zip(&profile.p_pa).map(|(x, y)| p(*x, *y)).collect();
    let saturation: Vec<Vec2> = profile.sd_m.iter().zip(&profile.p_sat_pa).map(|(x, y)| p(*x, *y)).collect();
    let markers = (0..profile.sd_m.len())
        .filter(|i| profile.planes.contains(i))
        .map(|i| Marker {
            id: format!("condensation:{}:{i}", element.id),
            at: p(profile.sd_m[i], profile.p_pa[i]),
            shape: MarkerShape::Cross,
            tone: check_tone(report, &check),
            label: loc(&format!("Condensation plane at s_d = {:.2} m: {:.0} Pa saturation", profile.sd_m[i], profile.p_sat_pa[i]), &format!("Tauebene bei s_d = {} m: {:.0} Pa Sättigung", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", profile.sd_m[i])), profile.p_sat_pa[i])),
            utilisation: None,
            bound_check: Some(check.clone()),
            binding: None,
        })
        .collect();
    Some(Diagram2d {
        id: format!("glaser:{}", element.id),
        title: loc(&format!("Glaser vapour-pressure profile of {}", element.id), &format!("Glaser-Dampfdruckverlauf von {}", element.id)),
        description: loc("Vapour pressure against the saturation pressure over the water-vapour diffusion-equivalent air layer thickness at the fixed winter climate of DIN 4108-3 Annex A, 20 °C and 50 % inside, -5 °C and 80 % outside, whatever indoor climate is entered; condensation planes hold the vapour pressure at saturation.", "Dampfdruck gegen Sättigungsdampfdruck über der wasserdampfdiffusionsäquivalenten Luftschichtdicke beim festen Winterklima nach DIN 4108-3 Anhang A, 20 °C und 50 % innen, -5 °C und 80 % außen, unabhängig vom eingegebenen Raumklima; Tauebenen halten den Dampfdruck auf der Sättigung."),
        axes: vec![axis("Equivalent air layer thickness s_d", "Wasserdampfdiffusionsäquivalente Luftschichtdicke s_d", QuantityKind::Length, "m"), axis("Vapour pressure", "Dampfdruck", QuantityKind::Pressure, "Pa")],
        series: vec![
            Series::Polyline { id: "vapour".into(), label: loc("Vapour pressure", "Dampfdruck"), points: vapour, style: stroke(check_tone(report, &check), 2.0, Dash::Solid) },
            Series::Polyline { id: "saturation".into(), label: loc("Saturation pressure", "Sättigungsdampfdruck"), points: saturation, style: stroke(Tone::Info, 2.0, Dash::Dashed) },
        ],
        markers,
        annotations: Vec::new(),
        focus: Some(focus_of(element)),
        legend: true,
        table_twin: DataTable { columns: vec![column("Equivalent air layer thickness", "Äquivalente Luftschichtdicke", "m", profile.sd_m), column("Vapour pressure", "Dampfdruck", "Pa", profile.p_pa), column("Saturation pressure", "Sättigungsdampfdruck", "Pa", profile.p_sat_pa)] },
    })
}

fn u_values(document: &Din4108Snapshot, report: &CheckReport, focus: Option<&str>) -> Option<Diagram2d> {
    let mut rows: Vec<(usize, &EnvelopeElement, f64)> = document.elements.iter().enumerate().filter_map(|(at, e)| super::elements::u_value_of(e).map(|u| (at + 1, e, u))).collect();
    if rows.is_empty() {
        return None;
    }
    let count = rows.len();
    if count > U_VALUE_BARS {
        rows.sort_by(|a, b| (Some(b.1.id.as_str()) == focus).cmp(&(Some(a.1.id.as_str()) == focus)).then(b.2.total_cmp(&a.2)));
        rows.truncate(U_VALUE_BARS);
        rows.sort_by_key(|row| row.0);
    }
    let shown = if count > U_VALUE_BARS { loc(&format!(" ({U_VALUE_BARS} of {count} shown, the highest)"), &format!(" ({U_VALUE_BARS} von {count} gezeigt, die höchsten)")) } else { loc("", "") };
    let undrawn = document.elements.iter().filter(|element| element.layers.len() > DRAWN_LAYERS).count();
    let missing = if undrawn > 0 { loc(&format!(" No temperature and vapour-pressure profile is drawn for elements with more than {DRAWN_LAYERS} layers: {undrawn}."), &format!(" Für Bauteile mit mehr als {DRAWN_LAYERS} Schichten werden kein Temperatur- und kein Dampfdruckverlauf gezeichnet: {undrawn}.")) } else { loc("", "") };
    let mut series = Vec::new();
    let mut markers = Vec::new();
    for (index, (_, element, u)) in rows.iter().enumerate() {
        let found = insulation_check(report, &element.id);
        let check = insulation_id(report, &element.id);
        let x = index as f64;
        series.push(Series::Polygon { id: format!("bar:{}", element.id), label: loc(&format!("U-value of {}: {u:.3} W/(m²·K)", element.id), &format!("U-Wert von {}: {} W/(m²·K)", element.id, semio_s_plugin_norm_compliance::german_number(format_args!("{u:.3}")))), ring: vec![p(x + 0.1, 0.0), p(x + 0.9, 0.0), p(x + 0.9, *u), p(x + 0.1, *u)], fill: Fill { tone: check_tone(report, &check), opacity: 0.6 }, hatch: None });
        markers.push(Marker { id: format!("pick:{}", element.id), at: p(x + 0.5, *u), shape: MarkerShape::Circle, tone: check_tone(report, &check), label: loc(&format!("Select {}", element.id), &format!("{} wählen", element.id)), utilisation: found.and_then(CheckResult::rated_utilisation), bound_check: Some(check), binding: None });
    }
    let (index, values): (Vec<f64>, Vec<f64>) = rows.iter().map(|(number, _, u)| (*number as f64, *u)).unzip();
    Some(Diagram2d {
        id: "u-values:building".into(),
        title: loc(&format!("U-values of the envelope elements{}", shown.en), &format!("U-Werte der Hüllflächenbauteile{}", shown.de)),
        description: loc(&format!("Heat transfer coefficient of the envelope elements in the order of the outliner; each bar is coloured by the check of its insulation.{}", missing.en), &format!("Wärmedurchgangskoeffizient der Hüllflächenbauteile in der Reihenfolge der Gliederung; jeder Balken ist nach dem Nachweis seiner Dämmung gefärbt.{}", missing.de)),
        axes: vec![axis("Element", "Bauteil", QuantityKind::Dimensionless, "1"), axis("U-value", "U-Wert", QuantityKind::HeatTransferCoefficient, "W/(m²·K)")],
        series,
        markers,
        annotations: Vec::new(),
        focus: None,
        legend: false,
        table_twin: DataTable { columns: vec![column("Element number", "Bauteilnummer", "1", index), column("U-value", "U-Wert", "W/(m²·K)", values)] },
    })
}

/// 📈️ Every diagram of the document; `focus` set to an unknown entity yields none, to an element only its own profiles and the building bars.
pub fn diagrams(document: &Din4108Snapshot, report: &CheckReport, focus: Option<&str>) -> Vec<Diagram2d> {
    if focus.is_some_and(|f| super::kit::entity_kind_of(document, f).is_none()) {
        return Vec::new();
    }
    let mut out: Vec<Diagram2d> = Vec::new();
    for element in document.elements.iter().filter(|e| focus.is_none_or(|f| f == e.id)) {
        out.extend(temperature(report, element));
        out.extend(glaser(report, element));
    }
    out.extend(u_values(document, report, focus));
    super::scene::projection::with_basis(super::scene::projection_kit::with_rated_markers(out, report), &super::scene::projection::Basis::new(super::norm::NormFamilyId::Din4108, super::norm::AnnexChoice::De))
}

/// 🧱️ The layer-stack section of one element: a hatched block per layer along the depth axis, draggable interface markers bound to the layer thicknesses and a table twin (EN ISO 6946); `None` for an element without layers or with more than [`DRAWN_LAYERS`].
pub fn layer_stack(report: &CheckReport, element: &EnvelopeElement) -> Option<Diagram2d> {
    if element.layers.is_empty() || element.layers.len() > DRAWN_LAYERS {
        return None;
    }
    let depth = depths(element);
    let check = insulation_id(report, &element.id);
    let hatches = [Hatch::Diagonal, Hatch::Dots, Hatch::Horizontal, Hatch::Vertical, Hatch::CrossDiagonal];
    let series = element
        .layers
        .iter()
        .enumerate()
        .map(|(i, layer)| {
            let insulating = layer.lambda <= 0.06;
            let material = crate::material_name(&layer.material_id);
            Series::Polygon {
                id: format!("layer:{}", layer.id),
                label: loc(&format!("Layer {} ({})", layer.id, material.en), &format!("Schicht {} ({})", layer.id, material.de)),
                ring: vec![p(depth[i], 0.0), p(depth[i + 1], 0.0), p(depth[i + 1], 1.0), p(depth[i], 1.0)],
                fill: Fill { tone: if insulating { Tone::Info } else { Tone::Neutral }, opacity: 0.35 },
                hatch: Some(if insulating { Hatch::Diagonal } else { hatches[1 + i % 4] }),
            }
        })
        .collect();
    let markers = (1..depth.len()).filter_map(|i| interface_marker(element, &depth, i, 0.5, &check, report)).collect();
    let thickness = element.layers.iter().map(|layer| layer.thickness_m).collect();
    let lambda = element.layers.iter().map(|layer| layer.lambda).collect();
    Some(Diagram2d {
        id: format!("layer-stack:{}", element.id),
        title: loc(&format!("Layer build-up of {}", element.id), &format!("Schichtaufbau von {}", element.id)),
        description: loc("Layers from the interior to the exterior surface, hatched by material class; dragging an interface changes the layer thickness.", "Schichten von der Innen- zur Außenoberfläche, nach Stoffklasse schraffiert; das Ziehen einer Schichtgrenze ändert die Schichtdicke."),
        axes: vec![axis("Depth from the interior surface", "Tiefe ab der Rauminnenoberfläche", QuantityKind::Length, "m"), diagram_parts::axis("Section", "Schnitt", QuantityKind::Dimensionless, "1", AxisScale::Linear, Some((0.0, 1.0)))],
        series,
        markers,
        annotations: Vec::new(),
        focus: Some(focus_of(element)),
        legend: true,
        table_twin: DataTable { columns: vec![column("Layer start", "Schichtbeginn", "m", depth[..depth.len() - 1].to_vec()), column("Thickness", "Dicke", "m", thickness), column("Conductivity", "Wärmeleitfähigkeit", "W/(m·K)", lambda)] },
    })
}
