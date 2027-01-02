//! 🧾️ The invariants of a `Nest2dSnapshot`: what every mutation and every decoder refuses.

use super::*;
use std::collections::BTreeSet;

/// 🚫️ A typed refusal: a stable code, an English and German sentence and the identities involved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nest2dRefusal {
    pub code: &'static str,
    pub message: String,
    pub targets: Vec<String>,
}

impl Nest2dRefusal {
    /// 🏗️ A refusal about `target`.
    pub fn new(code: &'static str, en: impl AsRef<str>, de: impl AsRef<str>, target: impl Into<String>) -> Self {
        Self { code, message: format!("{} / {}", en.as_ref(), de.as_ref()), targets: vec![target.into()] }
    }
}

impl std::fmt::Display for Nest2dRefusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

/// 🚫️ The code of a broken invariant.
pub const NEST_2D_INVARIANT: &str = "mutation.invariant";
/// 🚫️ The code of an unknown identity.
pub const NEST_2D_MISSING: &str = "mutation.target-missing";

fn invalid(en: &str, de: &str, target: &str) -> Nest2dRefusal {
    Nest2dRefusal::new(NEST_2D_INVARIANT, format!("{en} ({target})"), format!("{de} ({target})"), target)
}

/// 🔢️ Validates an authored part or sheet count without inspecting its geometry.
pub fn validate_quantity(id: &str, quantity: u32) -> Result<(), Nest2dRefusal> {
    if quantity > 0 { Ok(()) } else { Err(invalid("quantity must be at least 1", "die Stückzahl muss mindestens 1 sein", id)) }
}

/// 📐️ The exact signed area enclosed by a contour, positive counter-clockwise, arcs and cubics included.
pub fn contour_area(contour: &Nest2dContour) -> f64 {
    let cross = |a: Nest2dPoint, b: Nest2dPoint| a[0] * b[1] - a[1] * b[0];
    let mut from = contour.start;
    let mut area = 0.0;
    for segment in &contour.segments {
        let to = segment.to();
        match segment {
            Nest2dSegment::Line(_) => area += cross(from, to) / 2.0,
            Nest2dSegment::Arc(arc) => {
                area += cross(from, to) / 2.0;
                let chord = (to[0] - from[0]).hypot(to[1] - from[1]);
                let sweep = 4.0 * arc.bulge.atan();
                let half = (sweep / 2.0).sin();
                if half != 0.0 {
                    let radius = chord / (2.0 * half);
                    area += radius * radius * (sweep - sweep.sin()) / 2.0;
                }
            }
            Nest2dSegment::Cubic(cubic) => {
                let (p0, p1, p2, p3) = (from, cubic.control1, cubic.control2, to);
                area += (6.0 * cross(p0, p1) + 3.0 * cross(p0, p2) + cross(p0, p3) + 3.0 * cross(p1, p2) + 3.0 * cross(p1, p3) + 6.0 * cross(p2, p3)) / 20.0;
            }
        }
        from = to;
    }
    area + cross(from, contour.start) / 2.0
}

fn finite(values: &[f64]) -> bool {
    values.iter().all(|value| value.is_finite())
}

/// ✅️ Refuses a contour with non-finite coordinates, a chordless arc or a vanishing enclosed area.
pub fn validate_contour(contour: &Nest2dContour, owner: &str) -> Result<(), Nest2dRefusal> {
    let mut from = contour.start;
    let mut ok = finite(&from);
    for segment in &contour.segments {
        ok &= finite(&segment.to());
        match segment {
            Nest2dSegment::Line(_) => {}
            Nest2dSegment::Arc(arc) => ok &= arc.bulge.is_finite() && (arc.bulge == 0.0 || segment.to() != from),
            Nest2dSegment::Cubic(cubic) => ok &= finite(&cubic.control1) && finite(&cubic.control2),
        }
        from = segment.to();
    }
    let area = contour_area(contour).abs();
    if !ok || contour.segments.is_empty() || !area.is_finite() || area <= 1e-9 {
        return Err(invalid("degenerate contour", "entartete Kontur", owner));
    }
    Ok(())
}

fn non_negative(value: f64, owner: &str) -> Result<(), Nest2dRefusal> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(invalid("a dimension must be finite and not negative", "ein Maß muss endlich und nicht negativ sein", owner))
    }
}

fn positive(value: f64, owner: &str) -> Result<(), Nest2dRefusal> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(invalid("a size must be finite and positive", "eine Größe muss endlich und positiv sein", owner))
    }
}

fn finite_optional(value: Option<f64>, owner: &str) -> Result<(), Nest2dRefusal> {
    if value.is_some_and(|value| !value.is_finite()) {
        return Err(invalid("an angle must be finite", "ein Winkel muss endlich sein", owner));
    }
    Ok(())
}

