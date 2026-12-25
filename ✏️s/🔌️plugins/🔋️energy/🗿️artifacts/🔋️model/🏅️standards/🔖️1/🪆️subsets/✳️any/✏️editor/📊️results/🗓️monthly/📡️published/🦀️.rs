//! 📡️ The monthly figures of a finished or running publication, read from its result ledger in bounded reads.

use super::super::indexed::{EnergyResultSource, IndexedEnergyResults, PayloadLedger};
use super::FaceMonthSource;
use crate::results::ledger::FaceMonths;

/// 📒️ The ledger's face months addressed by the surface ids of the same publication.
pub struct PublishedMonths<'a, S: EnergyResultSource> {
    results: &'a IndexedEnergyResults<S>,
    ledger: PayloadLedger<&'a S>,
    months: FaceMonths,
}

impl<'a, S: EnergyResultSource> PublishedMonths<'a, S> {
    /// 🔍️ `None` unless the publication carries a ledger with one face record per surface row.
    pub fn new(results: &'a IndexedEnergyResults<S>) -> Option<Self> {
        let ledger = PayloadLedger::new(results.source())?;
        let months = FaceMonths::read(&ledger)?;
        (months.faces == results.len()).then_some(Self { results, ledger, months })
    }
}

impl<S: EnergyResultSource> FaceMonthSource for PublishedMonths<'_, S> {
    fn periods(&self) -> &[(u16, u8)] {
        &self.months.periods
    }
    fn bounds(&self, column: usize) -> [f64; 2] {
        self.months.bounds.get(column).copied().unwrap_or_default()
    }
    fn row_of(&self, id: u32) -> Option<usize> {
        self.results.row_of(id)
    }
    fn kwh(&self, row: usize, month: usize) -> Option<[f64; 4]> {
        self.months.kwh(&self.ledger, row, month)
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
