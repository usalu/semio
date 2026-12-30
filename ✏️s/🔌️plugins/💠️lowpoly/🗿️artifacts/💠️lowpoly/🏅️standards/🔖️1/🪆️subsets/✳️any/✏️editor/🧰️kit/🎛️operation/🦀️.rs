//! 🎛️ The modal mesh operation: which operation is open, its parameters and the selection it opened on. Pure data kept in
//! the `operation` utility param, so it is local view state: the preview applies it to the unchanged document, confirm
//! writes one edit and cancel leaves nothing.

use serde_json::{json, Map, Value};

/// 🔑️ Utility-param key of the open operation.
pub const OPERATION_PARAM: &str = "operation";
/// 🔑️ Utility-param key of the last confirmed operation, reopened by "repeat".
pub const LAST_OPERATION_PARAM: &str = "lastOperation";

/// 📏️ The one adjustable number of an operation: its range, keyboard step and default.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperationRange {
    pub minimum: f64,
    pub maximum: f64,
    pub step: f64,
    pub default: f64,
    pub integral: bool,
}

impl OperationRange {
    /// 📏️ `value` held inside the range, whole for integral operations; a non-finite value yields the default.
    pub fn clamp(self, value: f64) -> f64 {
        if !value.is_finite() {
            return self.default;
        }
        let held = value.clamp(self.minimum, self.maximum);
        if self.integral { held.round() } else { (held * 10_000.0).round() / 10_000.0 }
    }
}

/// 🎛️ Every parametric mesh operation that opens as a modal gesture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationKind {
    Extrude,
    Inset,
    Bevel,
    LoopCut,
    Mirror,
    Decimate,
    Snap,
    Subdivide,
    Merge,
}

impl OperationKind {
    pub const ALL: [Self; 9] = [Self::Extrude, Self::Inset, Self::Bevel, Self::LoopCut, Self::Subdivide, Self::Mirror, Self::Decimate, Self::Snap, Self::Merge];

    pub fn id(self) -> &'static str {
        match self {
            Self::Extrude => "extrude",
            Self::Inset => "inset",
            Self::Bevel => "bevel",
            Self::LoopCut => "loopCut",
            Self::Mirror => "mirror",
            Self::Decimate => "decimate",
            Self::Snap => "snap",
            Self::Subdivide => "subdivide",
            Self::Merge => "merge",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.id() == id)
    }

    /// 🎯️ The component granularity the operation edits; `None` for whole-object operations.
    pub fn granularity(self) -> Option<&'static str> {
        match self {
            Self::Extrude | Self::Inset | Self::Subdivide => Some("face"),
            Self::Bevel | Self::LoopCut => Some("edge"),
            Self::Snap | Self::Merge => Some("vertex"),
            Self::Mirror | Self::Decimate => None,
        }
    }

    pub fn range(self) -> OperationRange {
        let (minimum, maximum, step, default, integral) = match self {
            Self::Extrude => (-10.0, 10.0, 0.05, 0.25, false),
            Self::Inset => (0.001, 10.0, 0.01, 0.1, false),
            Self::Bevel => (0.001, 10.0, 0.01, 0.05, false),
            Self::LoopCut => (1.0, 16.0, 1.0, 1.0, true),
            Self::Mirror => (0.0, 2.0, 1.0, 0.0, true),
            Self::Decimate => (0.05, 1.0, 0.05, 0.5, false),
            Self::Snap => (0.01, 10.0, 0.05, 0.25, false),
            Self::Subdivide => (1.0, 4.0, 1.0, 1.0, true),
            Self::Merge => (0.001, 10.0, 0.01, 0.1, false),
        };
        OperationRange { minimum, maximum, step, default, integral }
    }

    /// 🧩️ Whether the operation has a second whole number (the bevel's segments).
    pub fn has_segments(self) -> bool {
        self == Self::Bevel
    }
}

/// 🪞️ The point the mirror plane passes through before its offset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MirrorOrigin {
    #[default]
    Object,
    Selection,
    World,
}

impl MirrorOrigin {
    pub const ALL: [Self; 3] = [Self::Object, Self::Selection, Self::World];

    pub fn id(self) -> &'static str {
        match self {
            Self::Object => "object",
            Self::Selection => "selection",
            Self::World => "world",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|origin| origin.id() == id)
    }
}

/// 📏️ The range of the mirror plane's offset along its axis, in object units.
pub const MIRROR_OFFSET_RANGE: OperationRange = OperationRange { minimum: -10.0, maximum: 10.0, step: 0.05, default: 0.0, integral: false };

/// 🪞️ The mirror plane: where it passes through, its offset, and the selection centre it opened on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MirrorPlane {
    pub origin: MirrorOrigin,
    pub offset: f64,
    pub centre: [f64; 3],
}

/// 🔏️ A selection by size and digest, so an open operation recognises it without holding it in the config.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelectionStamp {
    pub count: usize,
    pub digest: u64,
}

