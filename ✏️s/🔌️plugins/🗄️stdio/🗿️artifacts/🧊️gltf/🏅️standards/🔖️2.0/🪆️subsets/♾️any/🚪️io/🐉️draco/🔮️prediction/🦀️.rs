//! 🔮️ Attribute prediction: difference, parallelogram, constrained multi-parallelogram, portable texture coordinates and
//! geometric normal, with the wrap and the octahedron correction transforms.

use super::connectivity::{at, next, previous, View, NONE};
use super::entropy::{BitDecoder, Reader};
use super::{Budget, DracoRefusal};
use std::rc::Rc;

const BROKEN: DracoRefusal = DracoRefusal::Malformed("a prediction is inconsistent");

/// 🗺️ The order in which the values of one attribute decoder were written: a corner and a point per value.
pub(super) struct Order {
    pub(super) vertex_entry: Vec<u32>,
    pub(super) corners: Vec<u32>,
    pub(super) points: Vec<u32>,
}

/// 🧱️ Where positions are stored: as decoded integers, or as the floats of the stream.
pub(super) enum Coordinates<'a> {
    Integers(Rc<Vec<i32>>),
    Floats(&'a [u8]),
}

/// 📍️ The positions normals and texture coordinates are predicted from.
pub(super) struct Positions<'a> {
    pub(super) values: Coordinates<'a>,
    pub(super) entry_of_point: Rc<Vec<u32>>,
}

impl Positions<'_> {
    /// 📌️ The position of `point`; a float that is not finite or beyond 32 bits is refused when it is used.
    fn of(&self, point: usize) -> Result<[i128; 3], DracoRefusal> {
        let start = self.entry_of_point.get(point).and_then(|entry| (*entry as usize).checked_mul(3)).ok_or(BROKEN)?;
        let range = start..start.checked_add(3).ok_or(BROKEN)?;
        let mut out = [0i128; 3];
        match &self.values {
            Coordinates::Integers(values) => {
                for (out, value) in out.iter_mut().zip(values.get(range).ok_or(BROKEN)?) {
                    *out = i128::from(*value);
                }
            }
            Coordinates::Floats(bytes) => {
                let range = range.start.checked_mul(4).ok_or(BROKEN)?..range.end.checked_mul(4).ok_or(BROKEN)?;
                for (out, word) in out.iter_mut().zip(bytes.get(range).ok_or(BROKEN)?.chunks_exact(4)) {
                    let value = f32::from_le_bytes([word[0], word[1], word[2], word[3]]);
                    if !(value >= -2_147_483_648.0 && value < 2_147_483_648.0) {
                        return Err(DracoRefusal::Malformed("a position is not a finite 32 bit number"));
                    }
                    *out = i128::from(value as i32);
                }
            }
        }
        Ok(out)
    }
}

/// 🧭️ What the mesh predictions of one attribute look at.
pub(super) struct Context<'a> {
    pub(super) view: Option<View<'a>>,
    pub(super) order: &'a Order,
    pub(super) positions: Option<&'a Positions<'a>>,
}

impl<'a> Context<'a> {
    fn view(&self) -> Result<View<'a>, DracoRefusal> {
        self.view.ok_or(DracoRefusal::Unsupported("mesh prediction without connectivity"))
    }

    /// 🔎️ The value entry of the vertex at `corner`, [`NONE`] when there is none.
    fn entry(&self, view: View<'_>, corner: usize) -> usize {
        at(&self.order.vertex_entry, view.vertex(corner))
    }
}

/// 🎲️ The octahedron a unit normal is unfolded onto, quantized to `bits`.
#[derive(Clone, Copy)]
struct Octahedron {
    modulus: i32,
    largest: i32,
    center: i32,
}

impl Octahedron {
    fn new(largest_quantized: i32) -> Result<Self, DracoRefusal> {
        if largest_quantized < 3 || largest_quantized % 2 == 0 {
            return Err(BROKEN);
        }
        let bits = 32 - largest_quantized.leading_zeros();
        if !(2..=30).contains(&bits) {
            return Err(BROKEN);
        }
        let modulus = (1i32 << bits) - 1;
        Ok(Self { modulus, largest: modulus - 1, center: (modulus - 1) / 2 })
    }

