//! ⏳️ Resumable conversion of authored sheet geometry into the planar problem.

use super::*;
use std::borrow::Borrow;

#[path = "🧹️retirement/🦀️.rs"]
mod retirement;
pub use retirement::ProblemPreparationRetirement;

enum Destination {
    Outline,
    Hole,
    Defect,
    Quality(u32),
}

enum Geometry<'a> {
    Rectangle(&'a Nest2dRectangle),
    Contour(&'a Nest2dContour, Destination),
}

#[derive(Default)]
struct RowGeometry {
    outline: Option<Contour>,
    holes: Vec<Contour>,
    defects: Vec<Contour>,
    zones: Vec<Zone>,
    ordinal: usize,
    contour: Option<Contour>,
}

impl RowGeometry {
    fn advance(&mut self, geometry: Geometry<'_>) {
        match geometry {
            Geometry::Rectangle(size) => {
                self.outline = Some(Contour::rectangle(size.width, size.height));
                self.ordinal += 1;
            }
            Geometry::Contour(source, destination) => {
                let contour = self.contour.get_or_insert_with(|| Contour { start: source.start, edges: Vec::new() });
                if let Some(segment) = source.segments.get(contour.edges.len()) {
                    contour.edges.push(engine_edge(segment));
                    return;
                }
                let contour = self.contour.take().expect("active contour");
                match destination {
                    Destination::Outline => self.outline = Some(contour),
                    Destination::Hole => self.holes.push(contour),
                    Destination::Defect => self.defects.push(contour),
                    Destination::Quality(grade) => self.zones.push(Zone { contour, grade }),
                }
                self.ordinal += 1;
            }
        }
    }
}

#[derive(Default)]
struct PartOptions {
    orientation: Option<Rotation>,
    angles: Vec<f64>,
    indexed: usize,
    allowed: BTreeSet<u32>,
    ordered: Vec<u32>,
}

impl PartOptions {
    fn advance(&mut self, part: &Nest2dPart, stock_indices: &BTreeMap<String, u32>) -> bool {
        if self.orientation.is_none() {
            if let Nest2dOrientation::List(list) = &part.orientation {
                if let Some(degrees) = list.degrees.get(self.angles.len()) { self.angles.push(degrees.to_radians()); }
                else { self.orientation = Some(Rotation::List(std::mem::take(&mut self.angles))); }
            } else {
                self.orientation = Some(rotation(&part.orientation));
            }
            return false;
        }
        if let Some(id) = part.allowed_stock_ids.get(self.indexed) {
            if let Some(&stock) = stock_indices.get(id) { self.allowed.insert(stock); }
            self.indexed += 1;
            return false;
        }
        if let Some(stock) = self.allowed.pop_first() {
            self.ordered.push(stock);
            return false;
        }
        true
    }

    fn finish(self, part: &Nest2dPart) -> (Rotation, Option<Vec<u32>>) {
        (self.orientation.expect("prepared orientation"), (!part.allowed_stock_ids.is_empty()).then_some(self.ordered))
    }
}

enum Phase { StockIndex, Parts, Stock, Finish, Done }

/// 🧩️ Converts one authored edge, option, row or phase transition per logical unit.
pub struct ProblemPreparation<S> {
    source: S,
    phase: Phase,
    indexed: usize,
    stock_indices: BTreeMap<String, u32>,
    groups: BTreeMap<String, u32>,
    parts: Vec<PlanarPart>,
    stock: Vec<PlanarStock>,
    geometry: RowGeometry,
    part_options: PartOptions,
}

impl<S: Borrow<Nest2dSnapshot>> ProblemPreparation<S> {
    /// 🪢️ Captures an immutable document source without converting its rows.
    pub fn new(source: S) -> Self {
        Self { source, phase: Phase::StockIndex, indexed: 0, stock_indices: BTreeMap::new(), groups: BTreeMap::new(), parts: Vec::new(), stock: Vec::new(), geometry: RowGeometry::default(), part_options: PartOptions::default() }
    }

    /// ⏭️ Advances the conversion with a caller-provided yield boundary.
    pub fn advance_until(&mut self, should_yield: &mut dyn FnMut() -> bool) -> Option<PlanarProblem> {
        loop {
            if matches!(self.phase, Phase::Done) { return None; }
            let document = self.source.borrow();
            match self.phase {
                Phase::StockIndex => {
                    if let Some(stock) = document.stock.get(self.indexed) {
                        if let Ok(index) = u32::try_from(self.indexed) { self.stock_indices.insert(stock.id.clone(), index); }
                        self.indexed += 1;
                    } else { self.phase = Phase::Parts; }
                }
                Phase::Parts => match document.parts.get(self.parts.len()) {
                    Some(part) => {
                        if let Some(source) = part_geometry(part, self.geometry.ordinal) {
                            self.geometry.advance(source);
                        } else if self.part_options.advance(part, &self.stock_indices) {
                            let options = std::mem::take(&mut self.part_options).finish(part);
                            self.parts.push(prepared_part(part, std::mem::take(&mut self.geometry), options, &mut self.groups));
                        }
                    }
                    None => self.phase = Phase::Stock,
                },
                Phase::Stock => match document.stock.get(self.stock.len()) {
                    Some(stock) => {
                        if let Some(source) = stock_geometry(stock, self.geometry.ordinal) {
                            self.geometry.advance(source);
                        } else {
                            self.stock.push(prepared_stock(stock, std::mem::take(&mut self.geometry)));
                        }
                    }
                    None => self.phase = Phase::Finish,
                },
                Phase::Finish => {
                    self.phase = Phase::Done;
                    should_yield();
                    return Some(PlanarProblem { parts: std::mem::take(&mut self.parts), stock: std::mem::take(&mut self.stock), rules: engine_rules(&document.rules) });
                }
                Phase::Done => unreachable!(),
            }
            if should_yield() { return None; }
        }
    }

    /// 🔢️ Advances by at most the supplied number of logical conversion units.
    pub fn advance(&mut self, units: usize) -> Option<PlanarProblem> {
        if units == 0 { return None; }
        let mut remaining = units;
        self.advance_until(&mut || {
            remaining -= 1;
            remaining == 0
        })
    }
}

pub(super) fn batch_problem(document: &Nest2dSnapshot) -> PlanarProblem {
    let stock_indices: BTreeMap<_, _> = document.stock.iter().enumerate().filter_map(|(index, stock)| Some((stock.id.clone(), u32::try_from(index).ok()?))).collect();
    let mut groups = BTreeMap::new();
    let parts = document.parts.iter().map(|part| {
        let geometry = RowGeometry {
            outline: Some(engine_contour(&part.outline)), holes: part.holes.iter().map(engine_contour).collect(),
            ..Default::default()
        };
        let allowed_stock = (!part.allowed_stock_ids.is_empty()).then(|| {
            part.allowed_stock_ids.iter().filter_map(|id| stock_indices.get(id).copied()).collect::<BTreeSet<_>>().into_iter().collect()
        });
        prepared_part(part, geometry, (rotation(&part.orientation), allowed_stock), &mut groups)
    }).collect();
    let stock = document.stock.iter().map(|stock| {
        let mut geometry = RowGeometry {
            outline: Some(stock_contour(stock)), holes: stock.holes.iter().map(engine_contour).collect(),
            ..Default::default()
        };
        for zone in &stock.zones {
            match zone.kind {
                Nest2dZoneKind::Defect => geometry.defects.push(engine_contour(&zone.outline)),
                Nest2dZoneKind::Quality(quality) => geometry.zones.push(Zone { contour: engine_contour(&zone.outline), grade: quality.grade }),
            }
        }
        prepared_stock(stock, geometry)
    }).collect();
    PlanarProblem { parts, stock, rules: engine_rules(&document.rules) }
}

fn part_geometry(part: &Nest2dPart, ordinal: usize) -> Option<Geometry<'_>> {
    if ordinal == 0 { return Some(Geometry::Contour(&part.outline, Destination::Outline)); }
    Some(Geometry::Contour(part.holes.get(ordinal - 1)?, Destination::Hole))
}

