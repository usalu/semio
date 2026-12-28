//! 🕸️ Connectivity: corner tables with attribute seams, the sequential index list, the edgebreaker traversal (standard and
//! valence symbols, topology splits, holes) and the assignment of points to corners.

use super::entropy::{self, BitDecoder, Bits, Reader};
use super::{Budget, DracoLimits, DracoRefusal};
use std::collections::HashMap;

/// 🚫️ No corner or vertex.
pub(super) const NONE: usize = usize::MAX;

/// 🕳️ No corner or vertex as stored.
const EMPTY: u32 = u32::MAX;
/// 🧱️ The most faces whose corners and vertices fit 32 bits.
const MAX_FACES: usize = (u32::MAX / 4) as usize;
/// 📏️ The charged size of one [`Split`].
const SPLIT_BYTES: usize = 12;

const BROKEN: DracoRefusal = DracoRefusal::Malformed("the connectivity is inconsistent");

pub(super) fn next(corner: usize) -> usize {
    match corner {
        NONE => NONE,
        _ if corner % 3 == 2 => corner - 2,
        _ => corner + 1,
    }
}

pub(super) fn previous(corner: usize) -> usize {
    match corner {
        NONE => NONE,
        _ if corner % 3 == 0 => corner + 2,
        _ => corner - 1,
    }
}

pub(super) fn at(values: &[u32], index: usize) -> usize {
    values.get(index).copied().filter(|value| *value != EMPTY).map_or(NONE, |value| value as usize)
}

/// 🔗️ Stores a corner or vertex, [`NONE`] as [`EMPTY`].
fn link(values: &mut [u32], index: usize, value: usize) -> Result<(), DracoRefusal> {
    put(values, index, u32::try_from(value).unwrap_or(EMPTY))
}

fn put<T>(values: &mut [T], index: usize, value: T) -> Result<(), DracoRefusal> {
    *values.get_mut(index).ok_or(BROKEN)? = value;
    Ok(())
}

/// 🪡️ The connectivity of one attribute whose values are split along seam edges.
pub(super) struct Seams {
    edge: Vec<bool>,
    on_seam: Vec<bool>,
    vertex: Vec<u32>,
    leftmost: Vec<u32>,
}

impl Seams {
    fn bytes(&self) -> usize {
        self.edge.len() + self.on_seam.len() + 4 * (self.vertex.len() + self.leftmost.len())
    }
}

/// 🔭️ A corner table: the position connectivity, or the same cut along the seams of one attribute.
#[derive(Clone, Copy)]
pub(super) struct View<'a> {
    base: &'a Corners,
    seams: Option<&'a Seams>,
}

impl<'a> View<'a> {
    pub(super) fn corner_count(self) -> usize {
        self.base.opposite.len()
    }

    pub(super) fn vertex_count(self) -> usize {
        self.seams.map_or(self.base.leftmost.len(), |seams| seams.leftmost.len())
    }

    pub(super) fn opposite(self, corner: usize) -> usize {
        match self.seams {
            Some(seams) if seams.edge.get(corner).copied().unwrap_or(false) => NONE,
            _ => at(&self.base.opposite, corner),
        }
    }

    pub(super) fn vertex(self, corner: usize) -> usize {
        at(self.seams.map_or(&self.base.vertex, |seams| &seams.vertex), corner)
    }

    pub(super) fn leftmost(self, vertex: usize) -> usize {
        at(self.seams.map_or(&self.base.leftmost, |seams| &seams.leftmost), vertex)
    }

    pub(super) fn swing_left(self, corner: usize) -> usize {
        next(self.opposite(next(corner)))
    }

    pub(super) fn swing_right(self, corner: usize) -> usize {
        previous(self.opposite(previous(corner)))
    }

    pub(super) fn right_corner(self, corner: usize) -> usize {
        self.opposite(next(corner))
    }

    pub(super) fn left_corner(self, corner: usize) -> usize {
        self.opposite(previous(corner))
    }

    pub(super) fn on_boundary(self, vertex: usize) -> bool {
        let corner = self.leftmost(vertex);
        corner == NONE || self.swing_left(corner) == NONE
    }

