//! ✂️ Undoable changes of a layer's clipping mask flag.
use semio_s_artifact_raster_raster_diff::{diff_patch_layer, RasterDiff};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{find_layer, layer_clipping, RasterLayerPatch};
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeLayerClipping {
    pub layer_id: String,
    pub clipping: bool,
}
impl<Op> protocol::MutationKind<RasterSnapshot, Op> for ChangeLayerClipping where Op: protocol::Mutation<RasterSnapshot, Diff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::change_layer_clipping::ChangeLayerClipping> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "layer-clipping", kind: "change-layer-clipping", record: "ChangedLayerClipping" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change clipping mask", "Schnittmaske ändern")
    }
    fn target(&self) -> Vec<String> {
        vec![self.layer_id.clone()]
    }
}

impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for ChangeLayerClipping where Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::change_layer_clipping::ChangeLayerClipping> {
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
        let Some(layer) = find_layer(&base.layers, &self.layer_id) else {
            return protocol::MutationOutcome::refuse(protocol::OutcomeCode::TargetMissing, "The layer does not exist.", [self.layer_id.clone()]);
        };
        if layer_clipping(layer) == self.clipping {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The layer already has this clipping setting.");
        }
        protocol::MutationOutcome::new(diff_patch_layer(&self.layer_id, RasterLayerPatch { clipping: Some(self.clipping), ..Default::default() }))
    }
    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(find_layer(&base.layers, &self.layer_id).filter(|layer| layer_clipping(layer) != self.clipping).map(|layer| vec![Op::from(Self { layer_id: self.layer_id.clone(), clipping: layer_clipping(layer) })]).unwrap_or_default())
    }
}
