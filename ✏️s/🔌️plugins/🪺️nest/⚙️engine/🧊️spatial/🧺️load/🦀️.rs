//! 🧺️ A growing load: bodies in insertion order, the free space they leave and the incremental
//! checks every candidate position passes before it is taken.

use crate::boxes::Spaces;
use crate::math::{Aabb, V3};
use crate::model::Model;
use crate::shape::{clash, EPS};
use crate::rules::{blocks_unloading, inside, slides_out, support, Body};
use crate::voxels::{Grid, Mask};
use semio_s_plugin_nest_foundation::{InstanceId, StockId};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// 🧰️ What every load of a run shares.
#[derive(Debug)]
pub struct Context {
    pub model: Arc<Model>,
    /// 📦️ All parts, containers and obstacles are axis aligned boxes.
    pub boxes: bool,
    /// ↔️ Largest clearance any pair needs.
    pub gap: f64,
    /// 🤝️ Some rule needs to know what rests on what.
    pub contacts: bool,
    masks: Mutex<BTreeMap<(u32, usize, u64, bool), Arc<Mask>>>,
    grids: Mutex<BTreeMap<(u32, u64), Arc<Grid>>>,
}

impl Context {
    /// 🆕️ Shared data of a compiled model.
    pub fn new(model: Model) -> Self {
        let boxes = model.orientations.iter().flatten().all(|o| o.boxy) && model.bins.iter().all(|b| b.hull.is_none() && b.round.is_none() && b.obstacles.iter().all(|(s, _)| s.boxy));
        let gap = model.problem.parts.iter().fold(model.problem.rules.clearance, |m, p| m.max(p.clearance));
        let contacts = model.problem.rules.gravity && (model.problem.rules.min_support > 0.0 || model.problem.parts.iter().any(|p| p.fragile || !p.stackable || p.max_load.is_some()));
        Self { model: Arc::new(model), boxes, gap, contacts, masks: Mutex::default(), grids: Mutex::default() }
    }

    /// 🎭️ Raster of one part orientation, inflated by the clearance when `spaced`.
    pub fn mask(&self, part: u32, orientation: usize, h: f64, spaced: bool) -> Arc<Mask> {
        let inflate = if spaced { self.gap } else { 0.0 };
        let key = (part, orientation, h.to_bits(), spaced && self.gap > 0.0);
        let filled = !self.model.problem.rules.cavities;
        Arc::clone(self.masks.lock().expect("mask cache").entry(key).or_insert_with(|| Arc::new(Mask::new(self.solid(part, orientation), inflate, h, filled))))
    }

    /// 🧊️ The solid of one part orientation.
    pub fn solid(&self, part: u32, orientation: usize) -> &Arc<crate::shape::Solid> {
        self.model.orientations[part as usize][orientation].solid(&self.model.problem.parts[part as usize].shape)
    }

    /// 📏️ Cell edge for a container kind at `resolution` cells along its longest side.
    pub fn cell(&self, stock: u32, resolution: u32) -> f64 {
        let size = self.model.bins[stock as usize].interior.size();
        let h = size[0].max(size[1]).max(size[2]) / f64::from(resolution);
        h.max(size[2] / 126.0)
    }

    /// 🫙️ The grid of an empty container: walls and obstacles already blocked.
    pub fn empty_grid(&self, stock: u32, h: f64) -> Arc<Grid> {
        if let Some(grid) = self.grids.lock().expect("grid cache").get(&(stock, h.to_bits())) {
            return Arc::clone(grid);
        }
        let bin = &self.model.bins[stock as usize];
        let wall = self.model.problem.containers[stock as usize].wall_clearance;
        let pad = (self.gap / h - EPS).ceil().max(0.0) * h;
        let outer = Aabb { min: bin.interior.min.map(|v| v - pad), max: bin.interior.max.map(|v| v + pad) };
        let mut grid = Grid::new(&outer, h);
        if let Some((centre, radius)) = bin.round {
            let reach = radius + self.gap;
            grid.block(&|c| [c.min[0], c.max[0]].iter().any(|&x| [c.min[1], c.max[1]].iter().any(|&y| (x - centre) * (x - centre) + (y - centre) * (y - centre) > reach * reach)));
        }
        if let Some(hull) = &bin.hull {
            let cube = crate::problem::SpatialShape::Box { size: [h + 2.0 * wall; 3] };
            let probe = crate::shape::Solid::new(&cube, crate::math::IDENTITY);
            grid.block(&|c| !hull.contains(c.centre()) || hull.crosses(&probe, c.centre()));
        }
        for (solid, at) in &bin.obstacles {
            grid.stamp(&Mask::new(solid, 0.0, h, false), *at);
        }
        let grid = Arc::new(grid);
        self.grids.lock().expect("grid cache").insert((stock, h.to_bits()), Arc::clone(&grid));
        grid
    }
}

