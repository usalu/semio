//! 🏗️ Fast constructive placement: contact points around placed parts, first fit in corner order, then
//! a binary push into the corner.

use crate::checkpoint::{Reader, Writer};
use crate::compiled::{transform, Model, Oriented, PLAY};
use semio_s_plugin_nest_foundation::trig;
use crate::guillotine::{self, free_rectangles};
use crate::problem::{Corner, Objective, Point};
use crate::shape::Aabb;
use crate::world::{Placed, World};
use semio_s_plugin_nest_foundation::{NestRefusal, StockId};
use std::collections::HashMap;
use std::sync::Arc;

/// 🧭️ Signs pointing away from the start corner.
pub fn signs(corner: Corner) -> [f64; 2] {
    match corner {
        Corner::BottomLeft => [1.0, 1.0],
        Corner::BottomRight => [-1.0, 1.0],
        Corner::TopLeft => [1.0, -1.0],
        Corner::TopRight => [-1.0, -1.0],
    }
}

/// 📏️ How far a box reaches away from the start corner of its sheet.
pub fn reach(model: &Model, stock: usize, bounds: &Aabb) -> [f64; 2] {
    let sign = signs(model.problem.rules.corner);
    let inner = &model.stock[stock].inner;
    [if sign[0] > 0.0 { bounds.max[0] - inner.min[0] } else { inner.max[0] - bounds.min[0] }, if sign[1] > 0.0 { bounds.max[1] - inner.min[1] } else { inner.max[1] - bounds.min[1] }]
}

/// 🧠️ Contact points per sheet and what is already known not to fit.
#[derive(Clone, Debug, Default)]
pub struct Constructor {
    points: Vec<Vec<Point>>,
    floor: HashMap<(usize, usize), f64>,
    full: HashMap<(usize, usize), ()>,
}

impl Constructor {
    /// 💾️ Writes what was learnt, in a canonical order.
    pub fn encode(&self, w: &mut Writer) {
        w.size(self.points.len());
        for sheet in &self.points {
            w.size(sheet.len());
            for p in sheet {
                w.real(p[0]);
                w.real(p[1]);
            }
        }
        let mut floor: Vec<_> = self.floor.iter().collect();
        floor.sort_by_key(|(k, _)| **k);
        w.size(floor.len());
        for (&(part, sheet), &x) in floor {
            w.size(part);
            w.size(sheet);
            w.real(x);
        }
        let mut full: Vec<_> = self.full.keys().collect();
        full.sort_unstable();
        w.size(full.len());
        for &(part, sheet) in full {
            w.size(part);
            w.size(sheet);
        }
    }

    /// 📖️ Reads [`Self::encode`] back.
    pub fn decode(r: &mut Reader<'_>) -> Result<Self, NestRefusal> {
        const LIMIT: usize = 1 << 24;
        let mut out = Self::default();
        for _ in 0..r.size(LIMIT)? {
            let mut points = Vec::new();
            for _ in 0..r.size(LIMIT)? {
                points.push([r.real()?, r.real()?]);
            }
            out.points.push(points);
        }
        for _ in 0..r.size(LIMIT)? {
            let key = (r.size(LIMIT)?, r.size(LIMIT)?);
            out.floor.insert(key, r.real()?);
        }
        for _ in 0..r.size(LIMIT)? {
            out.full.insert((r.size(LIMIT)?, r.size(LIMIT)?), ());
        }
        Ok(out)
    }

    /// 🧽️ Forgets everything, after parts were removed or moved.
    pub fn reset(&mut self) {
        self.points.clear();
        self.floor.clear();
        self.full.clear();
    }

    fn points_of(&mut self, model: &Model, world: &World, sheet: usize) -> &mut Vec<Point> {
        while self.points.len() <= sheet {
            let index = self.points.len();
            let mut points = vec![[0.0, 0.0]];
            if index < world.sheets.len() {
                let stock = world.sheets[index].id.stock as usize;
                for obstacle in &model.stock[stock].obstacles {
                    self.contacts(model, stock, &obstacle.polygon.aabb(), obstacle.clearance, &mut points);
                }
                for item in &world.items {
                    if let Some(placed) = item.place.as_ref().filter(|p| p.sheet == index) {
                        let part = item.instance.part as usize;
                        self.contacts(model, stock, &placed.bounds(), model.gap(part, part), &mut points);
                        Self::hollows(model, stock, part, placed, &mut points);
                    }
                }
            }
            points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
            self.points.push(points);
        }
        &mut self.points[sheet]
    }

    fn contacts(&self, model: &Model, stock: usize, bounds: &Aabb, gap: f64, out: &mut Vec<Point>) {
        let far = reach(model, stock, bounds);
        let near = [far[0] - bounds.width(), far[1] - bounds.height()];
        let gap = gap + 2e-8;
        out.extend([[far[0] + gap, near[1]], [near[0], far[1] + gap], [far[0] + gap, 0.0], [0.0, far[1] + gap], [far[0] + gap, (near[1] + far[1]) * 0.5], [(near[0] + far[0]) * 0.5, far[1] + gap]]);
    }

