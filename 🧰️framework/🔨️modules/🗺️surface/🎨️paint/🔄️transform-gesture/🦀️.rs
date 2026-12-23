//! 🔄️ Pointer and keyboard math of the move, free transform and crop tools, the twin of `🟦️.ts`. A free transform is a
//! `delta` matrix in the box's parent space over the box's original `placement`; the pivot is a point of the box's local space.

use semio_framework_pixels_resample::{compose, invert, sin_cos_degrees, Matrix, TransformControls};

pub type Point2 = [f64; 2];

pub const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
pub const HANDLE_RADIUS: f64 = 8.0;
pub const EDGE_RADIUS: f64 = 6.0;
pub const ROTATE_RADIUS: f64 = 28.0;
pub const FOCUS_COUNT: usize = 10;
pub const PIVOT_FOCUS: usize = 9;
const UNITS: [Point2; 8] = [[0.0, 0.0], [0.5, 0.0], [1.0, 0.0], [1.0, 0.5], [1.0, 1.0], [0.5, 1.0], [0.0, 1.0], [0.0, 0.5]];

/// 🧲️ The hook view aids replace to snap a point to grid and guides.
pub type Snap<'a> = &'a dyn Fn(Point2) -> Point2;

/// 🔲️ The four rectangles `[x0, y0, x1, y1]` (top, bottom, left, right) that cover a viewport of `size` outside `inner`.
pub fn surround(inner: [f64; 4], size: [f64; 2]) -> [[f64; 4]; 4] {
    let ([left, right], [top, bottom]) = ([inner[0], inner[2]].map(|x| x.clamp(0.0, size[0])), [inner[1], inner[3]].map(|y| y.clamp(0.0, size[1])));
    [[0.0, 0.0, size[0], top], [0.0, bottom, size[0], size[1]], [0.0, top, left, bottom], [right, top, size[0], bottom]]
}