fn stock_geometry(stock: &Nest2dStock, ordinal: usize) -> Option<Geometry<'_>> {
    if ordinal == 0 {
        return Some(match &stock.outline {
            Nest2dStockOutline::Rectangle(size) => Geometry::Rectangle(size),
            Nest2dStockOutline::Contour(contour) => Geometry::Contour(contour, Destination::Outline),
        });
    }
    let index = ordinal - 1;
    if let Some(hole) = stock.holes.get(index) {
        return Some(Geometry::Contour(hole, Destination::Hole));
    }
    let zone = stock.zones.get(index - stock.holes.len())?;
    let destination = match zone.kind {
        Nest2dZoneKind::Defect => Destination::Defect,
        Nest2dZoneKind::Quality(quality) => Destination::Quality(quality.grade),
    };
    Some(Geometry::Contour(&zone.outline, destination))
}

fn prepared_part(part: &Nest2dPart, geometry: RowGeometry, (rotation, allowed_stock): (Rotation, Option<Vec<u32>>), groups: &mut BTreeMap<String, u32>) -> PlanarPart {
    let group = part.group.as_ref().map(|name| {
        let next = u32::try_from(groups.len()).unwrap_or(u32::MAX);
        *groups.entry(name.clone()).or_insert(next)
    });
    PlanarPart {
        outline: geometry.outline.expect("prepared part outline"),
        holes: geometry.holes,
        quantity: part.quantity,
        priority: part.priority,
        value: part.value,
        rotation,
        mirrorable: part.mirrorable,
        grain: part.grain_degrees.map(f64::to_radians),
        material: part.material.clone(),
        thickness: part.thickness,
        spacing: part.spacing.unwrap_or(0.0),
        allowed_stock,
        group,
        minimum_grade: part.minimum_grade,
    }
}

