//! 🗺️ Texture charts as budgeted work: islands are cut along seams, flattened with a least squares conformal map (charts that fold are cut
//! again by face direction), scaled to one texel density, turned to their smallest rectangle and packed by a rotating skyline packer.
//!
//! 🔗️ [Least squares conformal maps](https://doi.org/10.1145/566654.566590) · [Skyline packing](https://github.com/juj/RectangleBinPack)

use super::super::*;
use super::CHUNK;
use std::collections::BTreeMap;

type Complex = [f64; 2];

fn product(a: Complex, b: Complex) -> Complex {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

fn conjugate_product(a: Complex, b: Complex) -> Complex {
    [a[0] * b[0] + a[1] * b[1], a[0] * b[1] - a[1] * b[0]]
}

fn combine(a: Complex, scale: f64, b: Complex) -> Complex {
    [a[0] + scale * b[0], a[1] + scale * b[1]]
}

/// 📐️ The smallest cosine between the first face of a chart and every face of it once a folded island is cut again.
const CHART_COSINE: f32 = 0.5;

/// 🔎️ Halvings of the search for the largest scale at which every island fits.
const PACK_ROUNDS: u32 = 32;

/// 📦️ How charts are placed: the free texture distance between two of them in texture units, and whether they may be turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UvPackOptions {
    pub margin: f32,
    pub rotate: bool,
}

impl Default for UvPackOptions {
    fn default() -> Self {
        Self { margin: 4.0 / 512.0, rotate: true }
    }
}

/// 🎛️ What the chart work does to the texture coordinates.
#[derive(Clone, Copy, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub(super) enum Mode {
    Unwrap,
    Pack,
    AverageScale,
}

#[derive(semio_framework_value::RetireOwned)]
struct Chart {
    corners: Vec<u32>,
    uvs: Vec<Complex>,
    world: f64,
}

#[derive(semio_framework_value::RetireOwned)]
struct Triangle {
    corners: [usize; 3],
    weights: [Complex; 3],
    points: [usize; 3],
}

#[derive(semio_framework_value::RetireOwned)]
struct Build {
    corners: Vec<u32>,
    slots: BTreeMap<u32, usize>,
    parent: Vec<usize>,
    positions: Vec<[f32; 3]>,
    local: Vec<usize>,
    triangles: Vec<Triangle>,
    stage: u8,
    cursor: usize,
    open: bool,
    world: f64,
}

#[derive(semio_framework_value::RetireOwned)]
struct Solve {
    triangles: Vec<Triangle>,
    pins: [usize; 2],
    scale: f64,
    diagonal: Vec<f64>,
    x: Vec<Complex>,
    r: Vec<Complex>,
    p: Vec<Complex>,
    z: Vec<Complex>,
    ap: Vec<Complex>,
    stage: u8,
    cursor: usize,
    accumulator: f64,
    rz: f64,
    next: (f64, f64),
    alpha: f64,
    rr_target: f64,
    iterations: usize,
    limit: usize,
}

#[derive(semio_framework_value::RetireOwned)]
struct Item {
    chart: usize,
    size: Complex,
    place: Complex,
    turned: bool,
}

#[derive(semio_framework_value::RetireOwned)]
struct Pack {
    items: Vec<Item>,
    best: Vec<(Complex, bool)>,
    skyline: Vec<[f64; 3]>,
    cursor: usize,
    round: u32,
    low: f64,
    high: f64,
    best_scale: f64,
}

#[derive(semio_framework_value::RetireOwned)]
pub(super) struct Unwrap {
    mesh: HalfedgeMesh,
    mode: Mode,
    margin: f64,
    rotate: bool,
    phase: u8,
    cursor: usize,
    island_of: Vec<u32>,
    stack: Vec<u32>,
    islands: Vec<Vec<u32>>,
    island: usize,
    build: Option<Build>,
    solve: Option<(Build, Solve)>,
    charts: Vec<Chart>,
    pack: Option<Pack>,
    active_uv: Option<String>,
    uv_samples: Vec<semio_framework_value::DslValue>,
    retired_uv: Option<MeshAttribute>,
}

const UNSEEN: u32 = u32::MAX;

impl Unwrap {
    pub(super) fn new(mesh: HalfedgeMesh, mode: Mode, options: UvPackOptions) -> Self {
        let faces = mesh.face_count();
        let active_uv = mesh.attributes.iter().filter(|(_, attribute)| attribute.semantic == MeshAttributeSemantic::Uv).map(|(name, _)| name).min().cloned();
        Self { mesh, mode, margin: f64::from(options.margin), rotate: options.rotate, phase: 0, cursor: 0, island_of: vec![UNSEEN; faces], stack: Vec::new(), islands: Vec::new(), island: 0, build: None, solve: None, charts: Vec::new(), pack: None, active_uv, uv_samples: Vec::new(), retired_uv: None }
    }

