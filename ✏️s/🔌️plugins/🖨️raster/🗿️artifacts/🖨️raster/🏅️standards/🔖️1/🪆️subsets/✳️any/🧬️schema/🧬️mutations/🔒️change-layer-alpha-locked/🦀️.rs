//! 🔒️ Undoable changes of a pixel layer's transparency lock: while it holds, edits recolour the layer's pixels but never
//! change their transparency.
use semio_s_artifact_raster_raster_diff::{diff_patch_layer, RasterDiff};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{find_layer, RasterLayerNode, RasterLayerPatch};
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeLayerAlphaLocked {
    pub layer_id: String,
    pub alpha_locked: bool,
}
impl<Op> protocol::MutationKind<RasterSnapshot, Op> for ChangeLayerAlphaLocked where Op: protocol::Mutation<RasterSnapshot, Diff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::change_layer_alpha_locked::ChangeLayerAlphaLocked> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "layer-alpha-locked", kind: "change-layer-alpha-locked", record: "ChangedLayerAlphaLocked" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        match self.alpha_locked {
            true => semio_ui_locale::LocalizedLabel::native("Lock transparent pixels", "Transparente Pixel sperren"),
            false => semio_ui_locale::LocalizedLabel::native("Unlock transparent pixels", "Transparente Pixel entsperren"),
        }
    }
    fn target(&self) -> Vec<String> {
        vec![self.layer_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for ChangeLayerAlphaLocked where Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::change_layer_alpha_locked::ChangeLayerAlphaLocked> {
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
        let Some(layer) = find_layer(&base.layers, &self.layer_id) else {
            return protocol::MutationOutcome::refuse(protocol::OutcomeCode::TargetMissing, "The layer does not exist.", [self.layer_id.clone()]);
        };
        let RasterLayerNode::Pixel { alpha_locked, .. } = layer else {
            return protocol::MutationOutcome::refuse(protocol::OutcomeCode::Invariant, "Only a pixel layer has transparent pixels to lock.", [self.layer_id.clone()]);
        };
        if *alpha_locked == self.alpha_locked {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The layer already has this transparency lock.");
        }
        protocol::MutationOutcome::new(diff_patch_layer(&self.layer_id, RasterLayerPatch { alpha_locked: Some(self.alpha_locked), ..Default::default() }))
    }
    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(match find_layer(&base.layers, &self.layer_id) {
            Some(RasterLayerNode::Pixel { alpha_locked, .. }) if *alpha_locked != self.alpha_locked => vec![Op::from(Self { layer_id: self.layer_id.clone(), alpha_locked: *alpha_locked })],
            _ => Vec::new(),
        })
    }
}
