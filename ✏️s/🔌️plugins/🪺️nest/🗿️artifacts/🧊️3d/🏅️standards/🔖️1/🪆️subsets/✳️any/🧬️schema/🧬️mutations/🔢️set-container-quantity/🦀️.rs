//! 🔢️ Atomic guarded quantity and placement edit.
use crate::diff::{Nest3dDiff, Nest3dPlacementsDelta, Nest3dContainerPatch, Nest3dContainersModification};
use crate::schema::snapshot::{Nest3dSnapshot, Placement3d};
use crate::schema::mutations::{invalid, missing, no_op, outcome, sort_placements};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🔢️ Changes one quantity and atomically restores or guards affected placements.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetContainerQuantity {
    pub id: String,
    pub expected: u32,
    pub quantity: u32,
    pub restore: Vec<Placement3d>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected_pruned: Option<Vec<Placement3d>>,
}

impl SetContainerQuantity {
    fn plan(&self, base: &Nest3dSnapshot) -> Result<(Vec<Placement3d>, Self), String> {
        let old = base.container(&self.id).ok_or("target is missing")?;
        if old.quantity != self.expected { return Err("quantity changed".into()); }
        if self.quantity == self.expected { return Err("quantity is unchanged".into()); }
        let mut rows = base.placements.clone();
        let inverse = if self.quantity < self.expected {
            if !self.restore.is_empty() { return Err("a reduction cannot restore placements".into()); }
            let removed: Vec<_> = rows.iter().filter(|row| row.container_id == self.id && row.container_copy >= self.quantity).cloned().collect();
            if let Some(expected) = &self.expected_pruned {
                let mut expected = expected.clone();
                sort_placements(&mut expected);
                if expected != removed { return Err("placements on removed copies changed".into()); }
            }
            rows.retain(|row| row.container_id != self.id || row.container_copy < self.quantity);
            Self { id: self.id.clone(), expected: self.quantity, quantity: self.expected, restore: removed, expected_pruned: None }
        } else {
            if self.expected_pruned.is_some() { return Err("an increase cannot guard pruned placements".into()); }
            let mut keys: std::collections::BTreeSet<_> = rows.iter().map(Placement3d::placement_key).collect();
            for row in &self.restore {
                if row.container_id != self.id || row.container_copy < self.expected || row.container_copy >= self.quantity || !base.part(&row.part_id).is_some_and(|part| row.copy < part.quantity) || !keys.insert(row.placement_key()) { return Err("restored placement is unavailable".into()); }
                row.pose.validate()?;
            }
            rows.extend(self.restore.iter().cloned());
            sort_placements(&mut rows);
            let mut expected = self.restore.clone();
            sort_placements(&mut expected);
            Self { id: self.id.clone(), expected: self.quantity, quantity: self.expected, restore: Vec::new(), expected_pruned: Some(expected) }
        };
        Ok((rows, inverse))
    }
    fn admit<Op>(&self, inverse: Self) -> Result<(), String>
    where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<SetContainerQuantity> {
        let operations: Vec<Op> = vec![self.clone().into(), inverse.into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest3dSnapshot, Op>(operations.iter()).map(|_| ()).map_err(|error| error.to_string())
    }
}
impl<Op> MutationKind<Nest3dSnapshot, Op> for SetContainerQuantity
where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + From<SetContainerQuantity> + protocol::OpBinary {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "container quantity", kind: "set-container-quantity", record: "SetContainerQuantity" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native(&format!("Set container quantity \"{}\"", self.id), &format!("Anzahl für Behälter \"{}\" setzen", self.id)) }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}
impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for SetContainerQuantity
where Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + From<SetContainerQuantity> + protocol::OpBinary {
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        let Some(old) = base.container(&self.id) else { return missing("container", &self.id) };
        if old.quantity == self.expected && self.expected == self.quantity && self.restore.is_empty() && self.expected_pruned.is_none() { return no_op(format!("container quantity \"{}\" is unchanged.", self.id)); }
        let (placements, inverse) = match self.plan(base) { Ok(plan) => plan, Err(reason) => return invalid(reason, &self.id) };
        if let Err(reason) = self.admit::<Op>(inverse) { return invalid(format!("quantity edit cannot be recorded: {reason}"), &self.id); }
        let mut delta = Nest3dDiff::default();
        delta.containers.modified.push(Nest3dContainersModification { id: self.id.clone(), patch: Nest3dContainerPatch { quantity: Some(self.quantity), ..Default::default() } });
        delta.placements = Nest3dPlacementsDelta::between(&base.placements, &placements);
        outcome(delta)
    }
    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        let Ok((_, inverse)) = self.plan(base) else { return Ok(Vec::new()) };
        if self.admit::<Op>(inverse.clone()).is_err() { return Ok(Vec::new()); }
        Ok(vec![inverse.into()])
    }
}
