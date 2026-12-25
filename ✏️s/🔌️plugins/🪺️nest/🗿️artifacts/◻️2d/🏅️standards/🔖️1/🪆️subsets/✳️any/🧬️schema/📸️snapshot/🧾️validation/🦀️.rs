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
    if part.quantity < 1 {
        return Err(invalid("quantity must be at least 1", "die Stückzahl muss mindestens 1 sein", id));
    }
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
    unique(part.allowed_stock_ids.iter().map(String::as_str))
}

/// ✅️ The invariants of one stock piece.
pub fn validate_stock(stock: &Nest2dStock) -> Result<(), Nest2dRefusal> {
    let id = stock.id.as_str();
    identity(id)?;
    if stock.quantity < 1 {
        return Err(invalid("quantity must be at least 1", "die Stückzahl muss mindestens 1 sein", id));
    }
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
    non_negative(rules.kerf, "rules")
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

/// ✅️ The invariants of a whole document, including canonical order.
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
    snapshot.placements.iter().try_for_each(|placement| validate_placement(snapshot, placement))
}
