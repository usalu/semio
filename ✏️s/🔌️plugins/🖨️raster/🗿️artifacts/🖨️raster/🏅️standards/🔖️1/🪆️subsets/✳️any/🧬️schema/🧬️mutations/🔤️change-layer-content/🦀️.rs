//! 🔤️ Set what a pixel layer is made of (one text block, one shape, or nothing) together with the pixels rendered from it.
use semio_s_artifact_raster_raster_content::RasterLayerContent;
use semio_s_artifact_raster_raster_diff::{diff_patch_layer, RasterDiff};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{find_layer, RasterLayerContentChange, RasterLayerNode, RasterLayerPatch, RasterPixelContent, RasterTransform};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeLayerContent {
    pub layer_id: String,
    pub expected_image_key: Option<String>,
    pub content: Option<RasterLayerContent>,
    pub pixels: RasterPixelContent,
    pub transform: Option<RasterTransform>,
}

impl ChangeLayerContent {
    /// 🧱️ The step that turns the text or shape layer `layer_id` of `base` into plain pixels before its image is rewritten; `None` for every other layer.
    pub fn cleared(base: &RasterSnapshot, layer_id: &str) -> Option<Self> {
        let Some(RasterLayerNode::Pixel { content: Some(_), image_key, width, height, .. }) = find_layer(&base.layers, layer_id) else { return None };
        Some(Self { layer_id: layer_id.to_string(), expected_image_key: image_key.clone(), content: None, pixels: RasterPixelContent { image_key: image_key.clone(), width: *width, height: *height }, transform: None })
    }
}

/// 🛡️ Refuses a missing or non-pixel target, a stale image revision, invalid content, content without pixels and unusable pixels or placement.
pub fn validate(payload: &ChangeLayerContent, base: &RasterSnapshot) -> Result<(), protocol::OutcomeCode> {
    let layer = find_layer(&base.layers, &payload.layer_id).ok_or(protocol::OutcomeCode::TargetMissing)?;
    let RasterLayerNode::Pixel { image_key, .. } = layer else { return Err(protocol::OutcomeCode::TargetMissing) };
    if image_key != &payload.expected_image_key {
        return Err(protocol::OutcomeCode::TargetMismatch);
    }
    if let Some(content) = &payload.content {
        content.validate().map_err(|_| protocol::OutcomeCode::Invariant)?;
        if payload.pixels.image_key.is_none() {
            return Err(protocol::OutcomeCode::Invariant);
        }
    }
    if payload.pixels.image_key.as_ref().is_some_and(|key| !base.assets.contains_key(key)) {
        return Err(protocol::OutcomeCode::TargetMissing);
    }
    if [payload.pixels.width, payload.pixels.height].into_iter().flatten().any(|side| side == 0 || side > 16384) {
        return Err(protocol::OutcomeCode::Invariant);
    }
    if let Some(transform) = &payload.transform {
        semio_framework_pixels::compositing::inverse(transform.as_affine()).map_err(|_| protocol::OutcomeCode::Invariant)?;
    }
    Ok(())
}

impl<Op> protocol::MutationKind<RasterSnapshot, Op> for ChangeLayerContent
where
    Op: protocol::Mutation<RasterSnapshot, Diff = RasterDiff> + From<crate::change_layer_content::ChangeLayerContent>,
{
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "layer-content", kind: "change-layer-content", record: "ChangedLayerContent" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match self.content {
            Some(_) => semio_ui_locale::LocalizedLabel::native("Edit text or shape", "Text oder Form bearbeiten"),
            None => semio_ui_locale::LocalizedLabel::native("Turn into pixels", "In Pixel umwandeln"),
        }
    }
    fn target(&self) -> Vec<String> {
        vec![self.layer_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for ChangeLayerContent
where
    Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = RasterDiff> + From<crate::change_layer_content::ChangeLayerContent>,
{
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
        if let Err(code) = validate(self, base) {
            return protocol::MutationOutcome::refuse(code, "Text or shape content cannot be applied to this layer revision.", [self.layer_id.clone()]);
        }
        let patch = RasterLayerPatch { layer_content: Some(RasterLayerContentChange { content: self.content.clone() }), pixel_content: Some(self.pixels.clone()), transform: self.transform.clone(), ..Default::default() };
        protocol::MutationOutcome::new(diff_patch_layer(&self.layer_id, patch))
    }

    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        let Some(RasterLayerNode::Pixel { content, image_key, width, height, transform, .. }) = find_layer(&base.layers, &self.layer_id) else { return Ok(Vec::new()) };
        Ok(vec![Op::from(Self {
            layer_id: self.layer_id.clone(),
            expected_image_key: self.pixels.image_key.clone(),
            content: content.clone(),
            pixels: RasterPixelContent { image_key: image_key.clone(), width: *width, height: *height },
            transform: self.transform.as_ref().map(|_| transform.clone()),
        })])
    }
}