fn prepared_stock(stock: &Nest2dStock, geometry: RowGeometry) -> PlanarStock {
    PlanarStock {
        outline: geometry.outline.expect("prepared stock outline"),
        holes: geometry.holes,
        defects: geometry.defects,
        zones: geometry.zones,
        quantity: Some(stock.quantity),
        cost: stock.cost,
        material: stock.material.clone(),
        thickness: stock.thickness,
        grain: stock.grain_degrees.map(f64::to_radians),
        remnant: stock.remnant,
        margins: Margins { left: stock.margin.left, right: stock.margin.right, bottom: stock.margin.bottom, top: stock.margin.top },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn retained_conversion_matches_batch_and_yields_inside_each_contour() {
        let document: Nest2dSnapshot = semio_framework_pack_json::from_json_str(
            include_str!("../🧪️tests/🧫️fixtures/problem-setup.json"),
            semio_framework_pack_json::JsonMemberPolicy::Reject,
        ).unwrap();
        let document = Arc::new(document);
        let batch = batch_problem(&document);
        assert_eq!(batch.parts.iter().map(|part| part.group).collect::<Vec<_>>(), vec![Some(0), Some(0), Some(1)]);
        assert_eq!(batch.parts[0].allowed_stock.as_deref(), Some([0, 1].as_slice()));
        assert_eq!(batch.stock[0].defects.len(), 1);
        assert_eq!(batch.stock[0].zones[0].grade, 4);
        for budget in [1, 2, 7] {
            let mut work = ProblemPreparation::new(Arc::clone(&document));
            assert!(work.advance(0).is_none());
            let mut turns = 0;
            let retained = loop {
                turns += 1;
                if let Some(problem) = work.advance(budget) { break problem; }
                assert!(turns < 100);
            };
            assert!(turns > 1);
            assert_eq!(retained, batch);
            assert!(work.advance(1).is_none());
        }
    }
}
