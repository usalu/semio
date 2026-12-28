//! 📏️ Ruler guide drags: pulling guides out of the rulers, moving, turning and dropping them back, as pure steps over one scene.

/// 📐️ Thickness of the top and left rulers in screen pixels.
pub const CANVAS_RULER_THICKNESS_PX: f64 = 20.0;
/// 🖱️ How close in screen pixels a press must be to grab a guide.
pub const CANVAS_GUIDE_GRAB_PX: f64 = 4.0;
/// 🌐️ The largest distance from the origin a guide may have.
pub const CANVAS_GUIDE_POSITION_MAXIMUM: f64 = 10_000_000.0;

/// 🧭️ The ruler under a screen point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasRuler { Top, Left, Corner }

/// 📏️ One guide; `axis` `0` is a vertical line at `x`, `1` a horizontal line at `y`.
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasGuide {
    pub id: String,
    pub axis: usize,
    pub position: f64,
    pub locked: bool,
}

/// 🖼️ What a drag reads: camera `[x, y, zoom]`, canvas size, chrome insets `[left, top]` and the guides.
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasGuideScene {
    pub camera: [f64; 3],
    pub size: [f64; 2],
    pub insets: [f64; 2],
    pub rulers: bool,
    pub visible: bool,
    pub view_locked: bool,
    pub guides: Vec<CanvasGuide>,
}

/// 🖱️ One pointer sample in screen pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasGuidePointer {
    pub point: [f64; 2],
    pub alt: bool,
    pub shift: bool,
}

/// ✋️ One open drag: `source` is the guide being moved, absent while a new one leaves a ruler.
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasGuideDrag {
    pub source: Option<CanvasGuide>,
    pub own: usize,
    pub axis: usize,
    pub position: f64,
    pub discard: bool,
    pub moved: bool,
}

/// 🏁️ The one change a drag commits.
#[derive(Clone, Debug, PartialEq)]
pub enum CanvasGuideCommand {
    Add { axis: usize, value: f64 },
    Move { id: String, axis: usize, value: f64 },
    Remove { id: String },
}

fn world(scene: &CanvasGuideScene, point: [f64; 2]) -> [f64; 2] {
    let zoom = if scene.camera[2] > 0.0 { scene.camera[2] } else { 1.0 };
    [0, 1].map(|axis| scene.camera[axis] + (point[axis] - scene.size[axis] / 2.0) / zoom)
}

/// 📐️ The ruler under a screen point; both rulers start below the window chrome insets.
pub fn canvas_ruler_at([x, y]: [f64; 2], scene: &CanvasGuideScene) -> Option<CanvasRuler> {
    let [left, top] = scene.insets.map(|inset| inset.max(0.0));
    if !scene.rulers || x < left || y < top {
        return None;
    }
    match (y < top + CANVAS_RULER_THICKNESS_PX, x < left + CANVAS_RULER_THICKNESS_PX) {
        (true, true) => Some(CanvasRuler::Corner),
        (true, false) => Some(CanvasRuler::Top),
        (false, true) => Some(CanvasRuler::Left),
        (false, false) => None,
    }
}

/// 🎯️ The grabbable guide nearest a screen point, the later one on a tie.
pub fn canvas_guide_at(point: [f64; 2], scene: &CanvasGuideScene) -> Option<&CanvasGuide> {
    if !scene.visible || scene.view_locked {
        return None;
    }
    let at = world(scene, point);
    let zoom = if scene.camera[2] > 0.0 { scene.camera[2] } else { 1.0 };
    let tolerance = CANVAS_GUIDE_GRAB_PX / zoom;
    scene.guides.iter().rev().filter(|guide| !guide.locked).map(|guide| (guide, (at[guide.axis] - guide.position).abs())).filter(|(_, distance)| *distance <= tolerance).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(guide, _)| guide)
}

