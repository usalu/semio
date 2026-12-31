//! 📦️ Creates an owner and its guarded placements atomically.
use crate::diff::{Nest3dDiff, Nest3dPlacementsDelta, Nest3dContainersDelta};
use crate::schema::snapshot::{Nest3dSnapshot, Placement3d, Container3d};
use crate::schema::mutations::{duplicate, invalid, outcome, sort_placements};
use crate::schema::mutations::delete_container::DeleteContainer;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📦️ Creates one owner with its initial placements.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct CreateContainer { pub container: Container3d, pub placements: Vec<Placement3d>, pub counterpart_sources: Vec<String> }
impl CreateContainer {
    fn plan(&self, base: &Nest3dSnapshot) -> Result<(Vec<Placement3d>, DeleteContainer), String> {
        if base.container(&self.container.id).is_some() { return Err("target already exists".into()); }
        self.container.validate()?;
        if crate::schema::snapshot::part_sources(base, &self.placements).as_deref() != Some(self.counterpart_sources.as_slice()) { return Err("counterpart owner changed".into()); }
        let mut keys: std::collections::BTreeSet<_> = base.placements.iter().map(Placement3d::placement_key).collect();
        for row in &self.placements {
            if row.container_id != self.container.id || row.container_copy >= self.container.quantity || !base.part(&row.part_id).is_some_and(|part| row.copy < part.quantity) || !keys.insert(row.placement_key()) { return Err("restored placement is unavailable".into()); }
            row.pose.validate()?;
        }
        let mut expected = self.placements.clone();
        sort_placements(&mut expected);
        let mut rows = base.placements.clone();
        rows.extend(expected.iter().cloned());
        sort_placements(&mut rows);
        Ok((rows, DeleteContainer { id: self.container.id.clone(), expected: Some(self.container.clone()), expected_placements: Some(expected) }))
    }
    fn admit<Op>(&self, inverse: DeleteContainer) -> Result<(), String>
    where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<CreateContainer> + From<DeleteContainer> {
        let operations: Vec<Op> = vec![self.clone().into(), inverse.into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest3dSnapshot, Op>(operations.iter()).map(|_| ()).map_err(|error| error.to_string())
    }
}
impl<Op> MutationKind<Nest3dSnapshot, Op> for CreateContainer
where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<CreateContainer> + From<DeleteContainer> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "create", entity: "container", kind: "create-container", record: "CreatedContainer" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native(&format!("Create container \"{}\"", self.container.id), &format!("Behälter \"{}\" anlegen", self.container.id)) }
    fn target(&self) -> Vec<String> { vec![self.container.id.clone()] }
}
impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for CreateContainer
where Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<CreateContainer> + From<DeleteContainer> {
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        if base.container(&self.container.id).is_some() { return duplicate("container", &self.container.id); }
        let (placements, inverse) = match self.plan(base) { Ok(plan) => plan, Err(reason) => return invalid(reason, &self.container.id) };
        if let Err(reason) = self.admit::<Op>(inverse) { return invalid(format!("creation cannot be recorded: {reason}"), &self.container.id); }
        let mut containers = base.containers.clone();
        containers.push(self.container.clone());
        containers.sort_by(|a, b| a.id.cmp(&b.id));
        outcome(Nest3dDiff { containers: Nest3dContainersDelta::between(&base.containers, &containers), placements: Nest3dPlacementsDelta::between(&base.placements, &placements), ..Default::default() })
    }
    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        let Ok((_, inverse)) = self.plan(base) else { return Ok(Vec::new()) };
        if self.admit::<Op>(inverse.clone()).is_err() { return Ok(Vec::new()); }
        Ok(vec![inverse.into()])
    }
}