impl SelectionStamp {
    /// 🔏️ The stamp of the set of `ids`, whatever their order.
    pub fn of(ids: &[u32]) -> Self {
        let mut held = ids.to_vec();
        held.sort_unstable();
        held.dedup();
        let digest = held.iter().flat_map(|id| id.to_le_bytes()).fold(0xcbf2_9ce4_8422_2325_u64, |digest, byte| (digest ^ u64::from(byte)).wrapping_mul(0x1000_0000_01b3));
        Self { count: held.len(), digest }
    }
}

/// 🤏️ Where a value drag started: the pointer in view space and the value it had.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OperationDrag {
    pub anchor: [f64; 3],
    pub start: f64,
}

/// 📏️ Screen distance below which a press and release is a click, which confirms.
pub const CLICK_PIXELS: f64 = 4.0;

/// 📏️ Screen distance of one keyboard step for a drag of a whole-number or ratio operation.
const PIXELS_PER_STEP: f64 = 40.0;

/// 🎛️ One open (or last confirmed) operation.
#[derive(Clone, Debug, PartialEq)]
pub struct LowpolyOperation {
    pub kind: OperationKind,
    pub value: f64,
    pub segments: u32,
    pub object_id: String,
    pub selection: SelectionStamp,
    pub mirror: MirrorPlane,
    pub drag: Option<OperationDrag>,
}

impl LowpolyOperation {
    pub fn new(kind: OperationKind, object_id: String, ids: &[u32]) -> Self {
        Self { kind, value: kind.range().default, segments: 1, object_id, selection: SelectionStamp::of(ids), mirror: MirrorPlane::default(), drag: None }
    }

    /// ✏️ This operation with its mirror plane through `origin`.
    pub fn with_mirror_origin(mut self, origin: MirrorOrigin) -> Self {
        self.mirror.origin = origin;
        self
    }

    /// ✏️ This operation with its mirror plane moved `offset` along the axis.
    pub fn with_mirror_offset(mut self, offset: f64) -> Self {
        self.mirror.offset = MIRROR_OFFSET_RANGE.clamp(offset);
        self
    }

    /// ✏️ This operation with `value` clamped into its range.
    pub fn with_value(mut self, value: f64) -> Self {
        self.value = self.kind.range().clamp(value);
        self
    }

    pub fn with_segments(mut self, segments: u32) -> Self {
        self.segments = segments.clamp(1, 16);
        self
    }

    /// ➕️ This operation moved by `steps` keyboard steps.
    pub fn stepped(self, steps: f64) -> Self {
        let value = self.value + steps * self.kind.range().step;
        self.with_value(value)
    }

    /// 🤏️ This operation with a drag anchored at the view-space point `anchor`.
    pub fn pressed(mut self, anchor: [f64; 3]) -> Self {
        self.drag = Some(OperationDrag { anchor, start: self.value });
        self
    }

    /// 🤏️ The value of the drag with the pointer at `position`: movement towards the screen's right or top grows it.
    /// Length operations follow the pointer one to one, the others step every 40 pixels; `fine` divides the movement by
    /// ten and `stepped` holds the result on whole keyboard steps.
    pub fn dragged(mut self, position: [f64; 3], right: [f64; 3], up: [f64; 3], units_per_pixel: f64, fine: bool, stepped: bool) -> Self {
        let Some(drag) = self.drag else { return self };
        let moved: [f64; 3] = std::array::from_fn(|axis| position[axis] - drag.anchor[axis]);
        let along: f64 = (0..3).map(|axis| moved[axis] * (right[axis] + up[axis])).sum();
        let range = self.kind.range();
        let per_pixel = matches!(self.kind, OperationKind::LoopCut | OperationKind::Mirror | OperationKind::Decimate | OperationKind::Subdivide);
        let mut delta = if !per_pixel { along } else if units_per_pixel > 0.0 { along / units_per_pixel / PIXELS_PER_STEP * range.step } else { 0.0 };
        if fine {
            delta *= 0.1;
        }
        let mut value = drag.start + delta;
        if stepped {
            value = (value / range.step).round() * range.step;
        }
        self = self.with_value(value);
        self
    }

    /// ↩️ Restores the value before the active drag and clears its transient state.
    pub fn cancel_drag(mut self) -> Option<Self> {
        let drag = self.drag.take()?;
        self.value = drag.start;
        Some(self)
    }

    /// 👆️ Whether releasing at `position` ends a click rather than a drag.
    pub fn is_click(&self, position: [f64; 3], units_per_pixel: f64) -> bool {
        self.drag.is_some_and(|drag| (0..3).map(|axis| (position[axis] - drag.anchor[axis]).powi(2)).sum::<f64>().sqrt() <= CLICK_PIXELS * units_per_pixel.max(0.0))
    }

    fn to_value(&self) -> Value {
        let drag = self.drag.map(|drag| json!({ "anchor": drag.anchor, "start": drag.start }));
        let mirror = (self.kind == OperationKind::Mirror).then(|| json!({ "origin": self.mirror.origin.id(), "offset": self.mirror.offset, "centre": self.mirror.centre }));
        json!({ "kind": self.kind.id(), "value": self.value, "segments": self.segments, "objectId": self.object_id, "selected": self.selection.count, "digest": format!("{:016x}", self.selection.digest), "mirror": mirror, "drag": drag })
    }