    /// 💫️ Visits the corners around the vertex of `start`: leftwards, then rightwards from `start` when a boundary is met.
    pub(super) fn ring(self, start: usize, mut visit: impl FnMut(usize) -> Result<(), DracoRefusal>) -> Result<(), DracoRefusal> {
        let (mut corner, mut leftward, mut steps) = (start, true, 0usize);
        while corner != NONE {
            steps += 1;
            if steps > self.corner_count() {
                return Err(BROKEN);
            }
            visit(corner)?;
            if leftward {
                corner = self.swing_left(corner);
                if corner == NONE {
                    corner = self.swing_right(start);
                    leftward = false;
                } else if corner == start {
                    corner = NONE;
                }
            } else {
                corner = self.swing_right(corner);
            }
        }
        Ok(())
    }
}

/// 📐️ Opposite corner and vertex of every corner, and one corner of every vertex.
pub(super) struct Corners {
    opposite: Vec<u32>,
    vertex: Vec<u32>,
    leftmost: Vec<u32>,
}

impl Corners {
    pub(super) fn view(&self) -> View<'_> {
        View { base: self, seams: None }
    }

    fn pair(&mut self, one: usize, other: usize) -> Result<(), DracoRefusal> {
        link(&mut self.opposite, one, other)?;
        link(&mut self.opposite, other, one)
    }

    fn map(&mut self, corner: usize, vertex: usize) -> Result<(), DracoRefusal> {
        if vertex == NONE {
            return Err(BROKEN);
        }
        link(&mut self.vertex, corner, vertex)
    }

    /// ✂️ Renumbers the vertices of the table cut along the marked `edge`s.
    fn seams(&self, mut edge: Vec<bool>, budget: &mut Budget) -> Result<Seams, DracoRefusal> {
        let corners = self.opposite.len();
        budget.charge(self.leftmost.len(), 1)?;
        budget.charge(corners, 8)?;
        let mut on_seam = vec![false; self.leftmost.len()];
        for corner in 0..corners {
            if !edge.get(corner).copied().unwrap_or(false) {
                continue;
            }
            for corner in [corner, self.view().opposite(corner)] {
                if corner == NONE {
                    continue;
                }
                put(&mut edge, corner, true)?;
                put(&mut on_seam, self.view().vertex(next(corner)), true)?;
                put(&mut on_seam, self.view().vertex(previous(corner)), true)?;
            }
        }
        let mut seams = Seams { edge, on_seam, vertex: vec![EMPTY; corners], leftmost: Vec::with_capacity(corners) };
        let mut steps = 0usize;
        for vertex in 0..self.leftmost.len() {
            let start = self.view().leftmost(vertex);
            if start == NONE {
                continue;
            }
            let mut first = start;
            if seams.on_seam.get(vertex).copied().unwrap_or(false) {
                let cut = View { base: self, seams: Some(&seams) };
                let mut corner = cut.swing_left(first);
                while corner != NONE {
                    first = corner;
                    corner = cut.swing_left(corner);
                    steps += 1;
                    if corner == start || steps > corners.saturating_mul(2) {
                        return Err(BROKEN);
                    }
                }
            }
            let mut id = seams.leftmost.len();
            link(&mut seams.vertex, first, id)?;
            seams.leftmost.push(first as u32);
            let mut corner = self.view().swing_right(first);
            while corner != NONE && corner != first {
                steps += 1;
                if steps > corners.saturating_mul(4) {
                    return Err(BROKEN);
                }
                if seams.edge.get(next(corner)).copied().unwrap_or(false) {
                    id = seams.leftmost.len();
                    if id >= corners {
                        return Err(BROKEN);
                    }
                    seams.leftmost.push(corner as u32);
                }
                link(&mut seams.vertex, corner, id)?;
                corner = self.view().swing_right(corner);
            }
        }
        seams.leftmost.shrink_to_fit();
        budget.release(4 * (corners - seams.leftmost.len().min(corners)));
        Ok(seams)
    }
}

/// 🧊️ The decoded connectivity: the point of every corner and, for edgebreaker streams, the corner tables. A seam set
/// without an interior seam has no table of its own.
pub(super) struct Mesh {
    pub(super) faces: usize,
    pub(super) points: usize,
    pub(super) indices: Vec<u32>,
    edgebreaker: Option<(Corners, Vec<Option<Seams>>)>,
}

impl Mesh {
    pub(super) fn is_edgebreaker(&self) -> bool {
        self.edgebreaker.is_some()
    }

    pub(super) fn seam_count(&self) -> usize {
        self.edgebreaker.as_ref().map_or(0, |(_, seams)| seams.len())
    }

