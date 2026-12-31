//! 🔢️ Guarded part quantity with atomic placement restoration.
use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{placement, part, validate_placement, validate_quantity, validate_part, Nest2dPlacement, Nest2dInstanceKey, Nest2dRefusal, Nest2dSnapshot};
use crate::schema::mutations::support;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🔢️ Changes part quantity and restores or prunes its placements atomically.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetPartQuantity {
    pub id: String,
    pub expected: u32,
    pub quantity: u32,
    pub restore: Vec<Nest2dPlacement>,
    pub restore_reservations: Vec<Nest2dInstanceKey>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected_pruned_reservations: Option<Vec<Nest2dInstanceKey>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected_pruned: Option<Vec<Nest2dPlacement>>,
}

impl SetPartQuantity {
    /// 🛡️ Captures the authored rows a quantity reduction would remove.
    pub fn from_snapshot(base: &Nest2dSnapshot, id: String, quantity: u32) -> Result<Option<Self>, Nest2dRefusal> {
        let expected = part(base, &id).ok_or_else(|| support::missing_part(&id))?.quantity;
        validate_quantity(&id, quantity)?;
        if expected == quantity { return Ok(None); }
        let expected_pruned = (quantity < expected).then(|| base.placements.iter()
            .filter(|row| row.part_id == id && row.copy >= quantity).cloned().collect());
        let expected_pruned_reservations = (quantity < expected).then(|| base.waiting_reservations.iter()
            .filter(|key| key.part_id == id && key.copy >= quantity).cloned().collect());
        Ok(Some(Self { id, expected, quantity, restore: Vec::new(), expected_pruned, restore_reservations: Vec::new(), expected_pruned_reservations }))
    }

    fn inverse_leaf(&self, base: &Nest2dSnapshot) -> Self {
        let pruned = base.placements.iter().filter(|row| row.part_id == self.id && row.copy >= self.quantity).cloned().collect();
        let mut restored = self.restore.clone();
        restored.sort_by_key(|row| row.key());
        let pruned_reservations = base.waiting_reservations.iter().filter(|key| key.part_id == self.id && key.copy >= self.quantity).cloned().collect();
        let mut restored_reservations = self.restore_reservations.clone(); restored_reservations.sort();
        Self { id: self.id.clone(), expected: self.quantity, quantity: self.expected, restore: if self.quantity < self.expected { pruned } else { Vec::new() }, expected_pruned: (self.quantity > self.expected).then_some(restored), restore_reservations: if self.quantity < self.expected { pruned_reservations } else { Vec::new() }, expected_pruned_reservations: (self.quantity > self.expected).then_some(restored_reservations) }
    }
    fn check_budget<Op>(&self, base: &Nest2dSnapshot) -> Result<(), String>
    where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetPartQuantity> {
        let operations: Vec<Op> = vec![self.clone().into(), self.inverse_leaf(base).into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest2dSnapshot, Op>(operations.iter()).map_err(|error| error.to_string())?;
        Ok(())
    }
    /// 🔮️ Validates the whole edit before producing one resulting document.
    pub fn successor<Op>(&self, base: &Nest2dSnapshot) -> Result<Nest2dSnapshot, Nest2dRefusal>
    where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetPartQuantity> {
        let conflict = || Nest2dRefusal::new("mutation.conflict", "part quantity or placements changed", "Teilanzahl oder Platzierungen wurden geändert", self.id.clone());
        let old = part(base, &self.id).ok_or_else(|| support::missing_part(&self.id))?;
        if old.quantity != self.expected || ((!self.restore.is_empty() || !self.restore_reservations.is_empty()) && self.quantity <= self.expected) || ((self.expected_pruned.is_some() || self.expected_pruned_reservations.is_some()) && self.quantity >= self.expected) { return Err(conflict()); }
        if let Some(expected) = &self.expected_pruned_reservations { let mut expected = expected.clone(); expected.sort(); let actual: Vec<_> = base.waiting_reservations.iter().filter(|key| key.part_id == self.id && key.copy >= self.quantity).cloned().collect(); if expected != actual { return Err(conflict()); } }
        if let Some(expected) = &self.expected_pruned {
            let mut expected = expected.clone();
            expected.sort_by_key(|row| row.key());
            let actual: Vec<_> = base.placements.iter().filter(|row| row.part_id == self.id && row.copy >= self.quantity).cloned().collect();
            if expected != actual { return Err(conflict()); }
        }
        let mut next = base.clone();
        let row = next.parts.iter_mut().find(|row| row.id == self.id).unwrap();
        row.quantity = self.quantity;
        validate_part(row)?;
        let mut keys = std::collections::BTreeSet::new();
        for row in &self.restore {
            let key = row.key();
            if row.part_id != self.id || row.copy < self.expected || row.copy >= self.quantity || !keys.insert(key.clone()) || placement(base, &key.part_id, key.copy).is_some() { return Err(conflict()); }
            validate_placement(&next, row)?;
        }
        for key in &self.restore_reservations {
            if key.part_id != self.id || key.copy < self.expected || key.copy >= self.quantity || !keys.insert(key.clone()) || placement(base, &key.part_id, key.copy).is_some() || base.waiting_reservations.binary_search(key).is_ok() { return Err(conflict()); }
        }
        if self.expected != self.quantity {
            self.check_budget::<Op>(base).map_err(|reason| Nest2dRefusal::new("mutation.limit", format!("quantity edit cannot be recorded: {reason}"), format!("Anzahländerung kann nicht gespeichert werden: {reason}"), self.id.clone()))?;
            next.waiting_reservations.retain(|key| key.part_id != self.id || key.copy < self.quantity);
            next.waiting_reservations.extend(self.restore_reservations.iter().cloned()); next.waiting_reservations.sort();
            next.placements.retain(|row| row.part_id != self.id || row.copy < self.quantity);
            next.placements.extend(self.restore.iter().cloned());
            next.placements.sort_by_key(|row| row.key());
        }
        Ok(next)
    }
}
impl<Op> MutationKind<Nest2dSnapshot, Op> for SetPartQuantity
where Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetPartQuantity> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "part quantity", kind: "set-part-quantity", record: "SetPartQuantity" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Set part quantity", "Teilanzahl setzen") }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}
impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for SetPartQuantity
where Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + protocol::OpBinary + From<SetPartQuantity> {
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> { support::outcome(base, self.successor::<Op>(base)) }
    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if self.successor::<Op>(base).map_or(true, |next| next == *base) { return Ok(Vec::new()); }
        Ok(vec![self.inverse_leaf(base).into()])
    }
}
