/// 🚚 Publishes layers and their raster sources through the same bounded page receiver.
pub fn render_mounted_lanes<S: semio_plugin::ScenePageSegment, P: semio_plugin::ScenePageSource + ?Sized>(
    lanes: &[semio_plugin::BorrowedCanvas2dLane<'_, S, P>],
    bounds: [f64;4],
    config: &config::DrawingViewerCanvasWindowConfig,
    view: &semio_plugin::ViewModel,
) -> UiAssemblyResult<BuiltNode> {
    let requests = semio_plugin::WindowResourceRequests::scene(view, BODY_KEY)
        .ok_or_else(|| semio_plugin::PluginAssemblyError::new("drawing.viewer.page-receiver", "the window has not advertised a scene page receiver"))?;
    let camera = config.viewport;
    let mut spine = Canvas2dScene::base(camera.x, camera.y, camera.zoom, "[]".into());
    spine.framing = (!config.framed).then(|| semio_plugin::Canvas2dFraming { revision: 0, bounds, padding: 48.0 });
    semio_plugin::canvas2d_surface_from_borrowed_lanes(SURFACE_ID, spine, lanes, semio_plugin::surface_name(view.locale, "Drawing canvas", "Zeichenfläche"), None, &requests)
}
