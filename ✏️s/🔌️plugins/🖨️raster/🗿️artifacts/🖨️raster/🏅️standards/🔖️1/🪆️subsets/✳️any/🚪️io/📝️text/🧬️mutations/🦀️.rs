//! 🔧️ Tagged mutation records shared by Raster’s textual and binary codecs.

#[path="image.rs"]
mod image;
pub use image::{RasterMutationImageDsl, RasterMutationOctets};
use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke;
use semio_s_artifact_raster_raster_mutations_pixels::{change_layer_mask, change_layer_pixels, remove_layer_asset, transform_image};
use semio_s_artifact_raster_raster_mutations_layers::{create_layer, delete_layer, move_layer, rename_layer, reorder_layers, resize_layer, ungroup_layer};
use semio_s_artifact_raster_raster_mutations_layer_props::{change_layer_transform, change_layer_locked, change_layer_adjustment_parameter, change_layer_adjustment_kind, change_layer_blend_mode, change_layer_opacity, change_layer_visible};
pub use crate::{inverse_raster_mutation, RasterEnvelope, RasterMutation, RasterStore};
use semio_s_artifact_raster_raster_model::{RasterLayerNode, RasterSelectionSpan};
use protocol::OpText;

//#region 📖️SemioGrammar
/// 📖️ Normative handcrafted text grammar for this facet (`dialect grammar`).
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar


