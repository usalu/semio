//! ♻️ Incremental equality of the geometry retained for compiled stock.

use crate::problem::{Contour, PlanarStock};

#[derive(Default)]
enum Phase {
    #[default]
    Header,
    Outline,
    Holes,
    Defects,
    Zones,
    Done(bool),
}

/// ⏱️ Compares at most one edge or one contour or region transition per advance.
#[derive(Default)]
pub(super) struct StockComparison {
    phase: Phase,
    region: usize,
    edge: Option<usize>,
}

impl StockComparison {
    /// 🔍️ Returns the equality result when all relevant geometry has been compared.
    pub(super) fn advance(&mut self, old: &PlanarStock, new: &PlanarStock) -> Option<bool> {
        match self.phase {
            Phase::Header => {
                if old.margins != new.margins || old.holes.len() != new.holes.len() || old.defects.len() != new.defects.len() || old.zones.len() != new.zones.len() {
                    return self.finish(false);
                }
                self.phase = Phase::Outline;
            }
            Phase::Outline => {
                if let Some(equal) = self.contour(&old.outline, &new.outline) {
                    if !equal { return self.finish(false); }
                    self.phase = Phase::Holes;
                }
            }
            Phase::Holes => {
                let region = self.region;
                if self.region == old.holes.len() {
                    self.region = 0;
                    self.phase = Phase::Defects;
                } else if let Some(equal) = self.contour(&old.holes[region], &new.holes[region]) {
                    if !equal { return self.finish(false); }
                    self.region += 1;
                }
            }
            Phase::Defects => {
                let region = self.region;
                if self.region == old.defects.len() {
                    self.region = 0;
                    self.phase = Phase::Zones;
                } else if let Some(equal) = self.contour(&old.defects[region], &new.defects[region]) {
                    if !equal { return self.finish(false); }
                    self.region += 1;
                }
            }
            Phase::Zones => {
                if self.region == old.zones.len() { return self.finish(true); }
                let a = &old.zones[self.region];
                let b = &new.zones[self.region];
                if self.edge.is_none() && a.grade != b.grade { return self.finish(false); }
                if let Some(equal) = self.contour(&a.contour, &b.contour) {
                    if !equal { return self.finish(false); }
                    self.region += 1;
                }
            }
            Phase::Done(equal) => return Some(equal),
        }
        None
    }

    fn contour(&mut self, old: &Contour, new: &Contour) -> Option<bool> {
        match self.edge {
            None => {
                if old.start != new.start || old.edges.len() != new.edges.len() { return Some(false); }
                self.edge = Some(0);
                None
            }
            Some(edge) if edge == old.edges.len() => {
                self.edge = None;
                Some(true)
            }
            Some(edge) => {
                if old.edges[edge] != new.edges[edge] { return Some(false); }
                self.edge = Some(edge + 1);
                None
            }
        }
    }

    fn finish(&mut self, equal: bool) -> Option<bool> {
        self.phase = Phase::Done(equal);
        Some(equal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::problem::{Edge, Zone};

    fn compare(a: &PlanarStock, b: &PlanarStock) -> (bool, usize) {
        let mut comparison = StockComparison::default();
        for steps in 1..1_000_000 {
            if let Some(equal) = comparison.advance(a, b) { return (equal, steps); }
        }
        panic!("comparison did not finish")
    }

    fn expected(a: &PlanarStock, b: &PlanarStock) -> bool {
        a.outline == b.outline && a.holes == b.holes && a.defects == b.defects && a.zones == b.zones && a.margins == b.margins
    }

    #[test]
    fn matches_derived_geometry_equality() {
        let mut a = PlanarStock::rectangle(10.0, 20.0);
        a.holes.push(Contour::circle([2.0, 3.0], 1.0));
        a.defects.push(Contour::rectangle(2.0, 3.0));
        a.zones.push(Zone { contour: Contour::rectangle(4.0, 5.0), grade: 2 });
        let mut cases = vec![a.clone()];
        let mut b = a.clone(); b.quantity = None; b.cost = 9.0; b.material = Some("steel".into()); cases.push(b);
        let mut b = a.clone(); b.outline.start[0] = 1.0; cases.push(b);
        let mut b = a.clone(); b.holes[0].edges.pop(); cases.push(b);
        let mut b = a.clone(); b.defects[0].edges[2] = Edge::Line { to: [9.0, 8.0] }; cases.push(b);
        let mut b = a.clone(); b.zones[0].grade = 3; cases.push(b);
        let mut b = a.clone(); b.zones[0].contour.edges[2] = Edge::Line { to: [9.0, 8.0] }; cases.push(b);
        let mut b = a.clone(); b.margins.left = 1.0; cases.push(b);
        let mut b = a.clone(); b.outline.start[0] = f64::NAN; cases.push(b);
        for b in &cases { assert_eq!(compare(&a, b).0, expected(&a, b)); }
    }

    #[test]
    fn large_late_change_takes_one_edge_per_advance() {
        let mut a = PlanarStock::default();
        a.outline.edges = vec![Edge::Line { to: [1.0, 2.0] }; 10_000];
        let mut b = a.clone();
        b.outline.edges[9_999] = Edge::Line { to: [3.0, 4.0] };
        let (equal, steps) = compare(&a, &b);
        assert!(!equal);
        assert!(steps >= 10_000);
        assert!(compare(&a, &a).1 >= 10_000);
    }
}
