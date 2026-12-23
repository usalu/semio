//! 🔗️ Merge and remap: the remap, entity count and merge map records with the body merge, compaction remap and counting operations. See [`super`].

use super::*;

// #region ♻️Reachability
const COLD_COMPACT_STOCK:RetainedCloneGrant=RetainedCloneGrant {maximum_items:1<<30,maximum_copy_bytes:1<<30,maximum_capacity_bytes:1<<30,maximum_release_bytes:1<<30,maximum_depth:1<<10};
const COLD_COMPACT_BUDGET:u128=1_000_000_000_000;
const COLD_COMPACT_WORK:u64=1<<20;
/// ♻️ How many slots one [`Body::compact`] call actually freed, per store — informational only.
/// Kept ids never move (no index remap, only [`Store::free`] on the rest), so there is nothing
/// for a caller to translate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Remap {
    pub freed_vertices: usize,
    pub freed_edges: usize,
    pub freed_coedges: usize,
    pub freed_loops: usize,
    pub freed_faces: usize,
    pub freed_shells: usize,
    pub freed_solids: usize,
    pub freed_curves3: usize,
    pub freed_curves2: usize,
    pub freed_surfaces: usize,
}

/// ♻️ Per-store live counts — a cheap sanity probe for tests and diagnostics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EntityCounts {
    pub vertices: usize,
    pub edges: usize,
    pub coedges: usize,
    pub loops: usize,
    pub faces: usize,
    pub shells: usize,
    pub solids: usize,
    pub curves3: usize,
    pub curves2: usize,
    pub surfaces: usize,
}

