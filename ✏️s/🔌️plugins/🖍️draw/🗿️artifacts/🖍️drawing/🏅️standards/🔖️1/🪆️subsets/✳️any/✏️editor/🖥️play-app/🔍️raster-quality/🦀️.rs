//! 🔍️ Selects a bounded Draw raster tier from mounted geometry and measured Canvas panes.

use semio_plugin::VIEW_CONTEXT_WINDOW_INSTANCES;
use semio_framework_value::paged::Utf8Text;
use semio_s_artifact_draw_drawing_geometry::multiply;
use semio_s_artifact_draw_drawing_model::FillStyle;
use semio_s_artifact_draw_drawing_scene::{preparation::{id_order::{ID_ORDER_CAPACITY, IdOrder}, DocumentSceneContent, RasterDetailSelection}, raster::RasterSceneAsset};

use semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene;
use semio_s_artifact_draw_drawing_scene_mounted::{BASE_RASTER_SIDE as BASE_SIDE, DETAIL_RASTER_SIDE as DETAIL_SIDE};

/// 📏️ Converts committed CSS zoom to projected device pixels per drawing unit.
fn physical_zoom(zoom: f64, dpr: f64) -> Option<f64> {
    let density = zoom * dpr;
    (zoom > 0.0 && dpr > 0.0 && density.is_finite() && density > 0.0).then_some(density)
}

#[derive(Clone, Copy)]
pub(super) struct RasterPane {
    density: f64,
    bounds: Option<[f64; 4]>,
}

impl RasterPane {
    pub(super) fn measured(center: Option<[f64; 2]>, css: [f64; 2], zoom: f64, dpr: f64) -> Option<Self> {
        let density = physical_zoom(zoom, dpr)?;
        let bounds = center.and_then(|[x, y]| {
            let [w, h] = css.map(|side| side * 0.5 / zoom + 1.0 / density);
            let bounds = [x - w, y - h, x + w, y + h];
            valid_bounds(bounds).then_some(bounds)
        });
        Some(Self { density, bounds })
    }

    fn projected_density(self, bounds: Option<[f64; 4]>) -> Option<f64> {
        let overlaps = match (self.bounds, bounds.filter(|bounds| valid_bounds(*bounds))) {
            (Some([l, t, r, b]), Some([left, top, right, bottom])) => l <= right && r >= left && t <= bottom && b >= top,
            _ => true,
        };
        overlaps.then_some(self.density)
    }
}

fn valid_bounds([left, top, right, bottom]: [f64; 4]) -> bool {
    [left, top, right, bottom].into_iter().all(f64::is_finite) && left <= right && top <= bottom
}

fn pane_batches(panes: impl Iterator<Item = RasterPane>) -> impl Iterator<Item = [Option<RasterPane>; VIEW_CONTEXT_WINDOW_INSTANCES]> {
    let mut panes = panes.fuse().peekable();
    std::iter::from_fn(move || {
        panes.peek()?;
        Some(std::array::from_fn(|_| panes.next()))
    })
}

fn image_needs_detail(zoom: f64, source: [u32; 2], samples: [u32; 2], crop: Option<[f64; 4]>, extent: [f64; 2], transform: [f64; 6]) -> bool {
    let source_side = source[0].max(source[1]);
    if source_side <= BASE_SIDE || source.contains(&0) || samples.contains(&0) || !zoom.is_finite() || zoom <= 0.0 {
        return false;
    }
    let limit = u64::from(DETAIL_SIDE.min(source_side));
    let detail = source.map(|axis| (u64::from(axis) * limit / u64::from(source_side)).max(1));
    let shown = crop.map_or(source.map(f64::from), |[_, _, width, height]| [width, height]);
    let [a, b, c, d, _, _] = transform;
    let [width, height] = extent;
    [width * a.hypot(b), height * c.hypot(d)]
        .into_iter()
        .enumerate()
        .any(|(axis, world)| u64::from(samples[axis]) < detail[axis]
            && shown[axis] > 0.0
            && world * zoom > shown[axis] * f64::from(samples[axis]) / f64::from(source[axis]))
}

fn raster_needs_detail(
    zoom: f64,
    source: &RasterSceneAsset,
    crop: Option<[f64; 4]>,
    extent: [f64; 2],
    transform: [f64; 6],
) -> bool {
    image_needs_detail(zoom, source.extent(), [source.image.width, source.image.height], crop, extent, transform)
}

