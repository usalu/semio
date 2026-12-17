//! 🔗 Borrows a complete pair of Viewer lanes under one source and build.
use crate::owned_lane::{LaneView,OwnedLane};
use semio_s_artifact_draw_drawing_scene::identity::SceneIdentity;

pub(crate) struct ViewerLanePairView<'a> {
    pub layers: LaneView<'a>,
    pub raster_sources: LaneView<'a>,
}

/// 🔒 Returns both lane views together only when distinct owners match one complete build.
pub(crate) fn viewer_lane_pair<'a>(source: SceneIdentity, build: u64, layers: &'a OwnedLane, raster_sources: &'a OwnedLane) -> Option<ViewerLanePairView<'a>> {
    if std::ptr::eq(layers, raster_sources) { return None; }
    let layers = layers.view(source, build)?;
    let raster_sources = raster_sources.view(source, build)?;
    Some(ViewerLanePairView { layers, raster_sources })
}