//#region 🔖️OpText
/// ✂️ Local DSL-only mirror of `RasterMutation` — every real variant flattened into its own
/// keyworded record, converted at the `store::OpText` boundary only.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslOwnedReceiving, semio_framework_value::RetireOwned)]
pub enum RasterMutationDsl {
    CreateLayer {
        #[dsl(key = "parent")]
        parent_id: Option<String>,
        index: usize,
        #[dsl(statements)]
        layer: Box<RasterLayerNode>,
    },
    DeleteLayer {
        #[dsl(key = "id")]
        layer_id: String,
    },
    UngroupLayer {
        #[dsl(key = "id")]
        layer_id: String,
    },
    ReorderLayers {
        #[dsl(key = "id")]
        layer_id: String,
        #[dsl(key = "parent")]
        parent_id: Option<String>,
        index: usize,
    },
    RenameLayer {
        #[dsl(key = "id")]
        layer_id: String,
        new_name: String,
    },
    ChangeLayerLocked {
        #[dsl(key = "id")]
        layer_id:String,
        expected:bool,
        locked:bool,
    },
    ChangeLayerVisible {
        #[dsl(key = "id")]
        layer_id: String,
        new_visible: bool,
    },
    ChangeLayerClipping {
        #[dsl(key = "id")]
        layer_id: String,
        clipping: bool,
    },
    ChangeLayerAlphaLocked {
        #[dsl(key = "id")]
        layer_id: String,
        alpha_locked: bool,
    },
    ChangeLayerContent {
        #[dsl(key = "id")]
        layer_id: String,
        expected_image_key: Option<String>,
        #[dsl(statements, block)]
        content: Option<semio_s_artifact_raster_raster_model::RasterLayerContent>,
        #[dsl(block)]
        pixels: semio_s_artifact_raster_raster_model::RasterPixelContent,
        #[dsl(block)]
        transform: Option<semio_s_artifact_raster_raster_model::RasterTransform>,
    },
    ChangeLayerStyle {
        #[dsl(key = "id")]
        layer_id: String,
        #[dsl(block)]
        style: Option<semio_s_artifact_raster_raster_model::LayerStyle>,
    },
    ChangeCanvas {
        #[dsl(block)]
        expected: semio_s_artifact_raster_raster_model::RasterCanvas,
        #[dsl(block)]
        canvas: semio_s_artifact_raster_raster_model::RasterCanvas,
    },
    ChangeGuides {
        #[dsl(table)]
        expected: Vec<semio_s_artifact_raster_raster_model::RasterGuide>,
        #[dsl(table)]
        guides: Vec<semio_s_artifact_raster_raster_model::RasterGuide>,
    },
    ChangeLayerOpacity {
        #[dsl(key = "id")]
        layer_id: String,
        new_opacity: f32,
    },
    ChangeLayerBlendMode {
        #[dsl(key = "id")]
        layer_id: String,
        new_blend_mode: semio_s_artifact_raster_raster_model::RasterBlendMode,
    },
    MoveLayer {
        #[dsl(key = "id")]
        layer_id: String,
        new_x: f64,
        new_y: f64,
    },
    ResizeLayer {
        #[dsl(key = "id")]
        layer_id: String,
        new_width: u32,
        new_height: u32,
    },
    ChangeLayerAdjustmentKind {
        #[dsl(key = "id")]
        layer_id: String,
        new_adjustment_kind: String,
        #[dsl(key = "params")]
        params: Option<semio_s_artifact_raster_raster_model::RasterAdjustmentValue>,
    },
    AddLayerAsset {
        #[dsl(key = "id")]
        asset_id: String,
        #[dsl(block)]
        asset: RasterMutationImageDsl,
    },
    ChangeLayerAdjustmentParameter {
        #[dsl(key = "id")]
        layer_id:String,
        parameter:String,
        #[dsl(key = "expected")]
        expected:Option<semio_s_artifact_raster_raster_model::RasterAdjustmentValue>,
        #[dsl(key = "value")]
        value:Option<semio_s_artifact_raster_raster_model::RasterAdjustmentValue>,
    },
    ChangeLayerTransform {
        #[dsl(key="id")]
        layer_id:String,
        #[dsl(block)]
        expected:semio_s_artifact_raster_raster_model::RasterTransform,
        #[dsl(block)]
        transform:semio_s_artifact_raster_raster_model::RasterTransform,
    },
    ChangeLayerMask {
        #[dsl(key = "id")]
        layer_id: String,
        #[dsl(block)]
        expected: Option<semio_s_artifact_raster_raster_model::RasterLayerMask>,
        #[dsl(block)]
        mask: Option<semio_s_artifact_raster_raster_model::RasterLayerMask>,
    },
    ChangeLayerPixels {
        #[dsl(key = "id")]
        layer_id: String,
        expected_image_key: Option<String>,
        #[dsl(block)]
        content: semio_s_artifact_raster_raster_model::RasterPixelContent,
        #[dsl(block)]
        transform: Option<semio_s_artifact_raster_raster_model::RasterTransform>,
    },
    RemoveLayerAsset {
        #[dsl(key = "id")]
        asset_id: String,
    },
    PaintStroke {
        #[dsl(key = "id")]
        layer_id: String,
        target: String,
        tool: String,
        size: f64,
        hardness: f64,
        opacity: f64,
        color: Vec<f64>,
        dx: Vec<i64>,
        dy: Vec<i64>,
        #[dsl(key = "selection")]
        selection: Option<Vec<RasterSelectionSpan>>,
        #[dsl(key = "original")]
        original: Option<String>,
        #[dsl(key = "opens")]
        opens: Option<bool>,
        #[dsl(key = "pressures")]
        pressures: Option<Vec<i64>>,
        #[dsl(key = "pressure-size")]
        pressure_size: Option<bool>,
        #[dsl(key = "pressure-opacity")]
        pressure_opacity: Option<bool>,
    },
    FillRegion {
        #[dsl(key = "id")]
        layer_id: String,
        target: String,
        x: u32,
        y: u32,
        tolerance: u32,
        color: Vec<f64>,
        #[dsl(key = "selection")]
        selection: Option<Vec<RasterSelectionSpan>>,
    },
    ApplyFilter {
        #[dsl(key = "id")]
        layer_id: String,
        filter: String,
        #[dsl(key = "params")]
        params: semio_framework_value::DslValue,
        #[dsl(key = "selection")]
        selection: Option<Vec<RasterSelectionSpan>>,
    },
    TransformImage {
        #[dsl(key = "id")]
        layer_id: String,
        operation: String,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        bilinear: bool,
    },
    FillSelection {
        #[dsl(key = "id")]
        layer_id: String,
        target: String,
        color: Vec<f64>,
        #[dsl(key = "selection")]
        selection: Option<Vec<RasterSelectionSpan>>,
    },
    GradientFill {
        #[dsl(key = "id")]
        layer_id: String,
        target: String,
        #[dsl(block)]
        gradient: semio_s_artifact_raster_raster_mutations_pixels::gradient_fill::RasterGradient,
        #[dsl(key = "selection")]
        selection: Option<Vec<RasterSelectionSpan>>,
    },
    RetouchStroke {
        #[dsl(key = "id")]
        layer_id: String,
        #[dsl(block)]
        retouch: semio_s_artifact_raster_raster_mutations_pixels::retouch_stroke::RasterRetouch,
        #[dsl(block)]
        stroke: semio_s_artifact_raster_raster_mutations_pixels::retouch_stroke::RasterRetouchPath,
        #[dsl(key = "selection")]
        selection: Option<Vec<RasterSelectionSpan>>,
    },
    WritePixelRegion {
        #[dsl(key = "id")]
        layer_id: String,
        target: String,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        samples: RasterMutationOctets,
        runs: RasterMutationOctets,
    },
    EraseSimilar {
        #[dsl(key = "id")]
        layer_id: String,
        target: String,
        x: u32,
        y: u32,
        tolerance: u32,
        contiguous: bool,
        #[dsl(key = "selection")]
        selection: Option<Vec<RasterSelectionSpan>>,
    },
}

