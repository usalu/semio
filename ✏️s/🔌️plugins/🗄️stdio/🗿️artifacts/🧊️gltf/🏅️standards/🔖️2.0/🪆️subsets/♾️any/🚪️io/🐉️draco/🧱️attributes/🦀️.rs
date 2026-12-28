//! 🧱️ Attribute data: the vertex order of each decoder, the sequential value decoders, dequantization and the output
//! arrays per point.

use super::connectivity::{at, next, previous, Mesh, View, NONE};
use super::entropy::{self, Reader};
use super::prediction::{self, Context, Coordinates, Order, Positions};
use super::{Budget, DracoAttribute, DracoComponent, DracoRefusal};
use std::rc::Rc;

const BROKEN: DracoRefusal = DracoRefusal::Malformed("the attribute data is inconsistent");

/// 🗂️ One attribute decoder of the stream and the attributes it carries.
struct Decoder {
    seam: Option<usize>,
    corner_values: bool,
    by_degree: bool,
    attributes: Vec<Descriptor>,
}

#[derive(Clone, Copy)]
struct Descriptor {
    kind: u8,
    data_type: u8,
    components: usize,
    normalized: bool,
    unique_id: u32,
    coding: u8,
}

enum Values<'a> {
    Plain(&'a [u8]),
    Integers(Rc<Vec<i32>>),
}

enum Restore {
    None,
    Range { min: Vec<f32>, range: f32, bits: u8 },
    Octahedral { bits: u8 },
}

/// 📏️ Bytes per component of a Draco data type.
fn width(data_type: u8) -> Result<usize, DracoRefusal> {
    Ok(match data_type {
        1 | 2 | 11 => 1,
        3 | 4 => 2,
        5 | 6 | 9 => 4,
        7 | 8 | 10 => 8,
        _ => return Err(BROKEN),
    })
}

struct Walk<'a> {
    view: View<'a>,
    indices: &'a [u32],
    order: Order,
    faces: Vec<bool>,
}

