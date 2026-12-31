//! 📋️ The figures of a nesting report, computed from the document's layout.

use super::geometry::{bounds, flatten, map_contour, perimeter, FLATTEN_TOLERANCE};
use super::layout::{pose_map, stock_contour};
use crate::schema::snapshot::{contour_area, Nest2dInstanceKey, Nest2dObjective, Nest2dSnapshot};
use std::collections::BTreeMap;

/// 🚧️ A violation the caller's verification found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReportViolation {
    pub kind: String,
    pub instances: Vec<Nest2dInstanceKey>,
}

/// 🟫️ One used sheet copy.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetFigures {
    pub stock_id: String,
    pub label: Option<String>,
    pub copy: u32,
    pub placed: usize,
    pub area: f64,
    pub part_area: f64,
    pub utilisation: f64,
    pub used_width: f64,
    pub used_height: f64,
    pub cost: f64,
}

/// 🧩️ One part's demand and supply.
#[derive(Clone, Debug, PartialEq)]
pub struct PartFigures {
    pub id: String,
    pub label: Option<String>,
    pub required: u32,
    pub placed: u32,
    pub unplaced: u32,
    pub area: f64,
    pub minimum_grade: Option<u32>,
}

/// 📊️ The whole report.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub objective: Nest2dObjective,
    pub common_line: bool,
    pub sheets: Vec<SheetFigures>,
    pub parts: Vec<PartFigures>,
    pub violations: Vec<ReportViolation>,
    pub unplaced: Vec<Nest2dInstanceKey>,
    pub placed_count: usize,
    pub utilisation: f64,
    pub used_length: f64,
    pub cut_length: f64,
    pub pierce_count: usize,
    pub cost: f64,
}

/// 🧮️ Computes the figures; area is net of holes, cut length is every outline and hole of every placed copy.
pub fn report(snapshot: &Nest2dSnapshot, violations: &[ReportViolation]) -> Report {
    let mut sheets: BTreeMap<(&str, u32), SheetFigures> = BTreeMap::new();
    let mut counts: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
    let (mut cut_length, mut pierce_count) = (0.0, 0);
    let net = |outline: f64, holes: &[crate::schema::snapshot::Nest2dContour]| outline.abs() - holes.iter().map(|h| contour_area(h).abs()).sum::<f64>();
    for placement in &snapshot.placements {
        let (Some(part), Some(stock)) = (snapshot.parts.iter().find(|p| p.id == placement.part_id), snapshot.stock.iter().find(|s| s.id == placement.stock_id)) else { continue };
        let outline = stock_contour(stock);
        let origin = bounds(flatten(&outline, FLATTEN_TOLERANCE));
        let sheet = sheets.entry((stock.id.as_str(), placement.stock_copy)).or_insert_with(|| SheetFigures {
            stock_id: stock.id.clone(),
            label: stock.label.clone(),
            copy: placement.stock_copy,
            placed: 0,
            area: net(contour_area(&outline), &stock.holes),
            part_area: 0.0,
            utilisation: 0.0,
            used_width: 0.0,
            used_height: 0.0,
            cost: stock.cost,
        });
        let b = bounds(flatten(&map_contour(&pose_map(&placement.pose), &part.outline), FLATTEN_TOLERANCE));
        sheet.placed += 1;
        sheet.part_area += net(contour_area(&part.outline), &part.holes);
        sheet.used_width = sheet.used_width.max(b[2] - origin[0]);
        sheet.used_height = sheet.used_height.max(b[3] - origin[1]);
        counts.entry(part.id.as_str()).or_default().push(placement.copy);
        cut_length += perimeter(&part.outline) + part.holes.iter().map(perimeter).sum::<f64>();
        pierce_count += 1 + part.holes.len();
    }
    let mut sheets: Vec<SheetFigures> = sheets.into_values().collect();
    for sheet in &mut sheets {
        sheet.utilisation = if sheet.area > 0.0 { sheet.part_area / sheet.area } else { 0.0 };
    }
    let mut unplaced = Vec::new();
    let parts = snapshot
        .parts
        .iter()
        .map(|part| {
            let placed = counts.get(part.id.as_str()).cloned().unwrap_or_default();
            let missing: Vec<_> = (0..part.quantity).filter(|c| !placed.contains(c)).map(|copy| Nest2dInstanceKey { part_id: part.id.clone(), copy }).collect();
            let figures = PartFigures { id: part.id.clone(), label: part.label.clone(), required: part.quantity, placed: placed.len() as u32, unplaced: missing.len() as u32, area: net(contour_area(&part.outline), &part.holes), minimum_grade: part.minimum_grade };
            unplaced.extend(missing);
            figures
        })
        .collect();
    let area: f64 = sheets.iter().map(|s| s.area).sum();
    Report {
        objective: snapshot.rules.objective,
        common_line: snapshot.rules.common_line,
        utilisation: if area > 0.0 { sheets.iter().map(|s| s.part_area).sum::<f64>() / area } else { 0.0 },
        used_length: sheets.iter().map(|s| s.used_width).sum(),
        cost: sheets.iter().map(|s| s.cost).sum(),
        placed_count: sheets.iter().map(|s| s.placed).sum(),
        sheets,
        parts,
        violations: violations.to_vec(),
        unplaced,
        cut_length,
        pierce_count,
    }
}

