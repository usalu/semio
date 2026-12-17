/// 🚚 Projects the exact mounted lane through the window's bounded page receiver.
pub fn render_mounted_pages<S: semio_plugin::ScenePageSegment>(payload:&str,digest:u64,segments:&[S],bounds:[f64;4],config:&config::DrawingViewerCanvasWindowConfig,view:&semio_plugin::ViewModel) -> UiAssemblyResult<BuiltNode> {
    let requests=semio_plugin::WindowResourceRequests::scene(view,BODY_KEY).ok_or_else(||semio_plugin::PluginAssemblyError::new("drawing.viewer.page-receiver","the window has not advertised a scene page receiver"))?;
    let camera=config.viewport;
    let spine=Canvas2dScene { framing:(!config.framed).then(||semio_plugin::Canvas2dFraming{revision:0,bounds,padding:48.0}),camera_x:camera.x,camera_y:camera.y,zoom:camera.zoom,layers_json:"[]".into(),snapshot:None,tool_run_trace:None,lanes:Vec::new() };
    semio_plugin::canvas2d_surface_from_borrowed_pages(SURFACE_ID,spine,payload,digest,segments,semio_plugin::surface_name(view.locale,"Drawing canvas","Zeichenfläche"),None,&requests)
}