/// ♻️ Old→new id translation for every store [`Body::merge`] copied an entity into — needed by a
/// caller (the engine's handle registry) that must re-target ids it minted handles against before
/// the merge happened.
#[derive(Clone, Debug, Default)]
pub struct MergeMap {
    pub vertices: HashMap<VertexId, VertexId>,
    pub edges: HashMap<EdgeId, EdgeId>,
    pub faces: HashMap<FaceId, FaceId>,
    pub shells: HashMap<ShellId, ShellId>,
    pub solids: HashMap<SolidId, SolidId>,
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn null_coedge_for_merge() -> CoedgeId {
    ArenaId::from_raw(0, 0)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn null_loop_for_merge() -> LoopId {
    ArenaId::from_raw(0, 0)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn null_face_for_merge() -> FaceId {
    ArenaId::from_raw(0, 0)
}

impl Body {
    /// ♻️ Every entity transitively reachable from `roots`, walking solid→shell→face→(surface,
    /// loop)→coedge→(pcurve, edge)→(curve, vertex). The complement of this set is exactly what
    /// [`Body::compact`] is safe to free — see its own docstring.
    pub fn reachable_from(&self, roots: &[EntityRef]) -> ReachSet {
        let mut job=ReachabilityJob::new();
        for &root in roots {
            job.begin_root(root).expect("cold original reachability root");
            while !job.walk_is_complete() {
                walk_unit(&mut job,self).expect("cold original reachability turn");
            }
        }
        job.into_set()
    }

    /// ♻️ Frees every arena slot not in `keep` ([`Store::free`] bumps its generation) — ids for kept
    /// entities are left completely untouched (same index, same generation), so no caller ever
    /// needs to translate an id across a compaction; that is why the return value only reports
    /// counts, not a remap.
    pub fn compact(&mut self, keep: ReachSet) -> Remap {
        let mut job=BodyCompactionJob::new(keep).unwrap_or_else(|(error,_)|panic!("cold original compaction admission: {error}"));
        let mut wallet=semio_framework_value::AuthoringWallet::new(COLD_COMPACT_STOCK,COLD_COMPACT_BUDGET);
        let mut stall=0;while !job.terminal_is_empty(){let copy=job.next_copy_byte_demand(self).expect("cold original compact copy");let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:copy,maximum_capacity_bytes:job.next_capacity_byte_demand(self,copy).expect("cold original compact capacity"),maximum_release_bytes:job.next_release_byte_demand(self).expect("cold original compact release"),maximum_depth:job.next_depth_demand(self).expect("cold original compact depth")};let Some((turn,_))=wallet.run_settled(grant,COLD_COMPACT_WORK,|effect|job.step(self,effect)).expect("cold original compact turn")else{panic!("cold original compact quote refused")};let step=turn.result.expect("cold original compact step");wallet.post(step.progress()).expect("cold original compact stock");if step.progress()==Default::default(){stall+=1;assert!(stall<64,"cold original compaction stalled without progress: grant={grant:?}");}else{stall=0;}}
        job.freed()
    }

    /// ♻️ Live counts per store, e.g. to assert a compaction actually shrank the body.
    pub fn entity_counts(&self) -> EntityCounts {
        EntityCounts {
            vertices: self.vertices.len(),
            edges: self.edges.len(),
            coedges: self.coedges.len(),
            loops: self.loops.len(),
            faces: self.faces.len(),
            shells: self.shells.len(),
            solids: self.solids.len(),
            curves3: self.curves3.len(),
            curves2: self.curves2.len(),
            surfaces: self.surfaces.len(),
        }
    }

    /// ♻️ Copies every entity of `other` into `self`, offsetting `other`'s [`PersistentLabel`]s
    /// above `self`'s current high-water mark so the two label spaces never collide, and leaving
    /// everything already in `self` completely untouched (same ids, same labels) — the merge
    /// lifecycle a re-import needs so handles minted before the import stay resolvable. Loses
    /// nothing `other` carried (pcurves, tolerances, flip flags all copy verbatim), unlike the
    /// lossy [`Body::from_seed`]/[`Body::to_seed`] round trip which drops pcurves.
    pub fn merge(&mut self, other: &Body) -> MergeMap {
        self.merge_selected(other, None)
    }

    /// ♻️ [`Body::merge`] restricted to the entities of `other` inside `keep` (everything when
    /// `None`) — the extraction primitive behind a minimal standalone shape value. Labels shift by
    /// `self`'s high-water mark exactly like a full merge, so a fresh `self` preserves them verbatim.
    pub fn merge_selected(&mut self, other: &Body, keep: Option<&ReachSet>) -> MergeMap {
        let offset = self.labels.next();
        self.labels = LabelSource::from_next(offset + other.labels.next());
        self.copy_in(other, keep, |l: PersistentLabel| PersistentLabel(l.0 + offset))
    }

    /// ♻️ The one copy walk [`Body::merge_selected`], [`Body::extract`] and [`Body::absorb`] share, driven to completion: see
    /// [`BodyCopy`]. Never touches `self`'s label counter — the caller owns that bookkeeping.
    fn copy_in(&mut self, other: &Body, keep: Option<&ReachSet>, mut relabel: impl FnMut(PersistentLabel) -> PersistentLabel) -> MergeMap {
        let mut copy = BodyCopy::default();
        while !copy.step(self, other, keep, &mut relabel) {}
        copy.finish()
    }

    /// ✂️ A private working copy of exactly what `roots` reach, with every label preserved and the
    /// label counter continuing at `self`'s — the isolation an operation job runs in, so a cancelled
    /// or failed job leaves `self` untouched by construction. The [`MergeMap`] translates this body's
    /// ids into the copy's.
    pub fn extract(&self, roots: &[EntityRef]) -> (Body, MergeMap) {
        let mut out = Body::new();
        let map = BodyTransfer::extract(roots.to_vec()).drive(self, &mut out);
        (out, map)
    }

    /// 📥️ Appends everything `roots` reach in `scratch` — a working copy [`Body::extract`] made when
    /// this body's label counter stood at `scratch_base` — and leaves every entity already in `self`
    /// (same ids, same labels) completely untouched. A label the working copy minted keeps its offset
    /// from `scratch_base` above this body's counter *now* (identical to its own number when nothing
    /// else was minted meanwhile); a label that was copied in from this body and survived into the
    /// result gets a fresh one, so two live entities never share a label.
    pub fn absorb(&mut self, scratch: &Body, roots: &[EntityRef], scratch_base: u64) -> MergeMap {
        BodyTransfer::absorb(roots.to_vec(), scratch_base).drive(scratch, self)
    }
}

/// 🚚️ One resumable copy of the entities of a source body into a target body, one arena slot per unit, in the order
/// curves, surfaces, vertices, edges, coedges, loops, coedge links, faces, shells, solids.
#[derive(Default)]
pub struct BodyCopy {
    phase: u8,
    slot: usize,
    curves3: HashMap<Curve3Id, Curve3Id>,
    curves2: HashMap<Curve2Id, Curve2Id>,
    surfaces: HashMap<SurfaceId, SurfaceId>,
    coedges: HashMap<CoedgeId, CoedgeId>,
    loops: HashMap<LoopId, LoopId>,
    map: MergeMap,
}

impl BodyCopy {
    /// ⏱️ Copies at most one slot of `source` into `target`; true once everything inside `keep` is copied.
    pub fn step(&mut self, target: &mut Body, source: &Body, keep: Option<&ReachSet>, relabel: &mut dyn FnMut(PersistentLabel) -> PersistentLabel) -> bool {
        macro_rules! entry {
            ($store:ident) => {{
                if self.slot >= source.$store.slot_count() {
                    self.phase += 1;
                    self.slot = 0;
                    return false;
                }
                let found = source.$store.at(self.slot);
                self.slot += 1;
                let Some((id, item)) = found.filter(|(id, _)| keep.is_none_or(|set| set.$store.contains(id))) else { return false; };
                (id, item)
            }};
        }
        match self.phase {
            0 => {
                let (id, curve) = entry!(curves3);
                self.curves3.insert(id, target.curves3.insert(curve.clone()));
            }
            1 => {
                let (id, curve) = entry!(curves2);
                self.curves2.insert(id, target.curves2.insert(curve.clone()));
            }
            2 => {
                let (id, surface) = entry!(surfaces);
                self.surfaces.insert(id, target.surfaces.insert(surface.clone()));
            }
            3 => {
                let (id, v) = entry!(vertices);
                self.map.vertices.insert(id, target.vertices.insert(Vertex { position: v.position, tol: v.tol, label: relabel(v.label) }));
            }
            4 => {
                let (id, e) = entry!(edges);
                self.map.edges.insert(id, target.edges.insert(Edge { curve: self.curves3[&e.curve], range: e.range, v0: self.map.vertices[&e.v0], v1: self.map.vertices[&e.v1], tol: e.tol, label: relabel(e.label) }));
            }
            5 => {
                let (id, c) = entry!(coedges);
                let placeholder = Coedge { edge: self.map.edges[&c.edge], forward: c.forward, pcurve: c.pcurve.map(|p| self.curves2[&p]), prange: c.prange, loop_id: null_loop_for_merge(), next: null_coedge_for_merge(), prev: null_coedge_for_merge() };
                self.coedges.insert(id, target.coedges.insert(placeholder));
            }
            6 => {
                let (id, l) = entry!(loops);
                let placeholder = Loop { first: self.coedges[&l.first], face: null_face_for_merge() };
                self.loops.insert(id, target.loops.insert(placeholder));
            }
            7 => {
                let (id, c) = entry!(coedges);
                let patched = target.coedges.get_mut(self.coedges[&id]).expect("just inserted");
                patched.next = self.coedges[&c.next];
                patched.prev = self.coedges[&c.prev];
                patched.loop_id = self.loops[&c.loop_id];
            }
            8 => {
                let (id, f) = entry!(faces);
                let outer = f.outer.map(|l| self.loops[&l]);
                let inners: Vec<LoopId> = f.inners.iter().map(|l| self.loops[l]).collect();
                let new_id = target.faces.insert(Face { surface: self.surfaces[&f.surface], outer, inners: inners.clone(), flipped: f.flipped, tol: f.tol, label: relabel(f.label) });
                if let Some(outer_id) = outer {
                    target.loops.get_mut(outer_id).expect("just inserted").face = new_id;
                }
                for inner_id in &inners {
                    target.loops.get_mut(*inner_id).expect("just inserted").face = new_id;
                }
                self.map.faces.insert(id, new_id);
            }
            9 => {
                let (id, s) = entry!(shells);
                let faces = s.faces.iter().map(|f| self.map.faces[f]).collect();
                self.map.shells.insert(id, target.shells.insert(Shell { faces, label: relabel(s.label) }));
            }
            10 => {
                let (id, s) = entry!(solids);
                let outer = self.map.shells[&s.outer];
                let inners = s.inners.iter().map(|sh| self.map.shells[sh]).collect();
                self.map.solids.insert(id, target.solids.insert(Solid { outer, inners, label: relabel(s.label) }));
            }
            _ => return true,
        }
        false
    }

    /// 🏁️ The old-to-new ids of the finished copy.
    pub fn finish(self) -> MergeMap {
        self.map
    }

    /// 🪜️ Releases at most one id map; `false` when none holds anything.
    fn release(&mut self) -> bool {
        macro_rules! rung {
            ($($map:expr),+) => {
                $(if std::mem::take(&mut $map).capacity() > 0 {
                    return true;
                })+
            };
        }
        rung!(self.curves3, self.curves2, self.surfaces, self.coedges, self.loops, self.map.vertices, self.map.edges, self.map.faces, self.map.shells, self.map.solids);
        false
    }
}

/// 🏷️ How a [`BodyTransfer`] labels what it copies.
enum TransferLabels {
    Preserve { started: bool },
    Append { base: u64, store: u8, slot: usize, copied: u64, first: u64, next_fresh: u64, fresh: HashMap<u64, u64>, reserved: bool },
}

/// 🚚️ A resumable [`Body::extract`] or [`Body::absorb`]: the reachability walk from the roots, then (when appending) the
/// count of the labels the target has to reserve, then the [`BodyCopy`]. Present the same source and target on every step.
pub struct BodyTransfer {
    roots: Vec<EntityRef>,
    root: usize,
    walk: Option<ReachabilityJob>,
    keep: ReachSet,
    labels: TransferLabels,
    copy: BodyCopy,
}

impl BodyTransfer {
    fn new(roots: Vec<EntityRef>, labels: TransferLabels) -> Self {
        Self { roots, root: 0, walk: Some(ReachabilityJob::new()), keep: ReachSet::default(), labels, copy: BodyCopy::default() }
    }

    /// ✂️ The resumable [`Body::extract`]; the target is an empty body.
    pub fn extract(roots: Vec<EntityRef>) -> Self {
        Self::new(roots, TransferLabels::Preserve { started: false })
    }

    /// 📥️ The resumable [`Body::absorb`]. The labels the copy needs are reserved in the target before its first entity, so
    /// labels minted between two steps never collide with them.
    pub fn absorb(roots: Vec<EntityRef>, scratch_base: u64) -> Self {
        Self::new(roots, TransferLabels::Append { base: scratch_base, store: 0, slot: 0, copied: 0, first: 0, next_fresh: 0, fresh: HashMap::new(), reserved: false })
    }

    /// ⏱️ One unit: one step of the walk, one slot counted or one slot copied; true once the copy is complete.
    pub fn step(&mut self, source: &Body, target: &mut Body) -> Result<bool, ValueError> {
        if let Some(walk) = &mut self.walk {
            if !walk.walk_is_complete() {
                walk_unit(walk, source)?;
            } else if let Some(&root) = self.roots.get(self.root) {
                walk.begin_root(root).map_err(|_| ValueError::literal(ValueRefusalKind::InvariantViolated, "body transfer root admission is busy"))?;
                self.root += 1;
            } else {
                self.keep = self.walk.take().expect("walking").into_set();
            }
            return Ok(false);
        }
        let keep = &self.keep;
        match &mut self.labels {
            TransferLabels::Preserve { started } => {
                if !*started {
                    target.labels = LabelSource::from_next(source.labels.next());
                    *started = true;
                }
                Ok(self.copy.step(target, source, Some(keep), &mut |label| label))
            }
            TransferLabels::Append { base, store, slot, copied, first, next_fresh, fresh, reserved } => {
                let base = *base;
                if !*reserved {
                    macro_rules! count {
                        ($store:ident) => {
                            if *slot >= source.$store.slot_count() {
                                *store += 1;
                                *slot = 0;
                            } else {
                                if source.$store.at(*slot).is_some_and(|(id, item)| item.label.0 < base && keep.$store.contains(&id)) {
                                    *copied += 1;
                                }
                                *slot += 1;
                            }
                        };
                    }
                    match *store {
                        0 => count!(vertices),
                        1 => count!(edges),
                        2 => count!(faces),
                        3 => count!(shells),
                        4 => count!(solids),
                        _ => {
                            let minted = source.labels.next().saturating_sub(base);
                            *first = target.labels.next();
                            *next_fresh = *first + minted;
                            target.labels = LabelSource::from_next(*next_fresh + *copied);
                            *reserved = true;
                        }
                    }
                    return Ok(false);
                }
                let first = *first;
                Ok(self.copy.step(target, source, Some(keep), &mut |label| {
                    if label.0 >= base {
                        return PersistentLabel(first + (label.0 - base));
                    }
                    PersistentLabel(*fresh.entry(label.0).or_insert_with(|| {
                        *next_fresh += 1;
                        *next_fresh - 1
                    }))
                }))
            }
        }
    }

    /// 🪜️ Releases at most one owned buffer of the walk, the kept set, the label table or the id maps and returns `true`
    /// once a call finds none left. A closing transfer is never stepped again.
    pub fn close(&mut self) -> bool {
        if let Some(walk) = &mut self.walk {
            if !release_reach(&mut walk.keep) {
                self.walk = None;
            }
            return false;
        }
        if release_reach(&mut self.keep) || std::mem::take(&mut self.roots).capacity() > 0 {
            return false;
        }
        if let TransferLabels::Append { fresh, .. } = &mut self.labels {
            if std::mem::take(fresh).capacity() > 0 {
                return false;
            }
        }
        !self.copy.release()
    }

    /// ♾️ Runs every remaining unit of a transfer whose source is not changing.
    fn drive(mut self, source: &Body, target: &mut Body) -> MergeMap {
        while !self.step(source, target).expect("cold original body transfer") {}
        self.finish()
    }

    /// 🏁️ The old-to-new ids of the finished copy.
    pub fn finish(self) -> MergeMap {
        self.copy.finish()
    }
}

/// 🪜️ Releases at most one membership set of `keep`; `false` when none holds anything.
fn release_reach(keep: &mut ReachSet) -> bool {
    macro_rules! rung {
        ($($set:ident),+) => {
            $(if !keep.$set.0.terminal_is_empty() {
                drop(std::mem::take(&mut keep.$set));
                return true;
            })+
        };
    }
    rung!(vertices, edges, coedges, loops, faces, shells, solids, curves3, curves2, surfaces);
    false
}

/// 🧭️ One step of a reachability walk under exactly the grant it quotes.
fn walk_unit(walk: &mut ReachabilityJob, body: &Body) -> Result<(), ValueError> {
    let copy = walk.next_copy_byte_demand()?;
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy, maximum_capacity_bytes: walk.next_capacity_byte_demand(copy)?, maximum_release_bytes: walk.next_release_byte_demand()?, maximum_depth: walk.next_depth_demand()? };
    if let ReachabilityStep::Failed { error, .. } = walk.step(body, grant)? {
        return Err(error);
    }
    Ok(())
}
// #endregion ♻️Reachability