/// 🧲️ No snapping.
pub fn unsnapped(point: Point2) -> Point2 {
    point
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub placement: Matrix,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FreeState {
    pub delta: Matrix,
    pub pivot: Point2,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    Move,
    Scale(usize),
    Skew(usize),
    Rotate,
    Pivot,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CropRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CropHandle {
    Move,
    New,
    Resize(usize),
}

pub fn multiply(a: Matrix, b: Matrix) -> Matrix {
    [a[0] * b[0] + a[2] * b[1], a[1] * b[0] + a[3] * b[1], a[0] * b[2] + a[2] * b[3], a[1] * b[2] + a[3] * b[3], a[0] * b[4] + a[2] * b[5] + a[4], a[1] * b[4] + a[3] * b[5] + a[5]]
}

pub fn apply(m: Matrix, p: Point2) -> Point2 {
    [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]]
}

fn about(m: Matrix, at: Point2) -> Matrix {
    multiply(multiply([1.0, 0.0, 0.0, 1.0, at[0], at[1]], m), [1.0, 0.0, 0.0, 1.0, -at[0], -at[1]])
}

fn degrees(y: f64, x: f64) -> f64 {
    y.atan2(x) * (180.0 / std::f64::consts::PI)
}

fn round_half_up(value: f64) -> f64 {
    (value + 0.5).floor() + 0.0
}

fn snap_whole(value: f64) -> f64 {
    if (value - round_half_up(value)).abs() < 1e-9 { round_half_up(value) } else { value + 0.0 }
}

pub fn initial_state(frame: &Frame) -> FreeState {
    FreeState { delta: IDENTITY, pivot: [frame.x + frame.width / 2.0, frame.y + frame.height / 2.0] }
}

pub fn handle_local(frame: &Frame, index: usize) -> Point2 {
    [frame.x + UNITS[index][0] * frame.width, frame.y + UNITS[index][1] * frame.height]
}

pub fn preset_local(frame: &Frame, preset: usize) -> Point2 {
    [frame.x + (preset % 3) as f64 * 0.5 * frame.width, frame.y + (preset / 3) as f64 * 0.5 * frame.height]
}

pub fn box_matrix(frame: &Frame, state: &FreeState) -> Matrix {
    multiply(state.delta, frame.placement)
}

pub fn corners(frame: &Frame, matrix: Matrix) -> [Point2; 4] {
    [0, 2, 4, 6].map(|index| apply(matrix, handle_local(frame, index)))
}

pub fn is_identity(state: &FreeState) -> bool {
    state.delta.iter().zip(IDENTITY).all(|(value, same)| (value - same).abs() < 1e-9)
}

/// 🎛️ The numeric controls whose `compose` is `delta`, about the pivot in the parent space; `None` outside the control limits.
pub fn controls(frame: &Frame, state: &FreeState) -> Option<TransformControls> {
    let [a, b, c, d, e, f] = state.delta;
    let sx = a.hypot(b);
    if !(sx > 1e-9) { return None; }
    let (cos, sin) = (a / sx, b / sx);
    let (u, v) = (cos * c + sin * d, cos * d - sin * c);
    let [px, py] = apply(box_matrix(frame, state), state.pivot);
    let result = TransformControls {
        pivot_x: snap_whole(px),
        pivot_y: snap_whole(py),
        translate_x: snap_whole(e - px + a * px + c * py),
        translate_y: snap_whole(f - py + b * px + d * py),
        scale_x: snap_whole(sx),
        scale_y: snap_whole(v),
        rotation_degrees: snap_whole(degrees(b, a)),
        skew_x_degrees: snap_whole((u / v).atan() * (180.0 / std::f64::consts::PI)),
        skew_y_degrees: 0.0,
        flip_horizontal: false,
        flip_vertical: false,
        constrain_proportions: false,
    };
    compose(&result).ok().map(|_| result)
}

fn checked(frame: &Frame, state: FreeState) -> Option<FreeState> {
    controls(frame, &state).map(|_| state)
}

fn local(frame: &Frame, start: &FreeState, change: Matrix) -> Option<FreeState> {
    let delta = multiply(multiply(box_matrix(frame, start), change), invert(frame.placement).ok()?);
    checked(frame, FreeState { delta, pivot: start.pivot })
}

fn clamp_scale(value: f64) -> f64 {
    if value.abs() < 1e-3 { if value < 0.0 { -1e-3 } else { 1e-3 } } else { value }
}

/// 🖱️ The state after dragging `handle` from `from` to `to` (both in the parent space), starting at `start`; `None` when the box would degenerate.
pub fn drag(frame: &Frame, start: &FreeState, handle: Handle, from: Point2, to: Point2, modifiers: Modifiers, snap: Snap<'_>) -> Option<FreeState> {
    let matrix = box_matrix(frame, start);
    let step = [to[0] - from[0], to[1] - from[1]];
    let index = match handle {
        Handle::Move => {
            let [mut dx, mut dy] = step;
            if modifiers.shift {
                if dx.abs() >= dy.abs() { dy = 0.0; } else { dx = 0.0; }
            }
            let corner = corners(frame, matrix).into_iter().fold([f64::INFINITY; 2], |low, p| [low[0].min(p[0]), low[1].min(p[1])]);
            let snapped = snap([corner[0] + dx, corner[1] + dy]);
            return checked(frame, FreeState { delta: multiply([1.0, 0.0, 0.0, 1.0, snapped[0] - corner[0], snapped[1] - corner[1]], start.delta), pivot: start.pivot });
        }
        Handle::Pivot => {
            let at = apply(matrix, start.pivot);
            return Some(FreeState { delta: start.delta, pivot: apply(invert(matrix).ok()?, snap([at[0] + step[0], at[1] + step[1]])) });
        }
        Handle::Rotate => {
            let centre = apply(matrix, start.pivot);
            let mut angle = degrees(to[1] - centre[1], to[0] - centre[0]) - degrees(from[1] - centre[1], from[0] - centre[0]);
            if modifiers.shift {
                let before = controls(frame, start).map_or(0.0, |value| value.rotation_degrees);
                angle = round_half_up((before + angle) / 15.0) * 15.0 - before;
            }
            let (s, c) = sin_cos_degrees(angle);
            return checked(frame, FreeState { delta: multiply(about([c, s, -s, c, 0.0, 0.0], centre), start.delta), pivot: start.pivot });
        }
        Handle::Scale(index) | Handle::Skew(index) => index,
    };
    let grabbed = handle_local(frame, index);
    let at = apply(matrix, grabbed);
    let target = apply(invert(matrix).ok()?, snap([at[0] + step[0], at[1] + step[1]]));
    let anchor = if modifiers.alt { start.pivot } else { handle_local(frame, (index + 4) % 8) };
    if matches!(handle, Handle::Skew(_)) {
        return if index == 1 || index == 5 {
            let k = (target[0] - grabbed[0]) / (grabbed[1] - anchor[1]);
            local(frame, start, [1.0, 0.0, k, 1.0, -k * anchor[1], 0.0])
        } else {
            let k = (target[1] - grabbed[1]) / (grabbed[0] - anchor[0]);
            local(frame, start, [1.0, k, 0.0, 1.0, 0.0, -k * anchor[0]])
        };
    }
    let (wide, high) = (index != 1 && index != 5, index != 3 && index != 7);
    let mut sx = if wide { (target[0] - anchor[0]) / (grabbed[0] - anchor[0]) } else { 1.0 };
    let mut sy = if high { (target[1] - anchor[1]) / (grabbed[1] - anchor[1]) } else { 1.0 };
    if !sx.is_finite() || !sy.is_finite() { return None; }
    if modifiers.shift {
        if wide && high {
            let (dx, dy) = (grabbed[0] - anchor[0], grabbed[1] - anchor[1]);
            sx = ((target[0] - anchor[0]) * dx + (target[1] - anchor[1]) * dy) / (dx * dx + dy * dy);
            sy = sx;
        } else if wide {
            sy = sx.abs();
        } else {
            sx = sy.abs();
        }
    }
    let (sx, sy) = (clamp_scale(sx), clamp_scale(sy));
    local(frame, start, [sx, 0.0, 0.0, sy, anchor[0] * (1.0 - sx), anchor[1] * (1.0 - sy)])
}

fn distance(a: Point2, b: Point2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn segment_distance(p: Point2, a: Point2, b: Point2) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = dx * dx + dy * dy;
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / if length == 0.0 { 1.0 } else { length }).clamp(0.0, 1.0);
    distance(p, [a[0] + t * dx, a[1] + t * dy])
}