//#region 🔖️HandcraftedOpCodecs
/// ⚡️ P6 handcrafted OpText/OpBinary (derive no longer emits these traits).
impl OpText for RasterMutationDsl {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{} ", keyword);
            if line == keyword.as_str() || line.starts_with(&probe) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,(format!("unknown mutation line '{line}'")).to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(k, _)| k == &keyword).map(|(_, s)| *s).expect("variant spec must exist for its own keyword");
        semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline)
    }
}


//#endregion 🔖️HandcraftedOpCodecs

/// 🔢️ One coordinate of a stroke's points on the wire: grid steps from the point before, the first from the origin, so a
/// point costs a few bytes and is exact on every platform.
fn stroke_deltas(points: &[paint_stroke::RasterStrokePoint], axis: usize) -> Vec<i64> {
    let mut before = 0;
    points.iter().map(|point| { let at = point.steps()[axis]; let delta = at - before; before = at; delta }).collect()
}

pub fn raster_mutation_to_dsl(mutation: &RasterMutation) -> RasterMutationDsl {
    match mutation {
        RasterMutation::CreateLayer(payload) => RasterMutationDsl::CreateLayer { parent_id: payload.parent_id.clone(), index: payload.index, layer: payload.layer.clone() },
        RasterMutation::DeleteLayer(payload) => RasterMutationDsl::DeleteLayer { layer_id: payload.layer_id.clone() },
        RasterMutation::UngroupLayer(payload) => RasterMutationDsl::UngroupLayer { layer_id: payload.layer_id.clone() },
        RasterMutation::ReorderLayers(payload) => RasterMutationDsl::ReorderLayers { layer_id: payload.layer_id.clone(), parent_id: payload.parent_id.clone(), index: payload.index },
        RasterMutation::RenameLayer(payload) => RasterMutationDsl::RenameLayer { layer_id: payload.layer_id.clone(), new_name: payload.new_name.clone() },
        RasterMutation::ChangeLayerLocked(payload)=>RasterMutationDsl::ChangeLayerLocked {layer_id:payload.layer_id.clone(),expected:payload.expected,locked:payload.locked},
        RasterMutation::ChangeLayerClipping(payload) => RasterMutationDsl::ChangeLayerClipping { layer_id: payload.layer_id.clone(), clipping: payload.clipping },
        RasterMutation::ChangeLayerStyle(payload) => RasterMutationDsl::ChangeLayerStyle { layer_id: payload.layer_id.clone(), style: payload.style.clone() },
        RasterMutation::ChangeLayerContent(payload) => RasterMutationDsl::ChangeLayerContent { layer_id: payload.layer_id.clone(), expected_image_key: payload.expected_image_key.clone(), content: payload.content.clone(), pixels: payload.pixels.clone(), transform: payload.transform.clone() },
        RasterMutation::ChangeCanvas(payload) => RasterMutationDsl::ChangeCanvas { expected: payload.expected, canvas: payload.canvas },
        RasterMutation::ChangeGuides(payload) => RasterMutationDsl::ChangeGuides { expected: payload.expected.clone(), guides: payload.guides.clone() },
        RasterMutation::ChangeLayerVisible(payload) => RasterMutationDsl::ChangeLayerVisible { layer_id: payload.layer_id.clone(), new_visible: payload.new_visible },
        RasterMutation::ChangeLayerOpacity(payload) => RasterMutationDsl::ChangeLayerOpacity { layer_id: payload.layer_id.clone(), new_opacity: payload.new_opacity },
        RasterMutation::ChangeLayerBlendMode(payload) => RasterMutationDsl::ChangeLayerBlendMode { layer_id: payload.layer_id.clone(), new_blend_mode: payload.new_blend_mode },
        RasterMutation::MoveLayer(payload) => RasterMutationDsl::MoveLayer { layer_id: payload.layer_id.clone(), new_x: payload.new_x, new_y: payload.new_y },
        RasterMutation::ResizeLayer(payload) => RasterMutationDsl::ResizeLayer { layer_id: payload.layer_id.clone(), new_width: payload.new_width, new_height: payload.new_height },
        RasterMutation::ChangeLayerAdjustmentKind(payload) => RasterMutationDsl::ChangeLayerAdjustmentKind { layer_id: payload.layer_id.clone(), new_adjustment_kind: payload.new_adjustment_kind.clone(), params: payload.params.clone() },
        RasterMutation::AddLayerAsset(payload) => RasterMutationDsl::AddLayerAsset { asset_id: payload.asset_id.clone(), asset: RasterMutationImageDsl::from(payload.asset.image()) },
        RasterMutation::ChangeLayerAdjustmentParameter(payload) => RasterMutationDsl::ChangeLayerAdjustmentParameter {layer_id:payload.layer_id.clone(),parameter:payload.parameter.clone(),expected:payload.expected.clone(),value:payload.value.clone()},
        RasterMutation::ChangeLayerTransform(payload)=>RasterMutationDsl::ChangeLayerTransform {layer_id:payload.layer_id.clone(),expected:payload.expected.clone(),transform:payload.transform.clone()},
        RasterMutation::ChangeLayerMask(payload) => RasterMutationDsl::ChangeLayerMask { layer_id: payload.layer_id.clone(), expected: payload.expected.clone(), mask: payload.mask.clone() },
        RasterMutation::ChangeLayerPixels(payload) => RasterMutationDsl::ChangeLayerPixels { layer_id: payload.layer_id.clone(), expected_image_key: payload.expected_image_key.clone(), content: payload.content.clone(), transform: payload.transform.clone() },
        RasterMutation::RemoveLayerAsset(payload) => RasterMutationDsl::RemoveLayerAsset { asset_id: payload.asset_id.clone() },
        RasterMutation::PaintStroke(payload) => RasterMutationDsl::PaintStroke {
            layer_id: payload.layer_id.clone(),
            target: payload.target.clone(),
            tool: payload.tool.clone(),
            size: payload.brush.size,
            hardness: payload.brush.hardness,
            opacity: payload.brush.opacity,
            color: payload.brush.color.clone(),
            dx: stroke_deltas(&payload.points, 0),
            dy: stroke_deltas(&payload.points, 1),
            selection: payload.selection.as_ref().map(|spans| spans.iter().copied().collect()),
            original: payload.split.as_ref().map(|split| split.original.clone()),
            opens: payload.split.as_ref().filter(|split| split.opens).map(|split| split.opens),
            pressures: payload.points.iter().any(|point| point.pressure != 255).then(|| payload.points.iter().map(|point| i64::from(point.pressure)).collect()),
            pressure_size: payload.brush.pressure_size.then_some(true),
            pressure_opacity: payload.brush.pressure_opacity.then_some(true),
        },
        RasterMutation::FillRegion(payload) => RasterMutationDsl::FillRegion {
            layer_id: payload.layer_id.clone(),
            target: payload.target.clone(),
            x: payload.seed.x,
            y: payload.seed.y,
            tolerance: payload.tolerance,
            color: payload.color.clone(),
            selection: payload.selection.as_ref().map(|spans| spans.iter().copied().collect()),
        },
        RasterMutation::EraseSimilar(payload) => RasterMutationDsl::EraseSimilar {
            layer_id: payload.layer_id.clone(),
            target: payload.target.clone(),
            x: payload.seed.x,
            y: payload.seed.y,
            tolerance: payload.tolerance,
            contiguous: payload.contiguous,
            selection: payload.selection.as_ref().map(|spans| spans.iter().copied().collect()),
        },
        RasterMutation::ChangeLayerAlphaLocked(payload) => RasterMutationDsl::ChangeLayerAlphaLocked { layer_id: payload.layer_id.clone(), alpha_locked: payload.alpha_locked },
        RasterMutation::ApplyFilter(payload) => RasterMutationDsl::ApplyFilter {
            layer_id: payload.layer_id.clone(),
            filter: payload.filter.clone(),
            params: payload.params.clone(),
            selection: payload.selection.as_ref().map(|spans| spans.iter().copied().collect()),
        },
        RasterMutation::TransformImage(payload) => RasterMutationDsl::TransformImage {
            layer_id: payload.layer_id.clone(),
            operation: payload.operation.clone(),
            x: payload.x,
            y: payload.y,
            width: payload.width,
            height: payload.height,
            bilinear: payload.bilinear,
        },
        RasterMutation::FillSelection(payload) => RasterMutationDsl::FillSelection {
            layer_id: payload.layer_id.clone(),
            target: payload.target.clone(),
            color: payload.color.clone(),
            selection: payload.selection.as_ref().map(|spans| spans.iter().copied().collect()),
        },
        RasterMutation::GradientFill(payload) => RasterMutationDsl::GradientFill {
            layer_id: payload.layer_id.clone(),
            target: payload.target.clone(),
            gradient: payload.gradient.clone(),
            selection: payload.selection.as_ref().map(|spans| spans.iter().copied().collect()),
        },
        RasterMutation::RetouchStroke(payload) => RasterMutationDsl::RetouchStroke {
            layer_id: payload.layer_id.clone(),
            retouch: payload.retouch.clone(),
            stroke: payload.stroke.clone(),
            selection: payload.selection.as_ref().map(|spans| spans.iter().copied().collect()),
        },
        RasterMutation::WritePixelRegion(payload) => RasterMutationDsl::WritePixelRegion {
            layer_id: payload.layer_id.clone(),
            target: payload.target.clone(),
            x: payload.x,
            y: payload.y,
            width: payload.width,
            height: payload.height,
            samples: RasterMutationOctets::from_slice(&payload.samples),
            runs: RasterMutationOctets::from_slice(&payload.runs),
        },
    }
}

