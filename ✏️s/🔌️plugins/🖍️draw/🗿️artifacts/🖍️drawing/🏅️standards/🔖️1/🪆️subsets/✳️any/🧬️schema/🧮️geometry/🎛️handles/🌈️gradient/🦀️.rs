//! 🌈️ On-canvas gradient handles: their world-space layout, the press hit test and the fill one drag produces.
use semio_s_artifact_draw_drawing_model::fill::{edit_fill, stops, FillAxis, FillEdit};
use semio_s_artifact_draw_drawing_model::{DrawingAttributes, FillStyle};

/// 🎨️ Which authored paint the direct-selection gradient handles address.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawingPaintSlot {
    #[default]
    Fill,
    Stroke,
}

impl DrawingPaintSlot {
    /// 🆔️ The interaction option for the active paint.
    pub const fn option_id(self) -> &'static str {
        match self { Self::Fill => "gradient-target:fill", Self::Stroke => "gradient-target:stroke" }
    }

    /// 🧭️ Parses an exact paint option.
    pub fn from_option_id(id: &str) -> Option<Self> {
        [Self::Fill, Self::Stroke].into_iter().find(|slot| slot.option_id() == id)
    }

    /// 🎯️ The last selected paint; direct selection initially edits the fill.
    pub fn from_options(options: &[String]) -> Self {
        options.iter().rev().find_map(|id| Self::from_option_id(id)).unwrap_or_default()
    }

    /// 🪣️ Borrows the authored paint of this slot.
    pub fn paint(self, attributes: &DrawingAttributes) -> Option<&FillStyle> {
        match self {
            Self::Fill => attributes.fill.as_ref(),
            Self::Stroke => attributes.stroke.as_ref().and_then(|stroke| stroke.paint.as_ref()),
        }
    }
}

/// 📍️ What a press on the gradient overlay grabbed: an end of the axis, a stop, or the axis itself (which adds a stop).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GradientPart { Start, End, Stop(usize), Line }

/// 🧭️ The overlay in world space: the axis (linear start to end, radial centre to radius) and one marker per stop, hung
/// beside the axis so a stop at an end never covers that end.
#[derive(Clone, Debug, PartialEq)]
pub struct GradientHandles { pub start: [f64; 2], pub end: [f64; 2], pub normal: [f64; 2], pub stops: Vec<[f64; 2]> }

const STOP_GAP: f64 = 1.75;
const REMOVE_DISTANCE: f64 = 4.0;
const MINIMUM_RADIUS: f64 = 1e-6;
const CONIC_ARM: f64 = 50.0;

fn apply(m: [f64; 6], [x, y]: [f64; 2]) -> [f64; 2] { [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]] }

fn axis(fill: &FillStyle) -> Option<[[f64; 2]; 2]> {
    match fill {
        FillStyle::LinearGradient { x1, y1, x2, y2, .. } => Some([[*x1, *y1], [*x2, *y2]]),
        FillStyle::RadialGradient { cx, cy, r, .. } => Some([[*cx, *cy], [*cx + *r, *cy]]),
        FillStyle::ConicGradient { cx, cy, angle, .. } => Some([[*cx, *cy], [*cx + CONIC_ARM * angle.cos(), *cy + CONIC_ARM * angle.sin()]]),
        _ => None,
    }
}

/// 📏️ The unclamped parameter of `point` along `start`→`end`, zero for a collapsed axis.
fn parameter(point: [f64; 2], start: [f64; 2], end: [f64; 2]) -> f64 {
    let (x, y) = (end[0] - start[0], end[1] - start[1]);
    let length = x * x + y * y;
    if length > 0.0 { ((point[0] - start[0]) * x + (point[1] - start[1]) * y) / length } else { 0.0 }
}

fn distance(a: [f64; 2], b: [f64; 2]) -> f64 { (a[0] - b[0]).hypot(a[1] - b[1]) }

/// 🗺️ Lays out the handles of `fill` on a layer placed by `matrix`; `tolerance` is the pick radius in world units.
pub fn gradient_handles(fill: &FillStyle, matrix: [f64; 6], tolerance: f64) -> Option<GradientHandles> {
    let [from, to] = axis(fill)?;
    let (start, end) = (apply(matrix, from), apply(matrix, to));
    let length = distance(start, end);
    let normal = if length > 0.0 { [(start[1] - end[1]) / length, (end[0] - start[0]) / length] } else { [0.0, 1.0] };
    let gap = tolerance * STOP_GAP;
    let stops = stops(fill).iter().map(|stop| std::array::from_fn(|axis| start[axis] + (end[axis] - start[axis]) * stop.offset + normal[axis] * gap)).collect();
    start.iter().chain(&end).all(|value| value.is_finite()).then_some(GradientHandles { start, end, normal, stops })
}

