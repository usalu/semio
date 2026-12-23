//! 🧵️ Stitch and cleanup, stepped: the selected faces become the result solid through [`StitchState`], which welds the
//! contacts, groups and orients the shells, places void shells, removes what was not selected and merges coplanar facets,
//! one face, edge or bounded batch of arena slots per unit. See [`super`].

use super::containment::Containment;
use super::*;
use semio_framework_3d_brep_construction::primitives::MergeCoplanarJob;
use semio_framework_3d_brep_construction::staged::{release_job, Rung, StageDetail};

// #region 🔖️Weld
/// 🧵 Angular distance below which two wedge faces around one edge lie in the same direction (two surfaces tangent along the edge: a cylinder resting against a plane); the one whose material turns towards decreasing angle comes first, so each wedge's neighbour on its material side is the wedge it truly pairs with.
const WEDGE_TIE: f64 = 1e-9;

/// 🧵 Pairs the coedges meeting at one non-manifold `edge` into material wedges: each coedge pairs with the neighbour, in angular order around the edge, on the side its solid material lies, when that neighbour's material faces back. `None` when the wedges do not tile (a degenerate contact), leaving the edge alone.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn pair_coedges_around_edge(body: &Body, edge: EdgeId, uses: &[(CoedgeId, FaceId)]) -> Option<Vec<[CoedgeId; 2]>> {
    let data = body.edges.get(edge)?;
    let curve = body.curves3.get(data.curve)?;
    let middle = 0.5 * (data.range.0 + data.range.1);
    let along = curve.tangent(middle)?.normalized()?;
    let reference = along.any_orthogonal();
    let around = along.cross(reference);
    let mut wedges: Vec<(f64, f64, CoedgeId)> = Vec::with_capacity(uses.len());
    for &(coedge, face) in uses {
        let (co, face_data) = (body.coedges.get(coedge)?, body.faces.get(face)?);
        let surface = body.surfaces.get(face_data.surface)?;
        let pcurve = body.curves2.get(co.pcurve?)?;
        let uv = pcurve.eval(0.5 * (co.prange.0 + co.prange.1));
        let outward = surface.normal(uv.x, uv.y)?.normalized()? * if face_data.flipped { -1.0 } else { 1.0 };
        let travel = along * if co.forward != face_data.flipped { 1.0 } else { -1.0 };
        let inward = outward.cross(travel);
        let flat = |v: Vec3| v - along * v.dot(along);
        let direction = flat(inward).normalized()?;
        let material = flat(-outward).normalized()?;
        let angle = direction.dot(around).atan2(direction.dot(reference));
        let sense = if direction.cross(material).dot(along) >= 0.0 { 1.0 } else { -1.0 };
        wedges.push((angle, sense, coedge));
    }
    wedges.sort_by(|a, b| if (a.0 - b.0).abs() <= WEDGE_TIE { a.1.total_cmp(&b.1) } else { a.0.total_cmp(&b.0) });
    let count = wedges.len();
    let neighbour = |i: usize| if wedges[i].1 > 0.0 { (i + 1) % count } else { (i + count - 1) % count };
    let mut taken = vec![false; count];
    let mut pairs = Vec::with_capacity(count / 2);
    for i in 0..count {
        if taken[i] {
            continue;
        }
        let j = neighbour(i);
        if j == i || taken[j] || neighbour(j) != i || wedges[j].1 == wedges[i].1 {
            return None;
        }
        taken[i] = true;
        taken[j] = true;
        pairs.push([wedges[i].2, wedges[j].2]);
    }
    Some(pairs)
}
// #endregion 🔖️Weld