fn identity(id: &str) -> Result<(), Nest2dRefusal> {
    if id.is_empty() {
        return Err(invalid("an id must not be empty", "eine Id darf nicht leer sein", id));
    }
    Ok(())
}

fn unique<'a>(ids: impl Iterator<Item = &'a str>) -> Result<(), Nest2dRefusal> {
    let mut seen = BTreeSet::new();
    for id in ids {
        if !seen.insert(id) {
            return Err(invalid("duplicate id", "doppelte Id", id));
        }
    }
    Ok(())
}

/// ✅️ The invariants of one part.
pub fn validate_part(part: &Nest2dPart) -> Result<(), Nest2dRefusal> {
    let id = part.id.as_str();
    identity(id)?;
    validate_quantity(id, part.quantity)?;
    validate_contour(&part.outline, id)?;
    for hole in &part.holes {
        validate_contour(hole, id)?;
    }
    if !part.value.is_finite() {
        return Err(invalid("value must be finite", "der Wert muss endlich sein", id));
    }
    match &part.orientation {
        Nest2dOrientation::Step(step) => positive(step.degrees, id)?,
        Nest2dOrientation::List(list) => {
            if list.degrees.is_empty() || !finite(&list.degrees) {
                return Err(invalid("a rotation list needs finite angles", "eine Drehwinkelliste braucht endliche Winkel", id));
            }
        }
        Nest2dOrientation::Fixed | Nest2dOrientation::Free => {}
    }
    finite_optional(part.grain_degrees, id)?;
    if let Some(thickness) = part.thickness {
        non_negative(thickness, id)?;
    }
    if let Some(spacing) = part.spacing {
        non_negative(spacing, id)?;
    }
    for id in &part.allowed_stock_ids { identity(id)?; }
    unique(part.allowed_stock_ids.iter().map(String::as_str))
}

/// ✅️ The invariants of one stock piece.
pub fn validate_stock(stock: &Nest2dStock) -> Result<(), Nest2dRefusal> {
    let id = stock.id.as_str();
    identity(id)?;
    validate_quantity(id, stock.quantity)?;
    match &stock.outline {
        Nest2dStockOutline::Rectangle(rectangle) => {
            positive(rectangle.width, id)?;
            positive(rectangle.height, id)?;
        }
        Nest2dStockOutline::Contour(contour) => validate_contour(contour, id)?,
    }
    for hole in &stock.holes {
        validate_contour(hole, id)?;
    }
    unique(stock.zones.iter().map(|zone| zone.id.as_str()))?;
    if stock.zones.windows(2).any(|pair| pair[0].id > pair[1].id) {
        return Err(invalid("zones must be in ascending id order", "Zonen müssen aufsteigend nach Id geordnet sein", id));
    }
    for zone in &stock.zones {
        identity(&zone.id)?;
        validate_contour(&zone.outline, &zone.id)?;
    }
    non_negative(stock.cost, id)?;
    finite_optional(stock.grain_degrees, id)?;
    if let Some(thickness) = stock.thickness {
        non_negative(thickness, id)?;
    }
    for side in [stock.margin.left, stock.margin.right, stock.margin.top, stock.margin.bottom] {
        non_negative(side, id)?;
    }
    Ok(())
}

/// ✅️ The invariants of the rules.
pub fn validate_rules(rules: &Nest2dRules) -> Result<(), Nest2dRefusal> {
    non_negative(rules.spacing, "rules")?;
    non_negative(rules.kerf, "rules")?;
    if rules.search_lanes.is_some_and(|count| !(1..=16).contains(&count)) {
        return Err(invalid("search lanes must be between 1 and 16", "Suchspuren müssen zwischen 1 und 16 liegen", "rules"));
    }
    if rules.curve_tolerance.is_some_and(|value| !value.is_finite() || value < 0.0001) {
        return Err(invalid("curve tolerance must be at least 0.0001 mm", "Kurventoleranz muss mindestens 0,0001 mm betragen", "rules"));
    }
    if let Some(linear) = &rules.linear {
        validate_linear(linear)?;
    }
    Ok(())
}

fn linear_segment(a: Nest2dPoint, b: Nest2dPoint) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn linear_run_ends(curve: &[Nest2dPoint]) -> Result<Vec<f64>, Nest2dRefusal> {
    let invalid_curve = || invalid("invalid target polyline", "ungültige Zielpolylinie", "rules.linear");
    if !(2..=10_000).contains(&curve.len()) { return Err(invalid_curve()); }
    let mut ends = Vec::with_capacity(curve.len() - 1);
    let mut length = 0.0;
    for run in curve.windows(2) {
        let next = length + linear_segment(run[0], run[1]);
        if !next.is_finite() || next <= length { return Err(invalid_curve()); }
        ends.push(next);
        length = next;
    }
    Ok(ends)
}