    pub(super) fn phase(&self) -> &'static str {
        match self.phase {
            0 => "unwrap-islands",
            1 => "unwrap-triangles",
            2 => "unwrap-solve",
            3 => "unwrap-pack",
            _ => "unwrap-apply",
        }
    }

    pub(super) fn remaining(&self) -> usize {
        let faces = self.mesh.face_count();
        match self.phase {
            0 => faces.saturating_sub(self.cursor).div_ceil(CHUNK) * 3 + 8,
            1 | 2 => {
                let pending: usize = self.islands.iter().skip(self.island).map(|island| island.len().div_ceil(CHUNK) * 3 + 1).sum();
                let solving = self.solve.as_ref().map_or(0, |(_, solve)| solve.limit.saturating_sub(solve.iterations) * (solve.triangles.len().div_ceil(CHUNK) + solve.x.len().div_ceil(CHUNK) * 3 + 1));
                pending + solving.min(1 << 20) + self.mesh.halfedge_count().div_ceil(CHUNK) + PACK_ROUNDS as usize
            }
            3 => self.pack.as_ref().map_or(PACK_ROUNDS as usize, |pack| (PACK_ROUNDS.saturating_sub(pack.round) as usize) * pack.items.len().div_ceil(CHUNK / 4).max(1)) + self.mesh.halfedge_count().div_ceil(CHUNK),
            _ => self.mesh.halfedge_count().saturating_sub(self.cursor).div_ceil(CHUNK),
        }
    }

    pub(super) fn advance(&mut self) -> MeshResult<Option<HalfedgeMesh>> {
        match self.phase {
            0 => self.advance_islands()?,
            1 => self.advance_build()?,
            2 => self.advance_solve()?,
            3 => self.advance_pack()?,
            _ => return self.advance_apply(),
        }
        Ok(None)
    }

    fn loop_of(&self, face: u32) -> impl Iterator<Item = u32> + '_ {
        let first = self.mesh.faces[face as usize].halfedge;
        let mut next = Some(first);
        std::iter::from_fn(move || {
            let current = next?;
            let following = self.mesh.halfedges[current as usize].next;
            next = (following != first).then_some(following);
            Some(current)
        })
    }

    /// 🔗️ The twin across `halfedge` when both sides belong to one chart: not a seam, or for existing charts the same coordinates.
    fn joined(&self, halfedge: u32) -> Option<u32> {
        let corner = &self.mesh.halfedges[halfedge as usize];
        let twin = corner.twin?;
        let other = &self.mesh.halfedges[twin as usize];
        other.face?;
        if self.mode == Mode::Unwrap {
            return (!self.mesh.is_seam_pair(halfedge)).then_some(twin);
        }
        let sides = [halfedge, corner.next];
        let across = [twin, other.next];
        let welded = sides.iter().all(|&side| {
            across.iter().any(|&opposite| {
                let (held, found) = (self.texture_of(side), self.texture_of(opposite));
                self.mesh.halfedges[opposite as usize].vertex == self.mesh.halfedges[side as usize].vertex && (found[0] - held[0]).abs() < 1e-5 && (found[1] - held[1]).abs() < 1e-5
            })
        });
        welded.then_some(twin)
    }

    fn texture_of(&self, halfedge: u32) -> [f32; 2] {
        self.mesh.corner_uv(EdgeId(halfedge)).unwrap_or(self.mesh.halfedges[halfedge as usize].uv)
    }

    fn advance_islands(&mut self) -> MeshResult<()> {
        let faces = self.mesh.face_count();
        for _ in 0..CHUNK {
            let Some(face) = self.stack.pop() else {
                while self.cursor < faces && self.island_of[self.cursor] != UNSEEN {
                    self.cursor += 1;
                }
                if self.cursor == faces {
                    for island in &mut self.islands {
                        island.sort_unstable();
                    }
                    self.phase = 1;
                    self.island = 0;
                    return Ok(());
                }
                self.island_of[self.cursor] = self.islands.len() as u32;
                self.islands.push(Vec::new());
                self.stack.push(self.cursor as u32);
                continue;
            };
            let island = self.island_of[face as usize];
            self.islands[island as usize].push(face);
            let neighbours: Vec<u32> = self.loop_of(face).filter_map(|halfedge| self.joined(halfedge)).filter_map(|twin| self.mesh.halfedges[twin as usize].face).collect();
            for neighbour in neighbours {
                if self.island_of[neighbour as usize] == UNSEEN {
                    self.island_of[neighbour as usize] = island;
                    self.stack.push(neighbour);
                }
            }
        }
        Ok(())
    }

    fn root(parent: &mut [usize], mut slot: usize) -> usize {
        while parent[slot] != slot {
            parent[slot] = parent[parent[slot]];
            slot = parent[slot];
        }
        slot
    }

    fn advance_build(&mut self) -> MeshResult<()> {
        if self.island == self.islands.len() {
            self.phase = 3;
            return Ok(());
        }
        let mut build = self.build.take().unwrap_or(Build { corners: Vec::new(), slots: BTreeMap::new(), parent: Vec::new(), positions: Vec::new(), local: Vec::new(), triangles: Vec::new(), stage: 0, cursor: 0, open: false, world: 0.0 });
        let island = self.island as u32;
        let count = self.islands[self.island].len();
        let end = (build.cursor + CHUNK).min(count);
        for index in build.cursor..end {
            let face = self.islands[self.island][index];
            let halfedges: Vec<u32> = self.loop_of(face).collect();
            match build.stage {
                0 => {
                    for halfedge in halfedges {
                        build.slots.insert(halfedge, build.corners.len());
                        build.parent.push(build.corners.len());
                        build.corners.push(halfedge);
                    }
                }
                1 => {
                    for halfedge in halfedges {
                        let inside = self.joined(halfedge).filter(|&twin| self.mesh.halfedges[twin as usize].face.is_some_and(|face| self.island_of[face as usize] == island));
                        let Some(twin) = inside else {
                            build.open = true;
                            continue;
                        };
                        for side in [halfedge, self.mesh.halfedges[halfedge as usize].next] {
                            for opposite in [twin, self.mesh.halfedges[twin as usize].next] {
                                if self.mesh.halfedges[side as usize].vertex == self.mesh.halfedges[opposite as usize].vertex {
                                    let a = Self::root(&mut build.parent, build.slots[&side]);
                                    let b = Self::root(&mut build.parent, build.slots[&opposite]);
                                    build.parent[a.max(b)] = a.min(b);
                                }
                            }
                        }
                    }
                }
                _ => {
                    let positions: Vec<Vec3> = halfedges.iter().map(|&halfedge| Vec3(self.mesh.vertices[self.mesh.halfedges[halfedge as usize].vertex as usize].position)).collect();
                    let locals: Vec<usize> = halfedges.iter().map(|halfedge| build.local[build.slots[halfedge]]).collect();
                    for triangle in triangulate_polygon(&positions)? {
                        let points = triangle.map(|corner| positions[corner]);
                        build.world += f64::from(points[1].sub(points[0]).cross(points[2].sub(points[0])).length()) * 0.5;
                        if let Some(weights) = conformal_weights(points) {
                            build.triangles.push(Triangle { corners: triangle.map(|corner| locals[corner]), weights, points: triangle.map(|corner| build.slots[&halfedges[corner]]) });
                        }
                    }
                }
            }
        }
        build.cursor = end;
        if end == count {
            build.cursor = 0;
            build.stage += 1;
            if build.stage == 2 {
                let mut names: BTreeMap<usize, usize> = BTreeMap::new();
                for slot in 0..build.corners.len() {
                    let root = Self::root(&mut build.parent, slot);
                    let local = *names.entry(root).or_insert(build.positions.len());
                    if local == build.positions.len() {
                        build.positions.push(self.mesh.vertices[self.mesh.halfedges[build.corners[slot] as usize].vertex as usize].position);
                    }
                    build.local.push(local);
                }
            }
            if build.stage == 3 {
                return self.finish_build(build);
            }
        }
        self.build = Some(build);
        Ok(())
    }

    fn finish_build(&mut self, build: Build) -> MeshResult<()> {
        if self.mode != Mode::Unwrap {
            let uvs: Vec<Complex> = build.corners.iter().map(|&halfedge| self.texture_of(halfedge).map(f64::from)).collect();
            self.charts.push(Chart { corners: build.corners, uvs, world: build.world });
            self.island += 1;
            return Ok(());
        }
        if !build.open && self.cut_island()? {
            return Ok(());
        }
        let mut build = build;
        let triangles = std::mem::take(&mut build.triangles);
        let solve = Solve::new(&build.positions, triangles);
        self.solve = Some((build, solve));
        self.phase = 2;
        Ok(())
    }

    /// ✂️ Cuts the current island into charts of faces that look into one direction; false when it already is one.
    fn cut_island(&mut self) -> MeshResult<bool> {
        let faces = self.islands[self.island].clone();
        if faces.len() < 2 {
            return Ok(false);
        }
        let island = self.island as u32;
        for &face in &faces {
            self.island_of[face as usize] = UNSEEN;
        }
        let mut charts: Vec<Vec<u32>> = Vec::new();
        for &seed in &faces {
            if self.island_of[seed as usize] != UNSEEN {
                continue;
            }
            let name = if charts.is_empty() { island } else { (self.islands.len() + charts.len() - 1) as u32 };
            let facing = self.mesh.face_normal(FaceId(seed))?;
            let mut chart = Vec::new();
            let mut stack = vec![seed];
            self.island_of[seed as usize] = name;
            while let Some(face) = stack.pop() {
                chart.push(face);
                let neighbours: Vec<u32> = self.loop_of(face).filter_map(|halfedge| self.joined(halfedge)).filter_map(|twin| self.mesh.halfedges[twin as usize].face).collect();
                for neighbour in neighbours {
                    let free = self.island_of[neighbour as usize] == UNSEEN && faces.binary_search(&neighbour).is_ok();
                    if free && self.mesh.face_normal(FaceId(neighbour))?.dot(facing) >= CHART_COSINE {
                        self.island_of[neighbour as usize] = name;
                        stack.push(neighbour);
                    }
                }
            }
            chart.sort_unstable();
            charts.push(chart);
        }
        let split = charts.len() > 1;
        let mut charts = charts.into_iter();
        if let Some(first) = charts.next() {
            self.islands[self.island] = first;
        }
        self.islands.extend(charts);
        Ok(split)
    }

    fn advance_solve(&mut self) -> MeshResult<()> {
        let Some((_, solve)) = self.solve.as_mut() else { return Err(MeshKernelError::InvalidHandle) };
        if !solve.advance() {
            return Ok(());
        }
        let Some((build, solve)) = self.solve.take() else { return Err(MeshKernelError::InvalidHandle) };
        let coordinates = solve.coordinates();
        if coordinates.iter().any(|value| !value[0].is_finite() || !value[1].is_finite()) {
            return Err(MeshKernelError::InvalidInput("unwrap-did-not-converge".into()));
        }
        let areas: Vec<f64> = solve.triangles.iter().map(|triangle| area(triangle.corners.map(|corner| coordinates[corner]))).collect();
        let total: f64 = areas.iter().sum();
        let folded = areas.iter().any(|value| value * total.signum() < -1e-7 * total.abs()) || total.abs() <= 0.0;
        self.phase = 1;
        if folded && self.cut_island()? {
            return Ok(());
        }
        let mut uvs: Vec<Complex> = build.local.iter().map(|&local| coordinates[local]).collect();
        if folded {
            uvs = planar_chart(&self.mesh, &self.islands[self.island], &build.corners)?;
        } else if total < 0.0 {
            for uv in &mut uvs {
                uv[1] = -uv[1];
            }
        }
        self.charts.push(Chart { corners: build.corners, uvs, world: build.world });
        self.island += 1;
        Ok(())
    }

    fn start_pack(&mut self) -> MeshResult<()> {
        let textured: f64 = self.charts.iter().map(|chart| self.chart_area(chart)).sum();
        let world: f64 = self.charts.iter().map(|chart| chart.world).sum();
        let density = match self.mode {
            Mode::AverageScale if world > 0.0 => textured / world,
            _ => 1.0,
        };
        for index in 0..self.charts.len() {
            if self.mode == Mode::Pack {
                break;
            }
            let held = self.chart_area(&self.charts[index]);
            if held <= 0.0 || self.charts[index].world <= 0.0 {
                continue;
            }
            let factor = (self.charts[index].world * density / held).sqrt();
            let centre = match self.mode {
                Mode::AverageScale => centre(&self.charts[index].uvs),
                _ => [0.0; 2],
            };
            for uv in &mut self.charts[index].uvs {
                *uv = std::array::from_fn(|axis| centre[axis] + (uv[axis] - centre[axis]) * factor);
            }
        }
        if self.mode == Mode::AverageScale {
            self.phase = 4;
            self.cursor = 0;
            return Ok(());
        }
        let mut items = Vec::with_capacity(self.charts.len());
        for (index, chart) in self.charts.iter_mut().enumerate() {
            if self.rotate {
                let (cos, sin) = smallest_rectangle(&chart.uvs);
                for uv in &mut chart.uvs {
                    *uv = [uv[0] * cos + uv[1] * sin, uv[1] * cos - uv[0] * sin];
                }
            }
            let (low, high) = bounds(&chart.uvs);
            for uv in &mut chart.uvs {
                *uv = [uv[0] - low[0], uv[1] - low[1]];
            }
            items.push(Item { chart: index, size: [(high[0] - low[0]).max(1e-9), (high[1] - low[1]).max(1e-9)], place: [0.0; 2], turned: false });
        }
        let rotate = self.rotate;
        let tall = |item: &Item| if rotate { item.size[0].min(item.size[1]) } else { item.size[1] };
        let wide = |item: &Item| if rotate { item.size[0].max(item.size[1]) } else { item.size[0] };
        items.sort_by(|a, b| tall(b).total_cmp(&tall(a)).then(wide(b).total_cmp(&wide(a))).then(a.chart.cmp(&b.chart)));
        let covered: f64 = items.iter().map(|item| item.size[0] * item.size[1]).sum();
        let longest = items.iter().map(wide).fold(1e-9, f64::max);
        let high = ((1.0 + self.margin) / covered.sqrt()).min(1.0 / longest);
        let best = Vec::new();
        self.pack = Some(Pack { skyline: vec![[0.0, 0.0, 1.0 + self.margin]], best, items, cursor: 0, round: 0, low: 0.0, high, best_scale: 0.0 });
        Ok(())
    }

    fn chart_area(&self, chart: &Chart) -> f64 {
        let slots: BTreeMap<u32, usize> = chart.corners.iter().enumerate().map(|(slot, &halfedge)| (halfedge, slot)).collect();
        chart
            .corners
            .iter()
            .enumerate()
            .map(|(slot, &halfedge)| {
                let next = slots[&self.mesh.halfedges[halfedge as usize].next];
                let (a, b) = (chart.uvs[slot], chart.uvs[next]);
                (a[0] * b[1] - a[1] * b[0]) * 0.5
            })
            .sum::<f64>()
            .abs()
    }

    fn advance_pack(&mut self) -> MeshResult<()> {
        if self.pack.is_none() {
            return self.start_pack();
        }
        let margin = self.margin;
        let rotate = self.rotate;
        let Some(pack) = self.pack.as_mut() else { return Err(MeshKernelError::InvalidHandle) };
        let scale = if pack.round == 0 { pack.high } else { (pack.low + pack.high) * 0.5 };
        let side = 1.0 + margin;
        let end = (pack.cursor + CHUNK / 4).min(pack.items.len());
        let mut fits = true;
        for item in &mut pack.items[pack.cursor..end] {
            let upright = [item.size[0] * scale + margin, item.size[1] * scale + margin];
            let mut found: Option<(Complex, bool)> = None;
            for turned in [false, true] {
                if turned && !rotate {
                    continue;
                }
                let size = if turned { [upright[1], upright[0]] } else { upright };
                if let Some(place) = lowest_place(&pack.skyline, size, side) {
                    let top = |place: Complex, turned: bool| place[1] + if turned { upright[0] } else { upright[1] };
                    if found.is_none_or(|(held, held_turned)| (top(place, turned), place[0]) < (top(held, held_turned), held[0])) {
                        found = Some((place, turned));
                    }
                }
            }
            let Some((place, turned)) = found else {
                fits = false;
                break;
            };
            let size = if turned { [upright[1], upright[0]] } else { upright };
            raise(&mut pack.skyline, place, size);
            item.place = place;
            item.turned = turned;
        }
        pack.cursor = end;
        if fits && end < pack.items.len() {
            return Ok(());
        }
        if fits {
            pack.low = scale;
            pack.best_scale = scale;
            pack.best = pack.items.iter().map(|item| (item.place, item.turned)).collect();
        } else {
            pack.high = scale;
        }
        pack.round += 1;
        pack.cursor = 0;
        pack.skyline = vec![[0.0, 0.0, side]];
        if pack.round < PACK_ROUNDS && !(fits && pack.round == 1) {
            return Ok(());
        }
        if pack.best.is_empty() {
            return Err(MeshKernelError::InvalidInput("unwrap-margin-too-large".into()));
        }
        let Some(pack) = self.pack.take() else { return Err(MeshKernelError::InvalidHandle) };
        for (item, (place, turned)) in pack.items.iter().zip(&pack.best) {
            for uv in &mut self.charts[item.chart].uvs {
                let local = if *turned { [item.size[1] - uv[1], uv[0]] } else { *uv };
                *uv = [place[0] + local[0] * pack.best_scale, place[1] + local[1] * pack.best_scale];
            }
        }
        self.phase = 4;
        self.cursor = 0;
        Ok(())
    }

    fn advance_apply(&mut self) -> MeshResult<Option<HalfedgeMesh>> {
        use semio_framework_value::{DslValue, ValueError, ValueRefusalKind};

        let count = self.mesh.halfedge_count();
        if let Some(chart) = self.charts.pop() {
            let bounded = self.mode != Mode::AverageScale;
            for (&halfedge, uv) in chart.corners.iter().zip(&chart.uvs) {
                self.mesh.halfedges[halfedge as usize].uv = uv.map(|value| if bounded { value.clamp(0.0, 1.0) as f32 } else { value as f32 });
            }
            return Ok(None);
        }
        if self.cursor == 0 && self.active_uv.is_some() {
            self.uv_samples.try_reserve_exact(count).map_err(|_| MeshKernelError::Retained(ValueError::literal(ValueRefusalKind::AllocationFailed, "cannot reserve unwrapped mesh UV samples")))?;
        }
        let end = (self.cursor + CHUNK).min(count);
        if self.active_uv.is_some() {
            for halfedge in &self.mesh.halfedges[self.cursor..end] {
                self.uv_samples.push(DslValue::Array(halfedge.uv.into_iter().map(|value| DslValue::float(f64::from(value))).collect()));
            }
        }
        self.cursor = end;
        if end != count {
            return Ok(None);
        }
        if let Some(name) = &self.active_uv {
            let channel = self.mesh.attributes.get_mut(name).ok_or(MeshKernelError::InvalidHandle)?;
            self.retired_uv = Some(std::mem::replace(channel, MeshAttribute { domain: MeshAttributeDomain::Corner, semantic: MeshAttributeSemantic::Uv, interpolation: MeshAttributeInterpolation::Linear, values: std::mem::take(&mut self.uv_samples), indices: None }));
        }
        Ok(Some(std::mem::replace(&mut self.mesh, HalfedgeMesh::empty())))
    }
}