// #region 🔖️Shells
/// 🐚️ Stepped flood fill of faces into groups connected through shared edges: one unit indexes one face, one unit visits one
/// face.
#[derive(Default)]
struct ShellFill {
    faces: Vec<FaceId>,
    indexed: usize,
    edge_faces: HashMap<EdgeId, Vec<FaceId>>,
    adjacency: std::collections::BTreeMap<FaceId, std::collections::BTreeSet<FaceId>>,
    seed: usize,
    visited: HashSet<FaceId>,
    stack: Vec<FaceId>,
    group: Vec<FaceId>,
    groups: Vec<Vec<FaceId>>,
}

impl ShellFill {
    fn new(faces: Vec<FaceId>) -> Self {
        Self { faces, ..Self::default() }
    }

    /// ⏱️ One face; `true` once `groups` is complete.
    fn advance(&mut self, body: &Body) -> bool {
        if let Some(&face) = self.faces.get(self.indexed) {
            self.adjacency.entry(face).or_default();
            for coedge in body.face_coedges(face) {
                let Some(edge) = body.coedges.get(coedge).map(|coedge| coedge.edge) else { continue };
                let sharing = self.edge_faces.entry(edge).or_default();
                for &other in sharing.iter() {
                    self.adjacency.entry(face).or_default().insert(other);
                    self.adjacency.entry(other).or_default().insert(face);
                }
                sharing.push(face);
            }
            self.indexed += 1;
            return false;
        }
        while self.stack.is_empty() {
            let Some(&face) = self.faces.get(self.seed) else { return true };
            self.seed += 1;
            if self.visited.insert(face) {
                self.stack.push(face);
            }
        }
        if let Some(face) = self.stack.pop() {
            self.group.push(face);
            for &other in self.adjacency.get(&face).into_iter().flatten() {
                if self.visited.insert(other) {
                    self.stack.push(other);
                }
            }
        }
        if !self.stack.is_empty() {
            return false;
        }
        self.groups.push(std::mem::take(&mut self.group));
        while self.faces.get(self.seed).is_some_and(|face| self.visited.contains(face)) {
            self.seed += 1;
        }
        self.seed >= self.faces.len()
    }
}

impl Rung for ShellFill {
    fn release(&mut self) -> bool {
        self.faces.release() || self.edge_faces.release() || self.adjacency.release() || self.visited.release() || self.stack.release() || self.group.release() || self.groups.release()
    }
}

/// 🐚️ [`ShellFill`] driven to its groups.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn group_shells(body: &Body, selected: &[FaceId]) -> Vec<Vec<FaceId>> {
    let mut fill = ShellFill::new(selected.to_vec());
    while !fill.advance(body) {}
    fill.groups
}
// #endregion 🔖️Shells

// #region 🔖️Cleanup
/// 🗑️ Stepped removal of one solid wrapper, its shells and every face of them that is not kept: at most one face per unit.
#[derive(Default)]
struct Discard {
    solid: Option<SolidId>,
    planned: bool,
    shells: Vec<ShellId>,
    shell: Option<ShellId>,
    faces: Vec<FaceId>,
}

impl Discard {
    fn new(solid: SolidId) -> Self {
        Self { solid: Some(solid), ..Self::default() }
    }

    /// ⏱️ One face; `true` once the solid is gone.
    fn advance(&mut self, body: &mut Body, keep: &HashSet<FaceId>, rec: &mut OpRecorder) -> bool {
        let Some(solid) = self.solid else { return true };
        if !self.planned {
            let Some(data) = body.solids.get(solid) else { return true };
            self.shells = std::iter::once(data.outer).chain(data.inners.iter().copied()).rev().collect();
            self.planned = true;
        }
        loop {
            if let Some(face) = self.faces.pop() {
                if !keep.contains(&face) {
                    remove_face(body, face, rec);
                }
                return false;
            }
            if let Some(shell) = self.shell.take() {
                remove_shell(body, shell, rec);
            }
            let Some(shell) = self.shells.pop() else { break };
            if let Some(data) = body.shells.get(shell) {
                self.faces = data.faces.iter().rev().copied().collect();
                self.shell = Some(shell);
            }
        }
        remove_wrapper(body, solid, rec);
        self.solid = None;
        true
    }
}