    /// 🔭️ The position connectivity (`None`) or the one of seam set `seam`.
    pub(super) fn view(&self, seam: Option<usize>) -> Option<View<'_>> {
        let (corners, seams) = self.edgebreaker.as_ref()?;
        match seam {
            Some(index) => Some(View { base: corners, seams: seams.get(index)?.as_ref() }),
            None => Some(corners.view()),
        }
    }

    /// 🧹️ Frees the table of a seam set whose decoder is done.
    pub(super) fn release(&mut self, seam: usize, budget: &mut Budget) {
        let table = self.edgebreaker.as_mut().and_then(|(_, seams)| seams.get_mut(seam)).and_then(Option::take);
        budget.release(table.map_or(0, |table| table.bytes()));
    }
}

/// 📜️ The index list stored as such, entropy coded as differences or in plain.
pub(super) fn sequential(reader: &mut Reader<'_>, limits: &DracoLimits, budget: &mut Budget) -> Result<Mesh, DracoRefusal> {
    let faces = usize::try_from(reader.varint()?).map_err(|_| DracoRefusal::TooLarge)?;
    let points = usize::try_from(reader.varint()?).map_err(|_| DracoRefusal::TooLarge)?;
    if faces > limits.triangles.min(MAX_FACES) || points > limits.points.min(3 * MAX_FACES) {
        return Err(DracoRefusal::TooLarge);
    }
    let count = faces.checked_mul(3).ok_or(DracoRefusal::TooLarge)?;
    budget.charge(count, 4)?;
    let mut indices: Vec<u32> = Vec::with_capacity(count);
    let mut push = |value: u64| -> Result<(), DracoRefusal> {
        indices.push(u32::try_from(value).ok().filter(|index| (*index as usize) < points).ok_or(BROKEN)?);
        Ok(())
    };
    match reader.byte()? {
        0 => {
            let mut last = 0i64;
            for symbol in entropy::symbols(reader, count, 1, budget)? {
                let step = i64::from(symbol >> 1);
                last += if symbol & 1 == 1 { -step } else { step };
                push(u64::try_from(last).map_err(|_| BROKEN)?)?;
            }
            budget.release(4 * count);
        }
        1 => {
            for _ in 0..count {
                push(if points < 1 << 8 {
                    reader.little(1)?
                } else if points < 1 << 16 {
                    reader.little(2)?
                } else if points < 1 << 21 {
                    reader.varint()?
                } else {
                    reader.little(4)?
                })?;
            }
        }
        _ => return Err(DracoRefusal::Unsupported("sequential connectivity coding")),
    }
    Ok(Mesh { faces, points, indices, edgebreaker: None })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Symbol {
    C,
    S,
    L,
    R,
    E,
}

enum Symbols<'a> {
    Standard(Bits<'a>),
    Valence { contexts: Vec<Vec<u32>>, remaining: Vec<usize>, valence: Vec<u32>, active: Option<usize> },
}

impl Symbols<'_> {
    fn next(&mut self) -> Result<Symbol, DracoRefusal> {
        match self {
            Self::Standard(bits) => {
                if bits.read(1)? == 0 {
                    return Ok(Symbol::C);
                }
                Ok(match bits.read(2)? {
                    0 => Symbol::S,
                    1 => Symbol::L,
                    2 => Symbol::R,
                    _ => Symbol::E,
                })
            }
            Self::Valence { contexts, remaining, active, .. } => {
                let Some(context) = *active else { return Ok(Symbol::E) };
                let left = remaining.get_mut(context).ok_or(BROKEN)?;
                *left = left.checked_sub(1).ok_or(BROKEN)?;
                Ok(match contexts.get(context).and_then(|symbols| symbols.get(*left)) {
                    Some(0) => Symbol::C,
                    Some(1) => Symbol::S,
                    Some(2) => Symbol::L,
                    Some(3) => Symbol::R,
                    Some(4) => Symbol::E,
                    _ => return Err(BROKEN),
                })
            }
        }
    }

    /// ⚖️ Updates the valences around the new active corner and picks the context of the next symbol.
    fn reached(&mut self, corners: &Corners, corner: usize, symbol: Symbol) -> Result<(), DracoRefusal> {
        let Self::Valence { valence, active, .. } = self else { return Ok(()) };
        let view = corners.view();
        let added: [u32; 3] = match symbol {
            Symbol::C | Symbol::S => [0, 1, 1],
            Symbol::R => [1, 1, 2],
            Symbol::L => [1, 2, 1],
            Symbol::E => [2, 2, 2],
        };
        for (at_corner, amount) in [corner, next(corner), previous(corner)].into_iter().zip(added) {
            let value = valence.get_mut(view.vertex(at_corner)).ok_or(BROKEN)?;
            *value = value.saturating_add(amount);
        }
        let value = valence.get(view.vertex(next(corner))).copied().ok_or(BROKEN)?;
        *active = Some(value.clamp(2, 7) as usize - 2);
        Ok(())
    }

    fn merge(&mut self, into: usize, from: usize) -> Result<(), DracoRefusal> {
        let Self::Valence { valence, .. } = self else { return Ok(()) };
        let added = valence.get(from).copied().ok_or(BROKEN)?;
        let value = valence.get_mut(into).ok_or(BROKEN)?;
        *value = value.saturating_add(added);
        Ok(())
    }
}

