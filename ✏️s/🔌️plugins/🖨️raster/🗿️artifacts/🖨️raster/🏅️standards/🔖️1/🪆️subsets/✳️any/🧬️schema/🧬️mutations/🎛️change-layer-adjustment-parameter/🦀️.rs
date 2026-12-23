//! 🎛️ Conflict-checked, undoable editing of one non-destructive adjustment parameter; the whole effect must stay valid.
use semio_s_artifact_raster_raster_model::{adjustment_parameter_names, validate_adjustment, RasterAdjustmentParameter, RasterAdjustmentValue, RasterLayerNode, RasterLayerPatch, RASTER_ADJUSTMENT_KINDS};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_diff::{diff_patch_layer, RasterDiff};
use semio_s_artifact_raster_raster_model::find_layer;
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeLayerAdjustmentParameter {
    pub layer_id: String,
    pub parameter: String,
    pub expected: Option<RasterAdjustmentValue>,
    pub value: Option<RasterAdjustmentValue>,
}
pub fn validate(payload: &ChangeLayerAdjustmentParameter, base: &RasterSnapshot) -> Result<(), protocol::OutcomeCode> {
    let layer=find_layer(&base.layers,&payload.layer_id).ok_or(protocol::OutcomeCode::TargetMissing)?;validate_target(payload,layer)
}
pub fn validate_target(payload:&ChangeLayerAdjustmentParameter,layer:&RasterLayerNode)->Result<(),protocol::OutcomeCode>{
    let RasterLayerNode::Adjustment { adjustment_kind, params, .. } = layer else { return Err(protocol::OutcomeCode::TargetMissing); };
    let parameter = payload.parameter.as_str();
    if !RASTER_ADJUSTMENT_KINDS.iter().any(|kind| adjustment_parameter_names(kind).contains(&parameter)) { return Err(protocol::OutcomeCode::Invariant); }
    if !adjustment_parameter_names(adjustment_kind).contains(&parameter) { return Err(protocol::OutcomeCode::TargetMismatch); }
    let previous = params.get(parameter);
    if previous != payload.expected.as_ref().map(RasterAdjustmentValue::value) { return Err(protocol::OutcomeCode::TargetMismatch); }
    if previous.is_none() && payload.value.is_some() && params.len() >= semio_s_artifact_raster_raster_model::RASTER_OWNED_MAP_CAPACITY { return Err(protocol::OutcomeCode::TargetMismatch); }
    validate_adjustment(adjustment_kind, &|name| if name == parameter { payload.value.as_ref().map(RasterAdjustmentValue::value) } else { params.get(name) }).map_err(|_| protocol::OutcomeCode::Invariant)
}

impl<Op> protocol::MutationKind<RasterSnapshot, Op> for ChangeLayerAdjustmentParameter where Op: protocol::Mutation<RasterSnapshot, Diff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::change_layer_adjustment_parameter::ChangeLayerAdjustmentParameter> {

    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb:"change",entity:"layer-adjustment-parameter",kind:"change-layer-adjustment-parameter",record:"ChangedLayerAdjustmentParameter" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {semio_ui_locale::LocalizedLabel::native("Change adjustment parameter","Korrekturparameter ändern")}
    fn target(&self) -> Vec<String> {vec![self.layer_id.clone()]}
}

impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for ChangeLayerAdjustmentParameter where Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::change_layer_adjustment_parameter::ChangeLayerAdjustmentParameter> {
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
        if let Err(code)=validate(self,base) { return protocol::MutationOutcome::refuse(code,"Adjustment parameter cannot be applied to this layer revision.",[self.layer_id.clone()]); }
        protocol::MutationOutcome::new(diff_patch_layer(&self.layer_id,RasterLayerPatch { adjustment_parameters:Some(vec![RasterAdjustmentParameter {parameter:self.parameter.clone(),value:self.value.clone()}]),..Default::default() }))
    }
    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
        if validate(self,base).is_err() { return Vec::new(); }
        vec![Op::from(Self {layer_id:self.layer_id.clone(),parameter:self.parameter.clone(),expected:self.value.clone(),value:self.expected.clone()})]
    
    })())
}
}
