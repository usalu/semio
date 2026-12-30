//! 🪢️ Caller-funded welding of simple per-body section contours.

use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetirementDemand};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneProgress};
use super::{IconSvgSectionPiece, IconSvgSectionPieces, IconSvgSectionProvenance};
#[path = "📦️pages.rs"]
mod pages;
use pages::Pages;

const NONE: u32 = u32::MAX;
const MAX_SEGMENTS: usize = 1_000_000;

#[derive(Clone, Copy, Default)]
struct Slot { cell: [i64; 3], body: u64, head: u32, used: bool }
#[derive(Clone, Copy)]
struct Vertex { point: [f64; 3], next: u32, incident: [u32; 2] }
#[derive(Clone, Copy)]
struct Edge { ends: [u32; 2], body: u64, count: u32, visited: bool }
#[derive(Clone, Copy)]
struct PathEdge { edge: u32, forward: bool }

/// 🏷️ One raw contour occurrence and its welded edge, or no edge if it collapsed within tolerance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSvgContourOccurrence { pub piece: usize, pub body: u64, pub edge: Option<usize>, pub provenance: IconSvgSectionProvenance }

/// 🪢️ A simple closed loop or an open chain of welded edges in one geometric body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconSvgContourPath { pub body: u64, pub closed: bool, pub edges: usize, first: usize }

/// 📏️ One oriented welded edge; all source occurrences remain available separately.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconSvgContourEdge { pub edge: usize, pub points: [[f64; 3]; 2], pub occurrences: u32 }

#[derive(Clone, Copy)]
struct Pending { points: [[f64; 3]; 2], provenance: IconSvgSectionProvenance, body: u64, ids: [u32; 2] }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Count, Slots, Read, Probe, Chain, Home, AddVertex, LinkSlot, ResolveEdge, AddEdge, LinkA, LinkB, Increment, AddOccurrence, OpenSearch, ClosedSearch, EvenSearch, Walk, AddPathEdge, AddPath, DrainSlots, Done }

fn hash(body: u64, cell: [i64; 3], mask: usize) -> usize {
    let mut value = body ^ 0x9e37_79b9_7f4a_7c15;
    for component in cell { value ^= (component as u64).wrapping_add(0x9e37_79b9_7f4a_7c15).wrapping_add(value << 6).wrapping_add(value >> 2); value = value.wrapping_mul(0xbf58_476d_1ce4_e5b9); }
    value as usize & mask
}

/// 🗂️ Welded paths and all raw source occurrences, borrowing the exact section owner.
pub struct IconSvgContourPaths<'a, 'model> {
    pieces: &'a IconSvgSectionPieces<'model>,
    vertices: Pages<Vertex>, edges: Pages<Edge>, occurrences: Pages<IconSvgContourOccurrence>,
    path_edges: Pages<PathEdge>, paths: Pages<IconSvgContourPath>, closing: bool,
}

impl<'a, 'model> IconSvgContourPaths<'a, 'model> {
    /// ✂️ The exact section owner supplying the raw segments.
    pub fn pieces(&self) -> &'a IconSvgSectionPieces<'model> { self.pieces }
    /// 🔢️ The number of loops and open chains.
    pub fn len(&self) -> usize { self.paths.len() }
    /// 🫙️ Whether this owner contains no paths.
    pub fn is_empty(&self) -> bool { self.paths.len() == 0 }
    /// 🪢️ Borrows one completed path while open.
    pub fn path(&self, index: usize) -> Option<IconSvgContourPath> { if self.closing { None } else { self.paths.get(index).copied() } }
    /// 📏️ Resolves one ordered path edge to its oriented endpoints and multiplicity.
    pub fn edge(&self, path: usize, index: usize) -> Option<IconSvgContourEdge> {
        if self.closing { return None }
        let path = self.paths.get(path)?; if index >= path.edges { return None }
        let link = self.path_edges.get(path.first + index)?; let edge = self.edges.get(link.edge as usize)?;
        let ends = if link.forward { edge.ends } else { [edge.ends[1], edge.ends[0]] };
        Some(IconSvgContourEdge { edge: link.edge as usize, points: [self.vertices.get(ends[0] as usize)?.point, self.vertices.get(ends[1] as usize)?.point], occurrences: edge.count })
    }
    /// 🔖️ The number of original segment occurrences, including collapsed ones.
    pub fn occurrence_count(&self) -> usize { self.occurrences.len() }
    /// 🔍️ Borrows a source occurrence and its welded edge identity.
    pub fn occurrence(&self, index: usize) -> Option<IconSvgContourOccurrence> { if self.closing { None } else { self.occurrences.get(index).copied() } }
    /// 📏️ Quotes the next retained topology or output retirement.
    pub fn retirement_demand(&self) -> RetirementDemand {
        if !self.vertices.empty() { self.vertices.retirement_demand() } else if !self.edges.empty() { self.edges.retirement_demand() } else if !self.occurrences.empty() { self.occurrences.retirement_demand() } else if !self.path_edges.empty() { self.path_edges.retirement_demand() } else { self.paths.retirement_demand() }
    }
    /// ✅️ Whether closing retired all graph and path owners.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.vertices.empty() && self.edges.empty() && self.occurrences.empty() && self.path_edges.empty() && self.paths.empty() }

