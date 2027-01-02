//! 📤️ Borrowed ordered Curve publication rows shared by bounded producers.
use crate::schema::snapshot::{Nest2dInstanceKey, Nest2dLinearPlacement, Nest2dLinearResult, Nest2dLinearSnapshot};

pub(super) const MAXIMUM_ROWS: usize = 32;

/// 📦️ A checked batch of original solver rows in authored plan order.
pub struct LinearResultBatch<'a> {
    placements: &'a [Nest2dLinearPlacement],
    unplaced: &'a [Nest2dInstanceKey],
    placed_prefix: [u8; MAXIMUM_ROWS + 1],
}

impl<'a> LinearResultBatch<'a> {
    /// 📍️ Selects at most one batch from the two exact published frontiers.
    pub fn select(plan: &Nest2dLinearSnapshot, result: &'a Nest2dLinearResult, offsets: (usize, usize)) -> Option<Self> {
        Self::select_remaining(plan, offsets.0.checked_add(offsets.1)?, result.placements.get(offsets.0..)?, result.unplaced.get(offsets.1..)?)
    }

    /// 🧭️ Checks the next authored rows against two original cursors at their shared frontier.
    pub fn select_remaining(plan: &Nest2dLinearSnapshot, offset: usize, placements: &'a [Nest2dLinearPlacement], unplaced: &'a [Nest2dInstanceKey]) -> Option<Self> {
        let elements = plan.elements.get(offset..)?;
        if placements.len().checked_add(unplaced.len())? != elements.len() { return None; }
        let (mut placed, mut missing) = (0, 0);
        let mut placed_prefix = [0; MAXIMUM_ROWS + 1];
        for (index, element) in elements.iter().take(MAXIMUM_ROWS).enumerate() {
            let placement = placements.get(placed).is_some_and(|row| row.instance.part_id == element.part_id && row.instance.copy == element.copy);
            let waiting = unplaced.get(missing).is_some_and(|row| row.part_id == element.part_id && row.copy == element.copy);
            match (placement, waiting) {
                (true, false) => placed += 1,
                (false, true) => missing += 1,
                _ => return None,
            }
            placed_prefix[index + 1] = placed as u8;
        }
        Some(Self { placements: &placements[..placed], unplaced: &unplaced[..missing], placed_prefix })
    }

    /// 📏️ Returns the number of authored plan rows available in this batch.
    pub fn len(&self) -> usize { self.placements.len() + self.unplaced.len() }

    /// 🈳️ Reports whether both of the ordered result streams are exhausted.
    pub fn is_empty(&self) -> bool { self.len() == 0 }

    /// ✂️ Borrows the placed and unplaced prefixes without cloning IDs or rows.
    pub fn prefix(&self, count: usize) -> Option<(&'a [Nest2dLinearPlacement], &'a [Nest2dInstanceKey])> {
        if count > self.len() { return None; }
        let placed = usize::from(self.placed_prefix[count]);
        Some((&self.placements[..placed], &self.unplaced[..count - placed]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::snapshot::Nest2dLinearElement;
    use serde_json::Value;

    #[test]
    fn original_rows_match_the_authored_batch_at_every_prefix() {
        let fixture: Value = serde_json::from_str(include_str!("../🧪️tests/publication-batch.json")).unwrap();
        let copy = |value: &Value| u32::try_from(value.as_u64().unwrap()).unwrap();
        let key = |value| Nest2dInstanceKey { part_id: "beam-α".into(), copy: copy(value) };
        for row in fixture.as_array().unwrap() {
            let plan = Nest2dLinearSnapshot { elements: row["plan"].as_array().unwrap().iter().map(|value| Nest2dLinearElement {
                part_id: "beam-α".into(), copy: copy(value), start: [0.0, 0.0], end: [1.0, 0.0], pinned_distance: None,
            }).collect(), ..Default::default() };
            let result = Nest2dLinearResult {
                placements: row["placed"].as_array().unwrap().iter().map(|value| Nest2dLinearPlacement {
                    instance: key(value), distance: 0.0, translation: [0.0; 2], angle: 0.0,
                }).collect(),
                unplaced: row["unplaced"].as_array().unwrap().iter().map(key).collect(),
            };
            let offsets = (copy(&row["placedOffset"]) as usize, copy(&row["unplacedOffset"]) as usize);
            let batch = LinearResultBatch::select(&plan, &result, offsets);
            let prefix = batch.as_ref().and_then(|batch| batch.prefix(copy(&row["prefix"]) as usize));
            let remaining = offsets.0.checked_add(offsets.1).and_then(|offset| {
                LinearResultBatch::select_remaining(&plan, offset, result.placements.get(offsets.0..)?, result.unplaced.get(offsets.1..)?)
            });
            assert_eq!(remaining.as_ref().map(LinearResultBatch::len), batch.as_ref().map(LinearResultBatch::len));
            assert_eq!(remaining.and_then(|batch| batch.prefix(copy(&row["prefix"]) as usize)), prefix);
            let expected = &row["selection"];
            assert_eq!(prefix.is_some(), !expected.is_null(), "{}", row["name"]);
            if let Some((placements, unplaced)) = prefix {
                assert_eq!(placements.iter().map(|row| row.instance.copy).collect::<Vec<_>>(), expected["placed"].as_array().unwrap().iter().map(copy).collect::<Vec<_>>());
                assert_eq!(unplaced.iter().map(|key| key.copy).collect::<Vec<_>>(), expected["unplaced"].as_array().unwrap().iter().map(copy).collect::<Vec<_>>());
                assert_eq!(placements.as_ptr(), result.placements[offsets.0..].as_ptr());
                assert_eq!(unplaced.as_ptr(), result.unplaced[offsets.1..].as_ptr());
            }
        }
        let plan = Nest2dLinearSnapshot { elements: vec![Nest2dLinearElement { part_id: "beam-β".into(), copy: 0, start: [0.0, 0.0], end: [1.0, 0.0], pinned_distance: None }], ..Default::default() };
        let result = Nest2dLinearResult { unplaced: vec![Nest2dInstanceKey { part_id: "beam-α".into(), copy: 0 }], ..Default::default() };
        assert!(LinearResultBatch::select(&plan, &result, (0, 0)).is_none());
    }
}