fn within(frame: &Frame, p: Point2) -> bool {
    p[0] >= frame.x && p[0] <= frame.x + frame.width && p[1] >= frame.y && p[1] <= frame.y + frame.height
}

/// 🎯️ What the screen point grabs; `view` maps the parent space to screen pixels.
pub fn hit_test(frame: &Frame, state: &FreeState, view: Matrix, screen: Point2, ctrl: bool) -> Option<Handle> {
    let full = multiply(view, box_matrix(frame, state));
    if distance(apply(full, state.pivot), screen) <= HANDLE_RADIUS { return Some(Handle::Pivot); }
    for index in 0..8 {
        if distance(apply(full, handle_local(frame, index)), screen) <= HANDLE_RADIUS {
            return Some(if ctrl && index % 2 == 1 { Handle::Skew(index) } else { Handle::Scale(index) });
        }
    }
    let points = corners(frame, full);
    if ctrl {
        for edge in 0..4 {
            if segment_distance(screen, points[edge], points[(edge + 1) % 4]) <= EDGE_RADIUS { return Some(Handle::Skew(edge * 2 + 1)); }
        }
    }
    if within(frame, apply(invert(full).ok()?, screen)) { return Some(Handle::Move); }
    points.iter().any(|corner| distance(*corner, screen) <= ROTATE_RADIUS).then_some(Handle::Rotate)
}

fn arrow(key: &str) -> Option<Point2> {
    match key {
        "ArrowLeft" => Some([-1.0, 0.0]),
        "ArrowRight" => Some([1.0, 0.0]),
        "ArrowUp" => Some([0.0, -1.0]),
        "ArrowDown" => Some([0.0, 1.0]),
        _ => None,
    }
}

pub fn cycle_focus(focus: usize, backwards: bool) -> usize {
    (focus + if backwards { FOCUS_COUNT - 1 } else { 1 }) % FOCUS_COUNT
}

