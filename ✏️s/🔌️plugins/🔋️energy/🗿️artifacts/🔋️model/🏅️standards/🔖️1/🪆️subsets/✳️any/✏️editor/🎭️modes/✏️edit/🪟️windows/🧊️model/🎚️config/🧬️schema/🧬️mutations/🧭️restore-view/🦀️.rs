//! ⏪️ Restates the camera and view state of ONE `energy.model.3d` window: the inverse of `show-view`.

use super::{EnergyModelCameraPose, EnergyModelWindowConfig, EnergyModelWindowConfigDiff, EnergyModelWindowConfigMutation};

/// 🪟️ What a window remembers about its view besides the camera.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    semio_framework_dsl_record_derive::DslRecord,
    semio_framework_dsl_record_derive::DslReceiving,
    semio_framework_value::NativeReceive,
    semio_framework_value::ToValue,
    semio_framework_value::FromValue,
    semio_framework_value::RetireOwned,
    semio_framework_value::CanonicalJsonTree,
    semio_framework_value::RetainedClone,
)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", default)]
#[cfg_attr(test, serde(rename_all = "camelCase", default))]
pub struct EnergyModelViewState {
    pub plan: bool,
    pub framed: bool,
    pub revision: u32,
    #[dsl(block)]
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(skip_serializing_if = "Option::is_none"))]
    pub published: Option<EnergyModelCameraPose>,
    #[dsl(block)]
    #[value(skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(skip_serializing_if = "Option::is_none"))]
    pub saved: Option<EnergyModelCameraPose>,
}

impl EnergyModelViewState {
    /// 🕳️ Whether no view command ever ran in the window.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValue for EnergyModelViewState {
    fn default_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: 2 * std::mem::size_of::<Self>(), depth: 1, ..Default::default() }
    }
    fn default_work_demand() -> Result<u64, ::semio_framework_value::ValueError> {
        Ok(1)
    }
    fn admit_default<'reply>(
        output: &mut Option<Self>,
        effect: &mut ::semio_framework_value::RetainedAllocationEffect<'_>,
        reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply, ::semio_framework_value::RetainedCloneStep, ::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,
    ) -> Result<
        ::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply, ::semio_framework_value::RetainedCloneStep, ::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,
        ::semio_framework_value::ValueError,
    > {
        ::semio_framework_value_native_owned::native_decoding::owned::native_admit_default(output, <Self as ::semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValue>::default_demand(), || Self::default(), effect, reply)
    }
    fn recover_default<'reply>(
        _: &mut Option<Self>,
        _: &mut ::semio_framework_value::RetainedAllocationEffect<'_>,
        reply: ::semio_framework_value_native_owned::native_decoding::OriginalEffectReply<'reply, ::semio_framework_value::RetainedCloneStep, ::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,
    ) -> Result<
        ::semio_framework_value_native_owned::native_decoding::OriginalEffectReplyComplete<'reply, ::semio_framework_value::RetainedCloneStep, ::semio_framework_value_native_owned::native_decoding::OriginalReceivingPrimary>,
        ::semio_framework_value::ValueError,
    > {
        Ok(reply.pending())
    }
}

impl semio_framework_value_native_owned::native_decoding::owned::NativeDefault for EnergyModelViewState {
    type Cursor = semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValueCursor<Self>;
    fn default_cursor() -> Self::Cursor {
        semio_framework_value_native_owned::native_decoding::owned::NativeDefaultValueCursor::new()
    }
}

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
#[dsl(keyword = "restore-view")]
#[mutation_leaf(contract = ::protocol)]
pub struct RestoreView {
    #[dsl(block)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(default, skip_serializing_if = "Option::is_none"))]
    pub camera: Option<EnergyModelCameraPose>,
    #[dsl(block)]
    pub view: EnergyModelViewState,
}

impl protocol::MutationKind<EnergyModelWindowConfig, EnergyModelWindowConfigMutation> for RestoreView {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "restore", entity: "view", kind: "restore-view", record: "RestoreView" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Restore view", "Ansicht wiederherstellen")
    }
    fn target(&self) -> Vec<String> {
        vec!["camera".into(), "view".into()]
    }
}

impl protocol::ColdMutationKind<EnergyModelWindowConfig, EnergyModelWindowConfigMutation> for RestoreView {
    fn diff(&self, base: &EnergyModelWindowConfig) -> protocol::MutationOutcome<EnergyModelWindowConfigDiff> {
        if base.camera == self.camera && base.view == self.view {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The 3d window already shows this view.");
        }
        protocol::MutationOutcome::new(EnergyModelWindowConfigDiff { camera: Some(self.camera), view: Some(self.view), ..Default::default() })
    }
    fn inverse(&self, base: &EnergyModelWindowConfig) -> Result<Vec<EnergyModelWindowConfigMutation>, semio_framework_value::ValueError> {
        Ok((base.camera != self.camera || base.view != self.view).then(|| EnergyModelWindowConfigMutation::RestoreView(Self { camera: base.camera, view: base.view })).into_iter().collect())
    }
}

#[cfg(test)]
#[path = "🧪️tests/⚖️law/🦀️.rs"]
mod law_tests;