/// ✂️ The S symbol `source` joins the boundary opened at symbol `split` (both counted by the encoder).
struct Split {
    source: u32,
    split: u32,
    right: bool,
}

fn splits(reader: &mut Reader<'_>, faces: usize, budget: &mut Budget) -> Result<Vec<Split>, DracoRefusal> {
    let count = reader.count(faces)?;
    budget.charge(count, SPLIT_BYTES)?;
    let mut out: Vec<Split> = Vec::with_capacity(count);
    let mut last = 0usize;
    for _ in 0..count {
        let source = reader.count(faces)?.checked_add(last).ok_or(BROKEN)?;
        let delta = reader.count(source)?;
        out.push(Split { source: u32::try_from(source).map_err(|_| BROKEN)?, split: u32::try_from(source - delta).map_err(|_| BROKEN)?, right: false });
        last = source;
    }
    if count > 0 {
        let mut bits = Bits::new(reader.rest());
        for split in &mut out {
            split.right = bits.read(1)? == 1;
        }
        reader.take(bits.used())?;
    }
    Ok(out)
}

struct Traversal {
    corners: Corners,
    hole: Vec<bool>,
    isolated: Vec<usize>,
    vertex_limit: usize,
}

impl Traversal {
    fn vertex(&mut self, corner: usize) -> Result<usize, DracoRefusal> {
        let vertex = self.corners.leftmost.len();
        if vertex >= self.vertex_limit {
            return Err(BROKEN);
        }
        self.corners.leftmost.push(u32::try_from(corner).map_err(|_| BROKEN)?);
        self.corners.map(corner, vertex)?;
        Ok(vertex)
    }