/// ⌨️ One key of the design's table; `focus` is 0 for the box, 1 to 8 for a handle and 9 for the pivot. `None` when the key changes nothing.
pub fn key_step(frame: &Frame, state: &FreeState, focus: usize, key: &str, modifiers: Modifiers) -> Option<FreeState> {
    if let Some(step) = arrow(key) {
        if modifiers.alt {
            let amount = if modifiers.shift { 0.1 } else { 0.01 };
            return local(frame, state, about([1.0 + step[0] * amount, 0.0, 0.0, 1.0 - step[1] * amount, 0.0, 0.0], state.pivot));
        }
        let amount = if modifiers.shift { 10.0 } else { 1.0 };
        let handle = match focus { 0 => Handle::Move, PIVOT_FOCUS => Handle::Pivot, other => Handle::Scale(other - 1) };
        return drag(frame, state, handle, [0.0, 0.0], [step[0] * amount, step[1] * amount], Modifiers::default(), &unsnapped);
    }
    let turn = match key { "," | "<" => -1.0, "." | ">" => 1.0, _ => 0.0 };
    if turn != 0.0 && modifiers.alt {
        let (s, c) = sin_cos_degrees(turn);
        return local(frame, state, about([1.0, 0.0, s / c, 1.0, 0.0, 0.0], state.pivot));
    }
    if turn != 0.0 {
        let coarse = modifiers.shift || key == "<" || key == ">";
        let (s, c) = sin_cos_degrees(turn * if coarse { 15.0 } else { 1.0 });
        let centre = apply(box_matrix(frame, state), state.pivot);
        return checked(frame, FreeState { delta: multiply(about([c, s, -s, c, 0.0, 0.0], centre), state.delta), pivot: state.pivot });
    }
    match key {
        "h" | "H" => local(frame, state, about([-1.0, 0.0, 0.0, 1.0, 0.0, 0.0], state.pivot)),
        "v" | "V" => local(frame, state, about([1.0, 0.0, 0.0, -1.0, 0.0, 0.0], state.pivot)),
        "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" if focus == PIVOT_FOCUS => Some(FreeState { delta: state.delta, pivot: preset_local(frame, usize::from(key.as_bytes()[0] - b'1')) }),
        _ => None,
    }
}

/// 📣️ The name of a keyboard focus stop, German for `de`, otherwise English.
pub fn focus_name(language: &str, focus: usize) -> &'static str {
    const EN: [&str; FOCUS_COUNT] = ["Box", "Top left handle", "Top handle", "Top right handle", "Right handle", "Bottom right handle", "Bottom handle", "Bottom left handle", "Left handle", "Pivot"];
    const DE: [&str; FOCUS_COUNT] = ["Rahmen", "Anfasser oben links", "Anfasser oben", "Anfasser oben rechts", "Anfasser rechts", "Anfasser unten rechts", "Anfasser unten", "Anfasser unten links", "Anfasser links", "Drehpunkt"];
    if language == "de" { DE[focus] } else { EN[focus] }
}

/// 📣️ The live-region text of the box: size in the parent space and rotation.
pub fn describe(language: &str, frame: &Frame, state: &FreeState) -> String {
    let m = box_matrix(frame, state);
    let (width, height) = (round_half_up(m[0].hypot(m[1]) * frame.width), round_half_up(m[2].hypot(m[3]) * frame.height));
    let angle = round_half_up(controls(frame, state).map_or(0.0, |value| value.rotation_degrees));
    if language == "de" { format!("Breite {width}, Höhe {height}, Drehung {angle} Grad") } else { format!("Width {width}, height {height}, rotation {angle} degrees") }
}

/// ↔️ The whole-pixel offset of a move drag; Shift keeps the larger axis, `origin` is the moved content's corner that snaps.
pub fn move_delta(from: Point2, to: Point2, shift: bool, origin: Point2, snap: Snap<'_>) -> Point2 {
    let (mut dx, mut dy) = (to[0] - from[0], to[1] - from[1]);
    if shift {
        if dx.abs() >= dy.abs() { dy = 0.0; } else { dx = 0.0; }
    }
    let at = snap([origin[0] + dx, origin[1] + dy]);
    [round_half_up(at[0] - origin[0]), round_half_up(at[1] - origin[1])]
}