pub(super) fn raster_details(scene: &PreparedScene, panes: impl Iterator<Item = RasterPane>) -> RasterDetailSelection {
    let plan = &scene.plan;
    let mut selection = RasterDetailSelection::empty();
    let mut order = IdOrder::EMPTY;
    order.fill_indices(plan.assets.iter().take(ID_ORDER_CAPACITY).enumerate().filter_map(|(ordinal, asset)| {
        let [width, height] = asset.extent();
        (width.max(height) > BASE_SIDE).then_some(ordinal as u16)
    }), |ordinal| plan.assets[ordinal].id.as_str());
    if order.is_empty() {
        return selection;
    }
    for batch in pane_batches(panes) {
        let density = |bounds| batch.iter().flatten().filter_map(|pane| pane.projected_density(bounds)).reduce(f64::max);
        for (index, node) in plan.nodes.iter().enumerate() {
            if !node.visible || node.opacity <= 0.0 {
                continue;
            }
            let bounds = || if node.groups.iter().any(|group| group.effect.is_some()) {
                None
            } else {
                scene.geometry.get(index).and_then(|geometry| geometry.geometry_bounds)
            };
            if let DocumentSceneContent::Image { asset, width, height, crop } = &node.content {
                let Ok(ordinal) = order.search(asset, |ordinal| plan.assets[ordinal].id.as_str()) else { continue };
                if selection.contains(ordinal) {
                    continue;
                }
                if let Some(zoom) = density(bounds()) {
                    if raster_needs_detail(zoom, &plan.assets[ordinal], *crop, [*width, *height], node.transform) {
                        selection.insert(ordinal);
                    }
                }
                continue;
            }
            for (index, paint) in node.content.paint_styles().into_iter().enumerate() {
                let Some(FillStyle::Pattern { asset, width, height, transform }) = paint else { continue };
                let Ok(ordinal) = order.search_by(|ordinal| {
                    let key = (0..asset.text_chunk_count()).filter_map(|index| asset.text_chunk(index)).flat_map(str::bytes);
                    plan.assets[ordinal].id.bytes().cmp(key)
                }) else { continue };
                if selection.contains(ordinal) {
                    continue;
                }
                let bounds = if index == 0 { bounds() } else { None };
                let Some(zoom) = density(bounds) else { continue };
                if raster_needs_detail(zoom, &plan.assets[ordinal], None, [*width, *height], multiply(node.transform, *transform)) {
                    selection.insert(ordinal);
                }
            }
        }
    }
    selection
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize)]
    struct Case {
        name: String,
        source: [u32; 2],
        samples: [u32; 2],
        crop: Option<[f64; 4]>,
        extent: [f64; 2],
        transform: [f64; 6],
        tile: Option<[f64; 6]>,
        zoom: f64,
        dpr: Option<f64>,
        panes: Option<Vec<[f64; 6]>>,
        #[serde(rename = "ownerRect")]
        owner_rect: Option<[f64; 4]>,
        #[serde(rename = "unknownBounds", default)]
        unknown_bounds: bool,
        #[serde(rename = "repeatOffscreen", default)]
        repeat_offscreen: usize,
        expected: u32,
    }

    #[derive(serde::Deserialize)]
    struct Fixture {
        cases: Vec<Case>,
    }

    #[test]
    fn raster_density_agrees_with_the_affine_fixture() {
        let fixture: Fixture = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
        for row in fixture.cases {
            let transform = row.tile.map_or(row.transform, |tile| multiply(row.transform, tile));
            let density = match row.panes {
                Some(panes) => {
                    let bounds = (!row.unknown_bounds).then(|| {
                        let [x, y, w, h] = row.owner_rect.unwrap_or([0.0, 0.0, row.extent[0], row.extent[1]]);
                        let [a, b, c, d, tx, ty] = row.transform;
                        [[x, y], [x + w, y], [x, y + h], [x + w, y + h]].into_iter()
                            .map(|[x, y]| [a * x + c * y + tx, b * x + d * y + ty])
                            .fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY],
                                |[l, t, r, b], [x, y]| [l.min(x), t.min(y), r.max(x), b.max(y)])
                    });
                    let expected_reads = panes.len() + row.repeat_offscreen;
                    let reads = std::cell::Cell::new(0);
                    let panes = std::iter::repeat_n([5000.0, 64.0, 100.0, 100.0, 1.0, 3.0], row.repeat_offscreen)
                        .chain(panes).inspect(|_| reads.set(reads.get() + 1))
                        .filter_map(|[x, y, w, h, zoom, dpr]| RasterPane::measured(Some([x, y]), [w, h], zoom, dpr));
                    let density = pane_batches(panes).flat_map(|batch| batch.into_iter().flatten())
                        .filter_map(|pane| pane.projected_density(bounds)).reduce(f64::max);
                    assert_eq!(reads.get(), expected_reads, "{}", row.name);
                    density
                }
                None => row.dpr.and_then(|dpr| physical_zoom(row.zoom, dpr)),
            };
            let side = if density.is_some_and(|zoom|
                image_needs_detail(zoom, row.source, row.samples, row.crop, row.extent, transform)) {
                DETAIL_SIDE
            } else {
                BASE_SIDE
            };
            assert_eq!(side, row.expected, "{}", row.name);
        }
    }
}
