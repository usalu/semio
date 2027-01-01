//! 🌍️ The working layout: which part sits where on which sheet, with a uniform grid per sheet for
//! neighbour queries.

use crate::checkpoint::{Reader, Writer};
use crate::collision::{collide, on_stock};
use crate::compiled::{Model, Oriented};
use crate::construct::reach;
use crate::layout::PlanarPose;
use crate::problem::Point;
use crate::shape::Aabb;
use semio_s_plugin_nest_foundation::{Hold, InstanceId, NestRefusal, StockId};
use std::sync::Arc;

/// 📌️ Where an item currently is.
#[derive(Clone, Debug)]
pub struct Placed {
    pub sheet: usize,
    pub at: Point,
    pub shape: Arc<Oriented>,
}

impl Placed {
    /// ▫️ Box on the sheet.
    #[inline]
    pub fn bounds(&self) -> Aabb {
        self.shape.bounds.at(self.at)
    }
}

/// 🧱️ One instance of the problem.
#[derive(Clone, Debug)]
pub struct Item {
    pub instance: InstanceId,
    pub hold: Hold,
    pub place: Option<Placed>,
    /// 🙅️ Taken out by the user; the solver leaves it out.
    pub removed: bool,
}

/// 🕸️ Uniform bucket grid over one sheet.
#[derive(Clone, Debug)]
pub struct Grid {
    origin: Point,
    cell: f64,
    columns: usize,
    rows: usize,
    cells: Vec<Vec<(u32, Aabb)>>,
}

impl Grid {
    fn new(bounds: Aabb, cell: f64) -> Self {
        let cell = cell.max(bounds.width() / 128.0).max(bounds.height() / 128.0).max(1e-6);
        let columns = ((bounds.width() / cell).ceil() as usize).clamp(1, 128);
        let rows = ((bounds.height() / cell).ceil() as usize).clamp(1, 128);
        Self { origin: bounds.min, cell, columns, rows, cells: vec![Vec::new(); columns * rows] }
    }

    #[inline]
    fn range(&self, b: &Aabb) -> (usize, usize, usize, usize) {
        let clamp = |v: f64, limit: usize| ((v / self.cell).floor().max(0.0) as usize).min(limit - 1);
        (clamp(b.min[0] - self.origin[0], self.columns), clamp(b.max[0] - self.origin[0], self.columns), clamp(b.min[1] - self.origin[1], self.rows), clamp(b.max[1] - self.origin[1], self.rows))
    }

    fn insert(&mut self, id: u32, bounds: Aabb) {
        let (x0, x1, y0, y1) = self.range(&bounds);
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.cells[y * self.columns + x].push((id, bounds));
            }
        }
    }

    fn remove(&mut self, id: u32, bounds: Aabb) {
        let (x0, x1, y0, y1) = self.range(&bounds);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let cell = &mut self.cells[y * self.columns + x];
                if let Some(position) = cell.iter().position(|&(other, _)| other == id) {
                    cell.swap_remove(position);
                }
            }
        }
    }

    /// 🔎️ Visits each stored box within `gap` of `window` once, until `visit` returns `false`.
    pub fn query(&self, window: &Aabb, gap: f64, mut visit: impl FnMut(u32) -> bool) {
        let grown = Aabb { min: [window.min[0] - gap, window.min[1] - gap], max: [window.max[0] + gap, window.max[1] + gap] };
        let (x0, x1, y0, y1) = self.range(&grown);
        for y in y0..=y1 {
            for x in x0..=x1 {
                for &(id, bounds) in &self.cells[y * self.columns + x] {
                    if !bounds.near(window, gap) {
                        continue;
                    }
                    let (bx, _, by, _) = self.range(&bounds);
                    if x == bx.max(x0) && y == by.max(y0) && !visit(id) {
                        return;
                    }
                }
            }
        }
    }
}

/// 🗒️ One open sheet.
#[derive(Clone, Debug)]
pub struct Sheet {
    pub id: StockId,
    pub grid: Grid,
}

