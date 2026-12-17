/// 🧮 Bounds a certified Canvas request by one original frame's retained and work ceilings.
#[cfg(all(not(target_arch="wasm32"),not(target_os="wasi")))]
pub fn bounded_canvas_operator_limits(
    grant:semio_framework_job::RetainedCloneGrant,
    work:u64,
    mut painter:semio_renderer_wgpu_ui_engine::scene_interaction::CanvasMountedPainterSettings,
)->Option<semio_renderer_wgpu_ui_engine::scene_interaction::CanvasMountedProducerLimits>{
    use semio_renderer_wgpu_ui_engine::scene_interaction::CanvasMountedProducerLimits;
    let items=grant.maximum_items.min(4096);
    let bytes=grant.maximum_capacity_bytes.min(grant.maximum_copy_bytes).min(16*1024*1024);
    let depth=grant.maximum_depth.min(128);
    let work=work.min(100_000);
    if items==0||bytes==0||depth==0||work==0||grant.maximum_release_bytes==0||painter.group_depth==0||painter.item_limit==0||painter.byte_limit==0{return None}
    painter.group_depth=painter.group_depth.min(4);
    painter.item_limit=painter.item_limit.min(items);
    painter.byte_limit=painter.byte_limit.min(bytes);
    painter.raster_request_limit=painter.raster_request_limit.min(items).min(1024);
    painter.raster_source_byte_limit=painter.raster_source_byte_limit.min(bytes);
    let mut limits=CanvasMountedProducerLimits{
        source_bytes:bytes,layers:items,rasters:items.min(1024),parse_depth:depth as u8,
        native_demand:Default::default(),native_work:work,layer_batch:items.min(8),painter,
    };
    limits.native_demand.copy_bytes=grant.maximum_copy_bytes.min(65536);
    limits.native_demand.capacity_bytes=0;
    limits.native_demand.release_bytes=grant.maximum_release_bytes.min(1024*1024);
    limits.native_demand.depth=depth;
    Some(limits)
}

/// 🔐 Holds admission until the candidate source witness and disjoint paint loan are both proven.
#[cfg(all(not(target_arch="wasm32"),not(target_os="wasi")))]
fn certified_canvas_settings(_child:&ShellChromeChildCursor)->Option<semio_renderer_wgpu_ui_engine::scene_interaction::CanvasMountedPainterSettings>{None}