    /// 🕳️ Contact points inside the holes of a placed part.
    fn hollows(model: &Model, stock: usize, part: usize, placed: &Placed, out: &mut Vec<Point>) {
        if !model.problem.rules.part_in_hole {
            return;
        }
        let (sin, cos) = trig::sin_cos(placed.shape.angle);
        let gap = model.gap(part, part) + 2e-8;
        for hole in model.parts[part].rings.iter().skip(1) {
            let turned: Vec<Point> = hole.iter().map(|&p| transform(p, sin, cos, placed.shape.mirrored)).collect();
            let bounds = Aabb::of(&turned).at(placed.at);
            let far = reach(model, stock, &bounds);
            out.push([far[0] - bounds.width() + gap, far[1] - bounds.height() + gap]);
        }
    }

    /// 📌️ Records a new placement so later parts can touch it.
    pub fn placed(&mut self, model: &Model, world: &World, item: usize) {
        let Some(placed) = world.items[item].place.as_ref() else { return };
        let (sheet, bounds) = (placed.sheet, placed.bounds());
        let part = world.items[item].instance.part as usize;
        let stock = world.sheets[sheet].id.stock as usize;
        let mut fresh = Vec::new();
        self.contacts(model, stock, &bounds, model.gap(part, part), &mut fresh);
        Self::hollows(model, stock, part, placed, &mut fresh);
        let points = self.points_of(model, world, sheet);
        for p in fresh {
            let at = points.partition_point(|q| q[0].total_cmp(&p[0]).then(q[1].total_cmp(&p[1])).is_lt());
            if points.get(at) != Some(&p) {
                points.insert(at, p);
            }
        }
    }

    /// 🎯️ Translation putting the near corner of `shape` at the corner relative point `p`.
    fn anchor(model: &Model, stock: usize, slack: f64, shape: &Oriented, p: Point) -> Point {
        let sign = signs(model.problem.rules.corner);
        let inner = &model.stock[stock].inner;
        let p = [p[0].max(slack), p[1].max(slack)];
        let b = &shape.bounds;
        [if sign[0] > 0.0 { inner.min[0] + p[0] - b.min[0] } else { inner.max[0] - p[0] - b.max[0] }, if sign[1] > 0.0 { inner.min[1] + p[1] - b.min[1] } else { inner.max[1] - p[1] - b.max[1] }]
    }

    fn push(model: &Model, world: &World, sheet: usize, item: usize, shape: &Oriented, mut at: Point) -> Point {
        let sign = signs(model.problem.rules.corner);
        let size = shape.bounds.width().min(shape.bounds.height());
        for _ in 0..3 {
            let mut moved = false;
            for axis in [0, 1] {
                let mut step = size * 0.5;
                while step > (size * 1e-3).max(1e-4) {
                    let mut next = at;
                    next[axis] -= sign[axis] * step;
                    if world.fits(model, sheet, item, shape, next) {
                        at = next;
                        moved = true;
                    } else {
                        step *= 0.5;
                    }
                }
            }
            if !moved {
                break;
            }
        }
        at
    }

    /// 🔎️ Best constructive spot for an item on one open sheet, with its key (smaller is better).
    pub fn find(&mut self, model: &Model, world: &World, sheet: usize, item: usize) -> Option<([f64; 2], Placed)> {
        if model.problem.rules.guillotine {
            let free = free_rectangles(model, world, sheet);
            return guillotine::find(model, world, sheet, item, &free);
        }
        let part = world.items[item].instance.part as usize;
        if self.full.contains_key(&(part, sheet)) {
            return None;
        }
        let stock = world.sheets[sheet].id.stock as usize;
        let compiled = &model.parts[part];
        let shapes: &[Arc<Oriented>] = &compiled.orientations[stock];
        if shapes.is_empty() {
            return None;
        }
        let floor = self.floor.get(&(part, sheet)).copied().unwrap_or(0.0);
        let points = std::mem::take(self.points_of(model, world, sheet));
        let inner = model.stock[stock].inner;
        let mut used = [0.0f64; 2];
        for other in &world.items {
            if let Some(placed) = other.place.as_ref().filter(|p| p.sheet == sheet) {
                let far = reach(model, stock, &placed.bounds());
                used = [used[0].max(far[0]), used[1].max(far[1])];
            }
        }
        let rank = |far: [f64; 2]| [far[0].max(used[0]), far[1].max(used[1]), far[0] * 4.0 + far[1]];
        let ahead = |a: [f64; 3], b: [f64; 3]| (0..3).find(|&i| (a[i] - b[i]).abs() > 1e-7).is_some_and(|i| a[i] < b[i]);
        let mut best: Option<([f64; 3], Placed, f64)> = None;
        for shape in shapes {
            let (w, h) = (shape.bounds.width(), shape.bounds.height());
            if w > inner.width() + PLAY || h > inner.height() + PLAY {
                continue;
            }
            let mut found = 0;
            for &p in &points[points.partition_point(|p| p[0] < floor)..] {
                if best.as_ref().is_some_and(|(key, ..)| p[0] + w * 0.5 > key[0]) {
                    break;
                }
                let edge = compiled.slack;
                if p[0].max(edge) + w > inner.width() - edge + PLAY || p[1].max(edge) + h > inner.height() - edge + PLAY {
                    continue;
                }
                let at = Self::anchor(model, stock, edge, shape, p);
                if !world.fits(model, sheet, item, shape, at) {
                    continue;
                }
                let at = Self::push(model, world, sheet, item, shape, at);
                let far = reach(model, stock, &shape.bounds.at(at));
                let key = rank(far);
                if best.as_ref().is_none_or(|(k, ..)| ahead(key, *k)) {
                    best = Some((key, Placed { sheet, at, shape: shape.clone() }, p[0]));
                }
                found += 1;
                if found >= 3 {
                    break;
                }
            }
        }
        if best.is_none() {
            best = self.sweep(model, world, sheet, item, shapes).map(|(far, placed)| (rank(far), placed, 0.0));
        }
        *self.points_of(model, world, sheet) = points;
        match best {
            Some((key, placed, x)) => {
                self.floor.insert((part, sheet), (x - placed.shape.bounds.width()).max(0.0));
                Some(([key[0], key[1]], placed))
            }
            None => {
                self.full.insert((part, sheet), ());
                None
            }
        }
    }

