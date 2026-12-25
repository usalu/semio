//! 🧱️ Turns drawn loops into parts and stock: layer roles, holes by containment, zones on their sheets.

use super::error::{advance, InterchangeError, Refusal, Warning, Watch};
use super::geometry::{bounds, flatten, inside, join, map_contour, nesting, Affine, Chain, FLATTEN_TOLERANCE};
use crate::schema::snapshot::{validate_part, validate_stock, Nest2dContour, Nest2dOrientation, Nest2dPart, Nest2dQualityZone, Nest2dRectangle, Nest2dSegment, Nest2dSnapshot, Nest2dStock, Nest2dStockOutline, Nest2dZone, Nest2dZoneKind};
use std::collections::{BTreeMap, BTreeSet};

/// 🗂️ What a layer means.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Part,
    Stock,
    Defect,
    Quality(u32),
    Ignore,
}

/// 🔤️ The role a layer name stands for, in English and German spellings.
pub fn role_of(layer: &str) -> Role {
    let name = layer.trim().to_lowercase();
    let starts = |prefixes: &[&str]| prefixes.iter().any(|p| name.starts_with(p));
    if starts(&["stock", "sheet", "material", "tafel", "platte"]) {
        Role::Stock
    } else if starts(&["defect", "fehler"]) {
        Role::Defect
    } else if starts(&["quality", "grade", "qualit", "güte"]) {
        let digits: String = name.chars().filter(char::is_ascii_digit).collect();
        Role::Quality(digits.parse().unwrap_or(0))
    } else if starts(&["mark", "text", "dim", "frame", "guide", "label", "unplaced_label"]) {
        Role::Ignore
    } else {
        Role::Part
    }
}

/// ⚙️ What importers assume where a format says nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportOptions {
    pub millimetres_per_unit: Option<f64>,
    pub quantity: u32,
    pub orientation: Nest2dOrientation,
    pub mirrorable: bool,
}

impl Default for ImportOptions {
    fn default() -> Self {
        Self { millimetres_per_unit: None, quantity: 1, orientation: Nest2dOrientation::Fixed, mirrorable: false }
    }
}

impl ImportOptions {
    /// 🧩️ A part carrying the assumed attributes.
    pub fn part(&self) -> Nest2dPart {
        Nest2dPart { quantity: self.quantity, orientation: self.orientation.clone(), mirrorable: self.mirrorable, ..Nest2dPart::default() }
    }
}

/// 📥️ What a foreign file contributed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Imported {
    pub parts: Vec<Nest2dPart>,
    pub stock: Vec<Nest2dStock>,
    pub warnings: Vec<Warning>,
}

impl Imported {
    /// 🪺️ A document holding the imported parts and stock.
    pub fn into_snapshot(self) -> Nest2dSnapshot {
        Nest2dSnapshot { parts: self.parts, stock: self.stock, ..Nest2dSnapshot::default() }
    }

    /// 🔔️ Records a warning once.
    pub fn warn(&mut self, warning: Warning) {
        if !self.warnings.contains(&warning) {
            self.warnings.push(warning);
        }
    }
}

/// 🎨️ Geometry collected from a drawing before it becomes parts and stock.
#[derive(Debug, Default)]
pub struct Drawing {
    pub loops: Vec<(Role, Nest2dContour, Option<String>)>,
    pub runs: BTreeMap<Role, Vec<Chain>>,
}

impl Drawing {
    /// ➕️ Adds a subpath; a closed one stands alone, an open one waits to be joined.
    pub fn add(&mut self, role: Role, chain: Chain, closed: bool, name: Option<&str>) {
        if role == Role::Ignore {
            return;
        }
        if closed {
            self.loops.push((role, chain.close(), name.map(str::to_string)));
        } else {
            self.runs.entry(role).or_default().push(chain);
        }
    }
}

/// 🪪️ Hands out ids: the wished name when free, else `prefix-NNN`.
#[derive(Debug, Default)]
pub struct Ids {
    taken: BTreeSet<String>,
    next: BTreeMap<String, usize>,
}

impl Ids {
    /// 🏷️ A free id.
    pub fn take(&mut self, wish: Option<&str>, prefix: &str) -> String {
        if let Some(wish) = wish.map(str::trim).filter(|w| !w.is_empty()) {
            if self.taken.insert(wish.to_string()) {
                return wish.to_string();
            }
        }
        let base = wish.map(str::trim).filter(|w| !w.is_empty()).unwrap_or(prefix);
        let counter = self.next.entry(base.to_string()).or_insert(0);
        loop {
            *counter += 1;
            let id = format!("{base}-{counter:03}");
            if self.taken.insert(id.clone()) {
                return id;
            }
        }
    }

    /// 🔒️ Reserves an authored id, refusing a repeat.
    pub fn reserve(&mut self, id: &str) -> Result<(), InterchangeError> {
        if self.taken.insert(id.to_string()) {
            Ok(())
        } else {
            Err(InterchangeError::new(Refusal::DuplicateId, id))
        }
    }
}

/// ✅️ Validates a part with the schema's own invariants.
pub fn checked_part(part: Nest2dPart) -> Result<Nest2dPart, InterchangeError> {
    validate_part(&part).map(|()| part).map_err(|refusal| InterchangeError::new(Refusal::InvalidValue, refusal.message))
}

/// ✅️ Validates stock with the schema's own invariants.
pub fn checked_stock(mut stock: Nest2dStock) -> Result<Nest2dStock, InterchangeError> {
    stock.zones.sort_by(|a, b| a.id.cmp(&b.id));
    validate_stock(&stock).map(|()| stock).map_err(|refusal| InterchangeError::new(Refusal::InvalidValue, refusal.message))
}

