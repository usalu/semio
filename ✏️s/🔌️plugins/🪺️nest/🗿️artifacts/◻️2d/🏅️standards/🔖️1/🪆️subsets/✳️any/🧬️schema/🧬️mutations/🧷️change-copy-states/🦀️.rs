//! 🧷️ Guarded atomic planar copy-state transitions.
use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{inventory_row_source, packing_source, part, stock, validate_placement, Nest2dInstanceKey, Nest2dPlacement, Nest2dRefusal, Nest2dSnapshot};
use crate::schema::mutations::support;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
use std::collections::{BTreeMap, BTreeSet};

/// 🧷️ The persisted state of one planar copy.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum CopyState2d { Waiting, Reserved, Placed { placement: Nest2dPlacement } }

/// 🔀️ One exact guarded copy-state transition.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct CopyStateChange { pub key: Nest2dInstanceKey, pub expected: CopyState2d, pub replacement: CopyState2d }

/// 🧷️ Changes distinct copy states in one bounded event.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangeCopyStates {
    pub changes: Vec<CopyStateChange>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub part_sources: Option<Vec<String>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub stock_sources: Option<Vec<String>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub packing_source: Option<String>,
}

impl ChangeCopyStates {
    fn inverse_leaf(&self, part_sources: Vec<String>, stock_sources: Vec<String>) -> Self {
        Self { changes: self.changes.iter().map(|change| CopyStateChange { key: change.key.clone(), expected: change.replacement.clone(), replacement: change.expected.clone() }).collect(), part_sources: Some(part_sources), stock_sources: Some(stock_sources), packing_source: None }
    }

    fn admit<Op>(&self, base: &Nest2dSnapshot) -> Result<Option<(BTreeSet<Nest2dInstanceKey>, Self)>, Nest2dRefusal>
    where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<ChangeCopyStates> {
        let conflict = || Nest2dRefusal::new("mutation.conflict", "copy state or inventory changed", "Stückzustand oder Bestand wurde geändert", "copies");
        if self.packing_source.as_ref().is_some_and(|expected| packing_source(base) != *expected) {
            return Err(Nest2dRefusal::new("mutation.conflict", "packing inputs changed", "Verschachtelungseingaben wurden geändert", "copies"));
        }
        let current: BTreeMap<_, _> = base.placements.iter().map(|row| (row.key(), row)).collect();
        let mut keys = BTreeSet::new();
        let mut part_ids = BTreeSet::new();
        let mut stock_ids = BTreeSet::new();
        let mut changed = false;
        for change in &self.changes {
            if !keys.insert(change.key.clone()) { return Err(conflict()); }
            let item = part(base, &change.key.part_id).ok_or_else(conflict)?;
            if change.key.copy >= item.quantity { return Err(conflict()); }
            part_ids.insert(change.key.part_id.as_str());
            for state in [&change.expected, &change.replacement] {
                if let CopyState2d::Placed { placement } = state {
                    if placement.key() != change.key { return Err(conflict()); }
                    validate_placement(base, placement)?;
                    stock_ids.insert(placement.stock_id.as_str());
                }
            }
            let observed = match current.get(&change.key) {
                Some(row) => CopyState2d::Placed { placement: (*row).clone() },
                None if base.waiting_reservations.binary_search(&change.key).is_ok() => CopyState2d::Reserved,
                None => CopyState2d::Waiting,
            };
            if observed != change.expected { return Err(conflict()); }
            changed |= change.expected != change.replacement;
        }
        let part_sources: Vec<_> = part_ids.into_iter().map(|id| inventory_row_source(part(base, id).expect("checked part"))).collect();
        let stock_sources: Vec<_> = stock_ids.into_iter().map(|id| inventory_row_source(stock(base, id).expect("checked stock"))).collect();
        if self.part_sources.as_ref().is_some_and(|expected| *expected != part_sources) || self.stock_sources.as_ref().is_some_and(|expected| *expected != stock_sources) { return Err(conflict()); }
        if !changed { return Ok(None); }
        let inverse = self.inverse_leaf(part_sources, stock_sources);
        let operations: Vec<Op> = vec![self.clone().into(), inverse.clone().into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest2dSnapshot, Op>(operations.iter()).map_err(|error| Nest2dRefusal::new("mutation.limit", format!("copy edit cannot be recorded: {error}"), format!("Stückänderung kann nicht gespeichert werden: {error}"), "copies"))?;
        Ok(Some((keys, inverse)))
    }

    fn diff_for(&self, base: &Nest2dSnapshot, keys: &BTreeSet<Nest2dInstanceKey>) -> Nest2dDiff {
        let mut placements: Vec<_> = base.placements.iter().filter(|row| !keys.contains(&row.key())).cloned().collect();
        let mut reservations: Vec<_> = base.waiting_reservations.iter().filter(|key| !keys.contains(*key)).cloned().collect();
        for change in &self.changes {
            match &change.replacement {
                CopyState2d::Placed { placement } => placements.push(placement.clone()),
                CopyState2d::Reserved => reservations.push(change.key.clone()),
                CopyState2d::Waiting => {}
            }
        }
        placements.sort_by_key(Nest2dPlacement::key);
        reservations.sort();
        Nest2dDiff::copy_states_between(base, &placements, &reservations)
    }
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for ChangeCopyStates
where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<ChangeCopyStates> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "copy states", kind: "change-copy-states", record: "ChangedCopyStates" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change copy states", "Stückzustände ändern") }
    fn target(&self) -> Vec<String> { self.changes.iter().map(|change| change.key.to_string()).collect() }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for ChangeCopyStates
where Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<ChangeCopyStates> {
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        support::sparse_outcome(self.admit::<Op>(base).map(|result| result.map(|(keys, _)| self.diff_for(base, &keys))))
    }
    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        let Ok(Some((_, inverse))) = self.admit::<Op>(base) else { return Ok(Vec::new()); };
        Ok(vec![inverse.into()])
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
