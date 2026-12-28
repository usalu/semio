//! 🫧️ The live preview of an uncommitted filter draft: the document as the commit would leave it. Nothing is written, so a
//! newer draft simply replaces the preview and cancelling the draft removes it.

use semio_framework_pixels::RasterImage;
use semio_framework_value::DslValue;
use semio_s_artifact_raster_raster_diff::{canvas, painted, painted_diff};
use semio_s_artifact_raster_raster_editor_commands::commands::apply_filter::{apply_filter_leaf, ApplyFilter};
use semio_s_artifact_raster_raster_editor_controls::{preview_compose, preview_factor, preview_proxy};
use semio_s_artifact_raster_raster_editor_session::config::{filter_draft_active, RasterConfig};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{find_layer, RasterLayerNode};
use semio_s_artifact_raster_raster_mutations::RasterMutation;
use semio_s_artifact_raster_raster_mutations_pixels::apply_filter as leaf_kind;
use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::selection_mask;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

/// 🔮️ The session filter draft applied to the one selected pixel layer: `None` without a draft, for another selection, or
/// where the leaf would be refused or change nothing. The answer is the caller's to retire. Up to the preview pixel bound it runs the very leaf the commit
/// writes, so what is previewed is what is applied; a larger image is filtered on a reduced proxy by the same kernel.
pub fn draft_preview(selected: &[String], document: &RasterSnapshot, config: &RasterConfig) -> Option<RasterSnapshot> {
    let [layer_id] = selected else { return None };
    if !filter_draft_active(&config.filter_kind, config.filter_params()) {
        return None;
    }
    let RasterLayerNode::Pixel { image_key: Some(key), .. } = find_layer(&document.layers, layer_id)? else { return None };
    let image = document.assets.get(key)?.local_owner::<SemioImageSnapshot>()?;
    let factor = preview_factor(image.width, image.height);
    let payload = ApplyFilter { layer_id: layer_id.clone(), filter: config.filter_kind.clone(), params: config.filter_params().clone(), press: None };
    let RasterMutation::ApplyFilter(leaf) = apply_filter_leaf(&payload, document, config).ok()? else { return None };
    if factor != 1 && leaf.filter == "decontaminate" {
        return None;
    }
    let outcome = if factor == 1 { leaf_kind::diff(&leaf, document) } else { proxy_diff(leaf, factor, document)? };
    let (diff, _) = outcome.into_parts();
    let preview = semio_os_kernel::apply_diff_cold(&diff, document).ok();
    <semio_s_artifact_raster_raster_diff::RasterDiff as semio_os_kernel::MutationDiff<RasterSnapshot>>::retire_cold(diff);
    preview
}

/// 🔍️ The diff of `leaf` computed on the image reduced by `factor`: every radius shrinks with it, the selection stays at
/// full resolution.
fn proxy_diff(mut leaf: leaf_kind::ApplyFilter, factor: u32, document: &RasterSnapshot) -> Option<semio_os_kernel::MutationOutcome<semio_s_artifact_raster_raster_diff::RasterDiff>> {
    if leaf.filter == "blur" {
        let radius = leaf_kind::amount(&leaf)?;
        if radius > 0.0 {
            leaf.params = leaf_kind::amount_params((radius / f64::from(factor)).round().max(1.0));
        }
    }
    if leaf.filter == "gaussianBlur" {
        leaf.params = leaf_kind::amount_params(leaf_kind::amount(&leaf)? / f64::from(factor));
    }
    if leaf.filter == "unsharpMask" {
        let (amount, radius, threshold) = leaf_kind::unsharp(&leaf.params)?;
        leaf.params = DslValue::Object(vec![("amount".into(), DslValue::uint(u64::from(amount))), ("radius".into(), DslValue::float((radius / f64::from(factor)).max(0.1))), ("threshold".into(), DslValue::uint(u64::from(threshold)))]);
    }
    let canvas = canvas(&leaf.layer_id, "pixels", document).ok()?;
    let (width, height) = (canvas.source.width, canvas.source.height);
    let rgba = &canvas.source.frames.first()?.rgba8;
    let coverage = match &leaf.selection {
        Some(spans) => Some(selection_mask(spans, rgba.len() / 4)?),
        None => None,
    };
    let (samples, columns, rows) = preview_proxy(rgba, width, height, factor);
    let filtered = leaf_kind::filtered_pixels(&leaf, RasterImage { width: columns, height: rows, pixels: samples }, None).ok()?;
    let composed = preview_compose(rgba, width, &filtered, factor, coverage.as_deref());
    Some(painted_diff(painted(canvas, composed, &leaf.layer_id), document, &leaf.layer_id, "pixels", None))
}