/// 🔁️ Converts a decoded wire mutation through the same bounded actions as original receiving.
pub fn raster_mutation_from_dsl(mutation: RasterMutationDsl) -> Result<RasterMutation, semio_framework_diagnostic::TextError> {
    crate::binary::receive_decoded_mutation(mutation)
        .map_err(|error| semio_framework_diagnostic::TextError::new(error.kind, error.to_string(), semio_framework_diagnostic::TextSpan::at(1, 1)))
}

pub(crate) fn move_plain_mutation(mutation: RasterMutationDsl) -> RasterMutation {
    match mutation {
        RasterMutationDsl::CreateLayer { parent_id, index, layer } => RasterMutation::CreateLayer(create_layer::mutation::CreateLayer { parent_id, index, layer }),
        RasterMutationDsl::DeleteLayer { layer_id } => RasterMutation::DeleteLayer(delete_layer::mutation::DeleteLayer { layer_id }),
        RasterMutationDsl::UngroupLayer { layer_id } => RasterMutation::UngroupLayer(ungroup_layer::UngroupLayer { layer_id }),
        RasterMutationDsl::ReorderLayers { layer_id, parent_id, index } => RasterMutation::ReorderLayers(reorder_layers::mutation::ReorderLayers { layer_id, parent_id, index }),
        RasterMutationDsl::RenameLayer { layer_id, new_name } => RasterMutation::RenameLayer(rename_layer::mutation::RenameLayer { layer_id, new_name }),
        RasterMutationDsl::ChangeLayerLocked {layer_id,expected,locked}=>RasterMutation::ChangeLayerLocked(change_layer_locked::ChangeLayerLocked {layer_id,expected,locked}),
        RasterMutationDsl::ChangeLayerClipping { layer_id, clipping } => RasterMutation::ChangeLayerClipping(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_clipping::ChangeLayerClipping { layer_id, clipping }),
        RasterMutationDsl::ChangeLayerAlphaLocked { layer_id, alpha_locked } => RasterMutation::ChangeLayerAlphaLocked(semio_s_artifact_raster_raster_mutations_layer_props::change_layer_alpha_locked::ChangeLayerAlphaLocked { layer_id, alpha_locked }),
        RasterMutationDsl::ChangeLayerContent { layer_id, expected_image_key, content, pixels, transform } => RasterMutation::ChangeLayerContent(semio_s_artifact_raster_raster_mutations_pixels::change_layer_content::ChangeLayerContent { layer_id, expected_image_key, content, pixels, transform }),
        RasterMutationDsl::ChangeLayerStyle { layer_id, style } => RasterMutation::ChangeLayerStyle(semio_s_artifact_raster_raster_mutations_pixels::change_layer_style::ChangeLayerStyle { layer_id, style }),
        RasterMutationDsl::ChangeCanvas { expected, canvas } => RasterMutation::ChangeCanvas(semio_s_artifact_raster_raster_mutations_layer_props::change_canvas::ChangeCanvas { expected, canvas }),
        RasterMutationDsl::ChangeGuides { expected, guides } => RasterMutation::ChangeGuides(semio_s_artifact_raster_raster_mutations_layer_props::change_guides::ChangeGuides { expected, guides }),
        RasterMutationDsl::ChangeLayerVisible { layer_id, new_visible } => RasterMutation::ChangeLayerVisible(change_layer_visible::mutation::ChangeLayerVisible { layer_id, new_visible }),
        RasterMutationDsl::ChangeLayerOpacity { layer_id, new_opacity } => RasterMutation::ChangeLayerOpacity(change_layer_opacity::mutation::ChangeLayerOpacity { layer_id, new_opacity }),
        RasterMutationDsl::ChangeLayerBlendMode { layer_id, new_blend_mode } => RasterMutation::ChangeLayerBlendMode(change_layer_blend_mode::mutation::ChangeLayerBlendMode { layer_id, new_blend_mode }),
        RasterMutationDsl::MoveLayer { layer_id, new_x, new_y } => RasterMutation::MoveLayer(move_layer::mutation::MoveLayer { layer_id, new_x, new_y }),
        RasterMutationDsl::ResizeLayer { layer_id, new_width, new_height } => RasterMutation::ResizeLayer(resize_layer::mutation::ResizeLayer { layer_id, new_width, new_height }),
        RasterMutationDsl::ChangeLayerAdjustmentKind { layer_id, new_adjustment_kind, params } => RasterMutation::ChangeLayerAdjustmentKind(change_layer_adjustment_kind::mutation::ChangeLayerAdjustmentKind { layer_id, new_adjustment_kind, params }),
        RasterMutationDsl::ChangeLayerAdjustmentParameter {layer_id,parameter,expected,value} => RasterMutation::ChangeLayerAdjustmentParameter(change_layer_adjustment_parameter::ChangeLayerAdjustmentParameter {layer_id,parameter,expected,value}),
        RasterMutationDsl::ChangeLayerTransform {layer_id,expected,transform}=>RasterMutation::ChangeLayerTransform(change_layer_transform::ChangeLayerTransform {layer_id,expected,transform}),
        RasterMutationDsl::ChangeLayerMask { layer_id, expected, mask } => RasterMutation::ChangeLayerMask(change_layer_mask::ChangeLayerMask { layer_id, expected, mask }),
        RasterMutationDsl::ChangeLayerPixels { layer_id, expected_image_key, content, transform } => RasterMutation::ChangeLayerPixels(change_layer_pixels::ChangeLayerPixels { layer_id, expected_image_key, content, transform }),
        RasterMutationDsl::RemoveLayerAsset { asset_id } => RasterMutation::RemoveLayerAsset(remove_layer_asset::mutation::RemoveLayerAsset { asset_id }),
        RasterMutationDsl::TransformImage { layer_id, operation, x, y, width, height, bilinear } => RasterMutation::TransformImage(transform_image::TransformImage { layer_id, operation, x, y, width, height, bilinear }),
        RasterMutationDsl::AddLayerAsset { .. }
        | RasterMutationDsl::PaintStroke { .. }
        | RasterMutationDsl::FillRegion { .. }
        | RasterMutationDsl::EraseSimilar { .. }
        | RasterMutationDsl::ApplyFilter { .. }
        | RasterMutationDsl::FillSelection { .. }
        | RasterMutationDsl::GradientFill { .. }
        | RasterMutationDsl::RetouchStroke { .. }
        | RasterMutationDsl::WritePixelRegion { .. } => unreachable!("retained Raster field conversion handles this mutation"),
    }
}

