//! 🚧️ Guarded edits scoped to one obstacle on one target.

use crate::diff::{Nest3dContainerPatch, Nest3dContainersModification, Nest3dDiff, Nest3dObstaclePatch};
use crate::schema::mutations::{invalid, missing, no_op, outcome};
use crate::schema::snapshot::{merge_target_axes, Nest3dSnapshot, Obstacle};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🚧️ Changes one obstacle while guarding every edited coordinate.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangeObstacle {
    pub container_id: String,
    pub obstacle_id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<Obstacle>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub replacement: Option<Obstacle>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
}

impl ChangeObstacle {
    fn plan<Op>(&self, obstacles: &[Obstacle]) -> Result<(Nest3dObstaclePatch, Self), String>
    where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<Self> {
        let current = obstacles.iter().find(|row| row.id == self.obstacle_id);
        if self.obstacle_id.is_empty() { return Err("obstacle changed".into()); }
        let replacement = match (self.expected.as_ref(), self.replacement.as_ref(), current) {
            (Some(expected), Some(desired), Some(current)) if expected.id == self.obstacle_id && desired.id == self.obstacle_id => {
                let [x, y, z, width, depth, height] = merge_target_axes(
                    [expected.x, expected.y, expected.z, expected.width, expected.depth, expected.height],
                    [desired.x, desired.y, desired.z, desired.width, desired.depth, desired.height],
                    [current.x, current.y, current.z, current.width, current.depth, current.height],
                ).ok_or("obstacle changed")?;
                Some(Obstacle { id: current.id.clone(), x, y, z, width, depth, height })
            }
            _ if current == self.expected.as_ref() => self.replacement.clone(),
            _ => return Err("obstacle changed".into()),
        };
        if replacement.as_ref().is_some_and(|row| row.id != self.obstacle_id || !row.is_valid()) {
            return Err("obstacle geometry or identifier is invalid".into());
        }
        if self.before.as_ref().is_some_and(|before| current.is_some() || self.replacement.is_none() || !obstacles.iter().any(|row| row.id == *before)) {
            return Err("obstacle insertion anchor changed".into());
        }
        let patch = Nest3dObstaclePatch { id: self.obstacle_id.clone(), before: self.before.clone(), replacement };
        let reverse = patch.inverse(obstacles);
        let inverse = Self { container_id: self.container_id.clone(), obstacle_id: reverse.id, expected: patch.replacement.clone(), replacement: reverse.replacement, before: reverse.before };
        let entries: [Op; 2] = [self.clone().into(), inverse.clone().into()];
        semio_os_store_one_item::ArtifactStoreOneItemFootprint::for_gesture_iter::<Nest3dSnapshot, Op>(entries.iter())
            .map_err(|error| error.to_string())?;
        Ok((patch, inverse))
    }
}

impl<Op> MutationKind<Nest3dSnapshot, Op> for ChangeObstacle
where Op: protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<Self> {
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "obstacle", kind: "change-obstacle", record: "ChangedObstacle" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change obstacle", "Hindernis ändern")
    }

    fn target(&self) -> Vec<String> { vec![self.container_id.clone()] }
}

impl<Op> protocol::ColdMutationKind<Nest3dSnapshot, Op> for ChangeObstacle
where Op: protocol::ColdMutation<Nest3dSnapshot, ReferenceDiff = Nest3dDiff> + protocol::Mutation<Nest3dSnapshot, Diff = Nest3dDiff> + protocol::OpBinary + From<Self> {
    fn diff(&self, base: &Nest3dSnapshot) -> protocol::MutationOutcome<Nest3dDiff> {
        let Some(container) = base.container(&self.container_id) else { return missing("container", &self.container_id); };
        let (patch, _) = match self.plan::<Op>(&container.obstacles) {
            Ok(plan) => plan,
            Err(reason) => return invalid(reason, &self.obstacle_id),
        };
        if self.expected == self.replacement { return no_op("Obstacle is unchanged.".into()); }
        let mut delta = Nest3dDiff::default();
        delta.containers.modified.push(Nest3dContainersModification {
            id: self.container_id.clone(),
            patch: Nest3dContainerPatch { obstacles: vec![patch], ..Default::default() },
        });
        outcome(delta)
    }

    fn inverse(&self, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        let Some(container) = base.container(&self.container_id) else { return Ok(Vec::new()); };
        if self.expected == self.replacement { return Ok(Vec::new()); }
        let Ok((_, inverse)) = self.plan::<Op>(&container.obstacles) else { return Ok(Vec::new()); };
        Ok(vec![inverse.into()])
    }
}