/// 🚪️ Opens a drag from a ruler or on a guide; `None` leaves the press to the canvas.
pub fn canvas_guide_press(pointer: CanvasGuidePointer, scene: &CanvasGuideScene) -> Option<CanvasGuideDrag> {
    let ruler = canvas_ruler_at(pointer.point, scene);
    let (source, own) = match ruler {
        Some(CanvasRuler::Corner) => return None,
        Some(CanvasRuler::Top) => (None, 1),
        Some(CanvasRuler::Left) => (None, 0),
        None => {
            let guide = canvas_guide_at(pointer.point, scene)?.clone();
            let axis = guide.axis;
            (Some(guide), axis)
        }
    };
    let position = source.as_ref().map_or_else(|| world(scene, pointer.point)[own], |guide| guide.position);
    Some(CanvasGuideDrag { source, own, axis: own, position, discard: ruler.is_some(), moved: false })
}

/// 🖱️ Follows the pointer: Alt switches the direction, Shift rounds to whole units, a ruler marks the guide for dropping.
pub fn canvas_guide_move(drag: CanvasGuideDrag, pointer: CanvasGuidePointer, scene: &CanvasGuideScene) -> CanvasGuideDrag {
    let axis = if pointer.alt { 1 - drag.own } else { drag.own };
    let exact = world(scene, pointer.point)[axis];
    let value = if pointer.shift { (exact + 0.5).floor() } else { exact };
    let position = value.clamp(-CANVAS_GUIDE_POSITION_MAXIMUM, CANVAS_GUIDE_POSITION_MAXIMUM);
    CanvasGuideDrag { axis, position, discard: canvas_ruler_at(pointer.point, scene).is_some(), moved: true, ..drag }
}

/// 🏁️ The one command the drag commits, or `None` when nothing changes.
pub fn canvas_guide_release(drag: CanvasGuideDrag) -> Option<CanvasGuideCommand> {
    let CanvasGuideDrag { source, axis, position, discard, moved, .. } = drag;
    if !moved || !position.is_finite() {
        return None;
    }
    match source {
        None => (!discard).then_some(CanvasGuideCommand::Add { axis, value: position }),
        Some(guide) if discard => Some(CanvasGuideCommand::Remove { id: guide.id }),
        Some(guide) => (axis != guide.axis || position != guide.position).then_some(CanvasGuideCommand::Move { id: guide.id, axis, value: position }),
    }
}

/// 🔢️ One open numeric entry: a double click on a guide, or on a ruler for a new one. Values are document units.
#[derive(Clone, Debug, PartialEq)]
pub struct CanvasGuideEntry {
    pub source: Option<CanvasGuide>,
    pub axis: usize,
    pub value: f64,
}

/// 🔢️ The numeric entry a double click opens, or `None` when it belongs to the canvas.
pub fn canvas_guide_entry(point: [f64; 2], scene: &CanvasGuideScene) -> Option<CanvasGuideEntry> {
    let CanvasGuideDrag { source, axis, position, .. } = canvas_guide_press(CanvasGuidePointer { point, alt: false, shift: true }, scene)?;
    let value = source.as_ref().map_or_else(|| (position + 0.5).floor(), |guide| guide.position);
    Some(CanvasGuideEntry { source, axis, value })
}

/// ⌨️ The command Enter commits for the typed text; `None` for text that is no reachable number or changes nothing.
pub fn canvas_guide_enter(entry: &CanvasGuideEntry, text: &str) -> Option<CanvasGuideCommand> {
    let value = text.trim().replacen(',', ".", 1).parse::<f64>().ok().filter(|value| value.is_finite() && value.abs() <= CANVAS_GUIDE_POSITION_MAXIMUM)?;
    let axis = entry.axis;
    match &entry.source {
        None => Some(CanvasGuideCommand::Add { axis, value }),
        Some(guide) => (value != guide.position).then(|| CanvasGuideCommand::Move { id: guide.id.clone(), axis, value }),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
