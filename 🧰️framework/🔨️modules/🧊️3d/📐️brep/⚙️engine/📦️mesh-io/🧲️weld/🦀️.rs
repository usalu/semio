//! 🧲️ Protected vertex welding of a triangle soup, planned one bounded item at a time before any topology exists.

use semio_framework_3d_brep_vector::Pnt3;

/// 🪄️ The tolerance that asks for a weld relative to the mesh size and its shortest edges.
pub const AUTOMATIC_WELD: f64 = 0.0;

/// 🧾️ What welding adjusted: the distance used, vertices merged, vertices within that distance that kept their own place, and area-free triangles left out.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WeldReport {
    pub tolerance: f64,
    pub welded: usize,
    pub unwelded: usize,
    pub dropped: usize,
}

const NONE: u32 = u32::MAX;
const USED: u32 = 1;
const BAD: u32 = 2;
const CLEAR_CHUNK: usize = 256;

#[derive(Clone, Copy, Default, PartialEq)]
enum Stage {
    #[default]
    Points,
    Faces,
    ClearCells,
    Assign,
    ClearExact,
    ExactEdges,
    ExactFans,
    ClearRound,
    Edges,
    Fans,
    Bound,
    Judge,
    Dissolve,
    Done,
}

#[derive(Clone, Copy)]
enum Array {
    Cells,
    Exact,
    Corner,
    Head,
    Rep,
    Chain,
    Flags,
    MateExact,
    Mate,
    RootExact,
    Root,
    FansExact,
    Fans,
    Link,
}

/// 🗺️ The resumable welding plan: two exactly reserved buffers and a position in them.
#[derive(Default)]
pub(super) struct WeldPlan {
    pub(super) points: Vec<Pnt3>,
    pub(super) words: Vec<u32>,
    stage: Stage,
    item: usize,
    corners: usize,
    slots: usize,
    links: usize,
    low: [f64; 3],
    high: [f64; 3],
    shortest: f64,
    changed: bool,
    report: WeldReport,
}

impl WeldPlan {
    fn table_slots(corners: usize) -> usize {
        (corners * 2).next_power_of_two()
    }

    fn word_count(corners: usize) -> usize {
        Self::table_slots(corners) * 2 + corners * 15
    }

    pub(super) fn reserved_bytes(corners: usize) -> usize {
        corners * std::mem::size_of::<Pnt3>() + Self::word_count(corners) * std::mem::size_of::<u32>()
    }

    pub(super) fn capacity_bytes(&self) -> usize {
        self.points.capacity() * std::mem::size_of::<Pnt3>() + self.words.capacity() * std::mem::size_of::<u32>()
    }

    pub(super) fn is_reserved(&self) -> bool {
        self.corners != 0
    }

    pub(super) fn is_done(&self) -> bool {
        self.stage == Stage::Done
    }

    pub(super) fn report(&self) -> WeldReport {
        self.report
    }

    pub(super) fn tolerance(&self) -> f64 {
        self.report.tolerance
    }

    pub(super) fn reserve(&mut self, corners: usize, tolerance: f64) -> bool {
        if self.points.try_reserve_exact(corners).is_err() || self.words.try_reserve_exact(Self::word_count(corners)).is_err() {
            return false;
        }
        self.words.resize(Self::word_count(corners), 0);
        self.corners = corners;
        self.slots = Self::table_slots(corners);
        self.low = [f64::INFINITY; 3];
        self.high = [f64::NEG_INFINITY; 3];
        self.shortest = f64::INFINITY;
        self.report.tolerance = tolerance;
        true
    }

    fn base(&self, array: Array) -> usize {
        match array {
            Array::Cells => 0,
            Array::Exact => self.slots,
            _ => self.slots * 2 + (array as usize - Array::Corner as usize) * self.corners,
        }
    }

    fn get(&self, array: Array, index: usize) -> u32 {
        self.words[self.base(array) + index]
    }

    fn set(&mut self, array: Array, index: usize, value: u32) {
        let at = self.base(array) + index;
        self.words[at] = value;
    }

    /// 🔎️ The representative vertex and position of corner `corner` once the plan is done.
    pub(super) fn vertex(&self, corner: usize) -> (u32, Pnt3) {
        let rep = self.get(Array::Rep, self.get(Array::Corner, corner) as usize);
        (rep, self.points[rep as usize])
    }