/// 📐️ Twice-halved signed area of a triangle in the plane.
fn area([a, b, c]: [Complex; 3]) -> f64 {
    ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) * 0.5
}

fn bounds(points: &[Complex]) -> (Complex, Complex) {
    let mut low = [f64::INFINITY; 2];
    let mut high = [f64::NEG_INFINITY; 2];
    for point in points {
        for axis in 0..2 {
            low[axis] = low[axis].min(point[axis]);
            high[axis] = high[axis].max(point[axis]);
        }
    }
    if points.is_empty() {
        return ([0.0; 2], [0.0; 2]);
    }
    (low, high)
}

fn centre(points: &[Complex]) -> Complex {
    let (low, high) = bounds(points);
    [(low[0] + high[0]) * 0.5, (low[1] + high[1]) * 0.5]
}

/// 🪟️ The turn (cosine, sine) under which the points have their smallest axis-aligned rectangle, wider than tall.
fn smallest_rectangle(points: &[Complex]) -> (f64, f64) {
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    sorted.dedup();
    if sorted.len() < 3 {
        return (1.0, 0.0);
    }
    let turns = |a: Complex, b: Complex, c: Complex| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let mut hull: Vec<Complex> = Vec::new();
    for pass in 0..2 {
        let start = hull.len();
        for index in 0..sorted.len() {
            let point = sorted[if pass == 0 { index } else { sorted.len() - 1 - index }];
            while hull.len() >= start + 2 && turns(hull[hull.len() - 2], hull[hull.len() - 1], point) <= 0.0 {
                hull.pop();
            }
            hull.push(point);
        }
        hull.pop();
    }
    let mut best = (f64::INFINITY, 1.0, 0.0);
    let stride = hull.len().div_ceil(180);
    for index in (0..hull.len()).step_by(stride.max(1)) {
        let (a, b) = (hull[index], hull[(index + 1) % hull.len()]);
        let length = (b[0] - a[0]).hypot(b[1] - a[1]);
        if length <= 0.0 {
            continue;
        }
        let (cos, sin) = ((b[0] - a[0]) / length, (b[1] - a[1]) / length);
        let turned: Vec<Complex> = hull.iter().map(|point| [point[0] * cos + point[1] * sin, point[1] * cos - point[0] * sin]).collect();
        let (low, high) = bounds(&turned);
        let (width, height) = (high[0] - low[0], high[1] - low[1]);
        if width * height < best.0 {
            best = if width >= height { (width * height, cos, sin) } else { (width * height, sin, -cos) };
        }
    }
    (best.1, best.2)
}