    /// 🛑️ Stops reads and selects retirement.
    pub fn begin_close(&mut self) { self.closing = true; }
    /// 🧹️ Retires one funded page or index and returns the receipt.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), String> {
        if !self.closing { return Err("icon SVG contour close was not started".into()) }
        let mut receipt = Default::default();
        let done = if !self.vertices.empty() { self.vertices.retire(effect, &mut receipt)?; false }
        else if !self.edges.empty() { self.edges.retire(effect, &mut receipt)?; false }
        else if !self.occurrences.empty() { self.occurrences.retire(effect, &mut receipt)?; false }
        else if !self.path_edges.empty() { self.path_edges.retire(effect, &mut receipt)?; false }
        else if !self.paths.empty() { self.paths.retire(effect, &mut receipt)?; false }
        else { true };
        Ok((done, receipt))
    }
}

/// 🪢️ Welds closed loops and open chains without flattening the raw section owner.
pub struct IconSvgFundedContourWeld<'a, 'model> {
    pieces: &'a IconSvgSectionPieces<'model>, bodies: &'a [u64], weld: f64, phase: Phase,
    read: usize, segments: usize, slots_count: usize, endpoint: usize, base: [i64; 3], neighbor: usize, probe: usize, chain: u32, home: usize, new_vertex: u32,
    pending: Option<Pending>, edge: u32, search: usize, resume: Phase,
    trail_first: usize, trail_count: usize, trail_start: u32, trail_vertex: u32, trail_body: u64, trail_even: bool, trail_forward: bool,
    slots: Pages<Slot>, vertices: Pages<Vertex>, edges: Pages<Edge>, occurrences: Pages<IconSvgContourOccurrence>, path_edges: Pages<PathEdge>, paths: Pages<IconSvgContourPath>,
    receipt: RetainedCloneProgress, closing: bool,
}

