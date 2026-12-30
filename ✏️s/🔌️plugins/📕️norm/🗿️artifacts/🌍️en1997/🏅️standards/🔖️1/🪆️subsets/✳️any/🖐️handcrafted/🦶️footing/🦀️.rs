//! 🦶️ EN 1997 footing window: the section of each spread foundation with the contact pressure under its base (trapezoid for a resultant inside the kern, triangle with a reduced contact width outside it, EN 1997-1 6.5.4), the groundwater level, a draggable width marker, the governing load case, the check results of the footing and its editable geometry and load rows.

use super::*;
use semio_s_artifact_norm_en1997_checks::characteristic_resultants;
use semio_s_artifact_norm_en1997_model::{FoundationLoadCase, SpreadFoundation, VariableAction};
use semio_s_plugin_norm_compliance::AnnexChoice;
use semio_s_plugin_norm_app_surface::{named_entries, render_signature_window, signature_entry, signature_table_row, SignatureSection};
use semio_s_plugin_norm_structural_scene::projection_kit::diagram_parts::{axis, column, stroke};
use semio_s_plugin_norm_structural_scene::projection_kit::loc;
use semio_s_plugin_norm_structural_scene::{Affine, Diagram2d, QuantityKind, AxisRef, AxisScale, DataTable, Dash, FieldBinding, Fill, Marker, MarkerShape, Quantise, Series, Tone, Vec2};

/// 📐️ The path of a field of the footing `id`.
pub fn footing_path(id: &str, field: &str) -> String {
    format!("footings[id={id}].{field}")
}

/// 🧮️ The contact pressure under the base of a footing for its governing load case (the largest eccentricity), characteristic values, linear distribution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub vertical_n: f64,
    pub eccentricity_m: f64,
    pub q_max_kpa: f64,
    pub q_min_kpa: f64,
    pub contact_width_m: f64,
    pub inside_kern: bool,
    pub moment_positive: bool,
}

/// 🧮️ The governing load case of `footing` and the contact pressure it causes; `None` for a footing without a compressive equilibrium solution.
pub fn contact(footing: &SpreadFoundation, annex: AnnexChoice) -> Option<(String, Contact)> {
    let width = footing.width;
    let length = if footing.length > 0.0 { footing.length } else { 1.0 };
    let governing = footing
        .load_cases
        .iter()
        .flat_map(|case| characteristic_resultants(case, annex).into_iter().map(move |resultant| (case, resultant.v, resultant.m)))
        .filter(|(_, vertical, _)| *vertical > 0.0 && width > 0.0)
        .max_by(|a, b| (a.2.abs() / a.1).total_cmp(&(b.2.abs() / b.1)))?;
    let (case, vertical, moment) = governing;
    let eccentricity = moment.abs() / vertical;
    if eccentricity >= width / 2.0 {
        return None;
    }
    let inside_kern = eccentricity <= width / 6.0;
    let mean = vertical / (width * length);
    let (q_max, q_min, contact_width) = if inside_kern { (mean * (1.0 + 6.0 * eccentricity / width), mean * (1.0 - 6.0 * eccentricity / width), width) } else {
        let reduced = 3.0 * (width / 2.0 - eccentricity);
        (2.0 * vertical / (reduced * length), 0.0, reduced.min(width))
    };
    Some((case.id.clone(), Contact { vertical_n: vertical, eccentricity_m: eccentricity, q_max_kpa: q_max / 1000.0, q_min_kpa: q_min / 1000.0, contact_width_m: contact_width, inside_kern, moment_positive: moment >= 0.0 }))
}