impl OpText for RasterMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        raster_mutation_from_dsl(<RasterMutationDsl as OpText>::parse_op(line)?)
    }

    fn print_op(&self) -> String {
        let dsl = raster_mutation_to_dsl(self);
        let text = <RasterMutationDsl as OpText>::print_op(&dsl);
        semio_s_artifact_raster_raster_model::retire_raster_value_cold(dsl)
            .expect("Raster mutation text releases its temporary DSL value");
        text
    }
}

/// ⚡️ Binary mirror of the `OpText` bridge above — `RasterMutationDsl` already derives `OpBinary` via
/// `#[derive(dsl::DslEnum)]`, so this is a pure to/from-dsl forward.

//#endregion 🔖️OpText

/// 📜️ Describes the artifact mutation dialect.
pub const MUTATION_GRAMMAR_SEMIO: &str = include_str!("📖️mutations.grammar.semio");
/// 🧭️ Identifies the artifact mutation grammar.
pub const MUTATION_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️mutations.grammar.semio");

#[allow(unused_imports)]
mod mutations_codec {
use super::*;
use crate::*;

use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_adjustment_kind;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_blend_mode;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_opacity;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_visible;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_locked;
use semio_s_artifact_raster_raster_mutations_layers::create_layer;
use semio_s_artifact_raster_raster_mutations_layers::delete_layer;
use semio_s_artifact_raster_raster_mutations_layers::move_layer;
use semio_s_artifact_raster_raster_mutations_pixels::remove_layer_asset;
use semio_s_artifact_raster_raster_mutations_layers::rename_layer;
use semio_s_artifact_raster_raster_mutations_layers::reorder_layers;
use semio_s_artifact_raster_raster_mutations_layers::resize_layer;
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_pixels;
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_mask;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_adjustment_parameter;
use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke;
use semio_s_artifact_raster_raster_mutations_pixels::fill_region;
use semio_s_artifact_raster_raster_mutations_pixels::apply_filter;
use semio_s_artifact_raster_raster_mutations_pixels::transform_image;
use semio_s_artifact_raster_raster_mutations_pixels::fill_selection;

/// 🧩️ Decodes one committed `📸️snapshot/⬅️before/🔣️.json` document together with the
/// `🦠️mutation/🔣️.json` payload beside it — the same bytes the leaf's own fixture test
/// reads — into real typed values.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn bridge_decode_pair(snapshot_json: &str, mutation_json: &str) -> Result<(RasterSnapshot, RasterMutation), String> {
    let snapshot: RasterSnapshot = semio_framework_pack_json::from_json_str(snapshot_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| format!("the committed raster snapshot JSON does not decode: {error}"))?;
    match semio_framework_pack_json::from_json_str::<RasterMutation>(mutation_json, semio_framework_pack_json::JsonMemberPolicy::Reject) {
        Ok(mutation) => Ok((snapshot, mutation)),
        Err(error) => {
            retire_bridge_snapshot(snapshot);
            Err(format!("the committed raster mutation JSON does not decode: {error}"))
        }
    }
}