/// ⬇️ The lowest, then leftmost, position of a `size` rectangle on the skyline of a square of side `side`.
fn lowest_place(skyline: &[[f64; 3]], size: Complex, side: f64) -> Option<Complex> {
    let slack = 1e-12;
    let mut best: Option<Complex> = None;
    for (index, segment) in skyline.iter().enumerate() {
        let x = segment[0];
        if x + size[0] > side + slack {
            break;
        }
        let y = skyline[index..].iter().take_while(|covered| covered[0] < x + size[0] - slack).fold(0.0_f64, |high, covered| high.max(covered[1]));
        if y + size[1] <= side + slack && best.is_none_or(|held| y < held[1] - slack) {
            best = Some([x, y]);
        }
    }
    best
}

/// ⬆️ Raises the skyline under a rectangle placed at `place`.
fn raise(skyline: &mut Vec<[f64; 3]>, place: Complex, size: Complex) {
    let (left, right) = (place[0], place[0] + size[0]);
    let mut next: Vec<[f64; 3]> = Vec::with_capacity(skyline.len() + 2);
    let mut placed = false;
    for &[x, y, width] in skyline.iter() {
        let end = x + width;
        if end <= left + 1e-12 || x >= right - 1e-12 {
            if x >= right - 1e-12 && !placed {
                next.push([left, place[1] + size[1], size[0]]);
                placed = true;
            }
            next.push([x, y, width]);
            continue;
        }
        if x < left - 1e-12 {
            next.push([x, y, left - x]);
        }
        if !placed {
            next.push([left, place[1] + size[1], size[0]]);
            placed = true;
        }
        if end > right + 1e-12 {
            next.push([right, y, end - right]);
        }
    }
    if !placed {
        next.push([left, place[1] + size[1], size[0]]);
    }
    *skyline = next;
}

