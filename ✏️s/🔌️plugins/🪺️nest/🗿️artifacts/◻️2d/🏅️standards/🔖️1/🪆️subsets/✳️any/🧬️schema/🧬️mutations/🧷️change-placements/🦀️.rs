//! 🧷️ Atomic guarded placement changes.
use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{validate_placement, Nest2dPlacement, Nest2dRefusal, Nest2dSnapshot};
use std::collections::{BTreeMap, BTreeSet};
use crate::schema::mutations::{change_placement::ChangePlacement, support};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧷️ Changes distinct placements only while all expected rows match.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangePlacements { pub changes: Vec<ChangePlacement> }

fn placement_key(row: &Nest2dPlacement) -> (&str, u32) { (row.part_id.as_str(), row.copy) }

impl ChangePlacements {
    fn inverse_leaf(&self) -> Self { Self { changes: self.changes.iter().map(|row| ChangePlacement { expected: row.replacement.clone(), replacement: row.expected.clone() }).collect() } }
    /// 🔮️ Validates all rows and returns one atomic successor.
    pub fn successor<Op>(&self, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal>
    where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<ChangePlacements> {
        let conflict = || Nest2dRefusal::new("mutation.conflict", "placement changed", "Platzierung wurde geändert", "placement");
        if self.changes.is_empty() { return Ok(base.clone()); }
        let authored: BTreeMap<_, _> = base.placements.iter().map(|row| (placement_key(row), row)).collect();
        let mut keys = BTreeSet::new();
        for change in &self.changes {
            let row = change.expected.as_ref().or(change.replacement.as_ref()).ok_or_else(conflict)?;
            let key = placement_key(row);
            if crate::schema::snapshot::is_waiting_reserved(base, &row.key()) { return Err(conflict()); }
            if !keys.insert(key) || change.replacement.as_ref().is_some_and(|row| placement_key(row) != key) || authored.get(&key).copied() != change.expected.as_ref() {
                return Err(conflict());
            }
            if let Some(row) = &change.replacement { validate_placement(base, row)?; }
        }
        if self.changes.iter().all(|change| change.expected == change.replacement) { return Ok(base.clone()); }
        let operations: Vec<Op> = vec![self.clone().into(), self.inverse_leaf().into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest2dSnapshot, Op>(operations.iter()).map_err(|error| Nest2dRefusal::new("mutation.limit", format!("placement edit cannot be recorded: {error}"), format!("Platzierungsänderung kann nicht gespeichert werden: {error}"), "placement"))?;
        let mut next = base.clone();
        next.placements.retain(|row| !keys.contains(&placement_key(row)));
        next.placements.extend(self.changes.iter().filter_map(|row| row.replacement.clone()));
        next.placements.sort_unstable_by(|left, right| placement_key(left).cmp(&placement_key(right)));
        Ok(next)
    }
}
impl<Op> MutationKind<Nest2dSnapshot, Op> for ChangePlacements
where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<ChangePlacements> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "placements", kind: "change-placements", record: "ChangedPlacements" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change placements", "Platzierungen ändern") }
    fn target(&self) -> Vec<String> { self.changes.iter().filter_map(|row| row.expected.as_ref().or(row.replacement.as_ref())).map(|row| row.key().to_string()).collect() }
}
impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for ChangePlacements
where Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<ChangePlacements> {
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> { support::outcome(base, self.successor::<Op>(base)) }
    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if self.successor::<Op>(base).map_or(true, |next| next == *base) { return Ok(Vec::new()); }
        Ok(vec![self.inverse_leaf().into()])
    }
}