    fn from_value(value: &Value) -> Option<Self> {
        let kind = OperationKind::from_id(value.get("kind")?.as_str()?)?;
        let triple = |value: &Value| -> Option<[f64; 3]> {
            let items = value.as_array()?;
            Some([items.first()?.as_f64()?, items.get(1)?.as_f64()?, items.get(2)?.as_f64()?])
        };
        let drag = value.get("drag").and_then(|drag| Some(OperationDrag { anchor: triple(drag.get("anchor")?)?, start: drag.get("start")?.as_f64()? }));
        let mut operation = Self::new(kind, value.get("objectId")?.as_str()?.to_string(), &[])
            .with_value(value.get("value")?.as_f64()?)
            .with_segments(u32::try_from(value.get("segments")?.as_u64()?).ok()?);
        operation.selection = SelectionStamp { count: usize::try_from(value.get("selected")?.as_u64()?).ok()?, digest: u64::from_str_radix(value.get("digest")?.as_str()?, 16).ok()? };
        if let Some(mirror) = value.get("mirror").filter(|mirror| !mirror.is_null()) {
            operation.mirror = MirrorPlane { origin: MirrorOrigin::from_id(mirror.get("origin")?.as_str()?)?, offset: mirror.get("offset")?.as_f64()?, centre: triple(mirror.get("centre")?)? };
        }
        operation.drag = drag;
        Some(operation)
    }

    /// 📖️ The operation stored under `key` of the utility params, `None` when absent or unreadable.
    pub fn read(params: &Value, key: &str) -> Option<Self> {
        params.get(key).and_then(Self::from_value)
    }

    /// 🎯️ The component ids the operation applies to now: the live selection while it is the one the operation opened on.
    /// A changed selection makes it stale (`None`), so clearing the selection with Escape drops the preview. A loop cut
    /// opened with nothing selected follows the selection, else the hovered edge.
    pub fn effective_ids(&self, selected: &[u32], hovered: Option<u32>) -> Option<Vec<u32>> {
        if self.kind.granularity().is_none() {
            return Some(Vec::new());
        }
        if self.selection.count == 0 {
            return match self.kind {
                OperationKind::LoopCut if !selected.is_empty() => Some(selected.to_vec()),
                OperationKind::LoopCut => hovered.map(|edge| vec![edge]),
                _ => None,
            };
        }
        (SelectionStamp::of(selected) == self.selection).then(|| selected.to_vec())
    }
}

/// 🧷️ The utility params JSON with `key` set to `operation`, or removed for `None`.
pub fn params_with(params: &Value, entries: &[(&str, Option<&LowpolyOperation>)]) -> String {
    let mut map = params.as_object().cloned().unwrap_or_else(Map::new);
    for (key, operation) in entries {
        match operation {
            Some(operation) => map.insert((*key).to_string(), operation.to_value()),
            None => map.remove(*key),
        };
    }
    Value::Object(map).to_string()
}

/// ⌨️ One typed exact transform of the selection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TypedTransform {
    Move([f32; 3]),
    Turn { axis: [f32; 3], radians: f32 },
    Scale([f32; 3]),
}

/// ⌨️ Reads an exact transform typed in English or German: `move x 0.5`, `move 1 2 3`, `rotate z 45` (degrees),
/// `scale 2`, `scale x 2`; `g`, `r` and `s` abbreviate the verbs and a decimal comma counts as a point.
pub fn typed_transform(text: &str) -> Option<TypedTransform> {
    let lowered = text.trim().to_lowercase().replace(',', ".");
    let mut words = lowered.split_whitespace();
    let verb = words.next()?;
    let rest: Vec<&str> = words.collect();
    let number = |word: &str| word.parse::<f32>().ok().filter(|value| value.is_finite());
    let axis = |word: &str| ["x", "y", "z"].iter().position(|axis| *axis == word);
    let along = |index: usize, value: f32, rest: f32| std::array::from_fn(|slot| if slot == index { value } else { rest });
    match (verb, rest.as_slice()) {
        ("move" | "g" | "verschieben", [name, value]) => Some(TypedTransform::Move(along(axis(name)?, number(value)?, 0.0))),
        ("move" | "g" | "verschieben", [x, y, z]) => Some(TypedTransform::Move([number(x)?, number(y)?, number(z)?])),
        ("rotate" | "r" | "drehen", [name, value]) => Some(TypedTransform::Turn { axis: along(axis(name)?, 1.0, 0.0), radians: number(value)?.to_radians() }),
        ("scale" | "s" | "skalieren", [value]) => Some(TypedTransform::Scale([number(value)?; 3])),
        ("scale" | "s" | "skalieren", [name, value]) => Some(TypedTransform::Scale(along(axis(name)?, number(value)?, 1.0))),
        _ => None,
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
