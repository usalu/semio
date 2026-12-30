//! ✒️ Freehand ink and crop-by-drag on the page canvas: the gestures of the armed pen and crop tools, their overlay previews and their keyboard equivalents.
//! [Pointer events](https://www.w3.org/TR/pointerevents3/)

use super::*;

//#region ✒️Drawing
pub const INK_MODE: &str = "ink";
pub const CROP_MODE: &str = "crop";
pub const SIGNATURE_MODE: &str = "signature";
/// 📏️ Screen pixels between two kept stroke samples.
const STROKE_SPACING: f64 = 1.0;
/// 🧢️ Most samples a stroke keeps; a longer one is thinned to every second sample.
const STROKE_SAMPLE_LIMIT: usize = 800;
/// 📏️ Smallest crop rectangle in canvas units.
const CROP_MINIMUM: f64 = 4.0;

fn clamped(clip: [f64; 4], [x, y]: [f64; 2]) -> [f64; 2] {
    [x.clamp(clip[0], clip[0] + clip[2]), y.clamp(clip[1], clip[1] + clip[3])]
}

fn page_clip(sheet: &PageSheet, page: usize) -> Option<[f64; 4]> {
    sheet.viewport(page).map(PageViewport::clip_rect)
}

fn extend(gesture: &mut Gesture, pointer: &Pointer, clip: [f64; 4]) {
    let zoom = if pointer.zoom > 0.0 { pointer.zoom } else { 1.0 };
    let samples = if pointer.trail.is_empty() { vec![[pointer.x, pointer.y]] } else { pointer.trail.clone() };
    for sample in samples {
        let next = clamped(clip, sample).map(|value| (value * 100.0).round() / 100.0);
        if gesture.points.last().is_none_or(|last| (next[0] - last[0]).hypot(next[1] - last[1]) * zoom >= STROKE_SPACING) {
            gesture.points.push(next);
        }
    }
    while gesture.points.len() > STROKE_SAMPLE_LIMIT {
        let mut index = 0;
        gesture.points.retain(|_| {
            index += 1;
            index % 2 == 1
        });
    }
}

fn ordered([x0, y0]: [f64; 2], [x1, y1]: [f64; 2]) -> [f64; 4] {
    [x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)]
}

/// 🖊️ Whether `placement` arms the pen: freehand ink or a drawn signature.
pub fn draws(placement: &str) -> bool {
    placement == INK_MODE || placement == SIGNATURE_MODE
}

/// ✒️ The `create-annotation` arguments of one finished stroke: its samples in the page's user space, the pen width and colour.
pub fn ink_call(sheet: &PageSheet, page: usize, kind: &str, points: &[[f64; 2]], settings: &ToolSettings) -> Option<(&'static str, semio_framework_value::DslValue)> {
    let viewport = sheet.viewport(page)?;
    let mut user: Vec<(f64, f64)> = points.iter().map(|[x, y]| viewport.user_point(*x, *y)).collect();
    if let [(x, y)] = user[..] {
        user.push((x + 0.1, y));
    }
    if user.is_empty() {
        return None;
    }
    let extra = user.iter().map(|(x, y)| format!("{:.2},{:.2}", x, y)).collect::<Vec<_>>().join(",");
    let [red, green, blue] = settings.ink_rgb();
    let object = if kind == SIGNATURE_MODE { SIGNATURE_MODE } else { INK_MODE };
    Some(("create-annotation", semio_framework_value::DslValue::from(json!({ "page": page_number(page), "object": object, "extra": extra, "width": settings.ink_width, "red": red, "green": green, "blue": blue }))))
}

/// 🎬️ While presenting, a primary press moves on by one row, with shift back; nothing else touches the view or the document.
pub fn presentation_step(snapshot: &PdfSnapshot, view: &ViewState, tool: &str, pointer: &Pointer) -> Option<PointerStep> {
    if !ToolSettings::decode(&view.tools).presenting {
        return None;
    }
    if tool != "canvasPointerDown" || pointer.button != 0.0 {
        return Some(PointerStep::default());
    }
    let intent = if pointer.shift { ViewIntent::PreviousPage } else { ViewIntent::NextPage };
    let next = reduce_view(snapshot, view, &intent, (1.0, 1.0), &[]);
    Some(PointerStep { view: (next.page != view.page).then_some(next), ..Default::default() })
}

