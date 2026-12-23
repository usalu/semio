//! 🔄️ Replace Config in the WFC 3D config facet — the whole-record swap a host restore performs.

use super::{Wfc3dConfig, Wfc3dConfigDiff};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(test, serde(rename_all = "camelCase", deny_unknown_fields))]
#[dsl(keyword = "replace-config")]
#[mutation_leaf(contract = ::protocol)]
pub struct ReplaceConfig {
    #[dsl(block)]
    pub config: Wfc3dConfig,
}

impl<Op> protocol::MutationKind<Wfc3dConfig, Op> for ReplaceConfig
where
    Op: protocol::Mutation<Wfc3dConfig, Diff = Wfc3dConfigDiff> + From<ReplaceConfig>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "replace", entity: "config", kind: "replace-config", record: "ReplaceConfig" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Replace Config", "Konfiguration ersetzen")
    }
    fn target(&self) -> Vec<String> {
        vec!["config".into()]
    }
}

impl<Op> protocol::ColdMutationKind<Wfc3dConfig, Op> for ReplaceConfig
where
    Op: protocol::ColdMutation<Wfc3dConfig, ReferenceDiff = Wfc3dConfigDiff> + From<ReplaceConfig>,
{
    fn diff(&self, base: &Wfc3dConfig) -> protocol::MutationOutcome<Wfc3dConfigDiff> {
        let config = &self.config;
        protocol::MutationOutcome::new(Wfc3dConfigDiff {
            camera_x: (base.camera_x != config.camera_x).then_some(config.camera_x),
            camera_y: (base.camera_y != config.camera_y).then_some(config.camera_y),
            camera_zoom: (base.camera_zoom != config.camera_zoom).then_some(config.camera_zoom),
            active_tile_id: (base.active_tile_id != config.active_tile_id).then(|| config.active_tile_id.clone()),
            orbit_target_x: (base.orbit_target_x != config.orbit_target_x).then_some(config.orbit_target_x),
            orbit_target_y: (base.orbit_target_y != config.orbit_target_y).then_some(config.orbit_target_y),
            orbit_target_z: (base.orbit_target_z != config.orbit_target_z).then_some(config.orbit_target_z),
            orbit_yaw: (base.orbit_yaw != config.orbit_yaw).then_some(config.orbit_yaw),
            orbit_pitch: (base.orbit_pitch != config.orbit_pitch).then_some(config.orbit_pitch),
            orbit_distance: (base.orbit_distance != config.orbit_distance).then_some(config.orbit_distance),
            view_mode: (base.view_mode != config.view_mode).then(|| config.view_mode.clone()),
            neighbour_depth: (base.neighbour_depth != config.neighbour_depth).then_some(config.neighbour_depth),
        })
    }
    fn inverse(&self, base: &Wfc3dConfig) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(ReplaceConfig { config: base.clone() })])
    }
}
