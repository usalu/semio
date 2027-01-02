//! 📤️ The immutable prior Curve result and its bounded private wire projection.
use semio_s_artifact_nest_2d_schema::schema::snapshot::{Nest2dInstanceKey, Nest2dLinearPlacement, Nest2dStoredLinearResult};
use semio_framework_value_derive::{FromValue, ToValue};
const MAXIMUM_ROWS: usize = 32;

/// ✂️ Describes one guarded suffix removal from a private previous-result owner.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct PreviousLinearDrain { pub run_id: String, pub source: String, pub placement_offset: u32, pub unplaced_offset: u32, pub expected_placements: u32, pub expected_unplaced: u32, pub expected_tail: String }

/// ↩️ Describes restoring the exact rows removed by one private suffix operation.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct PreviousLinearRestore { pub run_id: String, pub source: String, pub placement_offset: u32, pub unplaced_offset: u32, pub placements: Vec<Nest2dLinearPlacement>, pub unplaced: Vec<Nest2dInstanceKey> }

/// 🧬️ Typed private operation values, not registered for public mutation dispatch.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "operation", rename_all = "camelCase", deny_unknown_fields)]
pub(crate) enum PreviousLinearOperation { DrainPrevious(PreviousLinearDrain), RestorePrevious(PreviousLinearRestore) }

/// 🧳️ Borrows the exact prior result while its tail pages are selected in reverse order.
pub struct PreviousLinearCursor<'a> { previous: Option<&'a Nest2dStoredLinearResult>, remaining: (usize, usize) }

/// 🧭️ Distinguishes an absent prior result, a drained present result and one borrowed tail page.
pub enum PreviousLinearNext<'a> { Absent, Complete(&'a Nest2dStoredLinearResult), Rows(PreviousLinearPage<'a>) }

/// 📦️ Describes one drain and its reverse restore without cloning any original rows.
pub struct PreviousLinearPage<'a> {
    previous: &'a Nest2dStoredLinearResult,
    before: (usize, usize),
    after: (usize, usize),
    placements: &'a [Nest2dLinearPlacement],
    unplaced: &'a [Nest2dInstanceKey],
}

impl<'a> PreviousLinearCursor<'a> {
    /// 🌱️ Admits only prior row counts representable by the operation offset schema.
    pub fn new(previous: Option<&'a Nest2dStoredLinearResult>) -> Option<Self> {
        let remaining = previous.map_or((0, 0), |old| (old.result.placements.len(), old.result.unplaced.len()));
        u32::try_from(remaining.0).ok()?; u32::try_from(remaining.1).ok()?;
        Some(Self { previous, remaining })
    }

    /// 👁️ Selects at most one bounded tail without changing the resident frontier.
    pub fn next(&self, maximum_rows: usize) -> Option<PreviousLinearNext<'a>> {
        if !(1..=MAXIMUM_ROWS).contains(&maximum_rows) { return None; }
        let Some(previous) = self.previous else { return Some(PreviousLinearNext::Absent) };
        if self.remaining == (0, 0) { return Some(PreviousLinearNext::Complete(previous)); }
        let placed = self.remaining.0.min(maximum_rows);
        let unplaced = self.remaining.1.min(maximum_rows - placed);
        let after = (self.remaining.0 - placed, self.remaining.1 - unplaced);
        Some(PreviousLinearNext::Rows(PreviousLinearPage {
            previous, before: self.remaining, after,
            placements: previous.result.placements.get(after.0..self.remaining.0)?,
            unplaced: previous.result.unplaced.get(after.1..self.remaining.1)?,
        }))
    }

    /// ⏭️ Advances only the selected page of this same retained previous result.
    pub fn advance(&mut self, page: &PreviousLinearPage<'_>) -> Option<()> {
        if !self.previous.is_some_and(|old| std::ptr::eq(old, page.previous)) || self.remaining != page.before { return None; }
        self.remaining = page.after; Some(())
    }
}