    fn replay(&mut self, symbols: &mut Symbols<'_>, count: usize, mut splits: Vec<Split>, keep_isolated: bool) -> Result<Vec<usize>, DracoRefusal> {
        let mut stack: Vec<usize> = Vec::new();
        let mut split_corners: HashMap<usize, usize> = HashMap::new();
        let mut merged = 0usize;
        for id in 0..count {
            let corner = 3 * id;
            let symbol = symbols.next()?;
            let corners = &mut self.corners;
            match symbol {
                Symbol::C => {
                    let a = *stack.last().ok_or(BROKEN)?;
                    let x = corners.view().vertex(next(a));
                    let b = next(corners.view().leftmost(x));
                    if b == NONE || a == b || corners.view().opposite(a) != NONE || corners.view().opposite(b) != NONE {
                        return Err(BROKEN);
                    }
                    corners.pair(a, corner + 1)?;
                    corners.pair(b, corner + 2)?;
                    let (a_previous, b_next) = (corners.view().vertex(previous(a)), corners.view().vertex(next(b)));
                    if x == a_previous || x == b_next {
                        return Err(BROKEN);
                    }
                    corners.map(corner, x)?;
                    corners.map(corner + 1, b_next)?;
                    corners.map(corner + 2, a_previous)?;
                    link(&mut corners.leftmost, a_previous, corner + 2)?;
                    put(&mut self.hole, x, false)?;
                    put_top(&mut stack, corner)?;
                }
                Symbol::R | Symbol::L => {
                    let a = *stack.last().ok_or(BROKEN)?;
                    if corners.view().opposite(a) != NONE {
                        return Err(BROKEN);
                    }
                    let (opposite, left, right) = if symbol == Symbol::R { (corner + 2, corner + 1, corner) } else { (corner + 1, corner, corner + 2) };
                    corners.pair(opposite, a)?;
                    self.vertex(opposite)?;
                    let corners = &mut self.corners;
                    let vertex_right = corners.view().vertex(previous(a));
                    corners.map(right, vertex_right)?;
                    link(&mut corners.leftmost, vertex_right, right)?;
                    let vertex_left = corners.view().vertex(next(a));
                    corners.map(left, vertex_left)?;
                    put_top(&mut stack, corner)?;
                }
                Symbol::S => {
                    let b = stack.pop().ok_or(BROKEN)?;
                    stack.extend(split_corners.get(&id).copied());
                    let a = *stack.last().ok_or(BROKEN)?;
                    if a == b || corners.view().opposite(a) != NONE || corners.view().opposite(b) != NONE {
                        return Err(BROKEN);
                    }
                    corners.pair(a, corner + 2)?;
                    corners.pair(b, corner + 1)?;
                    let p = corners.view().vertex(previous(a));
                    corners.map(corner, p)?;
                    let a_next = corners.view().vertex(next(a));
                    corners.map(corner + 1, a_next)?;
                    let b_previous = corners.view().vertex(previous(b));
                    corners.map(corner + 2, b_previous)?;
                    link(&mut corners.leftmost, b_previous, corner + 2)?;
                    let first = next(b);
                    let n = corners.view().vertex(first);
                    symbols.merge(p, n)?;
                    let leftmost = corners.view().leftmost(n);
                    link(&mut corners.leftmost, p, leftmost)?;
                    let (mut at_corner, mut turned) = (first, 0usize);
                    while at_corner != NONE {
                        (turned, merged) = (turned + 1, merged.saturating_add(1));
                        if turned > corners.opposite.len() || merged > corners.opposite.len().saturating_mul(64) {
                            return Err(BROKEN);
                        }
                        corners.map(at_corner, p)?;
                        at_corner = corners.view().swing_left(at_corner);
                        if at_corner == first {
                            return Err(BROKEN);
                        }
                    }
                    link(&mut corners.leftmost, n, NONE)?;
                    if keep_isolated {
                        self.isolated.push(n);
                    }
                    put_top(&mut stack, corner)?;
                }
                Symbol::E => {
                    for offset in 0..3 {
                        self.vertex(corner + offset)?;
                    }
                    stack.push(corner);
                }
            }
            let active = *stack.last().ok_or(BROKEN)?;
            symbols.reached(&self.corners, active, symbol)?;
            if matches!(symbol, Symbol::R | Symbol::L | Symbol::E) {
                let encoder_id = count - id - 1;
                while let Some(split) = splits.last() {
                    if split.source as usize > encoder_id {
                        return Err(BROKEN);
                    }
                    if split.source as usize != encoder_id {
                        break;
                    }
                    let decoder_id = count.checked_sub(split.split as usize).and_then(|id| id.checked_sub(1)).ok_or(BROKEN)?;
                    split_corners.insert(decoder_id, if split.right { next(active) } else { previous(active) });
                    splits.pop();
                }
            }
        }
        Ok(stack)
    }

    /// 🧶️ Closes the faces the encoder started its components with.
    fn start_faces(&mut self, mut stack: Vec<usize>, mut faces: usize, total: usize, interior: &mut BitDecoder<'_>) -> Result<(), DracoRefusal> {
        while let Some(a) = stack.pop() {
            if !interior.next() {
                continue;
            }
            if faces >= total {
                return Err(BROKEN);
            }
            let view = self.corners.view();
            let vertex_n = view.vertex(next(a));
            let b = next(view.leftmost(vertex_n));
            let vertex_x = view.vertex(next(b));
            let c = next(view.leftmost(vertex_x));
            if b == NONE || c == NONE || a == b || a == c || b == c || view.opposite(a) != NONE || view.opposite(b) != NONE || view.opposite(c) != NONE {
                return Err(BROKEN);
            }
            let vertex_p = view.vertex(next(c));
            let corner = 3 * faces;
            faces += 1;
            for (offset, (other, vertex)) in [(a, vertex_x), (b, vertex_p), (c, vertex_n)].into_iter().enumerate() {
                self.corners.pair(corner + offset, other)?;
                self.corners.map(corner + offset, vertex)?;
                put(&mut self.hole, vertex, false)?;
            }
        }
        if faces != total {
            return Err(BROKEN);
        }
        Ok(())
    }