/// 🪞️ The coordinates of an island that cannot be flattened conformally: its corners seen along its mean normal.
fn planar_chart(mesh: &HalfedgeMesh, faces: &[u32], corners: &[u32]) -> MeshResult<Vec<Complex>> {
    let mut normal = Vec3::ZERO;
    for &face in faces {
        normal = normal.add(mesh.face_normal(FaceId(face))?);
    }
    let normal = if normal.length() > 0.0 { normal.normalize() } else { mesh.face_normal(FaceId(faces.first().copied().unwrap_or(0)))? };
    let up = if normal.y().abs() < 0.9 { Vec3([0.0, 1.0, 0.0]) } else { Vec3([0.0, 0.0, 1.0]) };
    let right = up.cross(normal).normalize();
    let up = normal.cross(right);
    Ok(corners
        .iter()
        .map(|&halfedge| {
            let point = Vec3(mesh.vertices[mesh.halfedges[halfedge as usize].vertex as usize].position);
            [f64::from(point.dot(right)), f64::from(point.dot(up))]
        })
        .collect())
}

/// 🧮️ The complex conformal weights of one triangle: the energy of its image `z` is `|w0 z0 + w1 z1 + w2 z2|²`; `None` for a degenerate triangle.
fn conformal_weights(corners: [Vec3; 3]) -> Option<[Complex; 3]> {
    let point = |vertex: Vec3| vertex.0.map(f64::from);
    let (p0, p1, p2) = (point(corners[0]), point(corners[1]), point(corners[2]));
    let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let v = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
    let length = (e1[0] * e1[0] + e1[1] * e1[1] + e1[2] * e1[2]).sqrt();
    let normal = [e1[1] * v[2] - e1[2] * v[1], e1[2] * v[0] - e1[0] * v[2], e1[0] * v[1] - e1[1] * v[0]];
    let normal_length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    if length < 1e-12 || normal_length < 1e-12 * length * length {
        return None;
    }
    let x_axis = [e1[0] / length, e1[1] / length, e1[2] / length];
    let x3 = v[0] * x_axis[0] + v[1] * x_axis[1] + v[2] * x_axis[2];
    let y3 = normal_length / length;
    let root = (length * y3).sqrt();
    Some([[(x3 - length) / root, y3 / root], [-x3 / root, -y3 / root], [length / root, 0.0]])
}