impl Walk<'_> {
    fn seen_vertex(&self, vertex: usize) -> bool {
        at(&self.order.vertex_entry, vertex) != NONE
    }

    fn seen_face(&self, corner: usize) -> bool {
        corner == NONE || self.faces.get(corner / 3).copied().unwrap_or(true)
    }

    fn mark(&mut self, corner: usize) {
        if let Some(face) = self.faces.get_mut(corner / 3) {
            *face = true;
        }
    }

    fn visit(&mut self, vertex: usize, corner: usize) -> Result<(), DracoRefusal> {
        let point = self.indices.get(corner).copied().ok_or(BROKEN)?;
        let entry = u32::try_from(self.order.corners.len()).map_err(|_| BROKEN)?;
        *self.order.vertex_entry.get_mut(vertex).ok_or(BROKEN)? = entry;
        self.order.corners.push(u32::try_from(corner).map_err(|_| BROKEN)?);
        self.order.points.push(point);
        Ok(())
    }

    fn visit_new(&mut self, corner: usize) -> Result<(), DracoRefusal> {
        let vertex = self.view.vertex(corner);
        if !self.seen_vertex(vertex) {
            self.visit(vertex, corner)?;
        }
        Ok(())
    }

    fn depth_first(&mut self) -> Result<(), DracoRefusal> {
        let view = self.view;
        let mut stack = Vec::new();
        for start in (0..view.corner_count()).step_by(3) {
            if self.seen_face(start) {
                continue;
            }
            stack.push(start);
            self.visit_new(next(start))?;
            self.visit_new(previous(start))?;
            while let Some(&top) = stack.last() {
                if self.seen_face(top) {
                    stack.pop();
                    continue;
                }
                let mut corner = top;
                loop {
                    self.mark(corner);
                    let vertex = view.vertex(corner);
                    if !self.seen_vertex(vertex) {
                        let boundary = view.on_boundary(vertex);
                        self.visit(vertex, corner)?;
                        if !boundary {
                            corner = view.right_corner(corner);
                            if corner == NONE {
                                return Err(BROKEN);
                            }
                            continue;
                        }
                    }
                    let (right, left) = (view.right_corner(corner), view.left_corner(corner));
                    match (self.seen_face(right), self.seen_face(left)) {
                        (true, true) => {
                            stack.pop();
                            break;
                        }
                        (true, false) => corner = left,
                        (false, true) => corner = right,
                        (false, false) => {
                            *stack.last_mut().ok_or(BROKEN)? = left;
                            stack.push(right);
                            break;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn by_degree(&mut self) -> Result<(), DracoRefusal> {
        let view = self.view;
        let mut degree = vec![0u32; view.vertex_count()];
        let mut stacks: [Vec<usize>; 3] = Default::default();
        for start in (0..view.corner_count()).step_by(3) {
            stacks[0].push(start);
            let mut best = 0;
            for corner in [next(start), previous(start), start] {
                self.visit_new(corner)?;
            }
            loop {
                let Some(level) = (best..3).find(|level| !stacks[*level].is_empty()) else { break };
                best = level;
                let Some(mut corner) = stacks[level].pop() else { break };
                if self.seen_face(corner) {
                    continue;
                }
                loop {
                    self.mark(corner);
                    self.visit_new(corner)?;
                    let (right, left) = (view.right_corner(corner), view.left_corner(corner));
                    let (right_seen, left_seen) = (self.seen_face(right), self.seen_face(left));
                    let mut priority = |walk: &Self, corner: usize| -> Result<usize, DracoRefusal> {
                        let vertex = walk.view.vertex(corner);
                        if walk.seen_vertex(vertex) {
                            return Ok(0);
                        }
                        let degree = degree.get_mut(vertex).ok_or(BROKEN)?;
                        *degree += 1;
                        Ok(if *degree > 1 { 1 } else { 2 })
                    };
                    if !left_seen {
                        let level = priority(&*self, left)?;
                        if right_seen && level <= best {
                            corner = left;
                            continue;
                        }
                        stacks[level].push(left);
                        best = best.min(level);
                    }
                    if !right_seen {
                        let level = priority(&*self, right)?;
                        if level <= best {
                            corner = right;
                            continue;
                        }
                        stacks[level].push(right);
                        best = best.min(level);
                    }
                    break;
                }
            }
        }
        Ok(())
    }
}

/// 🚶️ The value order of one decoder, the value of every point and the bytes both hold.
fn order(mesh: &Mesh, decoder: &Decoder, budget: &mut Budget) -> Result<(Order, Vec<u32>, usize), DracoRefusal> {
    let points = budget.charge(mesh.points, 4)?;
    let Some(view) = mesh.view(decoder.seam.filter(|_| decoder.corner_values)) else {
        let order = budget.charge(mesh.points, 4)?;
        let identity = || (0..mesh.points).map(|point| point as u32).collect::<Vec<u32>>();
        return Ok((Order { vertex_entry: Vec::new(), corners: Vec::new(), points: identity() }, identity(), points + order));
    };
    let vertices = view.vertex_count();
    let order_bytes = budget.charge(vertices, 12)?;
    let mut scratch = budget.charge(mesh.faces, 1)?;
    if decoder.by_degree {
        scratch += budget.charge(vertices, 4)?;
        scratch += budget.charge(view.corner_count(), std::mem::size_of::<usize>())?;
    }
    let mut walk = Walk { view, indices: &mesh.indices, order: Order { vertex_entry: vec![u32::MAX; vertices], corners: Vec::with_capacity(vertices), points: Vec::with_capacity(vertices) }, faces: vec![false; mesh.faces] };
    if decoder.by_degree {
        walk.by_degree()?;
    } else {
        walk.depth_first()?;
    }
    let order = walk.order;
    let mut entry_of_point = vec![u32::MAX; mesh.points];
    for (corner, point) in mesh.indices.iter().enumerate() {
        let entry = order.vertex_entry.get(view.vertex(corner)).copied().filter(|entry| *entry != u32::MAX).ok_or(BROKEN)?;
        *entry_of_point.get_mut(*point as usize).ok_or(BROKEN)? = entry;
    }
    if entry_of_point.contains(&u32::MAX) {
        return Err(BROKEN);
    }
    budget.release(scratch);
    Ok((order, entry_of_point, points + order_bytes))
}

fn descriptors(reader: &mut Reader<'_>, total: &mut usize) -> Result<Vec<Descriptor>, DracoRefusal> {
    let count = reader.count(64)?;
    *total += count;
    if count == 0 || *total > 64 {
        return Err(BROKEN);
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let (kind, data_type, components, normalized) = (reader.byte()?, reader.byte()?, usize::from(reader.byte()?), reader.byte()? != 0);
        let unique_id = u32::try_from(reader.varint()?).map_err(|_| BROKEN)?;
        width(data_type)?;
        if components == 0 {
            return Err(BROKEN);
        }
        out.push(Descriptor { kind, data_type, components, normalized, unique_id, coding: 0 });
    }
    for descriptor in &mut out {
        descriptor.coding = reader.byte()?;
        if descriptor.coding > 3 {
            return Err(DracoRefusal::Unsupported("attribute coding"));
        }
    }
    Ok(out)
}

fn decoders(reader: &mut Reader<'_>, mesh: &Mesh) -> Result<Vec<Decoder>, DracoRefusal> {
    let count = usize::from(reader.byte()?);
    let mut out: Vec<Decoder> = Vec::new();
    let mut positions = false;
    for _ in 0..count {
        let mut decoder = Decoder { seam: None, corner_values: false, by_degree: false, attributes: Vec::new() };
        if mesh.is_edgebreaker() {
            let data = reader.byte()? as i8;
            let (kind, traversal) = (reader.byte()?, reader.byte()?);
            if kind > 1 || traversal > 1 {
                return Err(DracoRefusal::Unsupported("attribute traversal"));
            }
            decoder.seam = usize::try_from(data).ok();
            decoder.corner_values = kind == 1;
            decoder.by_degree = traversal == 1;
            match decoder.seam {
                None if positions => return Err(BROKEN),
                None => positions = true,
                Some(seam) if seam >= mesh.seam_count() || out.iter().any(|other| other.seam == Some(seam)) => return Err(BROKEN),
                Some(_) => {}
            }
            if decoder.corner_values && (decoder.seam.is_none() || decoder.by_degree) {
                return Err(BROKEN);
            }
        }
        out.push(decoder);
    }
    let mut total = 0;
    for decoder in &mut out {
        decoder.attributes = descriptors(reader, &mut total)?;
    }
    Ok(out)
}

/// 🔢️ The values of one attribute as stored: plain bytes, or predicted integers that stay charged with four bytes each.
fn values<'a>(reader: &mut Reader<'a>, descriptor: Descriptor, view: Option<View<'_>>, order: &Order, positions: Option<&Positions<'_>>, budget: &mut Budget) -> Result<Values<'a>, DracoRefusal> {
    let entries = order.points.len();
    if descriptor.coding == 0 {
        let size = entries.checked_mul(descriptor.components).and_then(|count| count.checked_mul(width(descriptor.data_type).ok()?)).ok_or(BROKEN)?;
        return Ok(Values::Plain(reader.take(size)?));
    }
    let components = if descriptor.coding == 3 {
        if descriptor.components != 3 || descriptor.data_type != 9 {
            return Err(BROKEN);
        }
        2
    } else {
        descriptor.components
    };
    let method = reader.byte()? as i8;
    let transform = if method == -2 { -1 } else { reader.byte()? as i8 };
    let count = entries.checked_mul(components).ok_or(BROKEN)?;
    let stored: Vec<u32> = if reader.byte()? > 0 {
        entropy::symbols(reader, count, components, budget)?
    } else {
        let size = usize::from(reader.byte()?);
        if !(1..=4).contains(&size) {
            return Err(BROKEN);
        }
        budget.charge(count, 4)?;
        let mut stored = Vec::with_capacity(count);
        for _ in 0..count {
            stored.push(reader.little(size)? as u32);
        }
        stored
    };
    let unsigned = prediction::corrections_are_positive(transform);
    let mut integers: Vec<i32> = stored.into_iter().map(|symbol| if unsigned { symbol as i32 } else { (symbol >> 1) as i32 ^ -((symbol & 1) as i32) }).collect();
    if method != -2 {
        prediction::original(reader, method, transform, &mut integers, components, &Context { view, order, positions }, budget)?;
    }
    Ok(Values::Integers(Rc::new(integers)))
}

/// 🔙️ Reads the parameters that turn integers back into floats; they follow the values of all attributes of a decoder.
fn restore(reader: &mut Reader<'_>, descriptor: Descriptor) -> Result<Restore, DracoRefusal> {
    Ok(match descriptor.coding {
        2 => {
            let mut min = Vec::with_capacity(descriptor.components);
            for _ in 0..descriptor.components {
                min.push(reader.float()?);
            }
            let (range, bits) = (reader.float()?, reader.byte()?);
            if !(1..=30).contains(&bits) || descriptor.data_type != 9 {
                return Err(BROKEN);
            }
            Restore::Range { min, range, bits }
        }
        3 => {
            let bits = reader.byte()?;
            if !(2..=30).contains(&bits) {
                return Err(BROKEN);
            }
            Restore::Octahedral { bits }
        }
        _ => Restore::None,
    })
}

/// 🧭️ The unit normal of two octahedral coordinates, in the single precision of the reference.
fn unit_normal(s: i32, t: i32, bits: u8) -> [f32; 3] {
    let scale = 2.0 / ((1i64 << bits) - 2) as f32;
    let (mut y, mut z) = (s as f32 * scale - 1.0, t as f32 * scale - 1.0);
    let x = 1.0 - y.abs() - z.abs();
    let offset = if x < 0.0 { -x } else { 0.0 };
    y += if y < 0.0 { offset } else { -offset };
    z += if z < 0.0 { offset } else { -offset };
    let squared = x * x + y * y + z * z;
    if f64::from(squared) < 1e-6 {
        return [0.0; 3];
    }
    let factor = 1.0 / squared.sqrt();
    [x * factor, y * factor, z * factor]
}

/// 🧵️ The values of every point in the component type of the attribute.
fn output(semantic: &str, descriptor: Descriptor, values: &Values<'_>, restore: &Restore, entry_of_point: &[u32], budget: &mut Budget) -> Result<DracoAttribute, DracoRefusal> {
    let component = match descriptor.data_type {
        1 => DracoComponent::I8,
        2 | 11 => DracoComponent::U8,
        3 => DracoComponent::I16,
        4 => DracoComponent::U16,
        5 => DracoComponent::I32,
        6 => DracoComponent::U32,
        9 => DracoComponent::F32,
        _ => return Err(DracoRefusal::Unsupported("64-bit attribute")),
    };
    if component == DracoComponent::F32 && matches!((values, restore), (Values::Integers(_), Restore::None)) {
        return Err(BROKEN);
    }
    let (width, components) = (component.byte_size(), descriptor.components);
    let length = entry_of_point.len().checked_mul(components).and_then(|count| count.checked_mul(width)).ok_or(DracoRefusal::TooLarge)?;
    budget.charge(length, 1)?;
    let mut out = Vec::with_capacity(length);
    for &entry in entry_of_point {
        let entry = entry as usize;
        match (values, restore) {
            (Values::Plain(bytes), _) => {
                let size = components * width;
                let start = entry.checked_mul(size).ok_or(BROKEN)?;
                out.extend_from_slice(bytes.get(start..start.checked_add(size).ok_or(BROKEN)?).ok_or(BROKEN)?);
            }
            (Values::Integers(integers), Restore::Octahedral { bits }) => {
                let start = entry.checked_mul(2).ok_or(BROKEN)?;
                let pair = integers.get(start..start.checked_add(2).ok_or(BROKEN)?).ok_or(BROKEN)?;
                out.extend(unit_normal(pair[0], pair[1], *bits).iter().flat_map(|value| value.to_le_bytes()));
            }
            (Values::Integers(integers), restore) => {
                let start = entry.checked_mul(components).ok_or(BROKEN)?;
                let element = integers.get(start..start.checked_add(components).ok_or(BROKEN)?).ok_or(BROKEN)?;
                if let Restore::Range { min, range, bits } = restore {
                    let step = *range / ((1u32 << bits) - 1) as f32;
                    out.extend(element.iter().zip(min).flat_map(|(value, min)| (*value as f32 * step + *min).to_le_bytes()));
                } else {
                    element.iter().for_each(|value| out.extend_from_slice(&value.to_le_bytes()[..width]));
                }
            }
        }
    }
    Ok(DracoAttribute { semantic: semantic.into(), unique_id: descriptor.unique_id, component, components, normalized: descriptor.normalized, values: out })
}

/// 📍️ The positions later predictions look at, shared with the decoded values.
fn parent<'a>(values: &Values<'a>, descriptor: Descriptor, entry_of_point: &Rc<Vec<u32>>) -> Option<Positions<'a>> {
    let values = match values {
        Values::Integers(integers) => Coordinates::Integers(Rc::clone(integers)),
        Values::Plain(bytes) if descriptor.data_type == 9 => Coordinates::Floats(*bytes),
        Values::Plain(_) => return None,
    };
    Some(Positions { values, entry_of_point: Rc::clone(entry_of_point) })
}

/// 🎒️ Decodes the attribute decoders of the stream one after another and returns the `wanted` attributes. Work arrays and
/// seam tables are freed as soon as their decoder is done; positions stay for later predictions.
pub(super) fn decode(reader: &mut Reader<'_>, mesh: &mut Mesh, wanted: &[(String, u32)], budget: &mut Budget) -> Result<Vec<DracoAttribute>, DracoRefusal> {
    let decoders = decoders(reader, mesh)?;
    let mut out: Vec<Option<DracoAttribute>> = wanted.iter().map(|_| None).collect();
    let mut positions: Option<Positions<'_>> = None;
    for decoder in &decoders {
        let (order, entry_of_point, order_bytes) = order(mesh, decoder, budget)?;
        let entry_of_point = Rc::new(entry_of_point);
        let view = mesh.view(decoder.seam.filter(|_| decoder.corner_values));
        let mut read = Vec::with_capacity(decoder.attributes.len());
        let mut parent_bytes = 0;
        for &descriptor in &decoder.attributes {
            let stored = values(reader, descriptor, view, &order, positions.as_ref(), budget)?;
            let held = match &stored {
                Values::Integers(integers) => 4 * integers.len(),
                Values::Plain(_) => 0,
            };
            let mut kept = false;
            if descriptor.kind == 0 && descriptor.components == 3 && positions.is_none() {
                positions = parent(&stored, descriptor, &entry_of_point);
                if positions.is_some() {
                    kept = true;
                    parent_bytes = 4 * entry_of_point.len();
                }
            }
            read.push((stored, if kept { 0 } else { held }));
        }
        let mut restores = Vec::with_capacity(read.len());
        for &descriptor in &decoder.attributes {
            restores.push(restore(reader, descriptor)?);
        }
        for ((&descriptor, (stored, held)), restore) in decoder.attributes.iter().zip(read).zip(&restores) {
            for ((semantic, id), slot) in wanted.iter().zip(&mut out) {
                if *id == descriptor.unique_id && slot.is_none() {
                    *slot = Some(output(semantic, descriptor, &stored, restore, &entry_of_point, budget)?);
                }
            }
            drop(stored);
            budget.release(held);
        }
        drop(order);
        budget.release(order_bytes - parent_bytes.min(order_bytes));
        if let Some(seam) = decoder.seam {
            mesh.release(seam, budget);
        }
    }
    wanted.iter().zip(out).map(|((_, id), attribute)| attribute.ok_or(DracoRefusal::MissingAttribute(*id))).collect()
}