/// 🖱️ One pointer tool run while the pen or the crop tool is armed; `None` for every other state.
pub(super) fn tool_step<'a>(sheet: impl FnOnce() -> &'a PageSheet, view: &ViewState, tool: &str, pointer: &Pointer) -> Option<PointerStep> {
    if !draws(&view.placement) && view.placement != CROP_MODE {
        return None;
    }
    let sheet = sheet();
    let next = |change: &dyn Fn(&mut ViewState)| {
        let mut next = view.clone();
        change(&mut next);
        (next != *view).then_some(next)
    };
    let open = Gesture::decode(&view.gesture).filter(|gesture| matches!(gesture.kind, GestureKind::Ink | GestureKind::Crop));
    Some(match (tool, open) {
        ("canvasPointerDown", _) if pointer.button == 0.0 => {
            let Some(page) = sheet.page_at(pointer.x, pointer.y) else { return Some(PointerStep::default()) };
            let kind = if draws(&view.placement) { GestureKind::Ink } else { GestureKind::Crop };
            let gesture = Gesture { handle: page, points: vec![[pointer.x, pointer.y]], ..Gesture::new(kind, sheet, pointer, Vec::new()) };
            PointerStep { view: next(&|view| view.gesture = gesture.encode()), ..Default::default() }
        }
        ("canvasPointerMove", Some(mut gesture)) => {
            let clip = page_clip(sheet, gesture.handle)?;
            drag(&mut gesture, pointer);
            if gesture.kind == GestureKind::Ink {
                extend(&mut gesture, pointer, clip);
            } else {
                gesture.at = clamped(clip, gesture.at);
            }
            PointerStep { view: next(&|view| view.gesture = gesture.encode()), ..Default::default() }
        }
        ("canvasPointerUp", Some(mut gesture)) => {
            let mut step = PointerStep::default();
            let clip = page_clip(sheet, gesture.handle)?;
            if pointer.cancelled {
                step.view = next(&|view| view.gesture.clear());
            } else if gesture.kind == GestureKind::Ink {
                extend(&mut gesture, pointer, clip);
                step.placement = ink_call(sheet, gesture.handle, &view.placement, &gesture.points, &ToolSettings::decode(&view.tools));
                step.view = next(&|view| view.gesture.clear());
            } else {
                let rect = ordered(clamped(clip, gesture.origin), clamped(clip, [pointer.x, pointer.y]));
                let kept = rect[2] - rect[0] >= CROP_MINIMUM && rect[3] - rect[1] >= CROP_MINIMUM;
                let mut settings = ToolSettings::decode(&view.tools);
                if kept {
                    settings.crop = Some(PendingCrop { page: gesture.handle, rect });
                }
                step.view = next(&|view| {
                    view.gesture.clear();
                    view.tools = settings.encode();
                });
            }
            step
        }
        _ => PointerStep::default(),
    })
}

/// ⌨️ The crop rectangle the keyboard starts from: the current page inset by a twentieth of its smaller side.
pub fn default_crop(sheet: &PageSheet, page: usize) -> Option<PendingCrop> {
    let [x, y, width, height] = page_clip(sheet, page)?;
    let inset = width.min(height) / 20.0;
    let across = inset.min((width - CROP_MINIMUM).max(0.0) / 2.0);
    let down = inset.min((height - CROP_MINIMUM).max(0.0) / 2.0);
    Some(PendingCrop { page, rect: [x + across, y + down, x + width - across, y + height - down] })
}