impl<'a, 'model> IconSvgFundedContourWeld<'a, 'model> {
    /// 🎫️ Binds raw pieces and an explicit geometric-body ID for each model triangle.
    pub fn new(pieces: &'a IconSvgSectionPieces<'model>, bodies: &'a [u64]) -> Result<Self, String> {
        if bodies.len() != pieces.model().triangle_count() { return Err("icon SVG contour body mapping did not match the model".into()) }
        if !pieces.is_open() { return Err("icon SVG section pieces are closing".into()) }
        let weld = pieces.tolerance() * 4.0;
        if !(weld > 0.0 && weld.is_finite()) { return Err("icon SVG contour weld tolerance was unusable".into()) }
        Ok(Self { pieces, bodies, weld, phase: Phase::Count, read: 0, segments: 0, slots_count: 0, endpoint: 0, base: [0;3], neighbor: 0, probe: 0, chain: NONE, home: 0, new_vertex: NONE, pending: None, edge: NONE, search: 0, resume: Phase::Read, trail_first: 0, trail_count: 0, trail_start: NONE, trail_vertex: NONE, trail_body: 0, trail_even: false, trail_forward: false,
            slots: Pages::new(0), vertices: Pages::new(0), edges: Pages::new(0), occurrences: Pages::new(0), path_edges: Pages::new(0), paths: Pages::new(0), receipt: Default::default(), closing: false })
    }
    /// 📊️ Reports the current bounded phase and source-piece cursor.
    pub fn progress(&self) -> (u8, usize, usize) { (self.phase as u8, self.read, self.pieces.len()) }
    /// 📏️ Quotes one hash, topology, path, allocation or retirement event.
    pub fn demand(&self) -> Result<RetirementDemand, String> {
        if self.receipt != Default::default() { return Err("icon SVG contour receipt must be collected".into()) }
        if self.closing { return Ok(if self.pending.is_some() { Default::default() } else { self.retirement_demand() }) }
        match self.phase {
            Phase::Slots if self.slots.len() < self.slots_count => self.slots.demand(),
            Phase::AddVertex => self.vertices.demand(),
            Phase::AddEdge => self.edges.demand(),
            Phase::AddOccurrence => self.occurrences.demand(),
            Phase::AddPathEdge => { let mut demand = self.path_edges.demand()?; if demand.capacity_bytes == 0 { demand.copy_bytes += size_of::<bool>(); } Ok(demand) },
            Phase::AddPath => self.paths.demand(),
            Phase::DrainSlots => Ok(self.slots.retirement_demand()),
            Phase::Done => Ok(Default::default()),
            _ => Ok(RetirementDemand { copy_bytes: 512, depth: 1, ..Default::default() }),
        }
    }
    /// 🧾️ Transfers the last bounded topology receipt.
    pub fn take_receipt(&mut self) -> RetainedCloneProgress { std::mem::take(&mut self.receipt) }

    fn cell(&self, point: [f64; 3]) -> Result<[i64; 3], String> {
        let mut result = [0;3];
        for axis in 0..3 {
            let value = (point[axis] / self.weld).floor();
            if !value.is_finite() || value <= i64::MIN as f64 + 2.0 || value >= i64::MAX as f64 - 2.0 { return Err("icon SVG contour grid coordinate exceeded its range".into()) }
            result[axis] = value as i64;
        }
        Ok(result)
    }
    fn neighbor_cell(&self) -> [i64; 3] { std::array::from_fn(|axis| self.base[axis] + ((self.neighbor / 3usize.pow(axis as u32)) % 3) as i64 - 1) }
    fn start_endpoint(&mut self) -> Result<(), String> {
        let pending = self.pending.expect("contour pending");
        self.base = self.cell(pending.points[self.endpoint])?; self.neighbor = 0;
        self.probe = hash(pending.body, self.neighbor_cell(), self.slots_count - 1); self.phase = Phase::Probe; Ok(())
    }
    fn next_neighbor(&mut self) {
        self.neighbor += 1;
        if self.neighbor == 27 { self.probe = hash(self.pending.expect("contour pending").body, self.base, self.slots_count - 1); self.phase = Phase::Home; }
        else { self.probe = hash(self.pending.expect("contour pending").body, self.neighbor_cell(), self.slots_count - 1); self.phase = Phase::Probe; }
    }
    fn matched(&mut self, id: u32) -> Result<(), String> {
        self.pending.as_mut().expect("contour pending").ids[self.endpoint] = id;
        if self.endpoint == 0 { self.endpoint = 1; self.start_endpoint()?; } else { self.phase = Phase::ResolveEdge; }
        Ok(())
    }
    fn start_trail(&mut self, start: u32, body: u64, resume: Phase, even: bool) {
        self.trail_first = self.path_edges.len(); self.trail_count = 0; self.trail_start = start; self.trail_vertex = start; self.trail_body = body; self.resume = resume; self.trail_even = even;
        self.phase = if even { Phase::AddPathEdge } else { Phase::Walk };
    }
    fn retirement_demand(&self) -> RetirementDemand {
        if !self.slots.empty() { self.slots.retirement_demand() } else if !self.vertices.empty() { self.vertices.retirement_demand() } else if !self.edges.empty() { self.edges.retirement_demand() } else if !self.occurrences.empty() { self.occurrences.retirement_demand() } else if !self.path_edges.empty() { self.path_edges.retirement_demand() } else { self.paths.retirement_demand() }
    }
    fn retire(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if !self.slots.empty() { self.slots.retire(effect, &mut self.receipt)?; }
        else if !self.vertices.empty() { self.vertices.retire(effect, &mut self.receipt)?; }
        else if !self.edges.empty() { self.edges.retire(effect, &mut self.receipt)?; }
        else if !self.occurrences.empty() { self.occurrences.retire(effect, &mut self.receipt)?; }
        else if !self.path_edges.empty() { self.path_edges.retire(effect, &mut self.receipt)?; }
        else if !self.paths.empty() { self.paths.retire(effect, &mut self.receipt)?; }
        else { return Ok(true) }
        Ok(false)
    }