/// ▭️ The rectangle a contour draws, when it is one.
pub fn rectangle_of(contour: &Nest2dContour) -> Option<Nest2dRectangle> {
    if contour.segments.len() != 3 || contour.segments.iter().any(|s| !matches!(s, Nest2dSegment::Line(_))) {
        return None;
    }
    let points = flatten(contour, FLATTEN_TOLERANCE);
    let b = bounds(points.iter().copied());
    let corner = |p: &[f64; 2]| ((p[0] - b[0]).abs() < 1e-6 || (p[0] - b[2]).abs() < 1e-6) && ((p[1] - b[1]).abs() < 1e-6 || (p[1] - b[3]).abs() < 1e-6);
    let square = points.windows(2).all(|w| (w[0][0] - w[1][0]).abs() < 1e-6 || (w[0][1] - w[1][1]).abs() < 1e-6);
    (points.len() == 4 && square && points.iter().all(corner)).then(|| Nest2dRectangle { width: b[2] - b[0], height: b[3] - b[1] })
}

/// 🧭️ Outlines with their holes, in drawing order.
pub fn outlines(loops: Vec<(Nest2dContour, Option<String>)>) -> Vec<(Nest2dContour, Vec<Nest2dContour>, Option<String>)> {
    let polygons: Vec<_> = loops.iter().map(|(c, _)| flatten(c, FLATTEN_TOLERANCE)).collect();
    let tree = nesting(&polygons);
    let mut out: BTreeMap<usize, (Nest2dContour, Vec<Nest2dContour>, Option<String>)> = loops.iter().enumerate().filter(|(i, _)| tree[*i].1 % 2 == 0).map(|(i, (c, n))| (i, (c.clone(), Vec::new(), n.clone()))).collect();
    for (index, (contour, _)) in loops.into_iter().enumerate() {
        if let (Some(parent), depth) = tree[index] {
            if depth % 2 == 1 {
                if let Some(entry) = out.get_mut(&parent) {
                    entry.1.push(contour);
                }
            }
        }
    }
    out.into_values().collect()
}

/// 🏗️ Builds parts and stock from a drawing and adds them to `into`; loose geometry is moved to its own origin.
pub fn assemble(mut drawing: Drawing, options: &ImportOptions, ids: &mut Ids, into: &mut Imported, watch: Watch<'_>) -> Result<(), InterchangeError> {
    for (role, runs) in std::mem::take(&mut drawing.runs) {
        drawing.loops.extend(join(runs)?.into_iter().map(|c| (role, c, None)));
    }
    let total = drawing.loops.len();
    advance(watch, 0, total)?;
    let of = |wanted: Role| drawing.loops.iter().filter(|l| l.0 == wanted).map(|l| (l.1.clone(), l.2.clone())).collect::<Vec<_>>();
    let mut sheets = Vec::new();
    for (outline, holes, name) in outlines(of(Role::Stock)) {
        let points = flatten(&outline, FLATTEN_TOLERANCE);
        let b = bounds(points.iter().copied());
        let shift = Affine::translate(-b[0], -b[1]);
        let local = map_contour(&shift, &outline);
        let stock = Nest2dStock {
            id: ids.take(name.as_deref(), "sheet"),
            outline: rectangle_of(&local).map_or_else(|| Nest2dStockOutline::Contour(local.clone()), Nest2dStockOutline::Rectangle),
            holes: holes.iter().map(|h| map_contour(&shift, h)).collect(),
            quantity: 1,
            ..Nest2dStock::default()
        };
        sheets.push((points, shift, stock));
    }
    let mut zones = 0;
    for (role, contour, name) in &drawing.loops {
        let kind = match role {
            Role::Defect => Nest2dZoneKind::Defect,
            Role::Quality(grade) => Nest2dZoneKind::Quality(Nest2dQualityZone { grade: *grade }),
            _ => continue,
        };
        let points = flatten(contour, FLATTEN_TOLERANCE);
        let b = bounds(points.iter().copied());
        let middle = [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0];
        let probe = if inside(middle, &points) { middle } else { points[0] };
        let Some((_, shift, stock)) = sheets.iter_mut().find(|(sheet, _, _)| inside(probe, sheet)) else {
            return Err(InterchangeError::new(Refusal::ZoneOutsideStock, format!("{:.3} {:.3}", probe[0], probe[1])));
        };
        zones += 1;
        stock.zones.push(Nest2dZone { id: name.clone().unwrap_or_else(|| format!("zone-{zones:03}")), kind, outline: map_contour(shift, contour) });
    }
    for (_, _, stock) in sheets {
        into.stock.push(checked_stock(stock)?);
    }
    for (index, (outline, holes, name)) in outlines(of(Role::Part)).into_iter().enumerate() {
        advance(watch, index, total)?;
        let b = bounds(flatten(&outline, FLATTEN_TOLERANCE));
        let shift = Affine::translate(-b[0], -b[1]);
        let part = Nest2dPart { id: ids.take(name.as_deref(), "part"), outline: map_contour(&shift, &outline), holes: holes.iter().map(|h| map_contour(&shift, h)).collect(), ..options.part() };
        into.parts.push(checked_part(part)?);
    }
    advance(watch, total, total)
}

/// 🔚️ Sorts into canonical order and refuses an import with nothing in it.
pub fn finish(mut imported: Imported) -> Result<Imported, InterchangeError> {
    if imported.parts.is_empty() && imported.stock.is_empty() {
        return Err(InterchangeError::new(Refusal::Empty, "no part or stock"));
    }
    imported.parts.sort_by(|a, b| a.id.cmp(&b.id));
    imported.stock.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(imported)
}