/// 🌍️ Items and sheets of a working layout.
#[derive(Clone, Debug)]
pub struct World {
    pub items: Vec<Item>,
    pub sheets: Vec<Sheet>,
    /// 🚧️ Per sheet, how far parts may reach along x while the search compresses; infinite otherwise.
    pub limits: Vec<f64>,
    cell: f64,
    widest_gap: f64,
}

pub(crate) struct WorldPreparation {
    items: Vec<Item>,
    sizes: Vec<f64>,
    part: usize,
    widest_gap: f64,
    done: bool,
}

impl WorldPreparation {
    pub(crate) fn new() -> Self { Self { items: Vec::new(), sizes: Vec::new(), part: 0, widest_gap: 0.0, done: false } }

    pub(crate) fn retired(&self) -> bool { self.items.is_empty() && self.sizes.is_empty() }

    pub(crate) fn retire_one(&mut self) -> bool { self.items.pop().is_some() || self.sizes.pop().is_some() }

    pub(crate) fn advance(&mut self, model: &Model, budget: usize) -> (usize, bool) {
        let mut spent = 0;
        while spent < budget && !self.done {
            if let Some(&instance) = model.instances.get(self.items.len()) {
                let bounds = model.parts[instance.part as usize].base.bounds;
                self.items.push(Item { instance, hold: Hold::Free, place: None, removed: false });
                self.sizes.push(bounds.width().max(bounds.height()));
            } else if self.part < model.parts.len() {
                self.widest_gap = self.widest_gap.max(model.gap(self.part, self.part));
                self.part += 1;
            } else {
                self.sizes.sort_by(f64::total_cmp);
                self.done = true;
            }
            spent += 1;
        }
        (spent, self.done)
    }

    pub(crate) fn into_world(self) -> World {
        assert!(self.done);
        let cell = self.sizes.get(self.sizes.len() / 2).copied().unwrap_or(1.0);
        World { items: self.items, sheets: Vec::new(), limits: Vec::new(), cell, widest_gap: self.widest_gap }
    }
}

impl World {
    pub(crate) fn retired(&self) -> bool {
        self.items.is_empty() && self.sheets.is_empty() && self.limits.is_empty()
    }

    pub(crate) fn retire_one(&mut self) -> bool {
        if self.items.pop().is_some() { return true; }
        if let Some(sheet) = self.sheets.last_mut() {
            if sheet.grid.cells.pop().is_some() { return true; }
            self.sheets.pop();
            return true;
        }
        if self.limits.pop().is_some() { return true; }
        false
    }

    /// 🆕️ Every instance unplaced, no sheet open.
    pub fn new(model: &Model) -> Self {
        let mut preparation = WorldPreparation::new();
        while !preparation.advance(model, usize::MAX).1 {}
        preparation.into_world()
    }

    /// 🔎️ Index of the open sheet with this identity.
    pub fn sheet_of(&self, id: StockId) -> Option<usize> {
        self.sheets.iter().position(|s| s.id == id)
    }

    /// 🆕️ Opens a specific copy of a stock, or returns it when already open.
    pub fn open(&mut self, model: &Model, id: StockId) -> usize {
        self.sheet_of(id).unwrap_or_else(|| {
            self.sheets.push(Sheet { id, grid: Grid::new(model.stock[id.stock as usize].bounds, self.cell) });
            self.limits.push(f64::INFINITY);
            self.sheets.len() - 1
        })
    }

    /// 📌️ Puts an item down, replacing its previous place.
    pub fn put(&mut self, item: usize, placed: Placed) {
        self.take(item);
        self.sheets[placed.sheet].grid.insert(item as u32, placed.bounds());
        self.items[item].place = Some(placed);
    }

    /// 🧺️ Removes selected items and makes restored items available to the constructor.
    pub(crate) fn amend_exclusions(&mut self, exclude: &[usize], restore: &[usize]) {
        for &item in exclude {
            self.take(item);
            self.items[item].hold = Hold::Free;
            self.items[item].removed = true;
        }
        for &item in restore {
            self.items[item].removed = false;
        }
    }

    /// 🫳️ Lifts an item off its sheet.
    pub fn take(&mut self, item: usize) -> Option<Placed> {
        let placed = self.items[item].place.take()?;
        self.sheets[placed.sheet].grid.remove(item as u32, placed.bounds());
        Some(placed)
    }