/// 🎯️ The part under `point`: the nearest stop, else the far end, else the near end, else the axis between them.
pub fn gradient_hit(handles: &GradientHandles, point: [f64; 2], tolerance: f64) -> Option<GradientPart> {
    let nearest = handles.stops.iter().enumerate().map(|(index, stop)| (index, distance(*stop, point))).filter(|(_, next)| *next <= tolerance).min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((index, _)) = nearest { return Some(GradientPart::Stop(index)); }
    if distance(handles.end, point) <= tolerance { return Some(GradientPart::End); }
    if distance(handles.start, point) <= tolerance { return Some(GradientPart::Start); }
    let t = parameter(point, handles.start, handles.end).clamp(0.0, 1.0);
    let foot = std::array::from_fn(|axis| handles.start[axis] + (handles.end[axis] - handles.start[axis]) * t);
    (distance(foot, point) <= tolerance * 0.5).then_some(GradientPart::Line)
}

/// ✊️ The fill a drag of `part` from `start` to `cursor` yields, `None` while nothing changes or the motion is refused. Ends
/// move by the pointer delta, a stop slides along the axis and leaves the gradient when pulled away from it.
pub fn gradient_drag(source: &FillStyle, part: GradientPart, matrix: [f64; 6], start: [f64; 2], cursor: [f64; 2], tolerance: f64) -> Option<FillStyle> {
    let handles = gradient_handles(source, matrix, tolerance)?;
    let local = crate::inverse(matrix)?;
    let [from, _] = axis(source)?;
    let delta = [cursor[0] - start[0], cursor[1] - start[1]];
    if !delta.iter().all(|value| value.is_finite()) { return None; }
    let moved = |handle: [f64; 2]| apply(local, [handle[0] + delta[0], handle[1] + delta[1]]);
    let edit = |fill: &FillStyle, edit: FillEdit| edit_fill(Some(fill), &edit).ok().flatten();
    let coordinate = |fill: &FillStyle, axis: FillAxis, value: f64| edit(fill, FillEdit::Coordinate { axis, value });
    let linear = matches!(source, FillStyle::LinearGradient { .. });
    let next = match part {
        GradientPart::Start if delta == [0.0, 0.0] => None,
        GradientPart::Start => {
            let [x, y] = moved(handles.start);
            let (first, second) = if linear { (FillAxis::X1, FillAxis::Y1) } else { (FillAxis::Cx, FillAxis::Cy) };
            coordinate(source, first, x).and_then(|fill| coordinate(&fill, second, y))
        }
        GradientPart::End if delta == [0.0, 0.0] => None,
        GradientPart::End => {
            let [x, y] = moved(handles.end);
            match source {
                _ if linear => coordinate(source, FillAxis::X2, x).and_then(|fill| coordinate(&fill, FillAxis::Y2, y)),
                FillStyle::ConicGradient { .. } => coordinate(source, FillAxis::Angle, (y - from[1]).atan2(x - from[0])),
                _ => coordinate(source, FillAxis::R, distance(from, [x, y]).max(MINIMUM_RADIUS)),
            }
        }
        GradientPart::Stop(_) if delta == [0.0, 0.0] => None,
        GradientPart::Stop(index) => {
            let stops = stops(source);
            let stop = stops.get(index)?;
            let away = (delta[0] * handles.normal[0] + delta[1] * handles.normal[1]).abs();
            if away > tolerance * REMOVE_DISTANCE && stops.len() > 2 {
                edit(source, FillEdit::RemoveStop { index })
            } else {
                let axis = [handles.end[0] - handles.start[0], handles.end[1] - handles.start[1]];
                let offset = (stop.offset + parameter(delta, [0.0, 0.0], axis)).clamp(0.0, 1.0);
                edit(source, FillEdit::Offset { index, value: offset })
            }
        }
        GradientPart::Line => edit(source, FillEdit::AddStop { offset: parameter(cursor, handles.start, handles.end).clamp(0.0, 1.0) }),
    };
    next.filter(|fill| fill != source)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
