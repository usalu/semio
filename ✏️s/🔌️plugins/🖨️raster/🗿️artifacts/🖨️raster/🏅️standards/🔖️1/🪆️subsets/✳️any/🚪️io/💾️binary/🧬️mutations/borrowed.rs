//! 🫳️ Borrowed schema projection for Raster tagged mutation records.

use crate::{RasterMutation, text::RasterMutationDsl};
use semio_framework_dsl_record::{BorrowedDslVariants, DslField, DslVariants, native_encoding::{FieldProjectionView, projection_path_error}};
use semio_framework_value::ValueError;
use semio_os_store_operation_wire::ArtifactPreparedOperationSource;

#[repr(transparent)]
struct RasterBorrowedMutation(RasterMutation);

fn block<'a, T: DslField>(value: &'a T, path: &[usize]) -> Result<FieldProjectionView<'a>, ValueError> {
    match path { [] => Ok(FieldProjectionView::Block), [0, rest @ ..] => DslField::projection_view(value, rest), _ => Err(projection_path_error()) }
}

fn optional_block<'a, T: DslField>(value: &'a Option<T>, path: &[usize]) -> Result<FieldProjectionView<'a>, ValueError> {
    match value { Some(value) => block(value, path), None if path.is_empty() => Ok(FieldProjectionView::Absent), None => Err(projection_path_error()) }
}

fn selection<'a>(value: &'a Option<semio_s_artifact_raster_raster_model::RasterSelectionSpans>, path: &[usize]) -> Result<FieldProjectionView<'a>, ValueError> {
    match (value, path) {
        (None, []) => Ok(FieldProjectionView::Absent),
        (Some(rows), []) => Ok(FieldProjectionView::List(rows.len())),
        (Some(rows), [row, rest @ ..]) => DslField::projection_view(rows.get(*row).ok_or_else(projection_path_error)?, rest),
        _ => Err(projection_path_error()),
    }
}

fn guides<'a>(value: &'a [semio_s_artifact_raster_raster_model::RasterGuide], path: &[usize]) -> Result<FieldProjectionView<'a>, ValueError> {
    match path { [] => Ok(FieldProjectionView::List(value.len())), [row, rest @ ..] => DslField::projection_view(value.get(*row).ok_or_else(projection_path_error)?, rest) }
}

fn floats<'a>(value: &'a [f64], path: &[usize]) -> Result<FieldProjectionView<'a>, ValueError> {
    match path { [] => Ok(FieldProjectionView::List(value.len())), [row] => Ok(FieldProjectionView::Float(*value.get(*row).ok_or_else(projection_path_error)?)), _ => Err(projection_path_error()) }
}

fn delta<'a>(points: &[semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::RasterStrokePoint], row: usize, axis: usize) -> Result<FieldProjectionView<'a>, ValueError> {
    let at = points.get(row).ok_or_else(projection_path_error)?.steps()[axis];
    Ok(FieldProjectionView::Int(at - row.checked_sub(1).map_or(0, |before| points[before].steps()[axis])))
}

fn image<'a>(value: &'a semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot, path: &[usize]) -> Result<FieldProjectionView<'a>, ValueError> {
    use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioColorspace;
    Ok(match path {
        [] => FieldProjectionView::Record(&[0, 1, 2, 3, 4, 5, 6, 7]),
        [0] => FieldProjectionView::Text(&value.schema),
        [1] => FieldProjectionView::UInt(u64::from(value.width)),
        [2] => FieldProjectionView::UInt(u64::from(value.height)),
        [3] => FieldProjectionView::Enum(match value.colorspace { SemioColorspace::Rgb => 0, SemioColorspace::Rgba => 1, SemioColorspace::Grayscale => 2, SemioColorspace::GrayscaleAlpha => 3, SemioColorspace::Indexed => 4 }),
        [4] => FieldProjectionView::UInt(u64::from(value.bit_depth)),
        [5] => FieldProjectionView::List(value.frames.len()),
        [5, row] => { value.frames.get(*row).ok_or_else(projection_path_error)?; FieldProjectionView::Record(&[0, 1]) },
        [5, row, 0] => FieldProjectionView::UInt(u64::from(value.frames.get(*row).ok_or_else(projection_path_error)?.delay_ms)),
        [5, row, 1] => FieldProjectionView::Bytes(&value.frames.get(*row).ok_or_else(projection_path_error)?.rgba8),
        [6] => value.icc.as_deref().map_or(FieldProjectionView::Absent, FieldProjectionView::Bytes),
        [7] => FieldProjectionView::List(value.metadata.len()),
        [7, row] => { value.metadata.get(*row).ok_or_else(projection_path_error)?; FieldProjectionView::Record(&[0, 1]) },
        [7, row, 0] => FieldProjectionView::Text(&value.metadata.get(*row).ok_or_else(projection_path_error)?.key),
        [7, row, 1] => FieldProjectionView::Text(&value.metadata.get(*row).ok_or_else(projection_path_error)?.value),
        _ => return Err(projection_path_error()),
    })
}

