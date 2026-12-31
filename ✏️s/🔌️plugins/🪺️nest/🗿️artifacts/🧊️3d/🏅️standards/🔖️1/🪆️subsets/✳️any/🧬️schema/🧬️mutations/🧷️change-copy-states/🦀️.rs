//! 🧷️ Guarded atomic copy-state transitions.
use crate::diff::{Nest3dDiff, Nest3dPlacementsDelta, Nest3dReservationsDelta};
use crate::schema::snapshot::{Nest3dSnapshot, Placement3d, PlacementKey, inventory_row_source, packing_source};
use crate::schema::mutations::{invalid, no_op, outcome};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧷️ The persisted state of one stock copy.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum CopyState3d { Waiting, Reserved, Placed { placement: Placement3d } }

/// 🔀️ One exact guarded state change.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct CopyStateChange { pub key: PlacementKey, pub expected: CopyState3d, pub replacement: CopyState3d }

/// 🧷️ Changes distinct copy states in one bounded event.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangeCopyStates {
    pub changes: Vec<CopyStateChange>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub packing_source: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub part_sources: Option<Vec<String>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub container_sources: Option<Vec<String>>,
}
impl ChangeCopyStates {
    fn inverse_leaf(&self, part_sources: Vec<String>, container_sources: Vec<String>) -> Self { Self { packing_source: None, changes: self.changes.iter().map(|change| CopyStateChange { key: change.key.clone(), expected: change.replacement.clone(), replacement: change.expected.clone() }).collect(), part_sources: Some(part_sources), container_sources: Some(container_sources) } }
    fn successor<Op>(&self, base: &Nest3dSnapshot) -> Result<Option<(Vec<Placement3d>, Vec<PlacementKey>, Self)>, String>
    where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<ChangeCopyStates> {
        if self.packing_source.as_ref().is_some_and(|expected| *expected != packing_source(base)) { return Err("packing inputs changed".into()); }
        let current: std::collections::BTreeMap<_, _> = base.placements.iter().map(|row| (row.placement_key(), row)).collect();
        let mut keys = std::collections::BTreeSet::new();
        let mut part_ids = std::collections::BTreeSet::new();
        let mut container_ids = std::collections::BTreeSet::new();
        let mut changed = false;
        for change in &self.changes {
            if !keys.insert(change.key.clone()) { return Err("duplicate copy".into()); }
            let part = base.part(&change.key.part_id).ok_or("part is missing")?;
            if change.key.copy >= part.quantity { return Err("copy is missing".into()); }
            part_ids.insert(change.key.part_id.as_str());
            for state in [&change.expected, &change.replacement] {
                if let CopyState3d::Placed { placement } = state {
                    if placement.placement_key() != change.key || !base.admits(placement) { return Err("placement target is missing".into()); }
                    placement.pose.validate()?; container_ids.insert(placement.container_id.as_str());
                }
            }
            let observed = match current.get(&change.key) { Some(row) => CopyState3d::Placed { placement: (*row).clone() }, None if base.is_waiting_reserved(&change.key) => CopyState3d::Reserved, None => CopyState3d::Waiting };
            if observed != change.expected { return Err("copy state changed".into()); }
            changed |= change.expected != change.replacement;
        }
        let part_sources: Vec<_> = part_ids.into_iter().map(|id| inventory_row_source(base.part(id).expect("checked part"))).collect();
        let container_sources: Vec<_> = container_ids.into_iter().map(|id| inventory_row_source(base.container(id).expect("checked container"))).collect();
        if self.part_sources.as_ref().is_some_and(|expected| *expected != part_sources) || self.container_sources.as_ref().is_some_and(|expected| *expected != container_sources) { return Err("inventory changed".into()); }
        if !changed { return Ok(None); }
        let inverse = self.inverse_leaf(part_sources, container_sources);
        let operations: Vec<Op> = vec![self.clone().into(), inverse.clone().into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest3dSnapshot, Op>(operations.iter()).map_err(|error| error.to_string())?;
        let mut placements: Vec<_> = base.placements.iter().filter(|row| !keys.contains(&row.placement_key())).cloned().collect();
        let mut reservations: Vec<_> = base.waiting_reservations.iter().filter(|key| !keys.contains(*key)).cloned().collect();
        for change in &self.changes { match &change.replacement { CopyState3d::Placed { placement } => placements.push(placement.clone()), CopyState3d::Reserved => reservations.push(change.key.clone()), CopyState3d::Waiting => {} } }
        placements.sort_by(|a, b| (&a.part_id, a.copy).cmp(&(&b.part_id, b.copy))); reservations.sort();
        Ok(Some((placements, reservations, inverse)))
    }
}
impl<Op> MutationKind<Nest3dSnapshot, Op> for ChangeCopyStates where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<ChangeCopyStates> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "copy states", kind: "change-copy-states", record: "ChangedCopyStates" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Change copy states", "Exemplarzustände ändern") }
    fn target(&self) -> Vec<String> { self.changes.iter().map(|change| format!("{}#{}", change.key.part_id, change.key.copy)).collect() }
}
impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for ChangeCopyStates where Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<ChangeCopyStates> {
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        match self.successor::<Op>(base) { Ok(None) => no_op("Copy states are unchanged.".into()), Ok(Some((placements, reservations, _))) => outcome(Nest3dDiff { placements: Nest3dPlacementsDelta::between(&base.placements, &placements), waiting_reservations: Nest3dReservationsDelta::between(&base.waiting_reservations, &reservations), ..Default::default() }), Err(reason) => invalid(reason, "copy") }
    }
    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        let Ok(Some((_, _, inverse))) = self.successor::<Op>(base) else { return Ok(Vec::new()); };
        Ok(vec![inverse.into()])
    }
}