fn record_linear_pin(pins: &mut Vec<(f64, f64)>, ends: &[f64], element: &Nest2dLinearElement, size: f64, distance: f64) -> Result<(), Nest2dRefusal> {
    let half = size / 2.0;
    let index = ends.partition_point(|&end| end <= distance);
    let offset = if index == 0 { 0.0 } else { ends[index - 1] };
    if !distance.is_finite() || distance - offset < half || ends.get(index).is_none_or(|end| end - distance < half) {
        return Err(invalid("invalid pinned linear position", "ungültige fixierte lineare Position", &element.part_id));
    }
    pins.push((distance - half, distance + half));
    Ok(())
}

fn validate_linear_pin_gaps(mut pins: Vec<(f64, f64)>, gap: f64) -> Result<(), Nest2dRefusal> {
    pins.sort_by(|a, b| a.0.total_cmp(&b.0));
    if pins.windows(2).any(|pair| pair[0].1 + gap > pair[1].0) {
        return Err(invalid("overlapping pinned linear positions", "überlappende fixierte lineare Positionen", "rules.linear"));
    }
    Ok(())
}

/// 🖇️ Checks projected pins against the geometry and gap of an already validated Curve plan.
pub fn validate_linear_pin_projection(linear: &Nest2dLinearSnapshot, mut distance: impl FnMut(&Nest2dLinearElement) -> Option<f64>) -> Result<(), Nest2dRefusal> {
    let ends = linear_run_ends(&linear.curve)?;
    let mut pins = Vec::new();
    for element in &linear.elements {
        if let Some(distance) = distance(element) {
            record_linear_pin(&mut pins, &ends, element, linear_segment(element.start, element.end), distance)?;
        }
    }
    validate_linear_pin_gaps(pins, linear.gap)
}

/// 🧮️ Validates the stock-independent linear target and source copies.
pub fn validate_linear(linear: &Nest2dLinearSnapshot) -> Result<(), Nest2dRefusal> {
    let owner = "rules.linear";
    non_negative(linear.gap, owner)?;
    let ends = linear_run_ends(&linear.curve)?;
    if linear.elements.len() > 20_000 {
        return Err(invalid("too many linear segments", "zu viele lineare Segmente", owner));
    }
    let mut keys = BTreeSet::new();
    let mut pins = Vec::new();
    for element in &linear.elements {
        identity(&element.part_id)?;
        let size = linear_segment(element.start, element.end);
        positive(size, &element.part_id)?;
        if let Some(distance) = element.pinned_distance { record_linear_pin(&mut pins, &ends, element, size, distance)?; }
        if !keys.insert((&element.part_id, element.copy)) {
            return Err(invalid("duplicate linear copy", "doppeltes lineares Stück", &element.part_id));
        }
    }
    validate_linear_pin_gaps(pins, linear.gap)
}

/// ✅️ One placement against the parts and stock it names.
pub fn validate_placement(snapshot: &Nest2dSnapshot, placement: &Nest2dPlacement) -> Result<(), Nest2dRefusal> {
    let name = format!("{}#{}", placement.part_id, placement.copy);
    let Some(part) = part(snapshot, &placement.part_id) else {
        return Err(Nest2dRefusal::new(NEST_2D_MISSING, format!("unknown part {}", placement.part_id), format!("unbekanntes Teil {}", placement.part_id), placement.part_id.clone()));
    };
    let Some(stock) = stock(snapshot, &placement.stock_id) else {
        return Err(Nest2dRefusal::new(NEST_2D_MISSING, format!("unknown stock {}", placement.stock_id), format!("unbekanntes Material {}", placement.stock_id), placement.stock_id.clone()));
    };
    if placement.copy >= part.quantity {
        return Err(invalid("copy exceeds the part quantity", "die Kopie überschreitet die Stückzahl des Teils", &name));
    }
    if placement.stock_copy >= stock.quantity {
        return Err(invalid("stock copy exceeds the stock quantity", "die Materialkopie überschreitet die Stückzahl des Materials", &name));
    }
    let pose = placement.pose;
    if !finite(&[pose.x, pose.y, pose.angle]) {
        return Err(invalid("a pose must be finite", "eine Lage muss endlich sein", &name));
    }
    Ok(())
}