impl Solve {
    fn new(positions: &[[f32; 3]], triangles: Vec<Triangle>) -> Self {
        let count = positions.len();
        let position = |local: usize| positions[local].map(f64::from);
        let distance = |a: usize, b: usize| (0..3).map(|axis| (position(a)[axis] - position(b)[axis]).powi(2)).sum::<f64>();
        let farthest = |from: usize| (0..count).fold(from, |best, local| if distance(from, local) > distance(from, best) { local } else { best });
        let first = if count > 0 { farthest(0) } else { 0 };
        let second = if count > 0 { farthest(first) } else { 0 };
        let pins = [first, second];
        let scale = if count > 0 { distance(first, second).sqrt() } else { 0.0 };
        let mut diagonal = vec![0.0f64; count];
        for triangle in &triangles {
            for (corner, weight) in triangle.corners.iter().zip(&triangle.weights) {
                diagonal[*corner] += weight[0] * weight[0] + weight[1] * weight[1];
            }
        }
        let zero = || vec![[0.0; 2]; count];
        let mut solve = Self { triangles, pins, scale, diagonal, x: zero(), r: zero(), p: zero(), z: zero(), ap: zero(), stage: 0, cursor: 0, accumulator: 0.0, rz: 0.0, next: (0.0, 0.0), alpha: 0.0, rr_target: 0.0, iterations: 0, limit: (4 * count).clamp(100, 20_000) };
        solve.initialise();
        solve
    }