    /// 📐️ True when the corners of `triangle` as given span an area.
    pub(super) fn is_face(&self, triangle: usize) -> bool {
        self.spans(std::array::from_fn(|k| self.get(Array::Corner, triangle * 3 + k) as usize))
    }

    pub(super) fn drop_triangle(&mut self) {
        self.report.dropped += 1;
    }

    fn spans(&self, ids: [usize; 3]) -> bool {
        let [a, b, c] = ids.map(|id| self.points[id]);
        (b - a).cross(c - a).normalized().is_some()
    }

    fn next(&mut self, stage: Stage) {
        self.stage = stage;
        self.item = 0;
    }

    fn hash(&self, key: [u64; 3]) -> usize {
        let mixed = key.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, &word| (hash ^ word).wrapping_mul(0x0100_0000_01b3).rotate_left(23));
        (mixed ^ (mixed >> 32)) as usize & (self.slots - 1)
    }

    fn slot(&self, table: Array, key: [u64; 3], same: impl Fn(&Self, usize) -> bool) -> (usize, Option<usize>) {
        let mut at = self.hash(key);
        loop {
            match self.get(table, at) {
                0 => return (at, None),
                stored if same(self, stored as usize - 1) => return (at, Some(stored as usize - 1)),
                _ => at = (at + 1) & (self.slots - 1),
            }
        }
    }

    fn bits(point: Pnt3) -> [u64; 3] {
        point.to_array().map(|axis| (axis + 0.0).to_bits())
    }

    fn cell(&self, point: Pnt3) -> Option<[i64; 3]> {
        let edge = self.report.tolerance / 3.0_f64.sqrt();
        let cell = point.to_array().map(|axis| (axis / edge).floor());
        cell.iter().all(|axis| axis.abs() < 4.0e15).then(|| cell.map(|axis| axis as i64))
    }

    fn cell_slot(&self, cell: [i64; 3]) -> (usize, Option<usize>) {
        self.slot(Array::Cells, cell.map(|axis| axis as u64), |plan, head| plan.cell(plan.points[head]) == Some(cell))
    }

    fn resolve_tolerance(&mut self) {
        if self.report.tolerance > AUTOMATIC_WELD {
            return;
        }
        let diagonal = (0..3).map(|axis| (self.high[axis] - self.low[axis]).powi(2)).sum::<f64>().sqrt();
        let reach = (0..3).map(|axis| self.high[axis].abs().max(self.low[axis].abs())).fold(0.0, f64::max);
        self.report.tolerance = (self.shortest * 0.25).min(diagonal * 1e-5).max(diagonal * 1e-9).max(reach * 1e-12).max(f64::MIN_POSITIVE);
    }

    fn point_step(&mut self, corner: &dyn Fn(usize) -> Pnt3) {
        let point = corner(self.item);
        for (axis, value) in point.to_array().into_iter().enumerate() {
            self.low[axis] = self.low[axis].min(value);
            self.high[axis] = self.high[axis].max(value);
        }
        let key = Self::bits(point);
        let (at, found) = self.slot(Array::Cells, key, |plan, id| Self::bits(plan.points[id]) == key);
        let id = found.unwrap_or_else(|| {
            self.points.push(point);
            let id = self.points.len() - 1;
            self.set(Array::Cells, at, id as u32 + 1);
            self.set(Array::Head, id, NONE);
            self.set(Array::Rep, id, id as u32);
            id
        });
        self.set(Array::Corner, self.item, id as u32);
        if self.item % 3 == 2 {
            for k in 0..3 {
                let a = self.points[self.get(Array::Corner, self.item - k) as usize];
                let b = self.points[self.get(Array::Corner, self.item - (k + 1) % 3) as usize];
                let length = a.distance(b);
                if length > 0.0 {
                    self.shortest = self.shortest.min(length);
                }
            }
        }
    }

    fn face_step(&mut self) {
        let ids: [usize; 3] = std::array::from_fn(|k| self.get(Array::Corner, self.item * 3 + k) as usize);
        if !self.spans(ids) {
            return;
        }
        for k in 0..3 {
            let (a, b) = (ids[k], ids[(k + 1) % 3]);
            let flags = self.get(Array::Flags, a);
            self.set(Array::Flags, a, flags | USED);
            if self.points[a].distance(self.points[b]) <= self.report.tolerance {
                for (from, to) in [(a, b), (b, a)] {
                    let link = self.links;
                    self.set(Array::Link, link * 2, to as u32);
                    let head = self.get(Array::Head, from);
                    self.set(Array::Link, link * 2 + 1, head);
                    self.set(Array::Head, from, link as u32);
                    self.links += 1;
                }
            }
        }
    }

    fn shares_face_with_member(&self, point: usize, rep: usize) -> bool {
        let mut link = self.get(Array::Head, point);
        while link != NONE {
            let other = self.get(Array::Link, link as usize * 2) as usize;
            if other < point && self.get(Array::Rep, other) as usize == rep {
                return true;
            }
            link = self.get(Array::Link, link as usize * 2 + 1);
        }
        false
    }

    fn assign_step(&mut self) {
        let id = self.item;
        if self.get(Array::Flags, id) & USED == 0 {
            return;
        }
        let point = self.points[id];
        let Some(cell) = self.cell(point) else { return };
        let mut near = false;
        let mut best: Option<(f64, usize)> = None;
        for x in -2..=2 {
            for y in -2..=2 {
                for z in -2..=2 {
                    let mut candidate = self.cell_slot([cell[0] + x, cell[1] + y, cell[2] + z]).1;
                    while let Some(rep) = candidate {
                        let distance = self.points[rep].distance(point);
                        if distance <= self.report.tolerance {
                            near = true;
                            if best.is_none_or(|(least, _)| distance < least) && !self.shares_face_with_member(id, rep) {
                                best = Some((distance, rep));
                            }
                        }
                        let next = self.get(Array::Chain, rep);
                        candidate = (next != 0).then(|| next as usize - 1);
                    }
                }
            }
        }
        if let Some((_, rep)) = best {
            self.set(Array::Rep, id, rep as u32);
            self.report.welded += 1;
            return;
        }
        if near {
            self.report.unwelded += 1;
        }
        let (at, head) = self.cell_slot(cell);
        match head {
            Some(head) => {
                let next = self.get(Array::Chain, head);
                self.set(Array::Chain, id, next);
                self.set(Array::Chain, head, id as u32 + 1);
            }
            None => self.set(Array::Cells, at, id as u32 + 1),
        }
    }

    fn corner_vertex(&self, corner: usize, welded: bool) -> usize {
        let id = self.get(Array::Corner, corner) as usize;
        if welded { self.get(Array::Rep, id) as usize } else { id }
    }

    fn mark(&mut self, vertex: usize) {
        let flags = self.get(Array::Flags, vertex);
        self.set(Array::Flags, vertex, flags | BAD);
    }

    fn find(&mut self, array: Array, mut corner: usize) -> usize {
        loop {
            let parent = self.get(array, corner) as usize;
            if parent == corner {
                return corner;
            }
            let grandparent = self.get(array, parent);
            self.set(array, corner, grandparent);
            corner = grandparent as usize;
        }
    }

    fn join(&mut self, array: Array, a: usize, b: usize) {
        let (a, b) = (self.find(array, a), self.find(array, b));
        self.set(array, a.max(b), a.min(b) as u32);
    }

    fn edge_step(&mut self, welded: bool) {
        if !self.is_face(self.item) {
            return;
        }
        let (table, mate, root) = if welded { (Array::Cells, Array::Mate, Array::Root) } else { (Array::Exact, Array::MateExact, Array::RootExact) };
        let start = self.item * 3;
        let ids: [usize; 3] = std::array::from_fn(|k| self.corner_vertex(start + k, welded));
        if welded && !self.spans(ids) {
            ids.into_iter().for_each(|id| self.mark(id));
            return;
        }
        let turn = |corner: usize| corner / 3 * 3 + (corner % 3 + 1) % 3;
        for k in 0..3 {
            let (a, b) = (ids[k], ids[(k + 1) % 3]);
            let ends = (a.min(b), a.max(b));
            let corner = start + k;
            let (at, found) = self.slot(table, [ends.0 as u64, ends.1 as u64, 0], |plan, first| {
                let (u, v) = (plan.corner_vertex(first, welded), plan.corner_vertex(turn(first), welded));
                (u.min(v), u.max(v)) == ends
            });
            let Some(first) = found else {
                self.set(table, at, corner as u32 + 1);
                continue;
            };
            let (u, v) = (self.corner_vertex(first, welded), self.corner_vertex(turn(first), welded));
            if self.get(mate, first) != NONE || (u < v) == (a < b) {
                if welded {
                    self.mark(a);
                    self.mark(b);
                }
                continue;
            }
            self.set(mate, first, corner as u32);
            let (at_a, at_b) = if u == a { (first, turn(first)) } else { (turn(first), first) };
            self.join(root, at_a, corner);
            self.join(root, at_b, turn(corner));
        }
    }

    fn fan_step(&mut self, welded: bool) {
        if !self.is_face(self.item / 3) {
            return;
        }
        let (root, fans) = if welded { (Array::Root, Array::Fans) } else { (Array::RootExact, Array::FansExact) };
        if self.find(root, self.item) == self.item {
            let vertex = self.corner_vertex(self.item, welded);
            let count = self.get(fans, vertex);
            self.set(fans, vertex, count + 1);
        }
    }

    fn clear_step(&mut self, arrays: &[(Array, usize)], next: Stage) {
        let mut offset = self.item;
        for &(array, length) in arrays {
            if offset < length {
                for index in offset..length.min(offset + CLEAR_CHUNK) {
                    let value = match array {
                        Array::Mate | Array::MateExact => NONE,
                        Array::Root | Array::RootExact => index as u32,
                        Array::Flags => self.get(array, index) & USED,
                        _ => 0,
                    };
                    self.set(array, index, value);
                }
                self.item += length.min(offset + CLEAR_CHUNK) - offset;
                return;
            }
            offset -= length;
        }
        self.next(next);
    }

    /// ⏱️ Advances the plan by one bounded item; `corner` reads the position of one triangle corner.
    pub(super) fn step(&mut self, corner: &dyn Fn(usize) -> Pnt3) {
        let (corners, triangles, points) = (self.corners, self.corners / 3, self.points.len());
        match self.stage {
            Stage::Points if self.item == corners => {
                self.resolve_tolerance();
                self.next(Stage::Faces);
                return;
            }
            Stage::Points => self.point_step(corner),
            Stage::Faces if self.item == triangles => return self.next(Stage::ClearCells),
            Stage::Faces => self.face_step(),
            Stage::ClearCells => return self.clear_step(&[(Array::Cells, self.slots), (Array::Chain, corners)], Stage::Assign),
            Stage::Assign if self.item == points => return self.next(if self.report.welded == 0 { Stage::Done } else { Stage::ClearExact }),
            Stage::Assign => self.assign_step(),
            Stage::ClearExact => return self.clear_step(&[(Array::Exact, self.slots), (Array::MateExact, corners), (Array::RootExact, corners), (Array::FansExact, corners)], Stage::ExactEdges),
            Stage::ExactEdges if self.item == triangles => return self.next(Stage::ExactFans),
            Stage::ExactEdges => self.edge_step(false),
            Stage::ExactFans if self.item == corners => return self.next(Stage::ClearRound),
            Stage::ExactFans => self.fan_step(false),
            Stage::ClearRound => {
                self.changed = false;
                return self.clear_step(&[(Array::Cells, self.slots), (Array::Mate, corners), (Array::Root, corners), (Array::Fans, corners), (Array::Flags, corners)], Stage::Edges);
            }
            Stage::Edges if self.item == triangles => return self.next(Stage::Fans),
            Stage::Edges => self.edge_step(true),
            Stage::Fans if self.item == corners => return self.next(Stage::Bound),
            Stage::Fans => self.fan_step(true),
            Stage::Bound if self.item == points => return self.next(Stage::Judge),
            Stage::Bound => {
                let rep = self.get(Array::Rep, self.item) as usize;
                let most = self.get(Array::FansExact, rep).max(self.get(Array::FansExact, self.item));
                self.set(Array::FansExact, rep, most);
            }
            Stage::Judge if self.item == points => return self.next(Stage::Dissolve),
            Stage::Judge => {
                if self.get(Array::Fans, self.item) > self.get(Array::FansExact, self.item) {
                    self.mark(self.item);
                }
            }
            Stage::Dissolve if self.item == points => return self.next(if self.changed { Stage::ClearRound } else { Stage::Done }),
            Stage::Dissolve => {
                let rep = self.get(Array::Rep, self.item) as usize;
                if rep != self.item && self.get(Array::Flags, rep) & BAD != 0 {
                    self.set(Array::Rep, self.item, self.item as u32);
                    self.report.welded -= 1;
                    self.report.unwelded += 1;
                    self.changed = true;
                }
            }
            Stage::Done => return,
        }
        self.item += 1;
    }
}
