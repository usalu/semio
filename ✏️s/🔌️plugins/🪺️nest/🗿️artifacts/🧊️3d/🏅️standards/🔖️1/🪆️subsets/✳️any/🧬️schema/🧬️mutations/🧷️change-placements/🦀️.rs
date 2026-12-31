//! 🧷️ Atomic guarded placement changes.
use crate::diff::Nest3dDiff;
use crate::schema::snapshot::{Nest3dSnapshot, Placement3d};
use crate::schema::mutations::{change_placement::ChangePlacement, invalid, no_op, placement_outcome};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧷️ Changes distinct placements only while all expected rows match.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangePlacements { pub changes: Vec<ChangePlacement> }

impl ChangePlacements {
    fn inverse_leaf(&self) -> Self { Self { changes: self.changes.iter().map(|row| ChangePlacement { expected: row.replacement.clone(), replacement: row.expected.clone() }).collect() } }
    fn successor<Op>(&self, base: &Nest3dSnapshot) -> Result<Option<Vec<Placement3d>>, String>
    where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<ChangePlacements> {
        let current: std::collections::BTreeMap<_, _> = base.placements.iter().map(|row| ((row.part_id.as_str(), row.copy), row)).collect();
        let mut keys = std::collections::BTreeSet::new();
        let mut changed = false;
        for change in &self.changes {
            let row = change.expected.as_ref().or(change.replacement.as_ref()).ok_or("placement is missing")?;
            let key = (row.part_id.as_str(), row.copy);
            if !keys.insert(key) || change.expected.as_ref().is_some_and(|row| (row.part_id.as_str(), row.copy) != key) || change.replacement.as_ref().is_some_and(|row| (row.part_id.as_str(), row.copy) != key) || current.get(&key).copied() != change.expected.as_ref() { return Err("placement changed".into()); }
            if let Some(row) = &change.replacement { if base.is_waiting_reserved(&row.placement_key()) { return Err("copy is reserved".into()); } row.pose.validate()?; if !base.admits(row) { return Err("placement target is missing".into()); } }
            changed |= change.expected != change.replacement;
        }
        if !changed { return Ok(None); }
        let operations: Vec<Op> = vec![self.clone().into(), self.inverse_leaf().into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest3dSnapshot, Op>(operations.iter()).map_err(|error| error.to_string())?;
        let mut rows: Vec<_> = base.placements.iter().filter(|row| !keys.contains(&(row.part_id.as_str(), row.copy))).cloned().collect();
        rows.extend(self.changes.iter().filter_map(|row| row.replacement.clone()));
        rows.sort_by(|a, b| (&a.part_id, a.copy).cmp(&(&b.part_id, b.copy)));
        Ok(Some(rows))
    }
}
impl<Op> MutationKind<Nest3dSnapshot, Op> for ChangePlacements
where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<ChangePlacements> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "placements", kind: "change-placements", record: "ChangedPlacements" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change placements", "Platzierungen ändern") }
    fn target(&self) -> Vec<String> { self.changes.iter().filter_map(|row| row.expected.as_ref().or(row.replacement.as_ref())).map(|row| format!("{}#{}", row.part_id, row.copy)).collect() }
}
impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for ChangePlacements
where Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<ChangePlacements> {
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        match self.successor::<Op>(base) { Ok(None) => no_op("The placements already are as requested.".into()), Ok(Some(rows)) => placement_outcome(base, rows, 0), Err(reason) => invalid(reason, "placement") }
    }
    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if !matches!(self.successor::<Op>(base), Ok(Some(_))) { return Ok(Vec::new()); }
        Ok(vec![self.inverse_leaf().into()])
    }
}