    /// 🧹️ Moves the highest vertices into the places that merging left empty.
    fn compact(&mut self) -> Result<(), DracoRefusal> {
        let mut vertices = self.corners.leftmost.len();
        for &empty in &self.isolated {
            while vertices > 0 && self.corners.view().leftmost(vertices - 1) == NONE {
                vertices -= 1;
            }
            if vertices == 0 || vertices - 1 < empty {
                continue;
            }
            let source = vertices - 1;
            let start = self.corners.view().leftmost(source);
            let mut ring = Vec::new();
            self.corners.view().ring(start, |corner| {
                ring.push(corner);
                Ok(())
            })?;
            for corner in ring {
                if self.corners.view().vertex(corner) != source {
                    return Err(BROKEN);
                }
                self.corners.map(corner, empty)?;
            }
            link(&mut self.corners.leftmost, empty, start)?;
            link(&mut self.corners.leftmost, source, NONE)?;
            let hole = self.hole.get(source).copied().ok_or(BROKEN)?;
            put(&mut self.hole, empty, hole)?;
            put(&mut self.hole, source, false)?;
            vertices -= 1;
        }
        self.corners.leftmost.truncate(vertices);
        Ok(())
    }
}

fn put_top(stack: &mut [usize], corner: usize) -> Result<(), DracoRefusal> {
    *stack.last_mut().ok_or(BROKEN)? = corner;
    Ok(())
}

/// 🔪️ The corners whose opposite edge is a seam, per attribute, and whether any of them lies inside the surface.
fn seam_edges(corners: &Corners, decoders: &mut [BitDecoder<'_>], budget: &mut Budget) -> Result<Vec<(Vec<bool>, bool)>, DracoRefusal> {
    let count = corners.opposite.len();
    budget.charge(count.saturating_mul(decoders.len()), 1)?;
    let mut edges: Vec<(Vec<bool>, bool)> = decoders.iter().map(|_| (vec![false; count], false)).collect();
    if decoders.is_empty() {
        return Ok(edges);
    }
    for corner in 0..count {
        let opposite = corners.view().opposite(corner);
        if opposite == NONE {
            for (edge, _) in &mut edges {
                put(edge, corner, true)?;
            }
        } else if opposite / 3 >= corner / 3 {
            for (decoder, (edge, interior)) in decoders.iter_mut().zip(&mut edges) {
                if decoder.next() {
                    put(edge, corner, true)?;
                    *interior = true;
                }
            }
        }
    }
    Ok(edges)
}

/// 🧷️ Splits every vertex into one point per distinct combination of attribute seams around it.
fn assign_points(corners: &Corners, hole: &[bool], seams: &[&Seams], with_attribute_data: bool, budget: &mut Budget) -> Result<(Vec<u32>, usize), DracoRefusal> {
    let count = corners.opposite.len();
    budget.charge(count, 4)?;
    if !with_attribute_data {
        if corners.vertex.iter().any(|vertex| *vertex as usize >= corners.leftmost.len()) {
            return Err(BROKEN);
        }
        return Ok((corners.vertex.clone(), corners.leftmost.len()));
    }
    let base = corners.view();
    let mut out = vec![EMPTY; count];
    let (mut points, mut steps) = (0usize, 0usize);
    for vertex in 0..corners.leftmost.len() {
        let start = base.leftmost(vertex);
        if start == NONE {
            continue;
        }
        let mut first = start;
        if !hole.get(vertex).copied().unwrap_or(false) {
            'seams: for seam in seams {
                if !seam.on_seam.get(vertex).copied().unwrap_or(false) {
                    continue;
                }
                let id = at(&seam.vertex, start);
                let mut corner = base.swing_right(start);
                while corner != start {
                    steps += 1;
                    if corner == NONE || steps > count.saturating_mul(32) {
                        return Err(BROKEN);
                    }
                    if at(&seam.vertex, corner) != id {
                        first = corner;
                        break 'seams;
                    }
                    corner = base.swing_right(corner);
                }
            }
        }
        link(&mut out, first, points)?;
        points += 1;
        let mut before = first;
        let mut corner = base.swing_right(first);
        while corner != NONE && corner != first {
            steps += 1;
            if steps > count.saturating_mul(40) {
                return Err(BROKEN);
            }
            let point = if seams.iter().any(|seam| at(&seam.vertex, corner) != at(&seam.vertex, before)) {
                points += 1;
                points - 1
            } else {
                at(&out, before)
            };
            link(&mut out, corner, point)?;
            before = corner;
            corner = base.swing_right(corner);
        }
    }
    if out.contains(&EMPTY) {
        return Err(BROKEN);
    }
    Ok((out, points))
}

