//! 🧬️ Energy model 3d window-config schema — the orbit pose one concrete `energy.model.3d` window
//! retains. Source of record: `🔣️.json`.

use super::EnergyModelViewState;

/// 🎥️ The persisted orbit pose, in the same z-up model metres the scene itself uses. Flat `[f64; 3]`
/// fields rather than a nested record so the whole config is one `lines` DSL document, and the
/// SAME three keys the react `World3dHost` sends under `camera` (`position`/`target`/`zoom`), so the
/// wire pose needs no renaming on the way in or out.
#[derive(Clone, Copy, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase")]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
pub struct EnergyModelCameraPose {
    pub position: [f64; 3],
    pub target: [f64; 3],
    pub zoom: f64,
}

impl Default for EnergyModelCameraPose {
    /// 🎞️ The framework's own default world camera, three-quarter from the south-west and above. A
    /// fresh window never actually shows it: `render` only publishes a STORED pose, and an unstored
    /// window gets the model-derived camera plus `fit_json`'s one-shot framing instead.
    fn default() -> Self {
        Self { position: [4.0, -4.0, 3.0], target: [0.0, 0.0, 0.0], zoom: 1.0 }
    }
}

impl EnergyModelCameraPose {
    /// ✅️ A pose is admissible when every coordinate is finite and the zoom is positive — the same
    /// question `Viewport3dOrbit::validate` asks, restated here because this record is the one that
    /// gets persisted.
    pub fn is_valid(&self) -> bool {
        self.position.iter().chain(self.target.iter()).all(|value| value.is_finite()) && self.zoom.is_finite() && self.zoom > 0.0
    }

    /// 🎬️ The exact `World3dScene::camera_json` string this pose stands for. `up` is always world Z:
    /// energy geometry is z-up by convention (`crate::scene`'s module docstring).
    pub fn scene_camera_json(&self) -> String {
        semio_plugin::world3d_camera_json(self.position, self.target, 45.0)
    }
}

/// 🎚️ Persisted local state for ONE concrete `energy.model.3d` window: its camera and its hidden zones.
/// Per WINDOW, not per app — two open 3d windows orbit independently, which is exactly why this is a
/// `WindowConfigOwner` state and not a field on `EnergyModelConfig`.
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive, Clone, Debug, Default, PartialEq, semio_os_kernel::DslArtifact, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", default)]
#[cfg_attr(test, serde(rename_all = "camelCase", default))]
#[dsl(layout = "lines")]
#[artifact(id = "energy.model3dwindowconfig")]
pub struct EnergyModelWindowConfig {
    #[dsl(block)]
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(skip_serializing_if = "Option::is_none"))]
    pub camera: Option<EnergyModelCameraPose>,
    #[value(skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(test, serde(skip_serializing_if = "Vec::is_empty"))]
    pub hidden_zones: Vec<u32>,
    #[dsl(block)]
    #[value(skip_serializing_if = "EnergyModelViewState::is_default")]
    #[cfg_attr(test, serde(skip_serializing_if = "EnergyModelViewState::is_default"))]
    pub view: EnergyModelViewState,
}

/// 🔺️ Sparse field delta over [`EnergyModelWindowConfig`]: every present slot is the new value of exactly that field.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct EnergyModelWindowConfigDiff {
    #[value(default, skip_serializing_if = "Option::is_none", deserialize_with = "deserialize_double_option")]
    pub camera: Option<Option<EnergyModelCameraPose>>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub hidden_zones: Option<Vec<u32>>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub view: Option<EnergyModelViewState>,
}

/// 🕳️ Tri-state decode of an `Option<Option<T>>` diff slot: a missing key leaves the slot unchanged, a present `null` clears it.
fn deserialize_double_option<T: semio_framework_value::FromValue>(value: semio_framework_value::DslValue) -> Result<Option<Option<T>>, semio_framework_value::ValueError> {
    <Option<T> as semio_framework_value::FromValue>::from_value(value).map(Some)
}

impl protocol::MutationDiff<EnergyModelWindowConfig> for EnergyModelWindowConfigDiff {


}

impl protocol::ColdMutationDiff<EnergyModelWindowConfig> for EnergyModelWindowConfigDiff {
    fn absorb(&mut self, other: Self) {
        if other.camera.is_some() {
            self.camera = other.camera;
        }
        if other.hidden_zones.is_some() {
            self.hidden_zones = other.hidden_zones;
        }
        if other.view.is_some() {
            self.view = other.view;
        }
    }

    fn apply(&self, base: &mut EnergyModelWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        if let Some(value) = self.camera { base.camera = value; }
        if let Some(value) = &self.hidden_zones { base.hidden_zones.clone_from(value); }
        if let Some(value) = self.view { base.view = value; }
        Ok(())
    }
}

impl protocol::DiffAlgebra<EnergyModelWindowConfig> for EnergyModelWindowConfigDiff {

    fn is_empty(&self) -> bool {
        self.camera.is_none() && self.hidden_zones.is_none() && self.view.is_none()
    }
}

impl protocol::ColdDiffAlgebra<EnergyModelWindowConfig> for EnergyModelWindowConfigDiff {
    fn inverse(&self, base: &EnergyModelWindowConfig) -> Self {
        Self { camera: self.camera.map(|_| base.camera), hidden_zones: self.hidden_zones.as_ref().map(|_| base.hidden_zones.clone()), view: self.view.map(|_| base.view) }
    }
}

impl semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValue for EnergyModelCameraPose {
    fn default_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Self>(), depth: 1, ..Default::default() }
    }
    fn default_work_demand()->Result<u64,::semio_framework_value::ValueError>{Ok(1)}
fn admit_default<'reply>(output:&mut Option<Self>,effect:&mut ::semio_framework_value::RetainedAllocationEffect<'_>,reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>)->Result<::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,::semio_framework_value::ValueError>{::semio_framework_value_native_owned::native_decoding::owned::native_admit_default(output,<Self as ::semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValue>::default_demand(),||Self::default(),effect,reply)}
fn recover_default<'reply>(_:&mut Option<Self>,_:&mut ::semio_framework_value::RetainedAllocationEffect<'_>,reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>)->Result<::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply,::semio_framework_value::RetainedCloneStep,::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,::semio_framework_value::ValueError>{Ok(reply.pending())}
}

impl semio_framework_value_native_owned::native_decoding::owned::NativeDefault for EnergyModelCameraPose {
    type Cursor = semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValueCursor<Self>;
    fn default_cursor() -> Self::Cursor { semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValueCursor::new() }
}
