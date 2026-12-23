//! 💄️ Set the drop shadow and outline of a pixel or group layer; its pixels stay as they are.
use semio_framework_pixels_layer_style::LayerStyle;
use semio_s_artifact_raster_raster_diff::{diff_patch_layer, RasterDiff};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{find_layer, layer_style, RasterLayerNode, RasterLayerPatch, RasterLayerStyleChange};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeLayerStyle {
    pub layer_id: String,
    pub style: Option<LayerStyle>,
}

/// 🛡️ Refuses a missing target, an adjustment layer (it has no silhouette), an invalid style and a style that paints nothing.
pub fn validate(payload: &ChangeLayerStyle, base: &RasterSnapshot) -> Result<(), protocol::OutcomeCode> {
    let layer = find_layer(&base.layers, &payload.layer_id).ok_or(protocol::OutcomeCode::TargetMissing)?;
    if matches!(layer, RasterLayerNode::Adjustment { .. }) {
        return Err(protocol::OutcomeCode::TargetMismatch);
    }
    if let Some(style) = &payload.style {
        if style.is_empty() || style.validate().is_err() {
            return Err(protocol::OutcomeCode::Invariant);
        }
    }
    Ok(())
}

impl<Op> protocol::MutationKind<RasterSnapshot, Op> for ChangeLayerStyle
where
    Op: protocol::Mutation<RasterSnapshot, Diff = RasterDiff> + From<crate::change_layer_style::ChangeLayerStyle>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "layer-style", kind: "change-layer-style", record: "ChangedLayerStyle" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match self.style {
            Some(_) => semio_ui_locale::LocalizedLabel::native("Change layer style", "Ebenenstil ändern"),
            None => semio_ui_locale::LocalizedLabel::native("Remove layer style", "Ebenenstil entfernen"),
        }
    }
    fn target(&self) -> Vec<String> {
        vec![self.layer_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for ChangeLayerStyle
where
    Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = RasterDiff> + From<crate::change_layer_style::ChangeLayerStyle>,
{
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
        if let Err(code) = validate(self, base) {
            return protocol::MutationOutcome::refuse(code, "The layer style cannot be applied to this layer.", [self.layer_id.clone()]);
        }
        let patch = RasterLayerPatch { layer_style: Some(RasterLayerStyleChange { style: self.style.clone() }), ..Default::default() };
        protocol::MutationOutcome::new(diff_patch_layer(&self.layer_id, patch))
    }

    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        if validate(self, base).is_err() {
            return Ok(Vec::new());
        }
        let Some(layer) = find_layer(&base.layers, &self.layer_id) else { return Ok(Vec::new()) };
        Ok(vec![Op::from(Self { layer_id: self.layer_id.clone(), style: layer_style(layer).cloned() })])
    }
}