    fn free(&self, local: usize) -> bool {
        local != self.pins[0] && local != self.pins[1] && self.diagonal[local] > 0.0
    }

    fn initialise(&mut self) {
        let count = self.x.len();
        let mut pinned = vec![[0.0f64; 2]; count];
        if self.pins[1] != self.pins[0] {
            pinned[self.pins[1]] = [1.0, 0.0];
        }
        let mut right = vec![[0.0f64; 2]; count];
        for triangle in &self.triangles {
            let sum = (0..3).fold([0.0; 2], |sum, k| combine(sum, 1.0, product(triangle.weights[k], pinned[triangle.corners[k]])));
            for k in 0..3 {
                right[triangle.corners[k]] = combine(right[triangle.corners[k]], -1.0, conjugate_product(triangle.weights[k], sum));
            }
        }
        let mut rz = 0.0;
        let mut rr = 0.0;
        for local in 0..count {
            if !self.free(local) {
                continue;
            }
            self.r[local] = right[local];
            self.z[local] = [right[local][0] / self.diagonal[local], right[local][1] / self.diagonal[local]];
            self.p[local] = self.z[local];
            rz += right[local][0] * self.z[local][0] + right[local][1] * self.z[local][1];
            rr += right[local][0] * right[local][0] + right[local][1] * right[local][1];
        }
        self.rz = rz;
        self.rr_target = rr * 1e-18;
        self.stage = if rr == 0.0 { 4 } else { 0 };
    }