impl semio_framework_dsl_record::native_encoding::FieldProjectionSource for RasterBorrowedMutation {
    fn projection_view(&self, path: &[usize]) -> Result<FieldProjectionView<'_>, ValueError> {
        (|| match (&self.0, path) {
            (RasterMutation::PaintStroke(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14])),
            (RasterMutation::PaintStroke(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::PaintStroke(value), [1]) => Ok(FieldProjectionView::Text(&value.target)),
            (RasterMutation::PaintStroke(value), [2]) => Ok(FieldProjectionView::Text(&value.tool)),
            (RasterMutation::PaintStroke(value), [3]) => Ok(FieldProjectionView::Float(value.brush.size)),
            (RasterMutation::PaintStroke(value), [4]) => Ok(FieldProjectionView::Float(value.brush.hardness)),
            (RasterMutation::PaintStroke(value), [5]) => Ok(FieldProjectionView::Float(value.brush.opacity)),
            (RasterMutation::PaintStroke(value), [6, rest @ ..]) => floats(&value.brush.color, rest),
            (RasterMutation::PaintStroke(value), [7]) | (RasterMutation::PaintStroke(value), [8]) => Ok(FieldProjectionView::List(value.points.len())),
            (RasterMutation::PaintStroke(value), [7, row]) => delta(&value.points, *row, 0),
            (RasterMutation::PaintStroke(value), [8, row]) => delta(&value.points, *row, 1),
            (RasterMutation::PaintStroke(value), [9, rest @ ..]) => selection(&value.selection, rest),
            (RasterMutation::PaintStroke(value), [10]) => Ok(value.split.as_ref().map_or(FieldProjectionView::Absent, |split| FieldProjectionView::Text(&split.original))),
            (RasterMutation::PaintStroke(value), [11]) => Ok(value.split.as_ref().filter(|split| split.opens).map_or(FieldProjectionView::Absent, |split| FieldProjectionView::Bool(split.opens))),
            (RasterMutation::PaintStroke(value), [12]) => Ok(if value.points.iter().any(|point| point.pressure != 255) { FieldProjectionView::List(value.points.len()) } else { FieldProjectionView::Absent }),
            (RasterMutation::PaintStroke(value), [12, row]) => Ok(FieldProjectionView::Int(i64::from(value.points.get(*row).ok_or_else(projection_path_error)?.pressure))),
            (RasterMutation::PaintStroke(value), [13]) => Ok(if value.brush.pressure_size { FieldProjectionView::Bool(true) } else { FieldProjectionView::Absent }),
            (RasterMutation::PaintStroke(value), [14]) => Ok(if value.brush.pressure_opacity { FieldProjectionView::Bool(true) } else { FieldProjectionView::Absent }),
            (RasterMutation::FillRegion(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2, 3, 4, 5, 6])),
            (RasterMutation::WritePixelRegion(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2, 3, 4, 5, 6, 7])),
            (RasterMutation::EraseSimilar(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2, 3, 4, 5, 6])),
            (RasterMutation::EraseSimilar(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::EraseSimilar(value), [1]) => Ok(FieldProjectionView::Text(&value.target)),
            (RasterMutation::EraseSimilar(value), [2]) => Ok(FieldProjectionView::UInt(u64::from(value.seed.x))),
            (RasterMutation::EraseSimilar(value), [3]) => Ok(FieldProjectionView::UInt(u64::from(value.seed.y))),
            (RasterMutation::EraseSimilar(value), [4]) => Ok(FieldProjectionView::UInt(u64::from(value.tolerance))),
            (RasterMutation::EraseSimilar(value), [5]) => Ok(FieldProjectionView::Bool(value.contiguous)),
            (RasterMutation::EraseSimilar(value), [6, rest @ ..]) => selection(&value.selection, rest),
            (RasterMutation::FillRegion(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::FillRegion(value), [1]) => Ok(FieldProjectionView::Text(&value.target)),
            (RasterMutation::FillRegion(value), [2]) => Ok(FieldProjectionView::UInt(u64::from(value.seed.x))),
            (RasterMutation::FillRegion(value), [3]) => Ok(FieldProjectionView::UInt(u64::from(value.seed.y))),
            (RasterMutation::FillRegion(value), [4]) => Ok(FieldProjectionView::UInt(u64::from(value.tolerance))),
            (RasterMutation::FillRegion(value), [5, rest @ ..]) => floats(&value.color, rest),
            (RasterMutation::FillRegion(value), [6, rest @ ..]) => selection(&value.selection, rest),
            (RasterMutation::ApplyFilter(_), []) | (RasterMutation::FillSelection(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2, 3])),
            (RasterMutation::ApplyFilter(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ApplyFilter(value), [1]) => Ok(FieldProjectionView::Text(&value.filter)),
            (RasterMutation::ApplyFilter(value), [2, rest @ ..]) => DslField::projection_view(&value.params, rest),
            (RasterMutation::ApplyFilter(value), [3, rest @ ..]) => selection(&value.selection, rest),
            (RasterMutation::FillSelection(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::FillSelection(value), [1]) => Ok(FieldProjectionView::Text(&value.target)),
            (RasterMutation::FillSelection(value), [2, rest @ ..]) => floats(&value.color, rest),
            (RasterMutation::FillSelection(value), [3, rest @ ..]) => selection(&value.selection, rest),
            (RasterMutation::GradientFill(_), []) | (RasterMutation::RetouchStroke(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2, 3])),
            (RasterMutation::GradientFill(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::GradientFill(value), [1]) => Ok(FieldProjectionView::Text(&value.target)),
            (RasterMutation::GradientFill(value), [2, rest @ ..]) => block(&value.gradient, rest),
            (RasterMutation::GradientFill(value), [3, rest @ ..]) => selection(&value.selection, rest),
            (RasterMutation::RetouchStroke(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::RetouchStroke(value), [1, rest @ ..]) => block(&value.retouch, rest),
            (RasterMutation::RetouchStroke(value), [2, rest @ ..]) => block(&value.stroke, rest),
            (RasterMutation::RetouchStroke(value), [3, rest @ ..]) => selection(&value.selection, rest),
            (RasterMutation::WritePixelRegion(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::WritePixelRegion(value), [1]) => Ok(FieldProjectionView::Text(&value.target)),
            (RasterMutation::WritePixelRegion(value), [2]) => Ok(FieldProjectionView::UInt(u64::from(value.x))),
            (RasterMutation::WritePixelRegion(value), [3]) => Ok(FieldProjectionView::UInt(u64::from(value.y))),
            (RasterMutation::WritePixelRegion(value), [4]) => Ok(FieldProjectionView::UInt(u64::from(value.width))),
            (RasterMutation::WritePixelRegion(value), [5]) => Ok(FieldProjectionView::UInt(u64::from(value.height))),
            (RasterMutation::WritePixelRegion(value), [6]) => Ok(FieldProjectionView::Bytes(&value.samples)),
            (RasterMutation::WritePixelRegion(value), [7]) => Ok(FieldProjectionView::Bytes(&value.runs)),
            (RasterMutation::AddLayerAsset(_), []) => Ok(FieldProjectionView::Record(&[0, 1])),
            (RasterMutation::AddLayerAsset(value), [0]) => Ok(FieldProjectionView::Text(&value.asset_id)),
            (RasterMutation::AddLayerAsset(_), [1]) => Ok(FieldProjectionView::Block),
            (RasterMutation::AddLayerAsset(value), [1, 0, rest @ ..]) => image(value.asset.image(), rest),
            (RasterMutation::CreateLayer(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2])),
            (RasterMutation::CreateLayer(value), [0]) => Ok(value.parent_id.as_deref().map_or(FieldProjectionView::Absent, FieldProjectionView::Text)),
            (RasterMutation::CreateLayer(value), [1]) => Ok(FieldProjectionView::UInt(value.index as u64)),
            (RasterMutation::CreateLayer(_), [2]) => Ok(FieldProjectionView::Statements(1)),
            (RasterMutation::CreateLayer(value), [2, 0, rest @ ..]) => value.layer.projected_variant_view(rest),
            (RasterMutation::DeleteLayer(_), []) | (RasterMutation::UngroupLayer(_), []) | (RasterMutation::RemoveLayerAsset(_), []) => Ok(FieldProjectionView::Record(&[0])),
            (RasterMutation::DeleteLayer(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::UngroupLayer(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::RemoveLayerAsset(value), [0]) => Ok(FieldProjectionView::Text(&value.asset_id)),
            (RasterMutation::RenameLayer(_), []) | (RasterMutation::ChangeLayerVisible(_), []) | (RasterMutation::ChangeLayerOpacity(_), []) | (RasterMutation::ChangeLayerBlendMode(_), []) => Ok(FieldProjectionView::Record(&[0, 1])),
            (RasterMutation::RenameLayer(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::RenameLayer(value), [1]) => Ok(FieldProjectionView::Text(&value.new_name)),
            (RasterMutation::ChangeLayerVisible(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ChangeLayerVisible(value), [1]) => Ok(FieldProjectionView::Bool(value.new_visible)),
            (RasterMutation::ChangeLayerOpacity(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ChangeLayerOpacity(value), [1]) => Ok(FieldProjectionView::Float(f64::from(value.new_opacity))),
            (RasterMutation::ChangeLayerBlendMode(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ChangeLayerBlendMode(value), [1, rest @ ..]) => DslField::projection_view(&value.new_blend_mode, rest),
            (RasterMutation::ChangeLayerAdjustmentKind(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2])),
            (RasterMutation::ChangeLayerAdjustmentKind(value), [2, rest @ ..]) => match &value.params { Some(item) => DslField::projection_view(item, rest), None if rest.is_empty() => Ok(FieldProjectionView::Absent), None => Err(projection_path_error()) },
            (RasterMutation::ChangeLayerAdjustmentKind(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ChangeLayerAdjustmentKind(value), [1]) => Ok(FieldProjectionView::Text(&value.new_adjustment_kind)),
            (RasterMutation::ChangeLayerLocked(_), []) | (RasterMutation::ResizeLayer(_), []) | (RasterMutation::ReorderLayers(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2])),
            (RasterMutation::ChangeLayerLocked(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ChangeLayerLocked(value), [1]) => Ok(FieldProjectionView::Bool(value.expected)),
            (RasterMutation::ChangeLayerLocked(value), [2]) => Ok(FieldProjectionView::Bool(value.locked)),
            (RasterMutation::ChangeLayerClipping(_), []) | (RasterMutation::ChangeCanvas(_), []) | (RasterMutation::ChangeGuides(_), []) => Ok(FieldProjectionView::Record(&[0, 1])),
            (RasterMutation::ChangeLayerClipping(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ChangeLayerClipping(value), [1]) => Ok(FieldProjectionView::Bool(value.clipping)),
            (RasterMutation::ChangeLayerAlphaLocked(_), []) => Ok(FieldProjectionView::Record(&[0, 1])),
            (RasterMutation::ChangeLayerAlphaLocked(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ChangeLayerAlphaLocked(value), [1]) => Ok(FieldProjectionView::Bool(value.alpha_locked)),
            (RasterMutation::ChangeLayerStyle(_), []) => Ok(FieldProjectionView::Record(&[0, 1])),
            (RasterMutation::ChangeLayerStyle(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ChangeLayerStyle(value), [1, rest @ ..]) => optional_block(&value.style, rest),
            (RasterMutation::ChangeLayerContent(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2, 3, 4])),
            (RasterMutation::ChangeLayerContent(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ChangeLayerContent(value), [1]) => Ok(value.expected_image_key.as_deref().map_or(FieldProjectionView::Absent, FieldProjectionView::Text)),
            (RasterMutation::ChangeLayerContent(_), [2]) => Ok(FieldProjectionView::Block),
            (RasterMutation::ChangeLayerContent(value), [2, 0]) => Ok(FieldProjectionView::Statements(usize::from(value.content.is_some()))),
            (RasterMutation::ChangeLayerContent(value), [2, 0, 0, rest @ ..]) => value.content.as_ref().ok_or_else(projection_path_error)?.projected_variant_view(rest),
            (RasterMutation::ChangeLayerContent(value), [3, rest @ ..]) => block(&value.pixels, rest),
            (RasterMutation::ChangeLayerContent(value), [4, rest @ ..]) => optional_block(&value.transform, rest),
            (RasterMutation::ChangeCanvas(value), [0, rest @ ..]) => block(&value.expected, rest),
            (RasterMutation::ChangeCanvas(value), [1, rest @ ..]) => block(&value.canvas, rest),
            (RasterMutation::ChangeGuides(value), [0, rest @ ..]) => guides(&value.expected, rest),
            (RasterMutation::ChangeGuides(value), [1, rest @ ..]) => guides(&value.guides, rest),
            (RasterMutation::ResizeLayer(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ResizeLayer(value), [1]) => Ok(FieldProjectionView::UInt(u64::from(value.new_width))),
            (RasterMutation::ResizeLayer(value), [2]) => Ok(FieldProjectionView::UInt(u64::from(value.new_height))),
            (RasterMutation::ReorderLayers(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ReorderLayers(value), [1]) => Ok(value.parent_id.as_deref().map_or(FieldProjectionView::Absent, FieldProjectionView::Text)),
            (RasterMutation::ReorderLayers(value), [2]) => Ok(FieldProjectionView::UInt(value.index as u64)),
            (RasterMutation::ChangeLayerAdjustmentParameter(_), []) | (RasterMutation::ChangeLayerPixels(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2, 3])),
            (RasterMutation::ChangeLayerAdjustmentParameter(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ChangeLayerAdjustmentParameter(value), [1]) => Ok(FieldProjectionView::Text(&value.parameter)),
            (RasterMutation::ChangeLayerAdjustmentParameter(value), [2, rest @ ..]) => match &value.expected { Some(item) => DslField::projection_view(item, rest), None if rest.is_empty() => Ok(FieldProjectionView::Absent), None => Err(projection_path_error()) },
            (RasterMutation::ChangeLayerAdjustmentParameter(value), [3, rest @ ..]) => match &value.value { Some(item) => DslField::projection_view(item, rest), None if rest.is_empty() => Ok(FieldProjectionView::Absent), None => Err(projection_path_error()) },
            (RasterMutation::ChangeLayerTransform(_), []) | (RasterMutation::ChangeLayerMask(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2])),
            (RasterMutation::ChangeLayerTransform(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ChangeLayerTransform(value), [1, rest @ ..]) => block(&value.expected, rest),
            (RasterMutation::ChangeLayerTransform(value), [2, rest @ ..]) => block(&value.transform, rest),
            (RasterMutation::ChangeLayerMask(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ChangeLayerMask(value), [1, rest @ ..]) => optional_block(&value.expected, rest),
            (RasterMutation::ChangeLayerMask(value), [2, rest @ ..]) => optional_block(&value.mask, rest),
            (RasterMutation::ChangeLayerPixels(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::ChangeLayerPixels(value), [1]) => Ok(value.expected_image_key.as_deref().map_or(FieldProjectionView::Absent, FieldProjectionView::Text)),
            (RasterMutation::ChangeLayerPixels(value), [2, rest @ ..]) => block(&value.content, rest),
            (RasterMutation::ChangeLayerPixels(value), [3, rest @ ..]) => optional_block(&value.transform, rest),
            (RasterMutation::TransformImage(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2, 3, 4, 5, 6])),
            (RasterMutation::TransformImage(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::TransformImage(value), [1]) => Ok(FieldProjectionView::Text(&value.operation)),
            (RasterMutation::TransformImage(value), [2]) => Ok(FieldProjectionView::UInt(u64::from(value.x))),
            (RasterMutation::TransformImage(value), [3]) => Ok(FieldProjectionView::UInt(u64::from(value.y))),
            (RasterMutation::TransformImage(value), [4]) => Ok(FieldProjectionView::UInt(u64::from(value.width))),
            (RasterMutation::TransformImage(value), [5]) => Ok(FieldProjectionView::UInt(u64::from(value.height))),
            (RasterMutation::TransformImage(value), [6]) => Ok(FieldProjectionView::Bool(value.bilinear)),
            (RasterMutation::MoveLayer(_), []) => Ok(FieldProjectionView::Record(&[0, 1, 2])),
            (RasterMutation::MoveLayer(value), [0]) => Ok(FieldProjectionView::Text(&value.layer_id)),
            (RasterMutation::MoveLayer(value), [1]) => Ok(FieldProjectionView::Float(value.new_x)),
            (RasterMutation::MoveLayer(value), [2]) => Ok(FieldProjectionView::Float(value.new_y)),
            _ => Err(projection_path_error()),
        })()
    }

    fn projection_key(&self, path: &[usize], index: usize) -> Result<&str, ValueError> {
        (|| match (&self.0, path) {
            (RasterMutation::CreateLayer(value), [2]) if index == 0 => Ok(value.layer.projected_variant_identity().0),
            (RasterMutation::CreateLayer(value), [2, 0, rest @ ..]) => value.layer.projected_variant_key(rest, index),
            (RasterMutation::ChangeLayerAdjustmentKind(value), [2, rest @ ..]) => DslField::projection_key(value.params.as_ref().ok_or_else(projection_path_error)?, rest, index),
            (RasterMutation::ApplyFilter(value), [2, rest @ ..]) => DslField::projection_key(&value.params, rest, index),
            (RasterMutation::ChangeLayerAdjustmentParameter(value), [2, rest @ ..]) => DslField::projection_key(value.expected.as_ref().ok_or_else(projection_path_error)?, rest, index),
            (RasterMutation::ChangeLayerAdjustmentParameter(value), [3, rest @ ..]) => DslField::projection_key(value.value.as_ref().ok_or_else(projection_path_error)?, rest, index),
            (RasterMutation::ChangeLayerTransform(value), [1, 0, rest @ ..]) => DslField::projection_key(&value.expected, rest, index),
            (RasterMutation::ChangeLayerTransform(value), [2, 0, rest @ ..]) => DslField::projection_key(&value.transform, rest, index),
            (RasterMutation::ChangeLayerMask(value), [1, 0, rest @ ..]) => DslField::projection_key(value.expected.as_ref().ok_or_else(projection_path_error)?, rest, index),
            (RasterMutation::ChangeLayerMask(value), [2, 0, rest @ ..]) => DslField::projection_key(value.mask.as_ref().ok_or_else(projection_path_error)?, rest, index),
            (RasterMutation::ChangeLayerPixels(value), [2, 0, rest @ ..]) => DslField::projection_key(&value.content, rest, index),
            (RasterMutation::ChangeLayerPixels(value), [3, 0, rest @ ..]) => DslField::projection_key(value.transform.as_ref().ok_or_else(projection_path_error)?, rest, index),
            (RasterMutation::ChangeLayerStyle(value), [1, 0, rest @ ..]) => DslField::projection_key(value.style.as_ref().ok_or_else(projection_path_error)?, rest, index),
            (RasterMutation::ChangeLayerContent(value), [2, 0]) if index == 0 => Ok(value.content.as_ref().ok_or_else(projection_path_error)?.projected_variant_identity().0),
            (RasterMutation::ChangeLayerContent(value), [2, 0, 0, rest @ ..]) => value.content.as_ref().ok_or_else(projection_path_error)?.projected_variant_key(rest, index),
            (RasterMutation::ChangeLayerContent(value), [3, 0, rest @ ..]) => DslField::projection_key(&value.pixels, rest, index),
            (RasterMutation::ChangeLayerContent(value), [4, 0, rest @ ..]) => DslField::projection_key(value.transform.as_ref().ok_or_else(projection_path_error)?, rest, index),
            (RasterMutation::ChangeCanvas(value), [0, 0, rest @ ..]) => DslField::projection_key(&value.expected, rest, index),
            (RasterMutation::ChangeCanvas(value), [1, 0, rest @ ..]) => DslField::projection_key(&value.canvas, rest, index),
            _ => Err(projection_path_error()),
        })()
    }
}

/// 🏷️ Borrows a mutation in the authored tagged record shape without constructing a DSL mirror.
pub fn projected_source(mutation: &RasterMutation) -> Option<ArtifactPreparedOperationSource<'_>> {
    let keyword = match mutation {
        RasterMutation::CreateLayer(_) => "create-layer",
        RasterMutation::AddLayerAsset(_) => "add-layer-asset",
        RasterMutation::DeleteLayer(_) => "delete-layer",
        RasterMutation::UngroupLayer(_) => "ungroup-layer",
        RasterMutation::RemoveLayerAsset(_) => "remove-layer-asset",
        RasterMutation::RenameLayer(_) => "rename-layer",
        RasterMutation::ChangeLayerVisible(_) => "change-layer-visible",
        RasterMutation::ChangeLayerOpacity(_) => "change-layer-opacity",
        RasterMutation::ChangeLayerBlendMode(_) => "change-layer-blend-mode",
        RasterMutation::ChangeLayerAdjustmentKind(_) => "change-layer-adjustment-kind",
        RasterMutation::ChangeLayerLocked(_) => "change-layer-locked",
        RasterMutation::ChangeLayerClipping(_) => "change-layer-clipping",
        RasterMutation::ChangeLayerContent(_) => "change-layer-content",
        RasterMutation::ChangeLayerStyle(_) => "change-layer-style",
        RasterMutation::ChangeCanvas(_) => "change-canvas",
        RasterMutation::ChangeGuides(_) => "change-guides",
        RasterMutation::ResizeLayer(_) => "resize-layer",
        RasterMutation::ReorderLayers(_) => "reorder-layers",
        RasterMutation::MoveLayer(_) => "move-layer",
        RasterMutation::ChangeLayerAdjustmentParameter(_) => "change-layer-adjustment-parameter",
        RasterMutation::ChangeLayerTransform(_) => "change-layer-transform",
        RasterMutation::ChangeLayerMask(_) => "change-layer-mask",
        RasterMutation::ChangeLayerPixels(_) => "change-layer-pixels",
        RasterMutation::TransformImage(_) => "transform-image",
        RasterMutation::PaintStroke(_) => "paint-stroke",
        RasterMutation::FillRegion(_) => "fill-region",
        RasterMutation::EraseSimilar(_) => "erase-similar",
        RasterMutation::ApplyFilter(_) => "apply-filter",
        RasterMutation::FillSelection(_) => "fill-selection",
        RasterMutation::WritePixelRegion(_) => "write-pixel-region",
        RasterMutation::GradientFill(_) => "gradient-fill",
        RasterMutation::RetouchStroke(_) => "retouch-stroke",
        RasterMutation::ChangeLayerAlphaLocked(_) => "change-layer-alpha-locked",
    };
    let variants = <RasterMutationDsl as BorrowedDslVariants>::VARIANTS;
    let ordinal = variants.iter().position(|(name, _)| *name == keyword)?;
    const TAGS: [u64; <RasterMutationDsl as BorrowedDslVariants>::VARIANTS.len()] = dsl::protocol_record::variant_tags(super::COMPONENT_PROTOCOL_SEMIO, <RasterMutationDsl as BorrowedDslVariants>::VARIANTS);
    let body = unsafe { &*std::ptr::from_ref(mutation).cast::<RasterBorrowedMutation>() };
    Some(ArtifactPreparedOperationSource::Pack { tag: TAGS[ordinal], body, spec: (variants[ordinal].1)() })
}

impl store::ArtifactPersistedOperation for RasterMutation {
    fn install_persisted_receiving(mut wire: store::ArtifactOperationWire<Self>) -> store::ArtifactOperationWire<Self> {
        wire.source = projected_source;
        wire.with_original_binary_receiving()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::OpBinary;
    use semio_framework_pixels::{BlockingTurns, EffectTurns};
    use semio_framework_value::RetainedCloneGrant;
    use semio_os_store_operation_wire::ArtifactPreparedOperationCursor;

    #[test]
    fn move_layer_projection_matches_authored_binary() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("borrowed.json")).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let mutation = RasterMutation::MoveLayer(semio_s_artifact_raster_raster_mutations_layers::move_layer::MoveLayer {
                layer_id: case["layerId"].as_str().unwrap().into(),
                new_x: case["x"].as_f64().unwrap(),
                new_y: case["y"].as_f64().unwrap(),
            });
            let expected = mutation.encode_op().unwrap();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
            let mut cursor = ArtifactPreparedOperationCursor::default();
            let mut bytes = Vec::new();
            for _ in 0..4096 {
                let mut chunk = [0; 64];
                let step = BlockingTurns::new(1024).turn(grant, |effect| cursor.advance(projected_source(&mutation).unwrap(), &mut chunk, effect)).unwrap().unwrap();
                bytes.extend_from_slice(&chunk[..step.written_bytes]);
                if step.complete { break; }
            }
            assert!(cursor.complete);
            assert_eq!(bytes, expected);
            if let Some(expected) = case.get("expected") { assert_eq!(bytes, serde_json::from_value::<Vec<u8>>(expected.clone()).unwrap()); }
            while !cursor.closed { BlockingTurns::new(1024).turn(grant, |effect| cursor.close(effect)).unwrap().unwrap(); }
        }
    }

    #[test]
    fn scalar_projections_match_authored_binary() {
        use semio_s_artifact_raster_raster_mutations_layers::{delete_layer::DeleteLayer, rename_layer::RenameLayer, reorder_layers::ReorderLayers, resize_layer::ResizeLayer};
        use semio_s_artifact_raster_raster_mutations_layer_props::{change_layer_adjustment_kind::ChangeLayerAdjustmentKind, change_layer_adjustment_parameter::ChangeLayerAdjustmentParameter, change_layer_blend_mode::ChangeLayerBlendMode, change_layer_locked::ChangeLayerLocked, change_layer_opacity::ChangeLayerOpacity, change_layer_visible::ChangeLayerVisible};
        use semio_s_artifact_raster_raster_mutations_pixels::remove_layer_asset::RemoveLayerAsset;
        let mutations = vec![
            RasterMutation::DeleteLayer(DeleteLayer { layer_id: "a".into() }),
            RasterMutation::RemoveLayerAsset(RemoveLayerAsset { asset_id: "a".into() }),
            RasterMutation::RenameLayer(RenameLayer { layer_id: "a".into(), new_name: "b".into() }),
            RasterMutation::ChangeLayerVisible(ChangeLayerVisible { layer_id: "a".into(), new_visible: false }),
            RasterMutation::ChangeLayerOpacity(ChangeLayerOpacity { layer_id: "a".into(), new_opacity: 0.25 }),
            RasterMutation::ChangeLayerBlendMode(ChangeLayerBlendMode { layer_id: "a".into(), new_blend_mode: semio_s_artifact_raster_raster_model::RasterBlendMode::ColorDodge }),
            RasterMutation::ChangeLayerAdjustmentKind(ChangeLayerAdjustmentKind { layer_id: "a".into(), new_adjustment_kind: "levels".into(), params: None }),
            RasterMutation::ChangeLayerAdjustmentParameter(ChangeLayerAdjustmentParameter { layer_id: "a".into(), parameter: "brightness".into(), expected: None, value: Some(semio_s_artifact_raster_raster_model::RasterAdjustmentValue::decimal(0.25)) }),
            RasterMutation::ChangeLayerLocked(ChangeLayerLocked { layer_id: "a".into(), expected: false, locked: true }),
            RasterMutation::ResizeLayer(ResizeLayer { layer_id: "a".into(), new_width: 12, new_height: 34 }),
            RasterMutation::ReorderLayers(ReorderLayers { layer_id: "a".into(), parent_id: None, index: 2 }),
            RasterMutation::ReorderLayers(ReorderLayers { layer_id: "a".into(), parent_id: Some("group".into()), index: 0 }),
        ];
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        for mutation in mutations {
            let expected = mutation.encode_op().unwrap();
            let mut cursor = ArtifactPreparedOperationCursor::default();
            let mut bytes = Vec::new();
            for _ in 0..4096 {
                let mut chunk = [0; 64];
                let step = BlockingTurns::new(1024).turn(grant, |effect| cursor.advance(projected_source(&mutation).unwrap(), &mut chunk, effect)).unwrap().unwrap();
                bytes.extend_from_slice(&chunk[..step.written_bytes]);
                if step.complete { break; }
            }
            assert!(cursor.complete);
            assert_eq!(bytes, expected);
            while !cursor.closed { BlockingTurns::new(1024).turn(grant, |effect| cursor.close(effect)).unwrap().unwrap(); }
        }
    }

    #[test]
    fn pixel_projections_match_authored_binary() {
        use semio_s_artifact_raster_raster_mutations_pixels::{apply_filter::ApplyFilter, fill_region::{FillRegion, RasterSeed}, fill_selection::FillSelection, paint_stroke::{PaintStroke, RasterBrush, RasterStrokePoint}, write_pixel_region::WritePixelRegion};
        let mutations = vec![
            RasterMutation::FillRegion(FillRegion { layer_id: "a".into(), target: "pixels".into(), seed: RasterSeed { x: 3, y: 2 }, tolerance: 40, color: vec![0.0, 1.0, 0.0, 1.0], selection: None }),
            RasterMutation::ApplyFilter(ApplyFilter { layer_id: "a".into(), filter: "blur".into(), params: semio_s_artifact_raster_raster_mutations_pixels::apply_filter::amount_params(1.0), selection: None }),
            RasterMutation::FillSelection(FillSelection { layer_id: "a".into(), target: "pixels".into(), color: vec![0.0, 0.5, 1.0, 1.0], selection: None }),
            RasterMutation::PaintStroke(PaintStroke { layer_id: "a".into(), target: "pixels".into(), tool: "brush".into(), brush: RasterBrush { pressure_size: false, pressure_opacity: false, size: 3.0, hardness: 0.5, opacity: 1.0, color: vec![0.0, 0.5, 1.0, 1.0] }, points: vec![RasterStrokePoint { pressure: 255, x: 1.0, y: 2.0 }, RasterStrokePoint { pressure: 255, x: 3.0, y: 4.0 }], selection: None, split: None }),
            RasterMutation::PaintStroke(PaintStroke { layer_id: "a".into(), target: "mask".into(), tool: "eraser".into(), brush: RasterBrush { pressure_size: false, pressure_opacity: false, size: 3.0, hardness: 0.5, opacity: 1.0, color: vec![0.0, 0.5, 1.0, 1.0] }, points: vec![RasterStrokePoint { pressure: 255, x: -1.5, y: 2.015625 }, RasterStrokePoint { pressure: 255, x: 600.0, y: -4.0 }, RasterStrokePoint { pressure: 255, x: 0.0, y: 0.0 }], selection: None, split: Some(semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::RasterStrokeSplit { original: "stroke-original-e".into(), opens: true }) }),
            RasterMutation::WritePixelRegion(WritePixelRegion { layer_id: "a".into(), target: "pixels".into(), x: 0, y: 0, width: 1, height: 1, samples: vec![1, 2, 3, 4], runs: Vec::new() }),
        ];
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        for mutation in mutations {
            let expected = mutation.encode_op().unwrap();
            let mut cursor = ArtifactPreparedOperationCursor::default();
            let mut bytes = Vec::new();
            for _ in 0..4096 {
                let mut chunk = [0; 64];
                let step = BlockingTurns::new(1024).turn(grant, |effect| cursor.advance(projected_source(&mutation).unwrap(), &mut chunk, effect)).unwrap().unwrap();
                bytes.extend_from_slice(&chunk[..step.written_bytes]);
                if step.complete { break; }
            }
            assert!(cursor.complete);
            assert_eq!(bytes, expected);
            while !cursor.closed { BlockingTurns::new(1024).turn(grant, |effect| cursor.close(effect)).unwrap().unwrap(); }
        }
    }

    #[test]
    fn image_projection_streams_the_authored_large_frame() {
        use semio_s_artifact_raster_raster_model::{RasterImagePayload, semio_image_from_rgba8, retire_raster_value_cold};
        use semio_s_artifact_raster_raster_mutations_pixels::add_layer_asset::AddLayerAsset;
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4 << 20, maximum_release_bytes: 4 << 20, maximum_depth: 64 };
        let image = semio_image_from_rgba8(512, 512, (0..(1 << 20)).map(|i| (i % 251) as u8).collect());
        let payload = RasterImagePayload::from_owned(image, grant).result.unwrap_or_else(|(error, _)| panic!("{error}")).0;
        let mutation = RasterMutation::AddLayerAsset(AddLayerAsset { asset_id: "large".into(), asset: payload });
        let expected = mutation.encode_op().unwrap();
        let mut cursor = ArtifactPreparedOperationCursor::default();
        let mut bytes = Vec::new();
        for _ in 0..100_000 {
            let mut chunk = [0; 64];
            let step = BlockingTurns::new(1024).turn(grant, |effect| cursor.advance(projected_source(&mutation).unwrap(), &mut chunk, effect)).unwrap().unwrap();
            bytes.extend_from_slice(&chunk[..step.written_bytes]);
            if step.complete { break; }
        }
        assert!(cursor.complete);
        assert_eq!(bytes, expected);
        while !cursor.closed { BlockingTurns::new(1024).turn(grant, |effect| cursor.close(effect)).unwrap().unwrap(); }
        retire_raster_value_cold(mutation).unwrap();
    }

    #[test]
    fn selection_projection_matches_authored_binary() {
        use semio_s_artifact_raster_raster_model::{RasterSelectionSpan, retire_raster_value_cold};
        let authored = RasterMutationDsl::FillRegion { layer_id: "a".into(), target: "pixels".into(), x: 2, y: 3, tolerance: 4, color: vec![0.0, 0.5, 1.0, 1.0], selection: Some(vec![RasterSelectionSpan { start: 2, length: 3, coverage: 255 }, RasterSelectionSpan { start: 8, length: 2, coverage: 127 }]) };
        let expected = authored.encode_op().unwrap();
        let mutation = super::super::receive_decoded_mutation(authored).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
        let mut cursor = ArtifactPreparedOperationCursor::default();
        let mut bytes = Vec::new();
        for _ in 0..4096 {
            let mut chunk = [0; 64];
            let step = BlockingTurns::new(1024).turn(grant, |effect| cursor.advance(projected_source(&mutation).unwrap(), &mut chunk, effect)).unwrap().unwrap();
            bytes.extend_from_slice(&chunk[..step.written_bytes]);
            if step.complete { break; }
        }
        assert!(cursor.complete);
        assert_eq!(bytes, expected);
        while !cursor.closed { BlockingTurns::new(1024).turn(grant, |effect| cursor.close(effect)).unwrap().unwrap(); }
        retire_raster_value_cold(mutation).unwrap();
    }

    #[test]
    fn create_layer_projection_matches_authored_binary() {
        use semio_s_artifact_raster_raster_model::{RasterLayerNode, RasterTransform, retire_raster_value_cold};
        use semio_s_artifact_raster_raster_mutations_layers::create_layer::CreateLayer;
        let mutation = RasterMutation::CreateLayer(CreateLayer { parent_id: None, index: 0, layer: Box::new(RasterLayerNode::Pixel { id: "a".into(), name: "Layer".into(), visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, width: Some(4), height: Some(3), image_key: None, content: None, style: None }) });
        let expected = mutation.encode_op().unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
        let mut cursor = ArtifactPreparedOperationCursor::default();
        let mut bytes = Vec::new();
        for _ in 0..4096 {
            let mut chunk = [0; 64];
            let step = BlockingTurns::new(1024).turn(grant, |effect| cursor.advance(projected_source(&mutation).unwrap(), &mut chunk, effect)).unwrap().unwrap();
            bytes.extend_from_slice(&chunk[..step.written_bytes]);
            if step.complete { break; }
        }
        assert!(cursor.complete);
        assert_eq!(bytes, expected);
        while !cursor.closed { BlockingTurns::new(1024).turn(grant, |effect| cursor.close(effect)).unwrap().unwrap(); }
        retire_raster_value_cold(mutation).unwrap();
    }

    #[test]
    fn nested_projections_match_authored_binary() {
        use semio_s_artifact_raster_raster_model::{RasterLayerMask, RasterLayerNode, RasterOwnedMap, RasterPixelContent, RasterTransform, retire_raster_value_cold};
        use semio_s_artifact_raster_raster_mutations_layers::create_layer::CreateLayer;
        use semio_s_artifact_raster_raster_mutations_pixels::{change_layer_mask::ChangeLayerMask, change_layer_pixels::ChangeLayerPixels};
        let transform = RasterTransform { x: 4.0, y: -2.0, ..Default::default() };
        let mask = RasterLayerMask { enabled: true, linked: false, invert: true, width: Some(4), height: Some(3), image_key: None, transform: transform.clone() };
        let mutations = vec![
            RasterMutation::ChangeLayerMask(ChangeLayerMask { layer_id: "a".into(), expected: None, mask: Some(mask.clone()) }),
            RasterMutation::ChangeLayerMask(ChangeLayerMask { layer_id: "a".into(), expected: Some(mask), mask: None }),
            RasterMutation::ChangeLayerPixels(ChangeLayerPixels { layer_id: "a".into(), expected_image_key: Some("before".into()), content: RasterPixelContent { image_key: Some("after".into()), width: Some(4), height: Some(3) }, transform: Some(transform.clone()) }),
            RasterMutation::CreateLayer(CreateLayer { parent_id: None, index: 0, layer: Box::new(RasterLayerNode::Adjustment { id: "adjust".into(), name: "Adjustment".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform, adjustment_kind: "levels".into(), params: RasterOwnedMap::new() }) }),
        ];
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 };
        for mutation in mutations {
            let expected = mutation.encode_op().unwrap();
            let mut cursor = ArtifactPreparedOperationCursor::default();
            let mut bytes = Vec::new();
            for _ in 0..4096 {
                let mut chunk = [0; 64];
                let step = BlockingTurns::new(1024).turn(grant, |effect| cursor.advance(projected_source(&mutation).unwrap(), &mut chunk, effect)).unwrap().unwrap();
                bytes.extend_from_slice(&chunk[..step.written_bytes]);
                if step.complete { break; }
            }
            assert!(cursor.complete);
            assert_eq!(bytes, expected);
            while !cursor.closed { BlockingTurns::new(1024).turn(grant, |effect| cursor.close(effect)).unwrap().unwrap(); }
            retire_raster_value_cold(mutation).unwrap();
        }
    }
}