/// 🧹️ The bridge's own retirement seam for a displaced document — the artifact's real
/// `retire_raster_snapshot`, named once here so every bridge frame retires the same way.
pub fn retire_bridge_snapshot(snapshot: RasterSnapshot) {
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(snapshot);
}
}
pub use mutations_codec::*;

#[allow(unused_imports)]
mod mutations_wire_codec {
use crate::*;

use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_adjustment_kind;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_blend_mode;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_opacity;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_visible;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_locked;
use semio_s_artifact_raster_raster_mutations_layers::create_layer;
use semio_s_artifact_raster_raster_mutations_layers::delete_layer;
use semio_s_artifact_raster_raster_mutations_layers::move_layer;
use semio_s_artifact_raster_raster_mutations_pixels::remove_layer_asset;
use semio_s_artifact_raster_raster_mutations_layers::rename_layer;
use semio_s_artifact_raster_raster_mutations_layers::reorder_layers;
use semio_s_artifact_raster_raster_mutations_layers::resize_layer;
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_pixels;
use semio_s_artifact_raster_raster_mutations_pixels::change_layer_mask;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_transform;
use semio_s_artifact_raster_raster_mutations_layer_props::change_layer_adjustment_parameter;
use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke;
use semio_s_artifact_raster_raster_mutations_pixels::fill_region;
use semio_s_artifact_raster_raster_mutations_pixels::apply_filter;
use semio_s_artifact_raster_raster_mutations_pixels::transform_image;
use semio_s_artifact_raster_raster_mutations_pixels::fill_selection;

/// 📤️ The bridge's answer shape: the resulting document beside the codes it raised, so a caller
/// that cannot name `protocol::MutationOutcome` can still tell an application from a refusal.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn bridge_render(snapshot: &RasterSnapshot, messages: Vec<String>) -> String {
    let value = semio_framework_pack_json::object([
        ("snapshot".to_string(), semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(snapshot))),
        ("messages".to_string(), semio_framework_pack_json::Value::Array(messages.into_iter().map(semio_framework_pack_json::Value::from).collect())),
    ]);
    semio_framework_pack_json::to_string(&value)
}
}
pub use mutations_wire_codec::*;