    fn canonical(self, s: i32, t: i32) -> [i32; 2] {
        let (largest, center) = (self.largest, self.center);
        if (s == 0 && (t == 0 || t == largest)) || (s == largest && t == 0) {
            [largest, largest]
        } else if s == 0 && t > center {
            [s, center.wrapping_sub(t.wrapping_sub(center))]
        } else if s == largest && t < center {
            [s, center.wrapping_add(center.wrapping_sub(t))]
        } else if t == largest && s < center {
            [center.wrapping_add(center.wrapping_sub(s)), t]
        } else if t == 0 && s > center {
            [center.wrapping_sub(s.wrapping_sub(center)), t]
        } else {
            [s, t]
        }
    }

    fn inside_diamond(self, point: [i32; 2]) -> bool {
        i64::from(point[0]).abs() + i64::from(point[1]).abs() <= i64::from(self.center)
    }

    fn invert_diamond(self, [s, t]: [i32; 2]) -> [i32; 2] {
        let (sign_s, sign_t) = if s >= 0 && t >= 0 {
            (1, 1)
        } else if s <= 0 && t <= 0 {
            (-1, -1)
        } else {
            (if s > 0 { 1 } else { -1 }, if t > 0 { 1 } else { -1 })
        };
        let (corner_s, corner_t) = (sign_s * self.center, sign_t * self.center);
        let mut u = s.wrapping_add(s).wrapping_sub(corner_s);
        let mut v = t.wrapping_add(t).wrapping_sub(corner_t);
        (u, v) = if sign_s * sign_t >= 0 { (v.wrapping_neg(), u.wrapping_neg()) } else { (v, u) };
        [u.wrapping_add(corner_s) / 2, v.wrapping_add(corner_t) / 2]
    }

    fn wrap(self, value: i32) -> i32 {
        if value > self.center {
            value.wrapping_sub(self.modulus)
        } else if value < -self.center {
            value.wrapping_add(self.modulus)
        } else {
            value
        }
    }

    fn original(self, predicted: [i32; 2], correction: [i32; 2]) -> [i32; 2] {
        let mut point = [predicted[0].wrapping_sub(self.center), predicted[1].wrapping_sub(self.center)];
        let diamond = self.inside_diamond(point);
        if !diamond {
            point = self.invert_diamond(point);
        }
        let [x, y] = point;
        let bottom_left = (x == 0 && y == 0) || (x < 0 && y <= 0);
        let turns: u32 = if x == 0 {
            if y == 0 { 0 } else if y > 0 { 3 } else { 1 }
        } else if x > 0 {
            if y >= 0 { 2 } else { 1 }
        } else if y <= 0 {
            0
        } else {
            3
        };
        if !bottom_left {
            point = rotate(point, turns);
        }
        let mut original = [self.wrap(point[0].wrapping_add(correction[0])), self.wrap(point[1].wrapping_add(correction[1]))];
        if !bottom_left {
            original = rotate(original, (4 - turns) % 4);
        }
        if !diamond {
            original = self.invert_diamond(original);
        }
        [original[0].wrapping_add(self.center), original[1].wrapping_add(self.center)]
    }
}

fn rotate([x, y]: [i32; 2], turns: u32) -> [i32; 2] {
    match turns {
        1 => [y, x.wrapping_neg()],
        2 => [x.wrapping_neg(), y.wrapping_neg()],
        3 => [y.wrapping_neg(), x],
        _ => [x, y],
    }
}

/// 🔁️ How a stored correction and a prediction give the original value.
#[derive(Clone, Copy)]
enum Transform {
    Wrap { min: i32, max: i32 },
    Octahedron(Octahedron),
}

impl Transform {
    fn read(reader: &mut Reader<'_>, kind: i8) -> Result<Self, DracoRefusal> {
        match kind {
            1 => {
                let (min, max) = (reader.signed()?, reader.signed()?);
                let spread = i64::from(max) - i64::from(min);
                if !(0..i64::from(i32::MAX)).contains(&spread) {
                    return Err(BROKEN);
                }
                Ok(Self::Wrap { min, max })
            }
            3 => {
                let octahedron = Octahedron::new(reader.signed()?)?;
                reader.signed()?;
                Ok(Self::Octahedron(octahedron))
            }
            _ => Err(DracoRefusal::Unsupported("prediction transform")),
        }
    }