fn nudge_crop_axis(bounds: [f64; 2], edges: [f64; 2], offset: f64, leading: bool) -> [f64; 2] {
    let [start, end] = bounds;
    if end - start <= CROP_MINIMUM {
        return bounds;
    }
    let [before, after] = edges;
    if leading {
        let after = after.clamp(start + CROP_MINIMUM, end);
        [(before + offset).clamp(start, (after - CROP_MINIMUM).max(start)), after]
    } else {
        let before = before.clamp(start, end - CROP_MINIMUM);
        [before, (after + offset).clamp((before + CROP_MINIMUM).min(end), end)]
    }
}

/// ⌨️ Arrows move the bottom right corner of the pending crop by one unit, shift and arrows move its top left corner by ten.
pub fn nudge_crop(sheet: &PageSheet, crop: PendingCrop, across: i8, down: i8) -> PendingCrop {
    let Some([x, y, width, height]) = page_clip(sheet, crop.page) else { return crop };
    let [left, top, right, bottom] = crop.rect;
    let leading = across.unsigned_abs() > 1 || down.unsigned_abs() > 1;
    let [left, right] = nudge_crop_axis([x, x + width], [left, right], f64::from(across), leading);
    let [top, bottom] = nudge_crop_axis([y, y + height], [top, bottom], f64::from(down), leading);
    PendingCrop { page: crop.page, rect: [left, top, right, bottom] }
}

fn stroke_layer(points: &[[f64; 2]], [red, green, blue]: [f64; 3], width: f64) -> Value {
    let segments: Vec<Value> = points.iter().enumerate().map(|(index, point)| json!({ "kind": if index == 0 { "move" } else { "line" }, "to": point })).collect();
    json!({ "id": "ink.preview", "segments": segments, "stroke": { "color": [red, green, blue, 1.0], "width": width, "cap": "round" } })
}

fn crop_layers(clip: [f64; 4], [left, top, right, bottom]: [f64; 4]) -> Vec<Value> {
    let [x, y, width, height] = clip;
    let shades = [[x, y, width, top - y], [x, bottom, width, y + height - bottom], [x, top, left - x, bottom - top], [right, top, x + width - right, bottom - top]];
    let mut layers: Vec<Value> = shades.iter().enumerate().filter(|(_, [_, _, width, height])| *width > 0.0 && *height > 0.0).map(|(index, [x, y, width, height])| {
        json!({ "id": format!("crop.shade{index}"), "segments": rect_segments(*x, *y, *width, *height), "fill": { "color": [0.0, 0.0, 0.0, 0.35] } })
    }).collect();
    layers.push(json!({ "id": "crop.frame", "segments": rect_segments(left, top, right - left, bottom - top), "stroke": { "color": [0.1, 0.45, 0.95, 1.0], "width": 1.5, "dash": [4.0, 3.0], "screenSpace": true } }));
    layers
}

/// 🫧️ The overlay of the armed pen or crop tool: the stroke being drawn, or the crop being dragged or waiting. `None` while neither is armed.
pub fn tool_layers(sheet: &PageSheet, view: &ViewState) -> Option<Vec<Value>> {
    if !draws(&view.placement) && view.placement != CROP_MODE {
        return None;
    }
    let settings = ToolSettings::decode(&view.tools);
    let open = Gesture::decode(&view.gesture).filter(|gesture| gesture.arranged == sheet.layout().flags());
    Some(match open {
        Some(gesture) if gesture.kind == GestureKind::Ink => sheet.viewport(gesture.handle).map_or_else(Vec::new, |viewport| vec![stroke_layer(&gesture.points, settings.ink_rgb(), settings.ink_width * viewport.unit)]),
        Some(gesture) if gesture.kind == GestureKind::Crop => page_clip(sheet, gesture.handle).map_or_else(Vec::new, |clip| crop_layers(clip, ordered(gesture.origin, gesture.at))),
        _ => settings.crop.filter(|_| view.placement == CROP_MODE).and_then(|crop| page_clip(sheet, crop.page).map(|clip| crop_layers(clip, crop.rect))).unwrap_or_default(),
    })
}
//#endregion ✒️Drawing
