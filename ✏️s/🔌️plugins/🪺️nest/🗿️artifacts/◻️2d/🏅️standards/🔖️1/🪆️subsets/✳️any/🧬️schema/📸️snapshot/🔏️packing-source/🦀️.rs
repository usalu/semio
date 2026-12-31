//! 🔏️ Canonical identity of the input that holds a planar layout proof.

use super::Nest2dSnapshot;
use semio_framework_hash::Sha256;
use semio_framework_value::ToValue;
use std::borrow::Borrow;

enum Section { Parts, Stock, Rules, Placements, Reservations, Finish }

struct RowSequence {
    next: Option<usize>,
}

impl RowSequence {
    fn feed(&mut self, hash: &mut Sha256, rows: &[impl ToValue]) -> bool {
        let Some(index) = self.next else {
            hash.update(&(rows.len() as u64).to_be_bytes());
            self.next = Some(0);
            return false;
        };
        let Some(row) = rows.get(index) else {
            self.next = None;
            return true;
        };
        let bytes = semio_framework_pack_json::to_json_string(row);
        hash.update(&(bytes.len() as u64).to_be_bytes());
        hash.update(bytes.as_bytes());
        self.next = Some(index + 1);
        false
    }
}

/// 🔐️ Hashes one authored row or sequence boundary per logical unit.
pub struct PackingSourcePreparation<S> {
    source: S,
    hash: Option<Sha256>,
    section: Section,
    sequence: RowSequence,
}

impl<S: Borrow<Nest2dSnapshot>> PackingSourcePreparation<S> {
    /// 🧷️ Captures a frozen snapshot source without serializing its rows.
    pub fn new(source: S) -> Self {
        let mut hash = Sha256::new();
        hash.update(b"semio.nest.2d.packing.v1\0");
        Self { source, hash: Some(hash), section: Section::Parts, sequence: RowSequence { next: None } }
    }

    /// ⏭️ Advances the identical batch and retained digest protocol.
    pub fn advance(&mut self, budget: usize) -> Option<String> {
        let snapshot = self.source.borrow();
        for _ in 0..budget {
            let hash = self.hash.as_mut()?;
            let next = match self.section {
                Section::Parts => self.sequence.feed(hash, &snapshot.parts).then_some(Section::Stock),
                Section::Stock => self.sequence.feed(hash, &snapshot.stock).then_some(Section::Rules),
                Section::Rules => self.sequence.feed(hash, std::slice::from_ref(&snapshot.rules)).then_some(Section::Placements),
                Section::Placements => self.sequence.feed(hash, &snapshot.placements).then_some(Section::Reservations),
                Section::Reservations => self.sequence.feed(hash, &snapshot.waiting_reservations).then_some(Section::Finish),
                Section::Finish => return Some(semio_framework_hash::hex_lower(&self.hash.take()?.finalize())),
            };
            if let Some(next) = next { self.section = next; }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn retained_digest_matches_the_original_framing_at_every_budget() {
        let document: Nest2dSnapshot = semio_framework_pack_json::from_json_str(
            include_str!("../../💡️inferences/🔄️conversion/🧪️tests/🧫️fixtures/problem-setup.json"),
            semio_framework_pack_json::JsonMemberPolicy::Reject,
        ).unwrap();
        let document = Arc::new(document);
        let mut reference = Sha256::new();
        reference.update(b"semio.nest.2d.packing.v1\0");
        fn append(reference: &mut Sha256, rows: &[impl ToValue]) {
            reference.update(&(rows.len() as u64).to_be_bytes());
            for row in rows {
                let value = semio_framework_pack_json::to_json_string(row);
                reference.update(&(value.len() as u64).to_be_bytes());
                reference.update(value.as_bytes());
            }
        }
        append(&mut reference, &document.parts);
        append(&mut reference, &document.stock);
        append(&mut reference, std::slice::from_ref(&document.rules));
        append(&mut reference, &document.placements);
        append(&mut reference, &document.waiting_reservations);
        let expected = semio_framework_hash::hex_lower(&reference.finalize());
        assert_eq!(super::super::packing_source(&document), expected);
        for budget in [1, 2, 7] {
            let mut cursor = PackingSourcePreparation::new(Arc::clone(&document));
            assert!(cursor.advance(0).is_none());
            let found = loop { if let Some(identity) = cursor.advance(budget) { break identity; } };
            assert_eq!(found, expected);
            assert!(cursor.advance(budget).is_none());
        }
    }
}
