/// 🧩 A segment digest prepared incrementally with its immutable scene lane.
pub trait ScenePageSegment {
    fn start(&self) -> usize;
    fn end(&self) -> usize;
    fn digest(&self) -> u64;
}

/// 📏 Maximum segment count admitted by the bounded Canvas2d page tree.
pub fn canvas2d_borrowed_page_segment_limit() -> usize {
    TREE_WINDOW_BODY_NODE_BUDGET.saturating_sub(2 + WindowResourceRequests::image_page_nodes()).min(UI_BUILT_CHILDREN_MAX)
}

/// 🚚 Publishes one bounded page of an already authenticated, borrowed Canvas2d lane.
/// The caller retains the exact immutable lane and its original segment digests until the returned tree is consumed.
pub fn canvas2d_surface_from_borrowed_pages<S: ScenePageSegment>(id: &str, mut spine: semio_ui_scene::Canvas2dScene, payload: &str, digest: u64, segments: &[S], name: &str, description: Option<&str>, requests: &WindowResourceRequests<'_>) -> UiAssemblyResult<BuiltNode> {
    let lane = semio_ui_scene::Canvas2dSceneLane::Layers;
    let key = lane.body_key();
    if id.is_empty() || requests.window_id.is_empty() || id.len() > UI_TEXT_MAX_BYTES || requests.window_id.len() > UI_TEXT_MAX_BYTES || payload.is_empty() || spine.tool_run_trace.is_some() || !spine.lanes.is_empty() || !(spine.layers_json.is_empty() || spine.layers_json == "[]") {
        return Err(ui_assembly_error("scene-resource.borrowed-owner"));
    }
    let length = u32::try_from(payload.len()).map_err(|_| ui_assembly_error("scene-resource.size"))?;
    if segments.is_empty() || segments.len() > canvas2d_borrowed_page_segment_limit() { return Err(ui_assembly_error("scene-resource.metadata-capacity")); }
    let mut previous = 0;
    for segment in segments {
        let start = segment.start(); let end = segment.end();
        if start != previous || end <= start || end > payload.len() || end - start > window_resource::WINDOW_RESOURCE_MAX_BYTES || !payload.is_char_boundary(start) || !payload.is_char_boundary(end) {
            return Err(ui_assembly_error("scene-resource.segment"));
        }
        previous = end;
    }
    if previous != payload.len() { return Err(ui_assembly_error("scene-resource.segment")); }
    spine.layers_json = "[]".into();
    spine.lanes.push(semio_ui_scene::SceneLaneRef { lane: lane.name().into(), bytes: length, hash: format!("{digest:016x}") });
    let props = semio_ui_scene::encode(SurfaceKind::Canvas2d, &spine).map_err(|error| ui_assembly_error_because("scene-surface.encode", error))?;
    let resource = |index:usize, segment:&S| {
        let owner = format!("{id}/{key}/{index}");
        window_resource::WindowResource { owner: window_resource::WindowResource::owner_digest(requests.window_id, &owner), digest: segment.digest(), bytes: (segment.end() - segment.start()) as u32 }
    };
    let active = requests.requests.iter().filter(|request| request.body_key == requests.body_key && request.open.is_none() && request.rows == 1)
        .find_map(|request| segments.iter().enumerate().find(|(index, segment)| resource(*index, segment).request_key() == request.node_key).map(|(index, _)| (index, request.offset)))
        .unwrap_or((0, 1));
    let mut children = Vec::with_capacity(segments.len());
    for (index, segment) in segments.iter().enumerate() {
        let resource = resource(index, segment);
        let page = window_resource::WindowResourcePage { resource, index: if active.0 == index { active.1.clamp(1, resource.pages()) } else { 1 } };
        let child = if active.0 == index {
            paged_text_carrier(&page.key(), page.text(&payload[segment.start()..segment.end()]).ok_or_else(|| ui_assembly_error("scene-resource.page"))?)?
        } else {
            column().try_id(page.key()).map_err(|_| ui_assembly_error("scene-resource.id"))?.try_build().map_err(|_| ui_assembly_error("scene-resource.build"))?
        };
        children.push(child);
    }
    let carrier = column().try_id(key).map_err(|_| ui_assembly_error("scene-resource.lane"))?.try_children(children).map_err(|_| ui_assembly_error("scene-resource.segments"))?.try_build().map_err(|_| ui_assembly_error("scene-resource.build"))?;
    let surface = surface(props).try_id(id).map_err(|_| ui_assembly_error("scene-surface.id"))?.try_label(name).map_err(|_| ui_assembly_error("scene-surface.label"))?;
    let surface = match description { Some(description) => surface.try_describe(description).map_err(|_| ui_assembly_error("scene-surface.description"))?, None => surface };
    surface.try_children(vec![carrier]).map_err(|_| ui_assembly_error("scene-surface.lanes"))?.try_build().map_err(|_| ui_assembly_error("scene-surface.build"))
}