/// 🕳️ Free space of one opened container.
#[derive(Clone, Debug)]
pub enum Room {
    Spaces(Spaces),
    Grid(Grid),
}

/// 🧺️ Bodies placed so far.
#[derive(Clone, Debug)]
pub struct Load {
    pub bodies: Vec<Body>,
    pub volume: f64,
    /// 🪵️ Per body: supporting bodies and contact areas.
    pub rests: Vec<Vec<(usize, f64)>>,
    pub carried: Vec<f64>,
    pub rooms: BTreeMap<StockId, Room>,
    pub mass: BTreeMap<StockId, f64>,
    pub resolution: u32,
}

impl Load {
    /// 🆕️ Nothing placed; meshes are rastered at `resolution` cells along the longest side.
    pub fn new(resolution: u32) -> Self {
        Self { bodies: Vec::new(), volume: 0.0, rests: Vec::new(), carried: Vec::new(), rooms: BTreeMap::new(), mass: BTreeMap::new(), resolution }
    }

    /// 🕳️ The room of a container, opened on first use.
    pub fn room(&mut self, context: &Context, stock: StockId) -> &mut Room {
        self.rooms.entry(stock).or_insert_with(|| {
            let bin = &context.model.bins[stock.stock as usize];
            if context.boxes {
                let smallest = context.model.orientations.iter().filter_map(|o| o.first()).map(|o| o.bounds.size()).flat_map(|s| s.into_iter()).fold(f64::INFINITY, f64::min);
                let inflated = Aabb { min: bin.interior.min, max: bin.interior.max.map(|v| v + context.gap) };
                let mut spaces = Spaces::new(inflated, smallest + context.gap);
                for (solid, at) in &bin.obstacles {
                    let b = solid.bounds.shifted(*at);
                    spaces.occupy(&Aabb { min: b.min, max: b.max.map(|v| v + context.gap) });
                }
                Room::Spaces(spaces)
            } else {
                Room::Grid((*context.empty_grid(stock.stock, context.cell(stock.stock, self.resolution))).clone())
            }
        })
    }

    /// ✅️ Whether physics and rules allow `body` on top of this load; answers what it rests on.
    pub fn admit(&self, context: &Context, body: &Body, ceiling: f64) -> Option<Vec<(usize, f64)>> {
        let model = &context.model;
        let rules = &model.problem.rules;
        let part = &model.problem.parts[body.instance.part as usize];
        let bounds = body.bounds();
        if bounds.max[2] > ceiling + EPS {
            return None;
        }
        let container = &model.problem.containers[body.stock.stock as usize];
        if container.max_mass.is_some_and(|max| self.mass.get(&body.stock).copied().unwrap_or(0.0) + part.mass > max + 1e-9) {
            return None;
        }
        let mut rests = Vec::new();
        if context.contacts {
            let (share, contacts) = support(model, &self.bodies, body);
            if share + 1e-9 < rules.min_support {
                return None;
            }
            for &(below, _) in &contacts {
                let carrier = &model.problem.parts[self.bodies[below].instance.part as usize];
                if carrier.fragile || !carrier.stackable {
                    return None;
                }
            }
            if !self.bears(context, &contacts, part.mass) {
                return None;
            }
            rests = contacts;
        }
        let others = || self.bodies.iter().filter(|o| o.stock == body.stock && o.instance != body.instance);
        if rules.unload_order {
            let mine = part.stop;
            let side = container.loading_side;
            for other in others() {
                let theirs = model.problem.parts[other.instance.part as usize].stop;
                let blocked = match (mine, theirs) {
                    (Some(a), Some(b)) if a < b => blocks_unloading(side, &bounds, &other.bounds()),
                    (Some(a), Some(b)) if a > b => blocks_unloading(side, &other.bounds(), &bounds),
                    _ => false,
                };
                if blocked {
                    return None;
                }
            }
        }
        if rules.no_interlocking {
            let mut ways = vec![container.loading_side.direction(), (2, 1.0)];
            if !rules.gravity {
                ways.extend([(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0), (2, -1.0)]);
            }
            if !ways.iter().any(|&(axis, sign)| slides_out(model, &self.bodies, &|_| true, body, axis, sign)) {
                return None;
            }
        }
        Some(rests)
    }

    fn bears(&self, context: &Context, contacts: &[(usize, f64)], weight: f64) -> bool {
        let mut added: BTreeMap<usize, f64> = BTreeMap::new();
        let share = |to: &[(usize, f64)], weight: f64, added: &mut BTreeMap<usize, f64>| {
            let area: f64 = to.iter().map(|c| c.1).sum();
            for &(below, a) in to {
                *added.entry(below).or_insert(0.0) += weight * a / area;
            }
        };
        share(contacts, weight, &mut added);
        let mut limit = usize::MAX;
        while let Some((&at, &extra)) = added.range(..limit).next_back() {
            limit = at;
            let max = context.model.problem.parts[self.bodies[at].instance.part as usize].max_load;
            if max.is_some_and(|max| self.carried[at] + extra > max + 1e-9) {
                return false;
            }
            share(&self.rests[at], extra, &mut added);
        }
        true
    }

