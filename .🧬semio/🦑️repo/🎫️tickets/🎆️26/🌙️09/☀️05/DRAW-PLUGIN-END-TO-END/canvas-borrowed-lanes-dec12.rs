/// 🧷 An immutable, already authenticated Canvas2d lane and its funded page table.
pub struct BorrowedCanvas2dLane<'a, S: ScenePageSegment, P: ScenePageSource + ?Sized> {
    pub lane: semio_ui_scene::Canvas2dSceneLane,
    pub payload: &'a P,
    pub digest: u64,
    pub segments: &'a [S],
}

/// 🚚 Publishes requested pages from one or two independently authenticated lanes.
/// The caller binds all lane owners to the same immutable visual generation until consumption.
pub fn canvas2d_surface_from_borrowed_lanes<S: ScenePageSegment, P: ScenePageSource + ?Sized>(id: &str, mut spine: semio_ui_scene::Canvas2dScene, lanes: &[BorrowedCanvas2dLane<'_, S, P>], name: &str, description: Option<&str>, requests: &WindowResourceRequests<'_>) -> UiAssemblyResult<BuiltNode> {
    if let [lane] = lanes {
        return canvas2d_surface_from_borrowed_pages(id, spine, lane.lane, lane.payload, lane.digest, lane.segments, name, description, requests);
    }
    if lanes.len() != 2 || lanes[0].lane == lanes[1].lane || !lanes.iter().any(|lane| lane.lane == semio_ui_scene::Canvas2dSceneLane::Layers) || !lanes.iter().any(|lane| lane.lane == semio_ui_scene::Canvas2dSceneLane::RasterSources) || id.is_empty() || requests.window_id.is_empty() || id.len() > UI_TEXT_MAX_BYTES || requests.window_id.len() > UI_TEXT_MAX_BYTES || !(spine.layers_json.is_empty() || spine.layers_json == "[]") || spine.tool_run_trace.is_some() || spine.raster_sources_json.is_some() || !spine.lanes.is_empty() {
        return Err(ui_assembly_error("scene-resource.borrowed-owner"));
    }
    let overlay_key = semio_ui_scene::Canvas2dSceneLane::OverlayLayers.body_key();
    let overlay = spine.overlay_layers_json.take().filter(|layers| !(layers.is_empty() || layers == "[]")).map(|layers| <semio_ui_scene::Canvas2dScene as semio_ui_scene::SceneDoc>::carrier_text(overlay_key, &layers));
    let inline_nodes = overlay.as_deref().map_or(0, paged_text_carrier_nodes);
    let mut total = 1usize.saturating_add(inline_nodes);
    for lane in lanes {
        if lane.payload.byte_len() == 0 || lane.segments.is_empty() { return Err(ui_assembly_error("scene-resource.borrowed-owner")); }
        let length = u32::try_from(lane.payload.byte_len()).map_err(|_| ui_assembly_error("scene-resource.size"))?;
        total = total.saturating_add(lane.segments.len());
        if total > canvas2d_borrowed_page_segment_limit() { return Err(ui_assembly_error("scene-resource.metadata-capacity")); }
        let mut previous = 0;
        for segment in lane.segments {
            let start = segment.start(); let end = segment.end();
            if start != previous || end <= start || end > lane.payload.byte_len() || end - start > window_resource::WINDOW_RESOURCE_MAX_BYTES || !lane.payload.is_text_boundary(start) || !lane.payload.is_text_boundary(end) { return Err(ui_assembly_error("scene-resource.segment")); }
            previous = end;
        }
        if previous != lane.payload.byte_len() { return Err(ui_assembly_error("scene-resource.segment")); }
        spine.lanes.push(semio_ui_scene::SceneLaneRef { lane: lane.lane.name().into(), bytes: length, hash: format!("{:016x}", lane.digest) });
    }
    let props = semio_ui_scene::encode(SurfaceKind::Canvas2d, &spine).map_err(|error| ui_assembly_error_because("scene-surface.encode", error))?;
    let resource = |lane: &BorrowedCanvas2dLane<'_, S, P>, index: usize, segment: &S| {
        let owner = format!("{id}/{}/{index}", lane.lane.body_key());
        window_resource::WindowResource { owner: window_resource::WindowResource::owner_digest(requests.window_id, &owner), digest: segment.digest(), bytes: (segment.end() - segment.start()) as u32 }
    };
    let active = requests.requests.iter().filter(|request| request.body_key == requests.body_key && request.open.is_none() && request.rows == 1)
        .find_map(|request| lanes.iter().enumerate().find_map(|(which, lane)| lane.segments.iter().enumerate().find(|(index, segment)| resource(lane, *index, segment).request_key() == request.node_key).map(|(index, _)| (which, index, request.offset))))
        .unwrap_or((0, 0, 1));
    let mut carriers = Vec::with_capacity(2 + usize::from(overlay.is_some()));
    if let Some(overlay) = &overlay { carriers.push(paged_text_carrier(overlay_key, overlay)?); }
    for (which, lane) in lanes.iter().enumerate() {
        let mut children = Vec::with_capacity(lane.segments.len());
        for (index, segment) in lane.segments.iter().enumerate() {
            let resource = resource(lane, index, segment);
            let selected = active.0 == which && active.1 == index;
            let page = window_resource::WindowResourcePage { resource, index: if selected { active.2.clamp(1, resource.pages()) } else { 1 } };
            let child = if selected {
                let start = segment.start();
                let range = page.text_range(segment.end() - start, |offset| lane.payload.is_text_boundary(start + offset)).ok_or_else(|| ui_assembly_error("scene-resource.page"))?;
                let text = lane.payload.page_text(start + range.start..start + range.end).ok_or_else(|| ui_assembly_error("scene-resource.page"))?;
                paged_text_carrier(&page.key(), &text)?
            } else {
                column().try_id(page.key()).map_err(|_| ui_assembly_error("scene-resource.id"))?.try_build().map_err(|_| ui_assembly_error("scene-resource.build"))?
            };
            children.push(child);
        }
        carriers.push(column().try_id(lane.lane.body_key()).map_err(|_| ui_assembly_error("scene-resource.lane"))?.try_children(children).map_err(|_| ui_assembly_error("scene-resource.segments"))?.try_build().map_err(|_| ui_assembly_error("scene-resource.build"))?);
    }
    let surface = surface(props).try_id(id).map_err(|_| ui_assembly_error("scene-surface.id"))?.try_label(name).map_err(|_| ui_assembly_error("scene-surface.label"))?;
    let surface = match description { Some(description) => surface.try_describe(description).map_err(|_| ui_assembly_error("scene-surface.description"))?, None => surface };
    surface.try_children(carriers).map_err(|_| ui_assembly_error("scene-surface.lanes"))?.try_build().map_err(|_| ui_assembly_error("scene-surface.build"))
}