    /// ➕️ Replaces the correction of entry `entry` in `values` by its original.
    fn apply(self, predicted: &[i32], values: &mut [i32], entry: usize) -> Result<(), DracoRefusal> {
        let width = predicted.len();
        let start = entry.checked_mul(width).ok_or(BROKEN)?;
        let out = values.get_mut(start..start.checked_add(width).ok_or(BROKEN)?).ok_or(BROKEN)?;
        match self {
            Self::Wrap { min, max } => {
                let span = max.wrapping_sub(min).wrapping_add(1);
                for (out, predicted) in out.iter_mut().zip(predicted) {
                    let mut value = (*predicted).clamp(min, max).wrapping_add(*out);
                    if value > max {
                        value = value.wrapping_sub(span);
                    } else if value < min {
                        value = value.wrapping_add(span);
                    }
                    *out = value;
                }
            }
            Self::Octahedron(octahedron) => {
                if width != 2 {
                    return Err(BROKEN);
                }
                let value = octahedron.original([predicted[0], predicted[1]], [out[0], out[1]]);
                out.copy_from_slice(&value);
            }
        }
        Ok(())
    }
}

/// 🔢️ Whether the corrections of transform `kind` are stored unsigned.
pub(super) fn corrections_are_positive(kind: i8) -> bool {
    kind == 3
}

/// ▱️ `next + previous - opposite` across the edge facing `corner`, when all three are already decoded.
fn parallelogram(context: &Context<'_>, view: View<'_>, values: &[i32], entry_index: usize, corner: usize, out: &mut [i32]) -> bool {
    let opposite = view.opposite(corner);
    if opposite == NONE {
        return false;
    }
    let (across, after, before) = (context.entry(view, opposite), context.entry(view, next(opposite)), context.entry(view, previous(opposite)));
    if across >= entry_index || after >= entry_index || before >= entry_index {
        return false;
    }
    let width = out.len();
    let value = |entry: usize, component: usize| values.get(entry * width + component).copied().unwrap_or(0);
    for (component, out) in out.iter_mut().enumerate() {
        *out = value(after, component).wrapping_add(value(before, component)).wrapping_sub(value(across, component));
    }
    true
}

/// 🚩️ `count` flags of one binary stream, charged as long as the caller holds them.
fn flags(reader: &mut Reader<'_>, count: usize, budget: &mut Budget) -> Result<Vec<bool>, DracoRefusal> {
    budget.charge(count, 1)?;
    let mut bits = BitDecoder::start(reader)?;
    Ok((0..count).map(|_| bits.next()).collect())
}

/// 🎯️ Reads the data of prediction `method` and turns the corrections in `values` (`width` per entry) into originals.
pub(super) fn original(reader: &mut Reader<'_>, method: i8, kind: i8, values: &mut [i32], width: usize, context: &Context<'_>, budget: &mut Budget) -> Result<(), DracoRefusal> {
    let count = if width == 0 { 0 } else { values.len() / width };
    let mut predicted = vec![0i32; width];
    match method {
        0 | 1 => {
            let transform = Transform::read(reader, kind)?;
            for index in 0..count {
                let across = method == 1 && index > 0 && {
                    let corner = at(&context.order.corners, index);
                    parallelogram(context, context.view()?, values, index, corner, &mut predicted)
                };
                if !across && index > 0 {
                    predicted.copy_from_slice(values.get((index - 1) * width..index * width).ok_or(BROKEN)?);
                }
                transform.apply(&predicted, values, index)?;
            }
        }
        4 => {
            let mut creases = Vec::with_capacity(4);
            for _ in 0..4 {
                let count = reader.count(context.view()?.corner_count())?;
                creases.push(if count > 0 { flags(reader, count, budget)? } else { Vec::new() });
            }
            let transform = Transform::read(reader, kind)?;
            constrained(context, transform, &creases, values, width, count)?;
            budget.release(creases.iter().map(Vec::len).sum());
        }
        5 => {
            if width != 2 {
                return Err(BROKEN);
            }
            let corner_count = context.view()?.corner_count();
            let stored = usize::try_from(reader.signed()?).ok().filter(|stored| *stored <= corner_count).ok_or(BROKEN)?;
            let mut orientations = flags(reader, stored, budget)?;
            let mut last = true;
            for orientation in &mut orientations {
                if !*orientation {
                    last = !last;
                }
                *orientation = last;
            }
            let transform = Transform::read(reader, kind)?;
            for index in 0..count {
                let value = texture_coordinate(context, values, index, &mut orientations)?;
                transform.apply(&value, values, index)?;
            }
            budget.release(stored);
        }
        6 => {
            if width != 2 || kind != 3 {
                return Err(BROKEN);
            }
            let octahedron = Octahedron::new(reader.signed()?)?;
            reader.signed()?;
            let mut flip = BitDecoder::start(reader)?;
            for index in 0..count {
                let value = normal(context, octahedron, index, flip.next())?;
                Transform::Octahedron(octahedron).apply(&value, values, index)?;
            }
        }
        _ => return Err(DracoRefusal::Unsupported("prediction scheme")),
    }
    Ok(())
}