pub fn apply_raster_mutation_json(snapshot_json: &str, mutation_json: &str) -> Result<String, String> {
    let (snapshot, mutation) = bridge_decode_pair(snapshot_json, mutation_json)?;
    let stepped = bridge_step(&snapshot, &mutation);
    retire_bridge_snapshot(snapshot);
    protocol::Mutation::retire_cold(mutation);
    let (applied, messages) = stepped?;
    let rendered = bridge_render(&applied, messages);
    retire_bridge_snapshot(applied);
    Ok(rendered)
}

pub fn undo_raster_mutation_json(snapshot_json: &str, mutation_json: &str) -> Result<String, String> {
    use protocol::{ColdMutation, Mutation};
    let (base, mutation) = bridge_decode_pair(snapshot_json, mutation_json)?;
    let inverse = match <RasterMutation as ColdMutation<RasterSnapshot>>::inverse(&mutation, &base) {
        Ok(inverse) => inverse,
        Err(error) => {
            Mutation::retire_cold(mutation);
            retire_bridge_snapshot(base);
            return Err(error.into_message());
        }
    };
    let stepped = bridge_step(&base, &mutation);
    Mutation::retire_cold(mutation);
    retire_bridge_snapshot(base);
    let (mut current, mut messages) = match stepped {
        Ok(pair) => pair,
        Err(error) => {
            retire_bridge_mutations(inverse);
            return Err(error);
        }
    };
    let mut pending = inverse.into_iter().rev();
    let mut refusal = None;
    while let Some(undo) = pending.next() {
        let stepped = bridge_step(&current, &undo);
        Mutation::retire_cold(undo);
        match stepped {
            Ok((next, raised)) => {
                retire_bridge_snapshot(std::mem::replace(&mut current, next));
                messages.extend(raised);
            }
            Err(error) => {
                refusal = Some(error);
                break;
            }
        }
    }
    if let Some(error) = refusal {
        retire_bridge_mutations(pending.collect());
        retire_bridge_snapshot(current);
        return Err(error);
    }
    let rendered = bridge_render(&current, messages);
    retire_bridge_snapshot(current);
    Ok(rendered)
}

