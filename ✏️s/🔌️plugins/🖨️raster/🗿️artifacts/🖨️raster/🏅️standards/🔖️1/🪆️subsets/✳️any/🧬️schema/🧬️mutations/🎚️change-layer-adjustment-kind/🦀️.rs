//! 🎚️ `change-layer-adjustment-kind` — changes the kind of an id-addressed `Adjustment` layer and resets the parameters of
//! both kinds to the new kind's defaults. `params` overrides single defaults (`null` leaves a parameter absent), which is how
//! undo restores the old kind with its values.

pub mod mutation {
    use semio_s_artifact_raster_raster_diff::RasterDiff;

    use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;

    //#region 🔖️ChangeLayerAdjustmentKind
    #[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[mutation_leaf(contract = ::protocol)]
    #[value(rename_all = "camelCase")]
    pub struct ChangeLayerAdjustmentKind {
        pub layer_id: String,
        pub new_adjustment_kind: String,
        #[value(default, skip_serializing_if = "Option::is_none")]
        pub params: Option<semio_s_artifact_raster_raster_model::RasterAdjustmentValue>,
    }

    impl<Op> protocol::MutationKind<RasterSnapshot, Op> for ChangeLayerAdjustmentKind
where
    Op: protocol::Mutation<RasterSnapshot, Diff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::change_layer_adjustment_kind::mutation::ChangeLayerAdjustmentKind> {
const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "layer", kind: "change-layer-adjustment-kind", record: "ChangedLayerAdjustmentKind" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
            semio_ui_locale::LocalizedLabel::native(&format!("Set layer {} adjustment kind to {}", self.layer_id, self.new_adjustment_kind), &format!("Korrekturart von Ebene {} auf {} setzen", self.layer_id, self.new_adjustment_kind))
        }
    fn target(&self) -> Vec<String> {
            vec![self.layer_id.clone()]
        }
}
impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for ChangeLayerAdjustmentKind
where
    Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::change_layer_adjustment_kind::mutation::ChangeLayerAdjustmentKind> {
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
            crate::change_layer_adjustment_kind::diff::diff(self, base)
        }
    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    crate::change_layer_adjustment_kind::inverse::inverse(self, base)
}
}
    //#endregion 🔖️ChangeLayerAdjustmentKind
}

pub use mutation::ChangeLayerAdjustmentKind;

//#region 🪢️TaxonomyMounts
#[path = "🔺️diff/🦀️.rs"]
pub mod diff;
#[path = "↩️inverse/🦀️.rs"]
pub mod inverse;
//#endregion 🪢️TaxonomyMounts
