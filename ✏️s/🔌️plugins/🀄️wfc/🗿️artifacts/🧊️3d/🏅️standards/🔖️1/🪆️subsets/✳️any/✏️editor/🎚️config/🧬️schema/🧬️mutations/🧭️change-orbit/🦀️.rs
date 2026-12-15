//! 🎥️ Change Orbit in the WFC 3D config facet — one mutation per settled orbit of the 3d preview camera (target, heading, elevation, distance).

use super::{Wfc3dConfig, Wfc3dConfigDiff};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(test, serde(rename_all = "camelCase", deny_unknown_fields))]
#[dsl(keyword = "change-orbit")]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangeOrbit {
    pub target_x: f64,
    pub target_y: f64,
    pub target_z: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub distance: f64,
}

impl<Op> protocol::MutationKind<Wfc3dConfig, Op> for ChangeOrbit
where
    Op: protocol::Mutation<Wfc3dConfig, Diff = Wfc3dConfigDiff> + From<ChangeOrbit>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "orbit", kind: "change-orbit", record: "ChangeOrbit" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Orbit", "Umlauf ändern")
    }
    fn target(&self) -> Vec<String> {
        vec!["orbit".into()]
    }
}

impl<Op> protocol::ColdMutationKind<Wfc3dConfig, Op> for ChangeOrbit
where
    Op: protocol::ColdMutation<Wfc3dConfig, ReferenceDiff = Wfc3dConfigDiff> + From<ChangeOrbit>,
{
    fn diff(&self, base: &Wfc3dConfig) -> protocol::MutationOutcome<Wfc3dConfigDiff> {
        let diff = Wfc3dConfigDiff {
            orbit_target_x: (base.orbit_target_x != self.target_x).then_some(self.target_x),
            orbit_target_y: (base.orbit_target_y != self.target_y).then_some(self.target_y),
            orbit_target_z: (base.orbit_target_z != self.target_z).then_some(self.target_z),
            orbit_yaw: (base.orbit_yaw != self.yaw).then_some(self.yaw),
            orbit_pitch: (base.orbit_pitch != self.pitch).then_some(self.pitch),
            orbit_distance: (base.orbit_distance != self.distance).then_some(self.distance),
            ..Default::default()
        };
        if protocol::DiffAlgebra::<Wfc3dConfig>::is_empty(&diff) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The orbit already holds that pose.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &Wfc3dConfig) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
        vec![Op::from(ChangeOrbit { target_x: base.orbit_target_x, target_y: base.orbit_target_y, target_z: base.orbit_target_z, yaw: base.orbit_yaw, pitch: base.orbit_pitch, distance: base.orbit_distance })]
    
    })())
}
}