fn section(footing: &SpreadFoundation, annex: AnnexChoice, groundwater: f64) -> Option<Diagram2d> {
    let (width, depth) = (footing.width, footing.embedment);
    if width <= 0.0 {
        return None;
    }
    let (case_id, pressure) = contact(footing, annex).map_or((String::new(), None), |(id, contact)| (id, Some(contact)));
    let half = width / 2.0;
    let slab = (0.15 * width).min(depth.max(0.1)).max(0.05);
    let mut series = vec![
        Series::Polyline { id: "ground".into(), label: loc("Ground surface", "Geländeoberkante"), points: vec![Vec2::new(-1.6 * width, 0.0), Vec2::new(1.6 * width, 0.0)], style: stroke(Tone::Neutral, 2.0, Dash::Solid) },
        Series::Polygon { id: "footing".into(), label: loc("Footing (schematic)", "Fundament (schematisch)"), ring: vec![Vec2::new(-half, -depth), Vec2::new(half, -depth), Vec2::new(half, -depth + slab), Vec2::new(-half, -depth + slab)], fill: Fill { tone: Tone::Neutral, opacity: 0.8 }, hatch: Some(semio_s_plugin_norm_structural_scene::Hatch::Diagonal) },
    ];
    let mut table_x = Vec::new();
    let mut table_q = Vec::new();
    let mut annotations = Vec::new();
    if let Some(contact) = pressure {
        let scale = 0.4 * width / contact.q_max_kpa.max(1.0);
        let (left, right, reach) = (-half, half, contact.contact_width_m);
        let (x_min, x_max, q_left, q_right) = if contact.inside_kern {
            (left, right, if contact.moment_positive { contact.q_min_kpa } else { contact.q_max_kpa }, if contact.moment_positive { contact.q_max_kpa } else { contact.q_min_kpa })
        } else if contact.moment_positive {
            (right - reach, right, 0.0, contact.q_max_kpa)
        } else {
            (left, left + reach, contact.q_max_kpa, 0.0)
        };
        let ring = vec![Vec2::new(x_min, -depth), Vec2::new(x_max, -depth), Vec2::new(x_max, -depth - scale * q_right), Vec2::new(x_min, -depth - scale * q_left)];
        series.push(Series::Polygon { id: "pressure".into(), label: loc(&format!("Contact pressure, load case {case_id}"), &format!("Sohldruck, Lastfall {case_id}")), ring, fill: Fill { tone: Tone::Warning, opacity: 0.45 }, hatch: Some(semio_s_plugin_norm_structural_scene::Hatch::Vertical) });
        table_q = vec![q_left, q_right];
        table_x = vec![x_min, x_max];
        annotations.push(semio_s_plugin_norm_structural_scene::DiagramNote { id: "scale".into(), at: Vec2::new(-1.5 * width, -depth - 0.5 * width), text: loc(&format!("Drawing scale: 1 m = {:.0} kPa", 1.0 / scale), &format!("Zeichenmaßstab: 1 m = {:.0} kPa", 1.0 / scale)), tone: Tone::Neutral });
    }
    if groundwater > 0.0 {
        series.push(Series::Limit { id: "groundwater".into(), label: loc("Groundwater level", "Grundwasserstand"), axis: AxisRef::Y, value: -groundwater, style: stroke(Tone::Info, 2.0, Dash::Dashed) });
    }
    let mut binding = FieldBinding::new(footing_path(&footing.id, "width"), Affine { base: 0.0, k: 2.0 }, "m");
    binding.quantise = Some(Quantise::Round { step: 0.05 });
    let marker = Marker { id: format!("reference:width:{}", footing.id), at: Vec2::new(half, -depth), shape: MarkerShape::Diamond, tone: Tone::Neutral, label: loc(&format!("Footing {} width B = {width:.2} m", footing.id), &format!("Fundament {} Breite B = {} m", footing.id, semio_s_plugin_norm_compliance::german_number(format_args!("{width:.2}")))), utilisation: None, bound_check: None, binding: Some(binding) };
    let reach = 1.6 * width;
    Some(Diagram2d {
        id: format!("footing:{}", footing.id),
        title: loc(&format!("Footing {} and contact pressure", footing.id), &format!("Fundament {} und Sohldruck", footing.id)),
        description: loc("Section across the width of the footing with the linear contact pressure of the governing load case; the width marker writes the footing width.", "Schnitt über die Breite des Fundaments mit dem linearen Sohldruck des maßgebenden Lastfalls; der Breitenmarker schreibt die Fundamentbreite."),
        axes: vec![axis("Position across the width", "Lage über die Breite", QuantityKind::Length, "m", AxisScale::Linear, Some((-reach, reach))), axis("Elevation", "Höhe", QuantityKind::Length, "m", AxisScale::Linear, Some((-(depth + 1.2 * width).max(1.0), 0.5)))],
        series,
        markers: vec![marker],
        annotations,
        focus: None,
        legend: true,
        table_twin: DataTable { columns: vec![column("Position of the base edge", "Lage der Sohlkante", "m", table_x), column("Contact pressure", "Sohldruck", "kPa", table_q)] },
    })
}

/// 📈️ The section of every footing with a width, in document order.
pub fn diagrams(document: &En1997Snapshot) -> Vec<Diagram2d> {
    document.footings.iter().filter_map(|footing| section(footing, document.annex, document.groundwater_level)).collect()
}

/// 📝️ The text alternative: the first footings with their size, embedment, governing load case, eccentricity and pressure range, and how many more the list holds.
pub fn alternative(cx: &Cx<'_>) -> String {
    let number = |value: f64, precision: u16| semio_s_plugin_norm_app_surface::format_number(value, precision, cx.locale);
    let footings = &cx.document.footings;
    if footings.is_empty() {
        return cx.say("The model has no footing yet; add one in the outliner.", "Das Modell hat noch kein Fundament; eines in der Gliederung hinzufügen.");
    }
    named_entries(footings.len(), " · ", ("in the list below", "in der Liste unten"), cx.locale, |index| {
        let f = &footings[index];
        let size = format!("{} × {} m, {} {} m", number(f.width, 2), number(f.length, 2), cx.say("embedment", "Einbindetiefe"), number(f.embedment, 2));
        match contact(f, cx.document.annex) {
            Some((case, c)) => format!("{} {}: {size}; {} {case}: e = {} m, {} {} … {} kPa{}", cx.say("Footing", "Fundament"), f.id, cx.say("load case", "Lastfall"), number(c.eccentricity_m, 2), cx.say("contact pressure", "Sohldruck"), number(c.q_min_kpa, 0), number(c.q_max_kpa, 0), if c.inside_kern { String::new() } else { cx.say(", resultant outside the kern: reduced contact width", ", Resultierende außerhalb der Kernweite: reduzierte Sohlfläche") }),
            None => format!("{} {}: {size}; {}", cx.say("Footing", "Fundament"), f.id, cx.say("no compressive contact pressure solution", "keine Druckspannungsverteilung im Gleichgewicht")),
        }
    })
}

