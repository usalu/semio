//! 🧹️ Removes an owner and its placements atomically.
use crate::diff::{Nest3dDiff, Nest3dPlacementsDelta, Nest3dContainersDelta};
use crate::schema::snapshot::{Nest3dSnapshot, Placement3d, Container3d};
use crate::schema::mutations::{invalid, missing, outcome, sort_placements};
use crate::schema::mutations::create_container::CreateContainer;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧹️ Deletes an owner; optional guards require its exact record and placements.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct DeleteContainer {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<Container3d>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected_placements: Option<Vec<Placement3d>>,
}
impl DeleteContainer {
    /// 📸️ Captures the authored rows removed by the command.
    pub fn from_snapshot(base: &Nest3dSnapshot, id: &str) -> Option<Self> {
        Some(Self {
            id: id.into(),
            expected: Some(base.container(id)?.clone()),
            expected_placements: Some(base.placements.iter().filter(|row| row.container_id == id).cloned().collect()),
        })
    }
    fn plan(&self, base: &Nest3dSnapshot) -> Result<(Vec<Placement3d>, CreateContainer), String> {
        let owner = base.container(&self.id).ok_or("target is missing")?;
        let removed: Vec<_> = base.placements.iter().filter(|row| row.container_id == self.id).cloned().collect();
        match (&self.expected, &self.expected_placements) {
            (None, None) => {},
            (Some(expected), Some(expected_rows)) => {
                let mut expected_rows = expected_rows.clone();
                sort_placements(&mut expected_rows);
                if expected != owner || expected_rows != removed { return Err("owner or placements changed".into()); }
            },
            _ => return Err("owner and placement guards must be supplied together".into()),
        }
        owner.validate()?;
        for row in &removed { row.pose.validate()?; if !base.admits(row) { return Err("placement target is missing".into()); } }
        let counterpart_sources = crate::schema::snapshot::part_sources(base, &removed).ok_or("counterpart owner is missing")?;
        let placements = base.placements.iter().filter(|row| row.container_id != self.id).cloned().collect();
        Ok((placements, CreateContainer { container: owner.clone(), placements: removed, counterpart_sources }))
    }
    fn admit<Op>(&self, inverse: CreateContainer) -> Result<(), String>
    where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<DeleteContainer> + From<CreateContainer> {
        let operations: Vec<Op> = vec![self.clone().into(), inverse.into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest3dSnapshot, Op>(operations.iter()).map(|_| ()).map_err(|error| error.to_string())
    }
}
impl<Op> MutationKind<Nest3dSnapshot, Op> for DeleteContainer
where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<DeleteContainer> + From<CreateContainer> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "delete", entity: "container", kind: "delete-container", record: "DeletedContainer" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native(&format!("Delete container \"{}\"", self.id), &format!("Behälter \"{}\" löschen", self.id)) }
    fn target(&self) -> Vec<String> { vec![self.id.clone()] }
}
impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for DeleteContainer
where Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<DeleteContainer> + From<CreateContainer> {
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        if base.container(&self.id).is_none() { return missing("container", &self.id); }
        let (placements, inverse) = match self.plan(base) { Ok(plan) => plan, Err(reason) => return invalid(reason, &self.id) };
        if let Err(reason) = self.admit::<Op>(inverse) { return invalid(format!("deletion cannot be recorded: {reason}"), &self.id); }
        let containers: Vec<_> = base.containers.iter().filter(|row| row.id != self.id).cloned().collect();
        outcome(Nest3dDiff { containers: Nest3dContainersDelta::between(&base.containers, &containers), placements: Nest3dPlacementsDelta::between(&base.placements, &placements), ..Default::default() })
    }
    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        let Ok((_, inverse)) = self.plan(base) else { return Ok(Vec::new()) };
        if self.admit::<Op>(inverse.clone()).is_err() { return Ok(Vec::new()); }
        Ok(vec![inverse.into()])
    }
}
