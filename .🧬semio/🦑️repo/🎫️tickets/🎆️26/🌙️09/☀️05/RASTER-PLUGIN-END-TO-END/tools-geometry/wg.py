def edit(p, old, new):
    s=open(p,encoding='utf-8').read()
    assert s.count(old)==1, (p,old,s.count(old))
    open(p,'w',encoding='utf-8').write(s.replace(old,new))
p='⚙️EngineCanvas/🎯️targets/🧊️wgpu/🖌️paint2d/🦀️.rs'
edit(p,'''    let Some(edit) = with_raster_host_mut(&scene.host_id, |host| host.paint_edit().cloned()).flatten() else {
        return Ok(false);
    };''','''    let transformed = flush_paint2d_transform(scene, input)?;
    let Some(edit) = with_raster_host_mut(&scene.host_id, |host| host.paint_edit().cloned()).flatten() else {
        return Ok(transformed);
    };''')
edit(p,'''/** 🖌️ Publishes one paint-2d edit intent exactly''','''/** 🕹️ The modifier keys the move, free transform and crop tools read during a pointer gesture. */
pub fn paint2d_pointer_modifiers(surface_id: &str, shift: bool, ctrl: bool, alt: bool) {
    with_raster_host_mut(surface_id, |host| host.set_pointer_modifiers(shift, ctrl, alt));
}

/** 🕹️ Publishes the committed transform, nudge or crop, if any, and takes it. */
fn flush_paint2d_transform(scene: &UiComponentSceneNode, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    let Some(edit) = with_raster_host_mut(&scene.host_id, |host| host.transform_edit().cloned()).flatten() else {
        return Ok(false);
    };
    write_paint2d_transform(scene, &edit, input)?;
    with_raster_host_mut(&scene.host_id, |host| host.take_transform_edit());
    Ok(true)
}

/** 🕹️ `transformLayer{layerId,controls}`, `transformSelection{layerId,target,controls,filter}`, `nudgeLayer{dx,dy}` or `cropCanvas{x,y,width,height}`. */
fn write_paint2d_transform(scene: &UiComponentSceneNode, edit: &semio_framework_surface::paint::TransformEdit, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<(), semio_ui_action::BoundedActionFault> {
    use semio_framework_surface::paint::TransformEdit;
    const CONTROL_KEYS: [&str; 13] = ["controls", "pivotX", "pivotY", "translateX", "translateY", "scaleX", "scaleY", "rotationDegrees", "skewXDegrees", "skewYDegrees", "flipHorizontal", "flipVertical", "constrainProportions"];
    let mut fields = vec![scene.controller_id.as_str(), edit.action(), "surfaceId", scene.surface_id.as_str()];
    match edit {
        TransformEdit::Layer { layer_id, .. } => {
            fields.extend(["layerId", layer_id.as_str()]);
            fields.extend(CONTROL_KEYS);
        }
        TransformEdit::Selection { layer_id, target, filter, .. } => {
            fields.extend(["layerId", layer_id.as_str(), "target", target.name(), "filter", filter]);
            fields.extend(CONTROL_KEYS);
        }
        TransformEdit::Nudge { .. } => fields.extend(["dx", "dy"]),
        TransformEdit::Crop { .. } => fields.extend(["x", "y", "width", "height"]),
    }
    let bytes = semio_ui_action::checked_action_string_bytes(&fields)?;
    let mut batch = input.reserve_actions(1, bytes)?;
    batch.action(&scene.controller_id, edit.action(), bytes, |builder| {
        builder.begin_object(None)?;
        builder.string(Some("surfaceId"), &scene.surface_id)?;
        let controls = match edit {
            TransformEdit::Layer { layer_id, controls } => {
                builder.string(Some("layerId"), layer_id)?;
                Some(controls)
            }
            TransformEdit::Selection { layer_id, target, controls, filter } => {
                builder.string(Some("layerId"), layer_id)?;
                builder.string(Some("target"), target.name())?;
                builder.string(Some("filter"), filter)?;
                Some(controls)
            }
            TransformEdit::Nudge { dx, dy } => {
                builder.number(Some("dx"), *dx)?;
                builder.number(Some("dy"), *dy)?;
                None
            }
            TransformEdit::Crop { x, y, width, height } => {
                for (key, value) in [("x", x), ("y", y), ("width", width), ("height", height)] {
                    builder.number(Some(key), *value)?;
                }
                None
            }
        };
        if let Some(c) = controls {
            builder.begin_object(Some("controls"))?;
            for (key, value) in [("pivotX", c.pivot_x), ("pivotY", c.pivot_y), ("translateX", c.translate_x), ("translateY", c.translate_y), ("scaleX", c.scale_x), ("scaleY", c.scale_y), ("rotationDegrees", c.rotation_degrees), ("skewXDegrees", c.skew_x_degrees), ("skewYDegrees", c.skew_y_degrees)] {
                builder.number(Some(key), value)?;
            }
            for (key, value) in [("flipHorizontal", c.flip_horizontal), ("flipVertical", c.flip_vertical), ("constrainProportions", c.constrain_proportions)] {
                builder.boolean(Some(key), value)?;
            }
            builder.end_container()?;
        }
        builder.end_container()
    })?;
    batch.publish()?;
    Ok(())
}

/** 🖌️ Publishes one paint-2d edit intent exactly''')
p='⚙️EngineCanvas/🎯️targets/🧊️wgpu/🧩️engine-surface-attach/🖌️paint-editor-and-composite/🦀️.rs'
edit(p,'''    let navigator = paint.view_mode == "navigator";
    if cache.view_mode''','''    changed |= host.set_pixel_selection(paint.pixel_selection_json.as_deref());
    let navigator = paint.view_mode == "navigator";
    if cache.view_mode''')
p='🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs'
edit(p,'''            let result = match intent.event {
                SceneIntentEvent::PointerDown { x, y, button, modifiers } => semio_renderer_wgpu_engine_board::paint2d::paint2d_pointer_button_into(''','''            if let SceneIntentEvent::PointerDown { modifiers, .. } | SceneIntentEvent::PointerMove { modifiers, .. } | SceneIntentEvent::PointerUp { modifiers, .. } = &intent.event {
                semio_renderer_wgpu_engine_board::paint2d::paint2d_pointer_modifiers(&scene.host_id, modifiers.shift, modifiers.ctrl || modifiers.meta, modifiers.alt);
            }
            let result = match intent.event {
                SceneIntentEvent::PointerDown { x, y, button, modifiers } => semio_renderer_wgpu_engine_board::paint2d::paint2d_pointer_button_into(''')