pub fn translation(dx: f64, dy: f64, pivot: Point2) -> TransformControls {
    TransformControls { pivot_x: pivot[0], pivot_y: pivot[1], translate_x: dx, translate_y: dy, scale_x: 1.0, scale_y: 1.0, rotation_degrees: 0.0, skew_x_degrees: 0.0, skew_y_degrees: 0.0, flip_horizontal: false, flip_vertical: false, constrain_proportions: false }
}

fn crop_frame(rect: CropRect) -> Frame {
    Frame { x: rect.x, y: rect.y, width: rect.width, height: rect.height, placement: IDENTITY }
}

fn whole_rect(left: f64, top: f64, right: f64, bottom: f64) -> CropRect {
    let (x, y) = (round_half_up(left.min(right)), round_half_up(top.min(bottom)));
    CropRect { x, y, width: (round_half_up(left.max(right)) - x).clamp(1.0, 16384.0), height: (round_half_up(top.max(bottom)) - y).clamp(1.0, 16384.0) }
}

pub fn crop_hit(rect: CropRect, view: Matrix, screen: Point2) -> Option<CropHandle> {
    let frame = crop_frame(rect);
    if let Some(index) = (0..8).find(|index| distance(apply(view, handle_local(&frame, *index)), screen) <= HANDLE_RADIUS) { return Some(CropHandle::Resize(index)); }
    Some(if within(&frame, apply(invert(view).ok()?, screen)) { CropHandle::Move } else { CropHandle::New })
}

/// ✂️ The crop rectangle after a drag from `from` to `to` in canvas pixels; Shift keeps the proportions of `start`, and squares a new one.
pub fn crop_drag(start: CropRect, handle: CropHandle, from: Point2, to: Point2, shift: bool, snap: Snap<'_>) -> CropRect {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    let index = match handle {
        CropHandle::Move => {
            let at = snap([start.x + dx, start.y + dy]);
            return CropRect { x: round_half_up(at[0]), y: round_half_up(at[1]), ..start };
        }
        CropHandle::New => {
            let a = snap(from);
            let [mut bx, mut by] = snap(to);
            if shift {
                let side = (bx - a[0]).abs().max((by - a[1]).abs());
                bx = a[0] + if bx < a[0] { -side } else { side };
                by = a[1] + if by < a[1] { -side } else { side };
            }
            return whole_rect(a[0], a[1], bx, by);
        }
        CropHandle::Resize(index) => index,
    };
    let grabbed = handle_local(&crop_frame(start), index);
    let target = snap([grabbed[0] + dx, grabbed[1] + dy]);
    let (mut left, mut top, mut right, mut bottom) = (start.x, start.y, start.x + start.width, start.y + start.height);
    let (wide, high) = (index != 1 && index != 5, index != 3 && index != 7);
    if matches!(index, 0 | 6 | 7) { left = target[0]; }
    if matches!(index, 2..=4) { right = target[0]; }
    if index <= 2 { top = target[1]; }
    if matches!(index, 4..=6) { bottom = target[1]; }
    if shift {
        let ratio = start.height / start.width;
        if wide {
            let height = (right - left).abs() * ratio;
            if high && index <= 2 { top = bottom - height; } else { bottom = top + height; }
        } else {
            right = left + (bottom - top).abs() / ratio;
        }
    }
    whole_rect(left, top, right, bottom)
}

/// ⌨️ Arrows move the crop rectangle 1 px (Shift 10); with Alt they change its width or height.
pub fn crop_key_step(rect: CropRect, key: &str, modifiers: Modifiers) -> Option<CropRect> {
    let step = arrow(key)?;
    let amount = if modifiers.shift { 10.0 } else { 1.0 };
    Some(if modifiers.alt {
        CropRect { width: (rect.width + step[0] * amount).clamp(1.0, 16384.0), height: (rect.height - step[1] * amount).clamp(1.0, 16384.0), ..rect }
    } else {
        CropRect { x: rect.x + step[0] * amount, y: rect.y + step[1] * amount, ..rect }
    })
}

#[cfg(test)]
#[path = "../🧪️tests/🔬️unit/🔄️transform-gesture/🦀️.rs"]
mod tests;