impl<'a> PreviousLinearPage<'a> {
    /// 🪪️ Borrows the complete prior header and its original immutable owner.
    pub fn previous(&self) -> &'a Nest2dStoredLinearResult { self.previous }
    /// 📍️ Returns the two row lengths before this drain.
    pub fn before(&self) -> (usize, usize) { self.before }
    /// ↩️ Returns the offsets at which the inverse restores the borrowed rows.
    pub fn after(&self) -> (usize, usize) { self.after }
    /// 📐️ Borrows the selected placements in their original order.
    pub fn placements(&self) -> &'a [Nest2dLinearPlacement] { self.placements }
    /// 🧩️ Borrows the selected missing keys in their original order.
    pub fn unplaced(&self) -> &'a [Nest2dInstanceKey] { self.unplaced }
}

#[path = "🎒️previous-wire/🦀️.rs"]
mod previous_wire;
pub use previous_wire::{PreviousLinearWireKind, PreviousLinearWireQuote, PreviousLinearWireSource};

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_nest_2d_schema::schema::snapshot::Nest2dLinearResult;
    use serde_json::Value;
    #[test]
    fn previous_tail_pages_restore_both_exact_original_streams() {
        let fixture: Value = serde_json::from_str(include_str!("../🧬️mutations/📏️linear-result/🧪️tests/previous-batch.json")).unwrap();
        let key = |value: &Value| Nest2dInstanceKey { part_id: "old-雪".into(), copy: value.as_u64().unwrap() as u32 };
        for case in fixture.as_array().unwrap() {
            let previous = case["previous"].as_object().map(|old| Nest2dStoredLinearResult {
                run_id: old["run"].as_str().unwrap().into(), source: old["source"].as_str().unwrap().into(),
                result: Nest2dLinearResult {
                    placements: old["placed"].as_array().unwrap().iter().map(|value| Nest2dLinearPlacement { instance: key(value), distance: 0.0, translation: [0.0; 2], angle: 0.0 }).collect(),
                    unplaced: old["missing"].as_array().unwrap().iter().map(key).collect(),
                },
            });
            let mut cursor = PreviousLinearCursor::new(previous.as_ref()).unwrap();
            assert!(cursor.next(0).is_none()); assert!(cursor.next(MAXIMUM_ROWS + 1).is_none());
            let equal_owner = previous.clone(); let mut other = PreviousLinearCursor::new(equal_owner.as_ref()).unwrap();
            let mut pages = Vec::new();
            for expected in case["pages"].as_array().unwrap() {
                let PreviousLinearNext::Rows(page) = cursor.next(case["limit"].as_u64().unwrap() as usize).unwrap() else { panic!("expected rows") };
                assert!(other.advance(&page).is_none());
                let PreviousLinearNext::Rows(retry) = cursor.next(case["limit"].as_u64().unwrap() as usize).unwrap() else { panic!("expected retry") };
                assert_eq!(retry.before(), page.before()); assert_eq!(retry.after(), page.after());
                let offsets = |value: &Value| (value[0].as_u64().unwrap() as usize, value[1].as_u64().unwrap() as usize);
                assert_eq!(page.before(), offsets(&expected["before"]));
                assert_eq!(page.after(), offsets(&expected["after"]));
                assert_eq!(page.placements().iter().map(|row| row.instance.copy).collect::<Vec<_>>(), expected["placed"].as_array().unwrap().iter().map(|v| key(v).copy).collect::<Vec<_>>());
                assert_eq!(page.unplaced().iter().map(|row| row.copy).collect::<Vec<_>>(), expected["missing"].as_array().unwrap().iter().map(|v| key(v).copy).collect::<Vec<_>>());
                cursor.advance(&page).unwrap();
                assert!(cursor.advance(&page).is_none());
                pages.push(page);
            }
            match cursor.next(case["limit"].as_u64().unwrap() as usize).unwrap() {
                PreviousLinearNext::Absent => assert!(previous.is_none()),
                PreviousLinearNext::Complete(old) => assert!(std::ptr::eq(old, previous.as_ref().unwrap())),
                PreviousLinearNext::Rows(_) => panic!("unexpected rows"),
            }
            let mut placed = Vec::new(); let mut unplaced = Vec::new();
            for page in pages.into_iter().rev() { assert_eq!(page.after(), (placed.len(), unplaced.len())); placed.extend_from_slice(page.placements()); unplaced.extend_from_slice(page.unplaced()); }
            if let Some(old) = previous.as_ref() { assert_eq!(placed, old.result.placements); assert_eq!(unplaced, old.result.unplaced); }
        }
    }

}