fn validate_linear_stage_relation(plan: &Nest2dLinearSnapshot, stage: &Nest2dLinearResultStage) -> Result<(), Nest2dRefusal> {
    if stage.run_id.is_empty() || stage.source != linear_source_identity(plan) || stage.placement_total.checked_add(stage.unplaced_total).map(|total| total as usize) != Some(plan.elements.len()) || stage.result.placements.len() > stage.placement_total as usize || stage.result.unplaced.len() > stage.unplaced_total as usize { return Err(invalid("invalid linear stage", "Ungültige lineare Stufe", "linearStage")); }
    if !linear_batch_matches(plan, 0, &stage.result.placements, &stage.result.unplaced) { return Err(invalid("invalid linear stage rows", "Ungültige Zeilen der linearen Stufe", "linearStage")); }
    Ok(())
}

/// ✅️ Validates an authored plan and its staged result prefix.
pub fn validate_linear_stage(plan: &Nest2dLinearSnapshot, stage: &Nest2dLinearResultStage) -> Result<(), Nest2dRefusal> {
    validate_linear(plan)?;
    validate_linear_stage_relation(plan, stage)
}

/// ✅️ The invariants of a whole document, including canonical order.
/// 📌️ Validates the canonical set of reserved waiting copies.
pub fn validate_waiting_reservations(snapshot: &Nest2dSnapshot, reservations: &[Nest2dInstanceKey]) -> Result<(), Nest2dRefusal> {
    validate_waiting_reservations_for(&snapshot.parts, &snapshot.placements, reservations)
}

/// 🛡️ Validates reservations against prospective canonical inventory and placements.
pub fn validate_waiting_reservations_for(parts: &[Nest2dPart], placements: &[Nest2dPlacement], reservations: &[Nest2dInstanceKey]) -> Result<(), Nest2dRefusal> {
    let refuse = || invalid("waiting reservations must name unique unplaced copies in order", "Reservierte wartende Stücke müssen eindeutige unplatzierte Stücke in Reihenfolge benennen", "waitingReservations");
    if reservations.windows(2).any(|pair| pair[0] >= pair[1]) { return Err(refuse()); }
    if !reservations.is_empty() && (parts.windows(2).any(|pair| pair[0].id >= pair[1].id) || placements.windows(2).any(|pair| (pair[0].part_id.as_str(), pair[0].copy) >= (pair[1].part_id.as_str(), pair[1].copy))) { return Err(refuse()); }
    for key in reservations {
        let part = parts.binary_search_by(|row| row.id.as_str().cmp(key.part_id.as_str())).ok().map(|index| &parts[index]);
        let placed = placements.binary_search_by(|row| (row.part_id.as_str(), row.copy).cmp(&(key.part_id.as_str(), key.copy))).is_ok();
        if !part.is_some_and(|item| key.copy < item.quantity) || placed { return Err(refuse()); }
    }
    Ok(())
}

pub fn validate_snapshot(snapshot: &Nest2dSnapshot) -> Result<(), Nest2dRefusal> {
    unique(snapshot.parts.iter().map(|part| part.id.as_str()))?;
    unique(snapshot.stock.iter().map(|stock| stock.id.as_str()))?;
    if snapshot.parts.windows(2).any(|pair| pair[0].id > pair[1].id) || snapshot.stock.windows(2).any(|pair| pair[0].id > pair[1].id) {
        return Err(invalid("parts and stock must be in ascending id order", "Teile und Material müssen aufsteigend nach Id geordnet sein", "snapshot"));
    }
    snapshot.parts.iter().try_for_each(validate_part)?;
    snapshot.stock.iter().try_for_each(validate_stock)?;
    validate_rules(&snapshot.rules)?;
    let keys: Vec<Nest2dInstanceKey> = snapshot.placements.iter().map(Nest2dPlacement::key).collect();
    if keys.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err(invalid("placements must be unique and in (partId, copy) order", "Platzierungen müssen eindeutig und nach (partId, copy) geordnet sein", "snapshot"));
    }
    if let Some(result) = &snapshot.linear_result {
        if result.run_id.is_empty() || result.source.is_empty() { return Err(invalid("invalid linear result identity", "Ungültige Identität des linearen Ergebnisses", "linearResult")); }
        if let Some(plan) = &snapshot.rules.linear {
            if result.source == linear_source_identity(plan) && !linear_result_matches(plan, &result.result) { return Err(invalid("invalid linear result geometry", "Ungültige Geometrie des linearen Ergebnisses", "linearResult")); }
        }
    }
    if let Some(stage) = &snapshot.linear_stage {
        let plan = snapshot.rules.linear.as_ref().ok_or_else(|| invalid("linear stage requires a plan", "Lineare Stufe benötigt einen Plan", "linearStage"))?;
        validate_linear_stage_relation(plan, stage)?;
    }
    validate_waiting_reservations(snapshot, &snapshot.waiting_reservations)?;
    snapshot.placements.iter().try_for_each(|placement| validate_placement(snapshot, placement))
}