fn action_entry(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, id: &str, row: &str, action: &VariableAction) -> UiAssemblyResult<BuiltNode> {
    let paths = held_paths(sig, &format!("{row}.variableActions[id={}]", action.id), &["category", "vertical", "horizontal", "moment", "horizontalLengthwise", "momentLengthwise"]);
    signature_entry(sig.windows, &format!("{id}.action.{}", action.id), format!("{} {}", cx.say("Variable action", "Veränderliche Einwirkung"), action.id), true, paths.len(), |slot| field_row(base, sig, &paths[slot]))
}

fn case_entry(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, footing: &SpreadFoundation, case: &FoundationLoadCase) -> UiAssemblyResult<BuiltNode> {
    let row = format!("footings[id={}].loadCases[id={}]", footing.id, case.id);
    let paths = held_paths(sig, &row, &["designSituation", "verticalPermanent", "horizontalPermanent", "momentPermanent", "horizontalPermanentLengthwise", "momentPermanentLengthwise", "precautionReference", "precautionAssessment", "precautionConclusion"]);
    let id = format!("{base}.footing.{}.case.{}", footing.id, case.id);
    signature_entry(sig.windows, &id, format!("{} {}", cx.say("Load case", "Lastfall"), case.id), true, paths.len() + case.variable_actions.len(), |slot| match slot.checked_sub(paths.len()) {
        None => field_row(base, sig, &paths[slot]),
        Some(action) => action_entry(cx, sig, base, &id, &row, &case.variable_actions[action]),
    })
}

fn footing_entry(cx: &Cx<'_>, sig: &SignatureContext<'_>, base: &str, index: usize, footing: &SpreadFoundation) -> UiAssemblyResult<BuiltNode> {
    let number = |value: f64, precision: u16| semio_s_plugin_norm_app_surface::format_number(value, precision, cx.locale);
    let paths = held_paths(sig, &format!("footings[id={}]", footing.id), &["width", "length", "embedment", "baseInclinationDeg", "settlementLimit", "baseInterfaceFrictionDeg", "baseInterfaceReference"]);
    let governing = contact(footing, cx.document.annex);
    let checks = usize::from(governing.is_some());
    let cases = checks + 1 + paths.len();
    signature_entry(sig.windows, &format!("{base}.footing.{}", footing.id), format!("{} {}", cx.say("Footing", "Fundament"), footing.id), index == 0, cases + footing.load_cases.len(), |slot| {
        if let Some((case, c)) = governing.as_ref().filter(|_| slot == 0) {
            return signature_table_row(format!("{base}.contact.{}", footing.id), &cx.say("Governing load case", "Maßgebender Lastfall"), &[case.clone(), format!("V {} kN", number(c.vertical_n / 1000.0, 0)), format!("e {} m", number(c.eccentricity_m, 2)), format!("q_max {} kPa", number(c.q_max_kpa, 0)), format!("q_min {} kPa", number(c.q_min_kpa, 0)), cx.say(if c.inside_kern { "within kern" } else { "outside kern" }, if c.inside_kern { "innerhalb der Kernweite" } else { "außerhalb der Kernweite" })]);
        }
        if slot == checks {
            return check_list(cx, sig, base, &footing.id);
        }
        match slot.checked_sub(cases) {
            None => field_row(base, sig, &paths[slot - checks - 1]),
            Some(case) => case_entry(cx, sig, base, footing, &footing.load_cases[case]),
        }
    })
}

/// 🪟️ The footing window: the sections with the contact pressure, their text alternative and table twin, and a scrolling list with one entry per footing: its governing load case, all its checks, its geometry and its load cases.
pub fn render(cx: &Cx<'_>, tree: &DslValue, body_key: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let sig = cx.signature(tree, windows);
    let footings = &cx.document.footings;
    let title = cx.say(&format!("Spread foundations ({})", footings.len()), &format!("Flachgründungen ({})", footings.len()));
    let sections = vec![SignatureSection::listed(format!("{body_key}.footings"), title, footings.len(), move |index| footing_entry(cx, &sig, body_key, index, &footings[index]))];
    render_signature_window(body_key, &cx.say("Footing and contact pressure", "Fundament und Sohldruck"), &alternative(cx), sections, &diagrams(cx.document), cx.controller, windows, cx.locale)
}
