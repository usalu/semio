/// 🎨 Submits a cropped replacement against the actual innermost parent.
pub(super) fn close_canvas_group(
    context: &super::GpuContext,
    attachments: &GroupAttachments,
    group: semio_ui_draw_contract::GroupAlpha,
    level: usize,
) -> Result<(), String> {
    let source = attachments.targets.get(level).and_then(Option::as_ref).ok_or("prepared group source was missing")?;
    let bounds = group.bounds;
    let scale = context.dpr;
    let (width, height) = (context.width, context.height);
    let x = ((bounds.x as f32 * scale) as u32).min(width);
    let y = ((bounds.y as f32 * scale) as u32).min(height);
    let w = if bounds.w == 0 { 0 } else { ((bounds.w as f32 * scale).round() as u32).max(1) };
    let h = if bounds.h == 0 { 0 } else { ((bounds.h as f32 * scale).round() as u32).max(1) };
    let w = w.min(width - x);
    let h = h.min(height - y);
    if w == 0 || h == 0 {
        return Ok(());
    }
    let scratch = attachments.scratch.as_ref().ok_or("prepared group backdrop was missing")?;
    let (layout, pipeline) = context.group_blend.as_ref().ok_or("prepared group pipeline was missing")?;
    let (parent_texture, parent_view) = if let Some(parent) = level.checked_sub(1) {
        let target = attachments.targets.get(parent).and_then(Option::as_ref).ok_or("prepared group parent was missing")?;
        (&target.texture, &target.view)
    } else {
        let target = context.composite_color.as_ref().ok_or("prepared group composite was missing")?;
        (&target.texture, target.view())
    };
    let device = &context.roots.device;
    let queue = &context.roots.queue;
    let mut encoder = device.create_command_encoder(&gpu_device::CommandEncoderDescriptor {
        label: Some("prepared_group_blend"),
    });
    context.pipelines.encode_prepared_group_blend(
        device, queue, &mut encoder, source, parent_texture, parent_view,
        scratch.texture.as_ref().ok_or("prepared group backdrop texture was missing")?,
        scratch.view.as_ref().ok_or("prepared group backdrop view was missing")?,
        layout, pipeline, scratch.parameters.as_ref().ok_or("prepared group blend uniform was missing")?,
        semio_ui_draw_contract::ScissorRect { x, y, w, h },
        [scratch.spec.width, scratch.spec.height], group.alpha, group.blend as u32,
    ).map_err(str::to_owned)?;
    queue.submit(encoder.finish()).map_err(|_| "prepared group submission failed".to_owned())?;
    Ok(())
}