    fn sweep(&self, model: &Model, world: &World, sheet: usize, item: usize, shapes: &[Arc<Oriented>]) -> Option<([f64; 2], Placed)> {
        const STEPS: usize = 48;
        let stock = world.sheets[sheet].id.stock as usize;
        let inner = model.stock[stock].inner;
        let slack = model.parts[world.items[item].instance.part as usize].slack;
        for column in 0..=STEPS {
            for row in 0..=STEPS {
                for shape in shapes {
                    let room = [inner.width() - 2.0 * slack - shape.bounds.width(), inner.height() - 2.0 * slack - shape.bounds.height()];
                    if room[0] < -PLAY || room[1] < -PLAY {
                        continue;
                    }
                    let p = [slack + room[0].max(0.0) * column as f64 / STEPS as f64, slack + room[1].max(0.0) * row as f64 / STEPS as f64];
                    let at = Self::anchor(model, stock, slack, shape, p);
                    if world.fits(model, sheet, item, shape, at) {
                        let at = Self::push(model, world, sheet, item, shape, at);
                        let far = reach(model, stock, &shape.bounds.at(at));
                        return Some(([far[0], far[1]], Placed { sheet, at, shape: shape.clone() }));
                    }
                }
            }
        }
        None
    }

    /// 🆕️ Next sheet copy not yet open, in order of preference.
    pub fn next_sheets(model: &Model, world: &World) -> Vec<StockId> {
        let mut types: Vec<usize> = (0..model.stock.len()).collect();
        let cost = |s: usize| model.problem.stock[s].cost / model.stock[s].area.max(1e-9);
        types.sort_by(|&a, &b| {
            model.problem.stock[b].remnant.cmp(&model.problem.stock[a].remnant).then_with(|| if model.problem.rules.objective == Objective::MinimiseCost { cost(a).total_cmp(&cost(b)) } else { std::cmp::Ordering::Equal }).then(a.cmp(&b))
        });
        types
            .into_iter()
            .filter_map(|s| {
                let limit = model.problem.stock[s].quantity.unwrap_or(u32::MAX);
                (0..limit).map(|copy| StockId::new(s as u32, copy)).find(|&id| world.sheet_of(id).is_none())
            })
            .collect()
    }

    /// 🏗️ Places one item (or, for a group, all of its members) on the first sheet that takes it.
    pub fn place(&mut self, model: &Model, world: &mut World, members: &[usize]) -> bool {
        for sheet in 0..world.sheets.len() {
            if self.try_sheet(model, world, sheet, members) {
                return true;
            }
        }
        for id in Self::next_sheets(model, world) {
            let sheet = world.open(model, id);
            if self.try_sheet(model, world, sheet, members) {
                return true;
            }
            world.sheets.pop();
            world.limits.truncate(sheet);
            self.points.truncate(sheet);
            self.floor.retain(|&(_, s), _| s != sheet);
            self.full.retain(|&(_, s), _| s != sheet);
        }
        false
    }

    fn try_sheet(&mut self, model: &Model, world: &mut World, sheet: usize, members: &[usize]) -> bool {
        let shared = members.iter().filter_map(|&m| world.items[m].place.as_ref().map(|p| p.sheet)).next();
        if shared.is_some_and(|s| s != sheet) {
            return false;
        }
        let mut done = Vec::new();
        for &member in members {
            if world.items[member].place.is_some() {
                continue;
            }
            let Some((_, placed)) = self.find(model, world, sheet, member) else {
                for &undo in &done {
                    world.take(undo);
                }
                if !done.is_empty() {
                    self.reset();
                }
                return false;
            };
            world.put(member, placed);
            self.placed(model, world, member);
            done.push(member);
        }
        true
    }
}