fn constrained(context: &Context<'_>, transform: Transform, creases: &[Vec<bool>], values: &mut [i32], width: usize, count: usize) -> Result<(), DracoRefusal> {
    let view = context.view()?;
    let mut used = [0usize; 4];
    let mut predicted = vec![0i32; width];
    let mut found = vec![0i32; width.checked_mul(4).ok_or(BROKEN)?];
    let mut steps = 0usize;
    for index in 0..count {
        if index == 0 {
            transform.apply(&predicted, values, 0)?;
            continue;
        }
        let start = at(&context.order.corners, index);
        let (mut corner, mut leftward, mut parallelograms, mut visited) = (start, true, 0usize, 0usize);
        while corner != NONE && parallelograms < 4 {
            visited += 1;
            steps += 1;
            if visited > view.corner_count() || steps > view.corner_count().saturating_mul(64) {
                return Err(BROKEN);
            }
            let slot = found.get_mut(parallelograms * width..(parallelograms + 1) * width).ok_or(BROKEN)?;
            if parallelogram(context, view, values, index, corner, slot) {
                parallelograms += 1;
            }
            corner = if leftward { view.swing_left(corner) } else { view.swing_right(corner) };
            if corner == start {
                break;
            }
            if corner == NONE && leftward {
                leftward = false;
                corner = view.swing_right(start);
            }
        }
        let mut kept = 0i32;
        predicted.fill(0);
        for candidate in 0..parallelograms {
            let context_index = parallelograms - 1;
            let crease = creases.get(context_index).and_then(|flags| flags.get(used[context_index])).copied().ok_or(BROKEN)?;
            used[context_index] += 1;
            if !crease {
                kept += 1;
                let slot = found.get(candidate * width..(candidate + 1) * width).ok_or(BROKEN)?;
                for (sum, value) in predicted.iter_mut().zip(slot) {
                    *sum = sum.wrapping_add(*value);
                }
            }
        }
        if kept == 0 {
            predicted.copy_from_slice(values.get((index - 1) * width..index * width).ok_or(BROKEN)?);
        } else {
            predicted.iter_mut().for_each(|sum| *sum /= kept);
        }
        transform.apply(&predicted, values, index)?;
    }
    Ok(())
}

fn square_root(number: u64) -> u64 {
    if number == 0 {
        return 0;
    }
    let number = u128::from(number);
    let (mut rest, mut root) = (number, 1u128);
    while rest >= 2 {
        root *= 2;
        rest /= 4;
    }
    loop {
        root = (root + number / root) / 2;
        if root * root <= number {
            return root as u64;
        }
    }
}