    /// 🔁️ One unit of the conjugate gradient solve; true once the island is solved.
    fn advance(&mut self) -> bool {
        let count = self.x.len();
        match self.stage {
            0 => {
                let end = (self.cursor + CHUNK).min(self.triangles.len());
                for triangle in &self.triangles[self.cursor..end] {
                    let masked = |k: usize| {
                        let local = triangle.corners[k];
                        if local != self.pins[0] && local != self.pins[1] && self.diagonal[local] > 0.0 { self.p[local] } else { [0.0; 2] }
                    };
                    let sum = (0..3).fold([0.0; 2], |sum, k| combine(sum, 1.0, product(triangle.weights[k], masked(k))));
                    for k in 0..3 {
                        let local = triangle.corners[k];
                        self.ap[local] = combine(self.ap[local], 1.0, conjugate_product(triangle.weights[k], sum));
                    }
                }
                self.cursor = end;
                if self.cursor == self.triangles.len() {
                    self.stage = 1;
                    self.cursor = 0;
                    self.accumulator = 0.0;
                }
            }
            1 => {
                let end = (self.cursor + CHUNK).min(count);
                for local in self.cursor..end {
                    if self.free(local) {
                        self.accumulator += self.p[local][0] * self.ap[local][0] + self.p[local][1] * self.ap[local][1];
                    }
                }
                self.cursor = end;
                if self.cursor == count {
                    if self.accumulator <= 0.0 || !self.accumulator.is_finite() {
                        return true;
                    }
                    self.alpha = self.rz / self.accumulator;
                    self.stage = 2;
                    self.cursor = 0;
                    self.accumulator = 0.0;
                    self.next = (0.0, 0.0);
                }
            }
            2 => {
                let end = (self.cursor + CHUNK).min(count);
                let (mut rz, mut rr) = (self.next.0, self.next.1);
                for local in self.cursor..end {
                    if !self.free(local) {
                        continue;
                    }
                    self.x[local] = combine(self.x[local], self.alpha, self.p[local]);
                    self.r[local] = combine(self.r[local], -self.alpha, self.ap[local]);
                    self.z[local] = [self.r[local][0] / self.diagonal[local], self.r[local][1] / self.diagonal[local]];
                    rz += self.r[local][0] * self.z[local][0] + self.r[local][1] * self.z[local][1];
                    rr += self.r[local][0] * self.r[local][0] + self.r[local][1] * self.r[local][1];
                }
                self.next = (rz, rr);
                self.cursor = end;
                if self.cursor == count {
                    self.iterations += 1;
                    if rr <= self.rr_target || self.iterations >= self.limit || !rz.is_finite() {
                        return true;
                    }
                    self.alpha = rz / self.rz;
                    self.rz = rz;
                    self.stage = 3;
                    self.cursor = 0;
                }
            }
            3 => {
                let end = (self.cursor + CHUNK).min(count);
                for local in self.cursor..end {
                    self.p[local] = if self.free(local) { combine(self.z[local], self.alpha, self.p[local]) } else { [0.0; 2] };
                    self.ap[local] = [0.0; 2];
                }
                self.cursor = end;
                if self.cursor == count {
                    self.stage = 0;
                    self.cursor = 0;
                }
            }
            _ => return true,
        }
        false
    }

    fn coordinates(&self) -> Vec<Complex> {
        let scale = if self.scale > 0.0 { self.scale } else { 1.0 };
        (0..self.x.len())
            .map(|local| {
                let value = if local == self.pins[1] && self.pins[1] != self.pins[0] { [1.0, 0.0] } else { self.x[local] };
                [value[0] * scale, value[1] * scale]
            })
            .collect()
    }
}