    /// 👣️ Advances one admitted contour-graph or path event.
    pub fn step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if self.closing { return Err("icon SVG contour weld is closing".into()) }
        let demand = self.demand()?;
        if self.phase == Phase::Done { return Ok(true) }
        if self.phase == Phase::DrainSlots {
            if self.slots.retire(effect, &mut self.receipt)? { self.phase = Phase::Done; }
            return Ok(self.phase == Phase::Done);
        }
        let prepared = match self.phase {
            Phase::Slots if self.slots.len() < self.slots_count => self.slots.prepare(effect, &mut self.receipt)?,
            Phase::AddVertex => self.vertices.prepare(effect, &mut self.receipt)?,
            Phase::AddEdge => self.edges.prepare(effect, &mut self.receipt)?,
            Phase::AddOccurrence => self.occurrences.prepare(effect, &mut self.receipt)?,
            Phase::AddPathEdge => self.path_edges.prepare(effect, &mut self.receipt)?,
            Phase::AddPath => self.paths.prepare(effect, &mut self.receipt)?,
            _ => true,
        };
        if !prepared { return Ok(false) }
        if !retained_clone_grant_admits(effect.grant(), demand) || !effect.performed(1).map_err(|error| format!("{error:?}"))? { return Ok(false) }
        self.receipt.copied_items = 1;
        match self.phase {
            Phase::Count => {
                if self.read < self.pieces.len() {
                    if matches!(self.pieces.get(self.read).ok_or("icon SVG section piece was missing")?, IconSvgSectionPiece::Contour { .. }) { self.segments += 1; }
                    self.read += 1;
                } else {
                    if self.segments > MAX_SEGMENTS { return Err("icon SVG contour segment limit exceeded".into()) }
                    if self.segments == 0 { self.phase = Phase::Done; }
                    else {
                        self.slots_count = self.segments.checked_mul(4).and_then(usize::checked_next_power_of_two).ok_or("icon SVG contour table extent overflow")?;
                        self.slots = Pages::new(self.slots_count); self.vertices = Pages::new(self.segments * 2); self.edges = Pages::new(self.segments); self.occurrences = Pages::new(self.segments); self.path_edges = Pages::new(self.segments); self.paths = Pages::new(self.segments);
                        self.read = 0; self.phase = Phase::Slots;
                    }
                }
            }
            Phase::Slots => {
                if self.slots.len() < self.slots_count { self.slots.push(Slot::default())?; self.receipt.copied_bytes = size_of::<Slot>(); }
                else { self.phase = Phase::Read; }
            }
            Phase::Read => {
                if self.read == self.pieces.len() { self.search = 0; self.phase = Phase::OpenSearch; }
                else {
                    match self.pieces.get(self.read).ok_or("icon SVG section piece was missing")? {
                        IconSvgSectionPiece::Contour { points, provenance } => {
                            let body = *self.bodies.get(provenance.model_face).ok_or("icon SVG contour body was missing")?;
                            self.pending = Some(Pending { points: *points, provenance: *provenance, body, ids: [NONE; 2] });
                            self.receipt.copied_bytes = size_of::<Pending>(); self.endpoint = 0; self.start_endpoint()?;
                        }
                        IconSvgSectionPiece::Kept { .. } => self.read += 1,
                    }
                }
            }
            Phase::Probe => {
                let slot = *self.slots.get(self.probe).ok_or("icon SVG contour slot was missing")?;
                self.receipt.copied_bytes = size_of::<Slot>();
                if !slot.used { self.next_neighbor(); }
                else if slot.body == self.pending.expect("contour pending").body && slot.cell == self.neighbor_cell() { self.chain = slot.head; self.phase = Phase::Chain; }
                else { self.probe = (self.probe + 1) & (self.slots_count - 1); }
            }
            Phase::Chain => {
                if self.chain == NONE { self.next_neighbor(); }
                else {
                    let vertex = *self.vertices.get(self.chain as usize).ok_or("icon SVG contour vertex was missing")?;
                    self.receipt.copied_bytes = size_of::<Vertex>();
                    let point = self.pending.expect("contour pending").points[self.endpoint];
                    let delta: [f64; 3] = std::array::from_fn(|axis| point[axis] - vertex.point[axis]);
                    if delta.iter().map(|value| value * value).sum::<f64>() <= self.weld * self.weld { let id = self.chain; self.matched(id)?; }
                    else { self.chain = vertex.next; }
                }
            }
            Phase::Home => {
                let slot = *self.slots.get(self.probe).ok_or("icon SVG contour slot was missing")?;
                self.receipt.copied_bytes = size_of::<Slot>();
                if !slot.used || slot.body == self.pending.expect("contour pending").body && slot.cell == self.base { self.home = self.probe; self.chain = if slot.used { slot.head } else { NONE }; self.phase = Phase::AddVertex; }
                else { self.probe = (self.probe + 1) & (self.slots_count - 1); }
            }
            Phase::AddVertex => {
                let pending = self.pending.expect("contour pending");
                self.new_vertex = u32::try_from(self.vertices.len()).map_err(|_| "icon SVG contour vertex limit exceeded")?;
                self.vertices.push(Vertex { point: pending.points[self.endpoint], next: self.chain, incident: [NONE; 2] })?;
                self.receipt.copied_bytes = size_of::<Vertex>(); self.phase = Phase::LinkSlot;
            }
            Phase::LinkSlot => {
                let slot = self.slots.get_mut(self.home).ok_or("icon SVG contour slot was missing")?;
                *slot = Slot { cell: self.base, body: self.pending.expect("contour pending").body, head: self.new_vertex, used: true };
                self.receipt.copied_bytes = size_of::<Slot>(); let id = self.new_vertex; self.matched(id)?;
            }
            Phase::ResolveEdge => {
                let pending = self.pending.expect("contour pending");
                if pending.ids[0] == pending.ids[1] { self.edge = NONE; self.phase = Phase::AddOccurrence; }
                else {
                    let first = *self.vertices.get(pending.ids[0] as usize).ok_or("icon SVG contour vertex was missing")?;
                    let second = *self.vertices.get(pending.ids[1] as usize).ok_or("icon SVG contour vertex was missing")?;
                    self.receipt.copied_bytes = 2 * size_of::<Vertex>();
                    let duplicate = first.incident.into_iter().filter(|id| *id != NONE).find(|id| self.edges.get(*id as usize).is_some_and(|edge| edge.ends.contains(&pending.ids[1])));
                    if let Some(edge) = duplicate { self.edge = edge; self.phase = Phase::Increment; }
                    else {
                        if first.incident[1] != NONE || second.incident[1] != NONE { return Err("icon SVG branching contours require a funded general graph".into()) }
                        self.phase = Phase::AddEdge;
                    }
                }
            }
            Phase::AddEdge => {
                let pending = self.pending.expect("contour pending");
                self.edge = u32::try_from(self.edges.len()).map_err(|_| "icon SVG contour edge limit exceeded")?;
                self.edges.push(Edge { ends: pending.ids, body: pending.body, count: 1, visited: false })?;
                self.receipt.copied_bytes = size_of::<Edge>(); self.phase = Phase::LinkA;
            }
            Phase::LinkA | Phase::LinkB => {
                let pending = self.pending.expect("contour pending");
                let index = usize::from(self.phase == Phase::LinkB);
                let vertex = self.vertices.get_mut(pending.ids[index] as usize).ok_or("icon SVG contour vertex was missing")?;
                let slot = vertex.incident.iter_mut().find(|edge| **edge == NONE).ok_or("icon SVG contour degree changed")?;
                *slot = self.edge; self.receipt.copied_bytes = size_of::<u32>();
                self.phase = if index == 0 { Phase::LinkB } else { Phase::AddOccurrence };
            }
            Phase::Increment => {
                let edge = self.edges.get_mut(self.edge as usize).ok_or("icon SVG contour edge was missing")?;
                edge.count = edge.count.checked_add(1).ok_or("icon SVG contour multiplicity overflow")?;
                self.receipt.copied_bytes = size_of::<u32>(); self.phase = Phase::AddOccurrence;
            }
            Phase::AddOccurrence => {
                let pending = self.pending.take().expect("contour pending");
                self.occurrences.push(IconSvgContourOccurrence { piece: self.read, body: pending.body, edge: (self.edge != NONE).then_some(self.edge as usize), provenance: pending.provenance })?;
                self.receipt.copied_bytes = size_of::<IconSvgContourOccurrence>(); self.read += 1; self.phase = Phase::Read;
            }
            Phase::OpenSearch => {
                if self.search == self.vertices.len() { self.search = 0; self.phase = Phase::ClosedSearch; }
                else {
                    let id = self.search as u32; self.search += 1;
                    let vertex = *self.vertices.get(id as usize).expect("contour vertex");
                    self.receipt.copied_bytes = size_of::<Vertex>();
                    let mut count = 0; let mut body = 0;
                    for edge in vertex.incident.into_iter().filter(|id| *id != NONE) {
                        let edge = self.edges.get(edge as usize).ok_or("icon SVG contour edge was missing")?;
                        if edge.count % 2 == 1 && !edge.visited { count += 1; body = edge.body; }
                    }
                    if count == 1 { self.start_trail(id, body, Phase::OpenSearch, false); }
                }
            }
            Phase::ClosedSearch | Phase::EvenSearch => {
                if self.search == self.edges.len() {
                    self.search = 0; self.phase = if self.phase == Phase::ClosedSearch { Phase::EvenSearch } else { Phase::DrainSlots };
                } else {
                    let id = self.search as u32; self.search += 1;
                    let edge = *self.edges.get(id as usize).expect("contour edge");
                    self.receipt.copied_bytes = size_of::<Edge>();
                    let selected = !edge.visited && if self.phase == Phase::ClosedSearch { edge.count % 2 == 1 } else { edge.count % 2 == 0 };
                    if selected { let resume = self.phase; self.edge = id; self.trail_forward = true; self.start_trail(edge.ends[0], edge.body, resume, edge.count % 2 == 0); }
                }
            }
            Phase::Walk => {
                let vertex = *self.vertices.get(self.trail_vertex as usize).ok_or("icon SVG contour vertex was missing")?;
                self.receipt.copied_bytes = size_of::<Vertex>();
                let next = vertex.incident.into_iter().filter(|id| *id != NONE).find(|id| self.edges.get(*id as usize).is_some_and(|edge| edge.count % 2 == 1 && !edge.visited));
                if let Some(id) = next {
                    self.edge = id; let edge = self.edges.get(id as usize).expect("contour edge"); self.trail_forward = edge.ends[0] == self.trail_vertex; self.phase = Phase::AddPathEdge;
                } else { self.phase = Phase::AddPath; }
            }
            Phase::AddPathEdge => {
                let edge = self.edges.get(self.edge as usize).ok_or("icon SVG contour edge was missing")?;
                let next = if self.trail_forward { edge.ends[1] } else { edge.ends[0] };
                self.path_edges.push(PathEdge { edge: self.edge, forward: self.trail_forward })?;
                self.edges.get_mut(self.edge as usize).expect("contour edge").visited = true;
                self.receipt.copied_bytes = size_of::<PathEdge>() + size_of::<bool>(); self.trail_vertex = next; self.trail_count += 1;
                self.phase = if self.trail_even { Phase::AddPath } else { Phase::Walk };
            }
            Phase::AddPath => {
                let closed = !self.trail_even && self.trail_vertex == self.trail_start;
                if self.trail_count == 0 || closed && self.trail_count < 3 || self.resume == Phase::ClosedSearch && !closed { return Err("icon SVG contour path topology was inconsistent".into()) }
                self.paths.push(IconSvgContourPath { body: self.trail_body, closed, edges: self.trail_count, first: self.trail_first })?;
                self.receipt.copied_bytes = size_of::<IconSvgContourPath>(); self.phase = self.resume;
            }
            Phase::DrainSlots | Phase::Done => unreachable!(),
        }
        Ok(self.phase == Phase::Done)
    }

    /// 📤️ Takes complete welded paths and all source occurrences.
    #[expect(clippy::result_large_err, reason = "Unfinished welding retains every graph owner for funded retirement.")]
    pub fn finish(mut self) -> Result<IconSvgContourPaths<'a, 'model>, Self> {
        if self.closing || self.phase != Phase::Done || self.receipt != Default::default() || !self.slots.empty() { return Err(self) }
        Ok(IconSvgContourPaths { pieces: self.pieces, vertices: std::mem::replace(&mut self.vertices, Pages::new(0)), edges: std::mem::replace(&mut self.edges, Pages::new(0)), occurrences: std::mem::replace(&mut self.occurrences, Pages::new(0)), path_edges: std::mem::replace(&mut self.path_edges, Pages::new(0)), paths: std::mem::replace(&mut self.paths, Pages::new(0)), closing: false })
    }
    /// 🛑️ Stops publication and selects retirement demands.
    pub fn begin_close(&mut self) { self.closing = true; }
    /// 🧹️ Retires one partially built graph allocation.
    pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        if !self.closing { return Err("icon SVG contour weld close was not started".into()) }
        if self.receipt != Default::default() { return Err("icon SVG contour receipt must be collected".into()) }
        if self.pending.take().is_some() { return Ok(false) }
        self.retire(effect)
    }
    /// ✅️ Whether cancelled work has retired all graph and output owners.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.pending.is_none() && self.slots.empty() && self.vertices.empty() && self.edges.empty() && self.occurrences.empty() && self.path_edges.empty() && self.paths.empty() && self.receipt == Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::{AuthoringWallet, RetainedCloneGrant};
    use super::super::model::{IconSvgModel, Triangle};
    use super::super::funded_section::fixture_pieces;

    #[test]
    fn funded_weld_preserves_shared_paths_occurrences_and_cancellation() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../🧪️tests/🧫️fixtures/🪢️contour-weld/🔣️.json")).unwrap();
        let tolerance = fixture["tolerance"].as_f64().unwrap();
        assert!(128 * size_of::<Slot>() <= 16_384 && 128 * size_of::<Vertex>() <= 16_384 && 128 * size_of::<Edge>() <= 16_384 && 128 * size_of::<IconSvgContourOccurrence>() <= 16_384);
        for case in fixture["cases"].as_array().unwrap() {
            let segments = case["segments"].as_array().unwrap();
            let mut model = IconSvgModel::default();
            model.triangles = vec![Triangle { points: [[0.0; 3]; 3], tint: [1.0; 4], primitive: 0 }; segments.len()];
            let mut bodies = Vec::new();
            let mut input = Vec::new();
            for (face, segment) in segments.iter().enumerate() {
                let body = segment["body"].as_u64().unwrap(); bodies.push(body);
                let points = serde_json::from_value(segment["points"].clone()).unwrap();
                let provenance = IconSvgSectionProvenance { tint: [1.0; 4], primitive: 0, source: body as usize, material_source: segment["materialSource"].as_u64().unwrap() as usize, source_face: face, model_face: face };
                input.push(IconSvgSectionPiece::Contour { points, provenance });
            }
            let pieces = fixture_pieces(&model, input, tolerance);
            let branching = case["branching"].as_bool().unwrap();
            let modes = if branching { 1 } else if case["paths"].as_array().unwrap().is_empty() { 2 } else { 3 };
            for mode in 0..modes {
                let stock = RetainedCloneGrant { maximum_items: 1_000_000, maximum_copy_bytes: 1<<27, maximum_capacity_bytes: 1<<27, maximum_release_bytes: 1<<27, maximum_depth: 64 };
                let mut wallet = AuthoringWallet::new(stock, 1<<28);
                let mut weld = IconSvgFundedContourWeld::new(&pieces, &bodies).unwrap();
                let mut allocated = 0;
                let mut released = 0;
                let mut denied = false;
                let mut release_denied = false;
                let mut closing = false;
                let mut rejected = false;
                let mut done = false;
                for _ in 0..100_000 {
                    let demand = weld.demand().unwrap();
                    assert!(demand.capacity_bytes <= 16_384 && demand.copy_bytes <= 16_384 && demand.release_bytes <= 16_384, "{}", case["name"]);
                    if !closing && !denied && demand.capacity_bytes > 0 {
                        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
                        let progress = weld.progress();
                        assert!(!wallet.run(grant, 1, |effect| weld.step(effect)).unwrap().unwrap().output.unwrap());
                        assert_eq!(weld.progress(), progress); assert_eq!(weld.take_receipt(), Default::default()); denied = true;
                    }
                    if closing && !release_denied && demand.release_bytes > 0 {
                        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
                        assert!(!wallet.run(grant, 1, |effect| weld.close_step(effect)).unwrap().unwrap().output.unwrap());
                        assert_eq!(weld.take_receipt(), Default::default()); release_denied = true;
                    }
                    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                    let answer = if closing { wallet.run(grant, 1, |effect| weld.close_step(effect)).unwrap().unwrap().output } else { wallet.run(grant, 1, |effect| weld.step(effect)).unwrap().unwrap().output };
                    let receipt = weld.take_receipt(); assert!(receipt.fits(grant));
                    allocated += receipt.retained_capacity_bytes; released += receipt.released_bytes; wallet.post(receipt).unwrap();
                    match answer {
                        Ok(true) => { done = true; break }
                        Ok(false) => {},
                        Err(error) => { assert!(branching && error.contains("branching contours"), "{}: {error}", case["name"]); rejected = true; weld.begin_close(); closing = true; }
                    }
                    if !closing && (mode == 1 && allocated > 0 || mode == 2 && weld.path_edges.len() > 0) { weld.begin_close(); closing = true; }
                }
                assert!(done && denied, "{} mode {mode}", case["name"]);
                if branching || mode != 0 {
                    assert!(closing && release_denied && weld.terminal_is_empty());
                    assert_eq!(rejected, branching);
                } else {
                    let mut paths = match weld.finish() { Ok(paths) => paths, Err(_) => panic!("weld unfinished") };
                    assert_eq!(paths.occurrence_count(), segments.len());
                    let mut expected = case["paths"].as_array().unwrap().iter().map(|path| (path["body"].as_u64().unwrap(), path["closed"].as_bool().unwrap(), path["points"].as_array().unwrap().len() - usize::from(!path["closed"].as_bool().unwrap()))).collect::<Vec<_>>();
                    let mut actual = (0..paths.len()).map(|index| { let path = paths.path(index).unwrap(); (path.body, path.closed, path.edges) }).collect::<Vec<_>>();
                    expected.sort(); actual.sort(); assert_eq!(actual, expected, "{}", case["name"]);
                    let mut collapsed = 0;
                    for (face, segment) in segments.iter().enumerate() {
                        let occurrence = paths.occurrence(face).unwrap();
                        assert_eq!(occurrence.piece, face);
                        assert_eq!(occurrence.body, segment["body"].as_u64().unwrap());
                        assert_eq!(occurrence.provenance.model_face, face);
                        assert_eq!(occurrence.provenance.material_source, segment["materialSource"].as_u64().unwrap() as usize);
                        collapsed += usize::from(occurrence.edge.is_none());
                    }
                    assert_eq!(collapsed, case["collapsed"].as_u64().unwrap() as usize);
                    for path_index in 0..paths.len() {
                        let path = paths.path(path_index).unwrap();
                        let mut first = None; let mut previous = None;
                        for edge_index in 0..path.edges {
                            let edge = paths.edge(path_index, edge_index).unwrap();
                            if let Some(point) = previous { assert_eq!(point, edge.points[0]); }
                            if first.is_none() { first = Some(edge.points[0]); }
                            previous = Some(edge.points[1]);
                            let occurrences = (0..paths.occurrence_count()).filter(|index| paths.occurrence(*index).unwrap().edge == Some(edge.edge)).count();
                            assert_eq!(occurrences, edge.occurrences as usize);
                        }
                        assert_eq!(first == previous, path.closed);
                    }
                    paths.begin_close(); assert!(paths.path(0).is_none());
                    for _ in 0..100_000 {
                        let demand = paths.retirement_demand();
                        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                        let (finished, receipt) = wallet.run(grant, 1, |effect| paths.close_step(effect)).unwrap().unwrap().output.unwrap();
                        assert!(receipt.fits(grant)); released += receipt.released_bytes; wallet.post(receipt).unwrap();
                        if finished { break }
                    }
                    assert!(paths.terminal_is_empty());
                }
                assert_eq!(allocated, released, "{} mode {mode}", case["name"]);
            }
        }
    }
}
