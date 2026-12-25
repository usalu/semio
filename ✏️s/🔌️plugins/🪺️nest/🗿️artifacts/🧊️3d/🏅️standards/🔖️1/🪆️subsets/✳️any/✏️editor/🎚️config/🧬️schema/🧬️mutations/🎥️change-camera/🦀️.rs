//! 🎥️ Moves the camera of one pane.

use super::{Nest3dConfig, Nest3dConfigDiff};

/// 🎥️ Moves the camera of one pane.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "change-camera")]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangeCamera {
    pub orbit_target_x: f64,
    pub orbit_target_y: f64,
    pub orbit_target_z: f64,
    pub orbit_yaw: f64,
    pub orbit_pitch: f64,
    pub orbit_distance: f64,
}

impl<Op> protocol::MutationKind<Nest3dConfig, Op> for ChangeCamera
where
    Op: protocol::Mutation<Nest3dConfig, Diff = Nest3dConfigDiff> + From<ChangeCamera>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "camera", kind: "change-camera", record: "ChangeCamera" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Camera", "Kamera ändern")
    }
    fn target(&self) -> Vec<String> {
        vec!["camera".into()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest3dConfig, Op> for ChangeCamera
where
    Op: protocol::ColdMutation<Nest3dConfig, ReferenceDiff = Nest3dConfigDiff> + From<ChangeCamera>,
{
    fn diff(&self, base: &Nest3dConfig) -> protocol::MutationOutcome<Nest3dConfigDiff> {
        let diff = Nest3dConfigDiff { orbit_target_x: (base.orbit_target_x != self.orbit_target_x).then(|| self.orbit_target_x.clone()), orbit_target_y: (base.orbit_target_y != self.orbit_target_y).then(|| self.orbit_target_y.clone()), orbit_target_z: (base.orbit_target_z != self.orbit_target_z).then(|| self.orbit_target_z.clone()), orbit_yaw: (base.orbit_yaw != self.orbit_yaw).then(|| self.orbit_yaw.clone()), orbit_pitch: (base.orbit_pitch != self.orbit_pitch).then(|| self.orbit_pitch.clone()), orbit_distance: (base.orbit_distance != self.orbit_distance).then(|| self.orbit_distance.clone()), ..Default::default() };
        if protocol::DiffAlgebra::<Nest3dConfig>::is_empty(&diff) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The mutation changes nothing. / Die Mutation ändert nichts.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &Nest3dConfig) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(ChangeCamera { orbit_target_x: base.orbit_target_x.clone(), orbit_target_y: base.orbit_target_y.clone(), orbit_target_z: base.orbit_target_z.clone(), orbit_yaw: base.orbit_yaw.clone(), orbit_pitch: base.orbit_pitch.clone(), orbit_distance: base.orbit_distance.clone() })])
    }
}