/// 📏️ Figures for a stock-independent linear layout.
#[derive(Clone, Debug, PartialEq)]
pub struct LinearReport {
    pub placements: Vec<crate::inferences::linear::Nest2dLinearPlacement>,
    pub unplaced: Vec<Nest2dInstanceKey>,
    pub target_length: f64,
    pub material_length: f64,
    pub utilisation: f64,
}

/// 🧮️ Computes the same preview used by the linear canvas and report window.
pub fn linear_report(linear: &crate::schema::snapshot::Nest2dLinearSnapshot) -> Option<LinearReport> {
    let result = crate::inferences::linear::preview(linear).ok()?;
    linear_report_from_result(linear, &result)
}

/// 📏️ Measures the target and the material represented in a complete or partial layout.
pub fn linear_lengths(linear: &crate::schema::snapshot::Nest2dLinearSnapshot, result: &crate::inferences::linear::Nest2dLinearResult) -> Option<(f64, f64)> {
    let length = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]).hypot(b[1] - a[1]);
    let target: f64 = linear.curve.windows(2).map(|p| length(p[0], p[1])).sum();
    let placed: std::collections::BTreeSet<_> = result.placements.iter().map(|row| (row.instance.part_id.as_str(), row.instance.copy)).collect();
    let material: f64 = linear.elements.iter().filter(|row| placed.contains(&(row.part_id.as_str(), row.copy))).map(|row| length(row.start, row.end)).sum();
    (target.is_finite() && material.is_finite()).then_some((target, material))
}

/// 📋️ Reports a complete result without solving the plan again.
pub fn linear_report_from_result(linear: &crate::schema::snapshot::Nest2dLinearSnapshot, result: &crate::inferences::linear::Nest2dLinearResult) -> Option<LinearReport> {
    if !crate::inferences::linear::result_matches(linear, result) { return None; }
    let (target_length, material_length) = linear_lengths(linear, result)?;
    Some(LinearReport { placements: result.placements.clone(), unplaced: result.unplaced.clone(), target_length, material_length, utilisation: if target_length > 0.0 { material_length / target_length } else { 0.0 } })
}

/// 🎯️ The objective in words.
pub fn objective_label(objective: Nest2dObjective, language: super::error::Language) -> &'static str {
    use super::error::Language::{De, En};
    match (objective, language) {
        (Nest2dObjective::MinimiseExtent, En) => "minimise used extent",
        (Nest2dObjective::MinimiseExtent, De) => "genutzte Ausdehnung minimieren",
        (Nest2dObjective::MinimiseCount, En) => "minimise sheet count",
        (Nest2dObjective::MinimiseCount, De) => "Tafelanzahl minimieren",
        (Nest2dObjective::MinimiseCost, En) => "minimise cost",
        (Nest2dObjective::MinimiseCost, De) => "Kosten minimieren",
        (Nest2dObjective::MaximiseValue, En) => "maximise value",
        (Nest2dObjective::MaximiseValue, De) => "Wert maximieren",
    }
}

/// 🔢️ A figure rounded to `digits` decimals without trailing zeros.
pub fn rounded(value: f64, digits: usize) -> String {
    let text = format!("{value:.digits$}");
    let text = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { &text };
    if text == "-0" { "0".into() } else { text.to_string() }
}

/// 📝️ The note on common-line cutting.
pub fn common_line_note(language: super::error::Language) -> &'static str {
    match language {
        super::error::Language::En => "Common-line cutting is on: cut length and pierce count are upper bounds.",
        super::error::Language::De => "Gemeinsame Schnittlinien sind aktiv: Schnittlänge und Einstiche sind Obergrenzen.",
    }
}
