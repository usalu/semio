//! 🧭️ Shows the plan or the 3d view in ONE addressed `energy.model.3d` window. The transition reads the window's own
//! state, so a command can address a window without having read it.

use super::{EnergyModelCameraPose, EnergyModelViewState, EnergyModelWindowConfig, EnergyModelWindowConfigDiff, EnergyModelWindowConfigMutation, RestoreView};

const NUDGE_M: f64 = 1e-5;
const NUDGE_CYCLE: u32 = 1000;

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    semio_framework_value::ToValue,
    semio_framework_value::FromValue,
    semio_framework_dsl_record_derive::DslRecord,
    dsl::MutationLeaf,
    semio_framework_value::RetireOwned,
    semio_framework_value::CanonicalJsonTree,
    semio_framework_value::RetainedClone,
    semio_framework_value::NativeReceive,
)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[dsl(keyword = "show-view")]
#[mutation_leaf(contract = ::protocol)]
pub struct ShowView {
    pub plan: bool,
    #[dsl(block)]
    pub preset: EnergyModelCameraPose,
}

/// 🫸️ The same view with its eye a few hundredths of a millimetre further back. The react host takes a published
/// camera only when the pose differs from the last one it sent itself.
fn nudged(pose: EnergyModelCameraPose, revision: u32) -> EnergyModelCameraPose {
    let back: [f64; 3] = std::array::from_fn(|axis| pose.position[axis] - pose.target[axis]);
    let length = back.iter().map(|value| value * value).sum::<f64>().sqrt();
    let direction = if length > 0.0 { back.map(|value| value / length) } else { [0.0, 0.0, 1.0] };
    let step = f64::from(revision % NUDGE_CYCLE + 1) * NUDGE_M;
    EnergyModelCameraPose { position: std::array::from_fn(|axis| pose.position[axis] + direction[axis] * step), ..pose }
}

impl ShowView {
    /// 🔀️ The camera and view state `base` turns into. The plan remembers the 3d pose the user left, the 3d view returns
    /// to it, and a window the user never moved gets the preset for the host to frame.
    pub fn applied(&self, base: &EnergyModelWindowConfig) -> (EnergyModelCameraPose, EnergyModelViewState) {
        let left = base.camera.filter(|camera| !(base.view.framed && base.view.published == Some(*camera)));
        let three = if base.view.plan { base.view.saved } else { left };
        let revision = base.view.revision.wrapping_add(1);
        let camera = nudged(if self.plan { self.preset } else { three.unwrap_or(self.preset) }, revision);
        let view = EnergyModelViewState { plan: self.plan, framed: !self.plan && three.is_none(), revision, published: Some(camera), saved: three.filter(|_| self.plan) };
        (camera, view)
    }
}

impl protocol::MutationKind<EnergyModelWindowConfig, EnergyModelWindowConfigMutation> for ShowView {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "switch", entity: "view", kind: "show-view", record: "ShowView" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Show view", "Ansicht zeigen")
    }
    fn target(&self) -> Vec<String> {
        vec!["camera".into(), "view".into()]
    }
}

impl protocol::ColdMutationKind<EnergyModelWindowConfig, EnergyModelWindowConfigMutation> for ShowView {
    fn diff(&self, base: &EnergyModelWindowConfig) -> protocol::MutationOutcome<EnergyModelWindowConfigDiff> {
        let (camera, view) = self.applied(base);
        protocol::MutationOutcome::new(EnergyModelWindowConfigDiff { camera: Some(Some(camera)), view: Some(view), ..Default::default() })
    }
    fn inverse(&self, base: &EnergyModelWindowConfig) -> Result<Vec<EnergyModelWindowConfigMutation>, semio_framework_value::ValueError> {
        Ok(vec![EnergyModelWindowConfigMutation::RestoreView(RestoreView { camera: base.camera, view: base.view })])
    }
}

#[cfg(test)]
#[path = "🧪️tests/⚖️law/🦀️.rs"]
mod law_tests;