use crate::retire_bridge_mutations;


use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;

//#region 🌉️Apply
// The central-apply entry points of the native bridge live here, outside the schema tree: only editors, io and stores call
// `protocol::apply_diff`.
/// ⚡️ Convenience wrapper kept for existing in-plugin callers (`RasterBuilderConstruction::mutate`,
/// the WASM bridge) — `diff().apply()` in one call, now delegating to the derive's real
/// `Mutation`/`MutationDiff` impls instead of a hand-written match.
pub fn apply_raster_mutation(snapshot: &RasterSnapshot, mutation: &RasterMutation) -> protocol::MutationApplyResult<RasterSnapshot> {
    protocol::apply_diff_cold(protocol::ColdMutation::diff(mutation, snapshot).diff(), snapshot)
}


/// ▶️ One diff-and-apply step, keeping the diagnostic codes the outcome raised — a rejected or
/// no-op kind is a RESULT this bridge reports, never an error it swallows.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn bridge_step(snapshot: &RasterSnapshot, mutation: &RasterMutation) -> Result<(RasterSnapshot, Vec<String>), String> {
    use protocol::{ColdMutation, Mutation};
    let (diff, raised) = <RasterMutation as ColdMutation<RasterSnapshot>>::diff(mutation, snapshot).into_parts();
    let messages: Vec<String> = raised.iter().map(|message| message.code.0.clone()).collect();
    let applied = protocol::apply_diff_cold(&diff, snapshot);
    <semio_s_artifact_raster_raster_diff::RasterDiff as protocol::MutationDiff<RasterSnapshot>>::retire_cold(diff);
    match applied {
        Ok(next) => Ok((next, messages)),
        Err(error) => Err(format!("{error:?}")),
    }
}
//#endregion 🌉️Apply