/// 🗺️ The texture coordinate of the tip of a triangle, mapped like its positions are.
fn texture_coordinate(context: &Context<'_>, values: &[i32], index: usize, orientations: &mut Vec<bool>) -> Result<[i32; 2], DracoRefusal> {
    let corner = at(&context.order.corners, index);
    let view = context.view()?;
    let (after, before) = (context.entry(view, next(corner)), context.entry(view, previous(corner)));
    if after == NONE || before == NONE {
        return Err(BROKEN);
    }
    let uv = |entry: usize| -> Result<[i32; 2], DracoRefusal> {
        let value = values.get(entry * 2..entry * 2 + 2).ok_or(BROKEN)?;
        Ok([value[0], value[1]])
    };
    if after < index && before < index {
        let (next_uv, previous_uv) = (uv(after)?, uv(before)?);
        if next_uv == previous_uv {
            return Ok(previous_uv);
        }
        let positions = context.positions.ok_or(BROKEN)?;
        let point = |entry: usize| positions.of(at(&context.order.points, entry));
        let (tip, next_position, previous_position) = (point(index)?, point(after)?, point(before)?);
        let edge: [i128; 3] = std::array::from_fn(|axis| previous_position[axis] - next_position[axis]);
        let length = edge.iter().fold(0i128, |sum, value| sum.wrapping_add(value * value));
        if length != 0 {
            let to_tip: [i128; 3] = std::array::from_fn(|axis| tip[axis] - next_position[axis]);
            let dot = (0..3).fold(0i128, |sum, axis| sum.wrapping_add(edge[axis] * to_tip[axis]));
            let edge_uv: [i128; 2] = std::array::from_fn(|axis| i128::from(previous_uv[axis]) - i128::from(next_uv[axis]));
            let along: [i128; 2] = std::array::from_fn(|axis| i128::from(i128::from(next_uv[axis]).wrapping_mul(length).wrapping_add(dot.wrapping_mul(edge_uv[axis])) as i64));
            let foot: [i128; 3] = std::array::from_fn(|axis| next_position[axis] + dot.wrapping_mul(edge[axis]) / length);
            let height = (0..3).fold(0i128, |sum, axis| {
                let delta = tip[axis] - foot[axis];
                sum.wrapping_add(delta.wrapping_mul(delta))
            });
            let scale = i128::from(square_root(height.wrapping_mul(length) as u64));
            let across = [i128::from(edge_uv[1].wrapping_mul(scale) as i64), i128::from(edge_uv[0].wrapping_neg().wrapping_mul(scale) as i64)];
            let sign: i128 = if orientations.pop().ok_or(BROKEN)? { 1 } else { -1 };
            return Ok(std::array::from_fn(|axis| (i128::from((along[axis] + sign * across[axis]) as i64) / length) as i32));
        }
    }
    let fallback = if after < index {
        after
    } else if index > 0 {
        index - 1
    } else {
        return Ok([0, 0]);
    };
    uv(fallback)
}

/// 🧲️ The area-weighted normal of the triangles around a vertex, in octahedral coordinates.
fn normal(context: &Context<'_>, octahedron: Octahedron, index: usize, flip: bool) -> Result<[i32; 2], DracoRefusal> {
    let positions = context.positions.ok_or(BROKEN)?;
    let view = context.view()?;
    let position = |corner: usize| positions.of(at(&context.order.points, context.entry(view, corner)));
    let corner = at(&context.order.corners, index);
    let center = position(corner)?;
    let mut sum = [0i64; 3];
    view.ring(corner, |at| {
        let (one, other) = (position(next(at))?, position(previous(at))?);
        let a: [i128; 3] = std::array::from_fn(|axis| one[axis] - center[axis]);
        let b: [i128; 3] = std::array::from_fn(|axis| other[axis] - center[axis]);
        for (axis, sum) in sum.iter_mut().enumerate() {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            *sum = sum.wrapping_add(a[u].wrapping_mul(b[v]).wrapping_sub(a[v].wrapping_mul(b[u])) as i64);
        }
        Ok(())
    })?;
    let total = sum.iter().fold(0u128, |total, value| total + u128::from(value.unsigned_abs()));
    let bound = 1u128 << 29;
    if total > bound {
        let quotient = i128::from((total / bound) as u64);
        sum = sum.map(|value| (i128::from(value) / quotient) as i64);
    }
    let mut vector = sum.map(|value| value as i32);
    let length = vector.iter().fold(0i64, |length, value| length + i64::from(*value).abs());
    let middle = i64::from(octahedron.center);
    if length == 0 {
        vector = [octahedron.center, 0, 0];
    } else {
        let x = (i64::from(vector[0]) * middle / length) as i32;
        let y = (i64::from(vector[1]) * middle / length) as i32;
        let rest = octahedron.center.wrapping_sub(x.wrapping_abs()).wrapping_sub(y.wrapping_abs());
        vector = [x, y, if vector[2] >= 0 { rest } else { rest.wrapping_neg() }];
    }
    if flip {
        vector = vector.map(i32::wrapping_neg);
    }
    let [x, y, z] = vector;
    let (s, t) = if x >= 0 {
        (y.wrapping_add(octahedron.center), z.wrapping_add(octahedron.center))
    } else {
        (if y < 0 { z.wrapping_abs() } else { octahedron.largest.wrapping_sub(z.wrapping_abs()) }, if z < 0 { y.wrapping_abs() } else { octahedron.largest.wrapping_sub(y.wrapping_abs()) })
    };
    Ok(octahedron.canonical(s, t))
}