    /// ➕️ Adds a body with what it rests on.
    pub fn push(&mut self, context: &Context, body: Body, rests: Vec<(usize, f64)>) {
        let weight = context.model.problem.parts[body.instance.part as usize].mass;
        *self.mass.entry(body.stock).or_insert(0.0) += weight;
        let mut added: BTreeMap<usize, f64> = BTreeMap::new();
        let spread = |to: &[(usize, f64)], weight: f64, added: &mut BTreeMap<usize, f64>| {
            let area: f64 = to.iter().map(|c| c.1).sum();
            for &(below, a) in to {
                *added.entry(below).or_insert(0.0) += weight * a / area;
            }
        };
        spread(&rests, weight, &mut added);
        let mut limit = usize::MAX;
        while let Some((&at, &extra)) = added.range(..limit).next_back() {
            limit = at;
            self.carried[at] += extra;
            spread(&self.rests[at], extra, &mut added);
        }
        self.occupy(context, &body);
        self.volume += body.solid.volume;
        self.bodies.push(body);
        self.rests.push(rests);
        self.carried.push(0.0);
    }

    fn occupy(&mut self, context: &Context, body: &Body) {
        let gap = context.gap;
        match self.room(context, body.stock) {
            Room::Spaces(spaces) => {
                let b = body.bounds();
                spaces.occupy(&Aabb { min: b.min, max: b.max.map(|v| v + gap) });
            }
            Room::Grid(grid) => {
                let filled = !context.model.problem.rules.cavities;
                let known = context.model.orientations[body.instance.part as usize].iter().position(|o| o.compiled().is_some_and(|s| Arc::ptr_eq(s, &body.solid)));
                let mask = known.map_or_else(|| Arc::new(Mask::new(&body.solid, 0.0, grid.h, filled)), |o| context.mask(body.instance.part, o, grid.h, false));
                grid.stamp(&mask, body.position);
            }
        }
    }

    /// 🔁️ Rebuilds a load from bodies in insertion order, recomputing contacts.
    pub fn replay(context: &Context, bodies: impl IntoIterator<Item = Body>, resolution: u32) -> Self {
        let mut load = Self::new(resolution);
        for body in bodies { load.replay_one(context, body); }
        load
    }

    /// ➕️ Replays one body with the same contact calculation as a complete replay.
    pub fn replay_one(&mut self, context: &Context, body: Body) {
        let rests = if context.contacts { support(&context.model, &self.bodies, &body).1 } else { Vec::new() };
        self.push(context, body, rests);
    }

    /// ✂️ Bodies surviving the removal of `gone`: anything resting on a removed body goes too.
    pub fn without(&self, gone: &dyn Fn(&Body) -> bool, fixed: &dyn Fn(InstanceId) -> bool) -> (Vec<Body>, Vec<InstanceId>) {
        let mut out = vec![false; self.bodies.len()];
        let (mut kept, mut removed) = (Vec::new(), Vec::new());
        for (i, body) in self.bodies.iter().enumerate() {
            out[i] = !fixed(body.instance) && (gone(body) || self.rests[i].iter().any(|&(below, _)| out[below]));
            if out[i] {
                removed.push(body.instance);
            } else {
                kept.push(body.clone());
            }
        }
        (kept, removed)
    }

    /// 🎯️ Mass weighted centre of the cargo of a container.
    pub fn centre_of_mass(&self, context: &Context, stock: StockId) -> Option<V3> {
        let (mut mass, mut moment) = (0.0, [0.0; 3]);
        for b in self.bodies.iter().filter(|b| b.stock == stock) {
            let m = context.model.problem.parts[b.instance.part as usize].mass;
            let c = context.model.centre_of_mass(b.instance.part, b.rotation, b.position, &b.solid);
            mass += m;
            moment = crate::math::add(moment, crate::math::scale(c, m));
        }
        (mass > 0.0).then(|| crate::math::scale(moment, 1.0 / mass))
    }

    /// 🫙️ Whether `body` is inside its container, clear of obstacles and of every other body.
    pub fn free_of_clashes(&self, context: &Context, body: &Body) -> bool {
        inside(&context.model, body)
            && !crate::rules::obstructed(&context.model, body)
            && self.bodies.iter().all(|o| o.stock != body.stock || o.instance == body.instance || !clash(&body.solid, body.position, &o.solid, o.position, context.model.problem.pair_clearance(body.instance.part, o.instance.part)))
    }
}