    /// 🔎️ Visits the items whose boxes come near `window`.
    pub fn neighbours(&self, sheet: usize, window: &Aabb, visit: impl FnMut(u32) -> bool) {
        self.sheets[sheet].grid.query(window, self.widest_gap, visit);
    }

    /// 💥️ Visits the items colliding with `shape` at `at` until `visit` returns `false`.
    pub fn colliding(&self, model: &Model, sheet: usize, part: usize, shape: &Oriented, at: Point, exclude: usize, mut visit: impl FnMut(usize) -> bool) {
        let window = shape.bounds.at(at);
        self.sheets[sheet].grid.query(&window, self.widest_gap, |id| {
            let other = id as usize;
            if other == exclude {
                return true;
            }
            let item = &self.items[other];
            match &item.place {
                Some(placed) if collide(shape, at, &placed.shape, placed.at, model.gap(part, item.instance.part as usize)) => visit(other),
                _ => true,
            }
        });
    }

    /// ✅️ Whether `item` could sit there: on usable sheet and clear of everything else.
    pub fn fits(&self, model: &Model, sheet: usize, item: usize, shape: &Oriented, at: Point) -> bool {
        let part = self.items[item].instance.part as usize;
        let compiled = &model.parts[part];
        let stock = self.sheets[sheet].id.stock as usize;
        if !on_stock(shape, at, &model.stock[stock], model.problem.parts[part].minimum_grade, compiled.slack) || reach(model, stock, &shape.bounds.at(at))[0] > self.limits[sheet] + 1e-7 {
            return false;
        }
        let mut free = true;
        self.colliding(model, sheet, part, shape, at, item, |_| {
            free = false;
            false
        });
        free
    }
}

impl World {
    /// 💾️ Writes sheets and placements.
    pub fn encode(&self, w: &mut Writer) {
        w.size(self.sheets.len());
        for (sheet, &limit) in self.sheets.iter().zip(&self.limits) {
            w.int(u64::from(sheet.id.stock));
            w.int(u64::from(sheet.id.copy));
            w.real(limit);
        }
        for item in &self.items {
            w.byte(match item.hold {
                Hold::Free => 0,
                Hold::Pinned => 1,
                Hold::Dragged => 2,
            });
            w.byte(u8::from(item.removed));
            w.byte(u8::from(item.place.is_some()));
            if let Some(p) = &item.place {
                w.size(p.sheet);
                for v in [p.at[0], p.at[1], p.shape.angle] {
                    w.real(v);
                }
                w.byte(u8::from(p.shape.mirrored));
            }
        }
    }

    /// 📖️ Reads [`Self::encode`] back for the same problem.
    pub fn decode(model: &Model, r: &mut Reader<'_>) -> Result<Self, NestRefusal> {
        const BROKEN: NestRefusal = NestRefusal::Checkpoint { reason: "out-of-range" };
        let mut world = Self::new(model);
        let items = world.items.len();
        for _ in 0..r.size(items + 1)? {
            let id = StockId::new(r.int()? as u32, r.int()? as u32);
            if model.problem.stock.get(id.stock as usize).is_none_or(|s| s.quantity.is_some_and(|q| id.copy >= q)) {
                return Err(NestRefusal::UnknownStock(id));
            }
            let sheet = world.open(model, id);
            world.limits[sheet] = r.real()?;
        }
        for item in 0..items {
            world.items[item].hold = match r.byte()? {
                0 => Hold::Free,
                1 => Hold::Pinned,
                _ => Hold::Dragged,
            };
            world.items[item].removed = r.byte()? != 0;
            if r.byte()? != 0 {
                let id = world.sheets.get(r.size(usize::MAX)?).map(|s| s.id).ok_or(BROKEN)?;
                let (x, y, angle) = (r.real()?, r.real()?, r.real()?);
                let mirrored = r.byte()? != 0;
                let pose = PlanarPose { x, y, angle, mirrored };
                if !pose.finite() {
                    return Err(BROKEN);
                }
                world.put_pose(model, item, id, pose);
            }
        }
        Ok(world)
    }
}