impl Rung for Discard {
    fn release(&mut self) -> bool {
        self.shells.release() || self.faces.release()
    }
}

/// 🔀 Removes every face of `solid`'s shells that is not in `keep`, then the shells and the solid: [`Discard`] driven to
/// its end. A kept face survives without a shell until the caller puts it into one.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn remove_solid_and_orphans(body: &mut Body, solid: SolidId, keep: &HashSet<FaceId>, rec: &mut OpRecorder) {
    let mut discard = Discard::new(solid);
    while !discard.advance(body, keep, rec) {}
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn remove_face(body: &mut Body, face: FaceId, rec: &mut OpRecorder) {
    let Some(data) = body.faces.get(face).cloned() else { return };
    for loop_id in data.outer.into_iter().chain(data.inners.iter().copied()) {
        for coedge in body.loop_coedges(loop_id) {
            body.coedges.remove(coedge);
        }
        body.loops.remove(loop_id);
    }
    rec.record_deleted(data.label);
    body.faces.remove(face);
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn remove_shell(body: &mut Body, shell: ShellId, rec: &mut OpRecorder) {
    if let Some(label) = body.shells.get(shell).map(|shell| shell.label) {
        rec.record_deleted(label);
    }
    body.shells.remove(shell);
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn remove_wrapper(body: &mut Body, solid: SolidId, rec: &mut OpRecorder) {
    if let Some(label) = body.solids.get(solid).map(|solid| solid.label) {
        rec.record_deleted(label);
    }
    body.solids.remove(solid);
}

/// 🧹️ Arena slots one unit of the orphan sweep reads.
pub const SWEEP_SLOTS: usize = 64;

/// 🧹️ The four walks of a [`Sweep`], in order.
#[derive(Clone, Copy, Default)]
enum Pass {
    #[default]
    UsedEdges,
    DeadEdges,
    UsedVertices,
    DeadVertices,
}

/// 🧹️ Stepped removal of every edge and vertex that no coedge or edge references any more, [`SWEEP_SLOTS`] arena slots per
/// unit. `protected_edges` and `protected_vertices` predate the boolean and are never freed: a bare wire's edges carry no
/// coedge at all.
#[derive(Default)]
struct Sweep {
    protected_edges: HashSet<EdgeId>,
    protected_vertices: HashSet<VertexId>,
    used_edges: HashSet<EdgeId>,
    used_vertices: HashSet<VertexId>,
    pass: Pass,
    slot: usize,
}

impl Sweep {
    /// ⏱️ One batch of slots; `true` once the last walk has ended.
    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> bool {
        let count = match self.pass {
            Pass::UsedEdges => body.coedges.slot_count(),
            Pass::DeadEdges | Pass::UsedVertices => body.edges.slot_count(),
            Pass::DeadVertices => body.vertices.slot_count(),
        };
        let end = count.min(self.slot + SWEEP_SLOTS);
        for index in self.slot..end {
            match self.pass {
                Pass::UsedEdges => {
                    if let Some((_, coedge)) = body.coedges.slot_at(index) {
                        self.used_edges.insert(coedge.edge);
                    }
                }
                Pass::DeadEdges => {
                    let Some((edge, label)) = body.edges.slot_at(index).map(|(id, edge)| (id, edge.label)) else { continue };
                    if !self.used_edges.contains(&edge) && !self.protected_edges.contains(&edge) {
                        rec.record_deleted(label);
                        body.edges.remove(edge);
                    }
                }
                Pass::UsedVertices => {
                    if let Some((_, edge)) = body.edges.slot_at(index) {
                        self.used_vertices.insert(edge.v0);
                        self.used_vertices.insert(edge.v1);
                    }
                }
                Pass::DeadVertices => {
                    let Some((vertex, label)) = body.vertices.slot_at(index).map(|(id, vertex)| (id, vertex.label)) else { continue };
                    if !self.used_vertices.contains(&vertex) && !self.protected_vertices.contains(&vertex) {
                        rec.record_deleted(label);
                        body.vertices.remove(vertex);
                    }
                }
            }
        }
        self.slot = end;
        if end < count {
            return false;
        }
        self.slot = 0;
        self.pass = match self.pass {
            Pass::UsedEdges => Pass::DeadEdges,
            Pass::DeadEdges => Pass::UsedVertices,
            Pass::UsedVertices => Pass::DeadVertices,
            Pass::DeadVertices => return true,
        };
        false
    }
}

impl Rung for Sweep {
    fn release(&mut self) -> bool {
        self.protected_edges.release() || self.protected_vertices.release() || self.used_edges.release() || self.used_vertices.release()
    }
}
// #endregion 🔖️Cleanup

// #region 🔖️Stitch
/// 🎟️ What a stitch starts from: the faces the classification selected, the two operand solids they were taken from, the
/// edges and vertices that predate the boolean, and whether the first operand is an open sheet, whose kept faces are wrapped
/// unclosed.
pub struct StitchInput {
    pub selected: Vec<FaceId>,
    pub operands: [SolidId; 2],
    pub protected_edges: HashSet<EdgeId>,
    pub protected_vertices: HashSet<VertexId>,
    pub tol: f64,
    pub sheet: bool,
}

/// 🧭️ What the next unit of a [`StitchState`] does.
#[derive(Clone, Copy)]
enum Stage {
    Pcurves(usize),
    Uses(usize),
    Weld(usize),
    Join(usize),
    Split(usize),
    Shells,
    Orient(usize, usize),
    Voids(usize, usize),
    Assemble(usize),
    Dissolve(usize),
    Remove(usize),
    Sweep,
    Facets,
    Prune,
    Finished,
}

impl Stage {
    fn tag(self) -> &'static str {
        match self {
            Self::Pcurves(_) => "stitch-pcurves",
            Self::Uses(_) | Self::Weld(_) => "stitch-weld",
            Self::Join(_) => "stitch-join-edges",
            Self::Split(_) => "stitch-split-edges",
            Self::Shells => "stitch-shells",
            Self::Orient(..) => "stitch-orient",
            Self::Voids(..) => "stitch-voids",
            Self::Assemble(_) | Self::Dissolve(_) => "stitch-assemble",
            Self::Remove(_) => "stitch-remove",
            Self::Sweep => "stitch-sweep",
            Self::Facets | Self::Prune | Self::Finished => "stitch-facets",
        }
    }
}

/// 🧵️ The stepped stitch of one boolean.
///
/// The selected faces get their p-curves, one face per unit. Vertices of those faces that sit at one position are welded to
/// one id and open edges that coincide are joined, then every edge used by more than two coedges — where lumps merely
/// touch — is split: the coedges are paired around the edge by the angle of each face's inward direction, and every pair
/// beyond the first gets its own copy of the edge, so each lump keeps a manifold boundary.
///
/// The faces are grouped into connected shells and every group is oriented outward by the sign of its volume, probed at the
/// validation's own tolerance since only the sign matters. A group a [`Containment`] places inside another becomes an inverted
/// void shell and every other group joins the outer shell of the one result solid, so no lump is dropped.
///
/// Then both operands lose every face that was not selected, orphan edges and vertices are swept and coplanar facets are
/// merged ([`MergeCoplanarJob`]). A sheet stops after the sweep and wraps its kept faces.
pub struct StitchState {
    stage: Stage,
    phase: &'static str,
    selected: Vec<FaceId>,
    kept: HashSet<FaceId>,
    operands: [SolidId; 2],
    tol: f64,
    sheet: bool,
    uses: HashMap<EdgeId, Vec<(CoedgeId, FaceId)>>,
    edges: Vec<EdgeId>,
    canonical: Vec<(Pnt3, VertexId)>,
    open: Vec<EdgeId>,
    joined: HashSet<EdgeId>,
    fill: ShellFill,
    groups: Vec<Vec<FaceId>>,
    shells: Vec<ShellId>,
    solids: Vec<SolidId>,
    volume: f64,
    measured: bool,
    void_of: Vec<Option<usize>>,
    containment: Option<Containment>,
    outer_faces: Vec<FaceId>,
    void_shells: Vec<ShellId>,
    discard: Discard,
    sweep: Sweep,
    facets: Option<MergeCoplanarJob>,
    result: Option<SolidId>,
    detail: StageDetail,
    done: usize,
    total: usize,
}

impl StitchState {
    /// 🎟️ Plans the stitch; the body is not read before the first unit.
    pub fn new(input: StitchInput) -> Self {
        let StitchInput { selected, operands, protected_edges, protected_vertices, tol, sheet } = input;
        let faces = selected.len();
        Self {
            stage: Stage::Pcurves(0),
            phase: Stage::Pcurves(0).tag(),
            kept: selected.iter().copied().collect(),
            selected,
            operands,
            tol,
            sheet,
            uses: HashMap::new(),
            edges: Vec::new(),
            canonical: Vec::new(),
            open: Vec::new(),
            joined: HashSet::new(),
            fill: ShellFill::default(),
            groups: Vec::new(),
            shells: Vec::new(),
            solids: Vec::new(),
            volume: 0.0,
            measured: true,
            void_of: Vec::new(),
            containment: None,
            outer_faces: Vec::new(),
            void_shells: Vec::new(),
            discard: Discard::default(),
            sweep: Sweep { protected_edges, protected_vertices, ..Sweep::default() },
            facets: None,
            result: None,
            detail: StageDetail { faces_total: faces, ..StageDetail::default() },
            done: 0,
            total: faces,
        }
    }

    /// 🔗️ Starts joining open edges once every contact vertex is welded.
    fn after_weld(&mut self) -> Stage {
        self.open = self.edges.iter().copied().filter(|edge| self.uses[edge].len() == 1).collect();
        self.total += self.open.len() + self.edges.len();
        if self.open.is_empty() {
            Stage::Split(0)
        } else {
            Stage::Join(0)
        }
    }

    fn start_shells(&mut self) -> Stage {
        self.fill = ShellFill::new(self.selected.clone());
        self.total += 2 * self.selected.len();
        Stage::Shells
    }

    fn start_removal(&mut self) -> Stage {
        self.discard = Discard::new(self.operands[0]);
        Stage::Remove(0)
    }

    /// 🫙️ The next ordered pair of lumps a containment proof is owed for, else the assembly.
    fn next_voids(&mut self, mut inner: usize, mut outer: usize) -> Stage {
        let lumps = self.solids.len();
        while inner < lumps {
            if outer >= lumps {
                (inner, outer) = (inner + 1, 0);
            } else if inner == outer || self.void_of[outer] == Some(inner) {
                outer += 1;
            } else {
                return Stage::Voids(inner, outer);
            }
        }
        self.total += 2 * lumps;
        Stage::Assemble(0)
    }

    /// 🧲️ Welds both end vertices of one edge onto the first vertex met at their positions.
    fn weld(&mut self, body: &mut Body, edge: EdgeId) {
        let radius = self.tol.max(1e-9) * 10.0;
        let Some(data) = body.edges.get(edge).cloned() else { return };
        let mut welded = [data.v0, data.v1];
        for vertex in &mut welded {
            let Some(position) = body.vertices.get(*vertex).map(|vertex| vertex.position) else { continue };
            match self.canonical.iter().find(|(point, _)| point.distance(position) <= radius) {
                Some(&(_, existing)) => *vertex = existing,
                None => self.canonical.push((position, *vertex)),
            }
        }
        if let Some(entry) = body.edges.get_mut(edge) {
            (entry.v0, entry.v1) = (welded[0], welded[1]);
        }
    }

    /// 🔗️ Joins open edge `index` with the first later open edge that lies on it.
    fn join(&mut self, body: &mut Body, index: usize) {
        let radius = self.tol.max(1e-9) * 10.0;
        let keep = self.open[index];
        if self.joined.contains(&keep) {
            return;
        }
        for &other in &self.open[index + 1..] {
            if self.joined.contains(&other) {
                continue;
            }
            let (Some(a), Some(b)) = (body.edges.get(keep).cloned(), body.edges.get(other).cloned()) else { continue };
            let closed = a.v0 == a.v1 && b.v0 == b.v1 && a.v0 == b.v0;
            let same_sense = if closed {
                let (Some(ca), Some(cb)) = (body.curves3.get(a.curve), body.curves3.get(b.curve)) else { continue };
                ca.tangent(a.range.0).zip(cb.tangent(b.range.0)).is_some_and(|(x, y)| x.dot(y) >= 0.0)
            } else {
                a.v0 == b.v0 && a.v1 == b.v1
            };
            let opposite_sense = if closed { !same_sense } else { a.v0 == b.v1 && a.v1 == b.v0 };
            if (a.v0 == a.v1 && !closed) || !(same_sense || opposite_sense) {
                continue;
            }
            let (Some(ca), Some(cb)) = (body.curves3.get(a.curve), body.curves3.get(b.curve)) else { continue };
            let along = |t: f64| if same_sense { t } else { 1.0 - t };
            let coincide = [0.25, 0.5, 0.75].into_iter().all(|t| ca.eval(a.range.0 + (a.range.1 - a.range.0) * t).distance(cb.eval(b.range.0 + (b.range.1 - b.range.0) * along(t))) <= radius);
            if !coincide {
                continue;
            }
            for &(coedge, _) in &self.uses[&other] {
                if let Some(entry) = body.coedges.get_mut(coedge) {
                    entry.edge = keep;
                    entry.forward ^= !same_sense;
                }
            }
            self.joined.insert(other);
            break;
        }
    }

    /// ✂️ Gives every wedge pair beyond the first of a non-manifold edge its own copy of the edge.
    fn split(&mut self, body: &mut Body, edge: EdgeId, rec: &mut OpRecorder) {
        if self.joined.contains(&edge) {
            return;
        }
        let uses = &self.uses[&edge];
        if uses.len() < 3 || uses.len() % 2 != 0 {
            return;
        }
        let Some(pairs) = pair_coedges_around_edge(body, edge, uses) else { return };
        let Some(data) = body.edges.get(edge).cloned() else { return };
        for pair in pairs.into_iter().skip(1) {
            let copy = make_edge(body, data.curve, data.range, data.v0, data.v1, data.tol, rec);
            self.detail.edges.push(copy);
            for coedge in pair {
                if let Some(entry) = body.coedges.get_mut(coedge) {
                    entry.edge = copy;
                }
            }
        }
    }

    /// ⏱️ The unit of the current stage and the stage after it.
    fn unit(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<Stage, KernelError> {
        let none = || KernelError::Boolean(BooleanError::InvalidResult("stitch produced no shells".into()));
        Ok(match self.stage {
            Stage::Pcurves(index) => {
                let face = *self.selected.get(index).ok_or_else(none)?;
                self.detail.face = index;
                if let Some(surface) = body.faces.get(face).and_then(|face| body.surfaces.get(face.surface)).cloned() {
                    arrangement::ensure_boundary_pcurves(body, face, &surface, self.tol)?;
                }
                if index + 1 < self.selected.len() {
                    Stage::Pcurves(index + 1)
                } else if self.sheet {
                    self.start_removal()
                } else {
                    self.total += self.selected.len();
                    Stage::Uses(0)
                }
            }
            Stage::Uses(index) => {
                let face = self.selected[index];
                self.detail.face = index;
                for coedge in body.face_coedges(face) {
                    if let Some(edge) = body.coedges.get(coedge).map(|coedge| coedge.edge) {
                        self.uses.entry(edge).or_default().push((coedge, face));
                    }
                }
                if index + 1 < self.selected.len() {
                    Stage::Uses(index + 1)
                } else {
                    self.edges = self.uses.keys().copied().collect();
                    self.edges.sort();
                    self.total += self.edges.len();
                    if self.edges.is_empty() {
                        self.start_shells()
                    } else {
                        Stage::Weld(0)
                    }
                }
            }
            Stage::Weld(index) => {
                self.weld(body, self.edges[index]);
                if index + 1 < self.edges.len() {
                    Stage::Weld(index + 1)
                } else {
                    self.after_weld()
                }
            }
            Stage::Join(index) => {
                self.join(body, index);
                if index + 1 < self.open.len() {
                    Stage::Join(index + 1)
                } else {
                    Stage::Split(0)
                }
            }
            Stage::Split(index) => {
                self.split(body, self.edges[index], rec);
                if index + 1 < self.edges.len() {
                    Stage::Split(index + 1)
                } else {
                    self.start_shells()
                }
            }
            Stage::Shells => {
                if !self.fill.advance(body) {
                    Stage::Shells
                } else {
                    self.groups = std::mem::take(&mut self.fill.groups);
                    if self.groups.is_empty() {
                        return Err(none());
                    }
                    self.total += self.selected.len();
                    Stage::Orient(0, 0)
                }
            }
            Stage::Orient(group, index) => {
                let faces = &self.groups[group];
                if index == 0 {
                    self.shells.push(add_shell(body, faces.clone(), rec));
                    (self.volume, self.measured) = (0.0, true);
                }
                self.detail.face = index;
                match face_volume_contribution(body, faces[index], 1e-3) {
                    Ok(volume) => self.volume += volume,
                    Err(_) => self.measured = false,
                }
                if index + 1 < faces.len() {
                    Stage::Orient(group, index + 1)
                } else {
                    if self.measured && self.volume < 0.0 {
                        for &face in faces {
                            flip_face(body, face);
                        }
                    }
                    self.solids.push(add_solid(body, self.shells[group], Vec::new(), rec));
                    if group + 1 < self.groups.len() {
                        Stage::Orient(group + 1, 0)
                    } else {
                        self.void_of = vec![None; self.solids.len()];
                        self.next_voids(0, 0)
                    }
                }
            }
            Stage::Voids(inner, outer) => {
                let (within, around, tol) = (self.solids[inner], self.solids[outer], self.tol);
                let proof = self.containment.get_or_insert_with(|| Containment::new(body, within, around, tol, false));
                match proof.advance(body) {
                    None => Stage::Voids(inner, outer),
                    Some(held) => {
                        self.containment = None;
                        if held? {
                            self.void_of[inner] = Some(outer);
                            self.next_voids(inner + 1, 0)
                        } else {
                            self.next_voids(inner, outer + 1)
                        }
                    }
                }
            }
            Stage::Assemble(lump) => {
                if self.void_of[lump].is_some() {
                    for &face in &self.groups[lump] {
                        flip_face(body, face);
                    }
                    self.void_shells.push(self.shells[lump]);
                } else {
                    self.outer_faces.extend_from_slice(&self.groups[lump]);
                }
                if lump + 1 < self.solids.len() {
                    Stage::Assemble(lump + 1)
                } else {
                    Stage::Dissolve(0)
                }
            }
            Stage::Dissolve(lump) => {
                remove_wrapper(body, self.solids[lump], rec);
                if self.void_of[lump].is_none() {
                    remove_shell(body, self.shells[lump], rec);
                }
                if lump + 1 < self.solids.len() {
                    Stage::Dissolve(lump + 1)
                } else {
                    if self.outer_faces.is_empty() {
                        return Err(KernelError::Boolean(BooleanError::InvalidResult("stitch found only enclosed shells and no outer boundary".into())));
                    }
                    let outer = add_shell(body, std::mem::take(&mut self.outer_faces), rec);
                    self.result = Some(add_solid(body, outer, std::mem::take(&mut self.void_shells), rec));
                    self.start_removal()
                }
            }
            Stage::Remove(operand) => {
                if !self.discard.advance(body, &self.kept, rec) {
                    Stage::Remove(operand)
                } else if operand == 0 {
                    self.discard = Discard::new(self.operands[1]);
                    Stage::Remove(1)
                } else {
                    Stage::Sweep
                }
            }
            Stage::Sweep => {
                if !self.sweep.advance(body, rec) {
                    Stage::Sweep
                } else if self.sheet {
                    let shell = add_shell(body, self.selected.clone(), rec);
                    self.result = Some(add_solid(body, shell, Vec::new(), rec));
                    Stage::Finished
                } else {
                    self.facets = self.result.map(|solid| MergeCoplanarJob::new(solid, self.tol));
                    Stage::Facets
                }
            }
            Stage::Facets => {
                let job = self.facets.as_mut().ok_or_else(none)?;
                let step = job.advance(body, rec)?;
                if let Some(detail) = job.progress().detail {
                    self.detail.edges = detail.edges;
                }
                match step {
                    StageStep::Working => Stage::Facets,
                    StageStep::Done(StageOutput::Solid(merged)) => match self.result.replace(merged) {
                        Some(stitched) if stitched != merged => {
                            self.discard = Discard::new(stitched);
                            Stage::Prune
                        }
                        _ => Stage::Finished,
                    },
                    StageStep::Done(other) => return Err(KernelError::Operation(format!("coplanar merge did not yield a solid: {other:?}"))),
                }
            }
            Stage::Prune => {
                if self.discard.advance(body, &HashSet::new(), rec) {
                    Stage::Finished
                } else {
                    Stage::Prune
                }
            }
            Stage::Finished => return Err(KernelError::Operation("stitch already finished".into())),
        })
    }
}

impl StagedOperation for StitchState {
    fn progress(&self) -> StageProgress {
        StageProgress { done: self.done, total: self.total, phase: self.phase, detail: Some(self.detail.clone()) }
    }

    fn close(&mut self) -> bool {
        if let Some(proof) = self.containment.as_mut() {
            if proof.close() {
                self.containment = None;
            }
            return false;
        }
        !(release_job(&mut self.facets)
            || self.selected.release()
            || self.kept.release()
            || self.uses.release()
            || self.edges.release()
            || self.canonical.release()
            || self.open.release()
            || self.joined.release()
            || self.fill.release()
            || self.groups.release()
            || self.shells.release()
            || self.solids.release()
            || self.void_of.release()
            || self.outer_faces.release()
            || self.void_shells.release()
            || self.discard.release()
            || self.sweep.release()
            || self.detail.edges.release())
    }

    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError> {
        self.phase = self.stage.tag();
        self.detail.edges.clear();
        self.stage = self.unit(body, rec)?;
        self.done += 1;
        if matches!(self.stage, Stage::Finished) {
            self.total = self.done;
            let solid = self.result.ok_or_else(|| KernelError::Operation("stitch finished without a solid".into()))?;
            return Ok(StageStep::Done(StageOutput::Solid(solid)));
        }
        self.total = self.total.max(self.done + 1);
        Ok(StageStep::Working)
    }
}

/// ♾️ [`StitchState`] driven to the result solid.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn stitch(body: &mut Body, input: StitchInput, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    drive_solid(&mut StitchState::new(input), body, rec)
}
// #endregion 🔖️Stitch
