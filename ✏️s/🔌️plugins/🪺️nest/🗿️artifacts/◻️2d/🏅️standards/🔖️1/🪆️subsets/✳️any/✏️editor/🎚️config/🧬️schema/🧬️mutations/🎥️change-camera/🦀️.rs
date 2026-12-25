//! 🎥️ Moves the camera of one pane.

use super::{Nest2dConfig, Nest2dConfigDiff};

/// 🎥️ Moves the camera of one pane.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_dsl_record_derive::DslReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(keyword = "change-camera")]
#[mutation_leaf(contract = ::protocol)]
pub struct ChangeCamera {
    pub camera_x: f64,
    pub camera_y: f64,
    pub camera_zoom: f64,
}

impl<Op> protocol::MutationKind<Nest2dConfig, Op> for ChangeCamera
where
    Op: protocol::Mutation<Nest2dConfig, Diff = Nest2dConfigDiff> + From<ChangeCamera>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "camera", kind: "change-camera", record: "ChangeCamera" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change Camera", "Kamera ändern")
    }
    fn target(&self) -> Vec<String> {
        vec!["camera".into()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dConfig, Op> for ChangeCamera
where
    Op: protocol::ColdMutation<Nest2dConfig, ReferenceDiff = Nest2dConfigDiff> + From<ChangeCamera>,
{
    fn diff(&self, base: &Nest2dConfig) -> protocol::MutationOutcome<Nest2dConfigDiff> {
        let diff = Nest2dConfigDiff { camera_x: (base.camera_x != self.camera_x).then(|| self.camera_x.clone()), camera_y: (base.camera_y != self.camera_y).then(|| self.camera_y.clone()), camera_zoom: (base.camera_zoom != self.camera_zoom).then(|| self.camera_zoom.clone()), ..Default::default() };
        if protocol::DiffAlgebra::<Nest2dConfig>::is_empty(&diff) {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The mutation changes nothing. / Die Mutation ändert nichts.");
        }
        protocol::MutationOutcome::new(diff)
    }
    fn inverse(&self, base: &Nest2dConfig) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(vec![Op::from(ChangeCamera { camera_x: base.camera_x.clone(), camera_y: base.camera_y.clone(), camera_zoom: base.camera_zoom.clone() })])
    }
}
