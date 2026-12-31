//! 🔢️ Atomic guarded quantity and placement edit.
use crate::diff::{Nest3dDiff, Nest3dPlacementsDelta, Nest3dReservationsDelta, Nest3dPartPatch, Nest3dPartsModification};
use crate::schema::snapshot::{Nest3dSnapshot, Placement3d, PlacementKey};
use crate::schema::mutations::{invalid, missing, no_op, outcome, sort_placements};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🔢️ Changes one quantity and atomically restores or guards affected placements.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetPartQuantity {
    pub id: String,
    pub expected: u32,
    pub quantity: u32,
    pub restore: Vec<Placement3d>,
    pub restore_reservations: Vec<PlacementKey>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected_pruned_reservations: Option<Vec<PlacementKey>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected_pruned: Option<Vec<Placement3d>>,
}

impl SetPartQuantity {
    fn plan(&self, base: &Nest3dSnapshot) -> Result<(Vec<Placement3d>, Vec<PlacementKey>, Self), String> {
        let old = base.part(&self.id).ok_or("target is missing")?;
        if old.quantity != self.expected { return Err("quantity changed".into()); }
        if self.quantity == self.expected { return Err("quantity is unchanged".into()); }
        let mut rows = base.placements.clone();
        let mut reservations = base.waiting_reservations.clone();
        let inverse = if self.quantity < self.expected {
            if !self.restore.is_empty() || !self.restore_reservations.is_empty() { return Err("a reduction cannot restore copies".into()); }
            let removed: Vec<_> = rows.iter().filter(|row| row.part_id == self.id && row.copy >= self.quantity).cloned().collect();
            if let Some(expected) = &self.expected_pruned {
                let mut expected = expected.clone();
                sort_placements(&mut expected);
                if expected != removed { return Err("placements on removed copies changed".into()); }
            }
            let removed_reservations: Vec<_> = reservations.iter().filter(|key| key.part_id == self.id && key.copy >= self.quantity).cloned().collect();
            if let Some(expected) = &self.expected_pruned_reservations { let mut expected = expected.clone(); expected.sort(); if expected != removed_reservations { return Err("reservations on removed copies changed".into()); } }
            rows.retain(|row| row.part_id != self.id || row.copy < self.quantity);
            reservations.retain(|key| key.part_id != self.id || key.copy < self.quantity);
            Self { id: self.id.clone(), expected: self.quantity, quantity: self.expected, restore: removed, restore_reservations: removed_reservations, expected_pruned: None, expected_pruned_reservations: None }
        } else {
            if self.expected_pruned.is_some() || self.expected_pruned_reservations.is_some() { return Err("an increase cannot guard pruned copies".into()); }
            let mut keys: std::collections::BTreeSet<_> = rows.iter().map(Placement3d::placement_key).collect();
            for row in &self.restore {
                if row.part_id != self.id || row.copy < self.expected || row.copy >= self.quantity || !base.container(&row.container_id).is_some_and(|target| row.container_copy < target.quantity) || !keys.insert(row.placement_key()) { return Err("restored placement is unavailable".into()); }
                row.pose.validate()?;
            }
            keys.extend(reservations.iter().cloned());
            for key in &self.restore_reservations { if key.part_id != self.id || key.copy < self.expected || key.copy >= self.quantity || !keys.insert(key.clone()) { return Err("restored reservation is unavailable".into()); } }
            reservations.extend(self.restore_reservations.iter().cloned());
            reservations.sort();
            rows.extend(self.restore.iter().cloned());
            sort_placements(&mut rows);
            let mut expected = self.restore.clone();
            sort_placements(&mut expected);
            let mut expected_reservations = self.restore_reservations.clone(); expected_reservations.sort();
            Self { id: self.id.clone(), expected: self.quantity, quantity: self.expected, restore: Vec::new(), restore_reservations: Vec::new(), expected_pruned: Some(expected), expected_pruned_reservations: Some(expected_reservations) }
        };
        Ok((rows, reservations, inverse))
    }
    fn admit<Op>(&self, inverse: Self) -> Result<(), String>
    where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<SetPartQuantity> {
        let operations: Vec<Op> = vec![self.clone().into(), inverse.into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest3dSnapshot, Op>(operations.iter()).map(|_| ()).map_err(|error| error.to_string())
    }
}
impl<Op> MutationKind<Nest3dSnapshot, Op> for SetPartQuantity
where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + From<SetPartQuantity> + protocol::OpBinary {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "part quantity", kind: "set-part-quantity", record: "SetPartQuantity" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native(&format!("Set part quantity \"{}\"", self.id), &format!("Anzahl für Teil \"{}\" setzen", self.id)) }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}
impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for SetPartQuantity
where Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + From<SetPartQuantity> + protocol::OpBinary {
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        let Some(old) = base.part(&self.id) else { return missing("part", &self.id) };
        if old.quantity == self.expected && self.expected == self.quantity && self.restore.is_empty() && self.restore_reservations.is_empty() && self.expected_pruned.is_none() && self.expected_pruned_reservations.is_none() { return no_op(format!("part quantity \"{}\" is unchanged.", self.id)); }
        let (placements, reservations, inverse) = match self.plan(base) { Ok(plan) => plan, Err(reason) => return invalid(reason, &self.id) };
        if let Err(reason) = self.admit::<Op>(inverse) { return invalid(format!("quantity edit cannot be recorded: {reason}"), &self.id); }
        let mut delta = Nest3dDiff::default();
        delta.parts.modified.push(Nest3dPartsModification { id: self.id.clone(), patch: Nest3dPartPatch { quantity: Some(self.quantity), ..Default::default() } });
        delta.placements = Nest3dPlacementsDelta::between(&base.placements, &placements);
        delta.waiting_reservations = Nest3dReservationsDelta::between(&base.waiting_reservations, &reservations);
        outcome(delta)
    }
    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        let Ok((_, _, inverse)) = self.plan(base) else { return Ok(Vec::new()) };
        if self.admit::<Op>(inverse.clone()).is_err() { return Ok(Vec::new()); }
        Ok(vec![inverse.into()])
    }
}