/// 🪢️ Rebuilds the connectivity from the edgebreaker symbols.
pub(super) fn edgebreaker(reader: &mut Reader<'_>, limits: &DracoLimits, budget: &mut Budget) -> Result<Mesh, DracoRefusal> {
    let traversal = reader.byte()?;
    if traversal != 0 && traversal != 2 {
        return Err(DracoRefusal::Unsupported("edgebreaker traversal"));
    }
    let new_vertices = usize::try_from(reader.varint()?).map_err(|_| DracoRefusal::TooLarge)?;
    let faces = usize::try_from(reader.varint()?).map_err(|_| DracoRefusal::TooLarge)?;
    if faces > limits.triangles.min(MAX_FACES) {
        return Err(DracoRefusal::TooLarge);
    }
    let corner_count = faces.checked_mul(3).ok_or(DracoRefusal::TooLarge)?;
    if new_vertices > corner_count {
        return Err(BROKEN);
    }
    let attribute_count = usize::from(reader.byte()?);
    let symbol_count = reader.count(faces)?;
    let split_symbols = reader.count(symbol_count)?;
    let splits = splits(reader, faces, budget)?;
    let split_bytes = splits.len() * SPLIT_BYTES;
    let vertex_limit = new_vertices.checked_add(split_symbols).ok_or(BROKEN)?;
    budget.charge(corner_count, 8)?;
    budget.charge(vertex_limit, 4)?;
    let mut scratch = budget.charge(vertex_limit, 1 + 4 + std::mem::size_of::<usize>())?;
    scratch += budget.charge(faces, std::mem::size_of::<usize>())?;
    scratch += budget.charge(split_symbols, 4 * std::mem::size_of::<usize>())?;
    let mut bits = None;
    if traversal == 0 {
        let size = reader.count(reader.remaining())?;
        bits = Some(Bits::new(reader.take(size)?));
    }
    let mut interior = BitDecoder::start(reader)?;
    let mut seam_decoders = Vec::with_capacity(attribute_count);
    for _ in 0..attribute_count {
        seam_decoders.push(BitDecoder::start(reader)?);
    }
    let mut context_bytes = 0;
    let mut symbols = match bits {
        Some(bits) => Symbols::Standard(bits),
        None => {
            let (mut contexts, mut remaining, mut total) = (Vec::with_capacity(6), Vec::with_capacity(6), 0usize);
            for _ in 0..6 {
                let count = reader.count(faces - total)?;
                total += count;
                contexts.push(entropy::symbols(reader, count, 1, budget)?);
                context_bytes += 4 * count;
                remaining.push(count);
            }
            Symbols::Valence { contexts, remaining, valence: vec![0; vertex_limit], active: None }
        }
    };
    let mut state = Traversal { corners: Corners { opposite: vec![EMPTY; corner_count], vertex: vec![EMPTY; corner_count], leftmost: Vec::with_capacity(vertex_limit) }, hole: vec![true; vertex_limit], isolated: Vec::new(), vertex_limit };
    let stack = state.replay(&mut symbols, symbol_count, splits, attribute_count == 0)?;
    drop(symbols);
    budget.release(split_bytes + context_bytes);
    state.start_faces(stack, symbol_count, faces, &mut interior)?;
    state.compact()?;
    let Traversal { corners, hole, isolated, .. } = state;
    drop(isolated);
    let edges = seam_edges(&corners, &mut seam_decoders, budget)?;
    let mut seams = Vec::with_capacity(edges.len());
    for (edge, interior_seam) in edges {
        if interior_seam {
            seams.push(Some(corners.seams(edge, budget)?));
        } else {
            budget.release(edge.len());
            seams.push(None);
        }
    }
    let (indices, points) = assign_points(&corners, &hole, &seams.iter().flatten().collect::<Vec<_>>(), attribute_count > 0, budget)?;
    if points > limits.points {
        return Err(DracoRefusal::TooLarge);
    }
    drop(hole);
    budget.release(scratch);
    Ok(Mesh { faces, points, indices, edgebreaker: Some((corners, seams)) })
}
