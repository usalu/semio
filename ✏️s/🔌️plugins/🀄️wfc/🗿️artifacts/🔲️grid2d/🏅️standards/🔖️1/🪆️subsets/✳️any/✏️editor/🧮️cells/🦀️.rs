//! 🧮️ The cell vocabulary every grid2d pane, command and inspector shares: the `cell` interaction ids, grid geometry, the compact domain codec and the propagation-consistent candidates.

use crate::schema::snapshot::{Grid2dSnapshot, WfcDirection2d};
use crate::standards::v1::subsets::any::io::binary::snapshot::{decode_palette_indices, encode_palette_indices};
use semio_s_artifact_wfc_grid2d_inferences::host::inferences::problem;
use semio_s_plugin_wfc_engine as wfc;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

//#region 🔖️Identity
/// 🕹️ The one interaction domain of the grid: cells, tiles and rules, shared by both panes, the tree and the inspector.
pub const DOMAIN: &str = "cell";
pub const GRANULARITY_CELL: &str = "cell";
pub const GRANULARITY_TILE: &str = "tile";
pub const GRANULARITY_RULE: &str = "rule";

pub fn cell_id(x: u32, y: u32) -> String {
    format!("cell:{x}:{y}")
}

pub fn parse_cell_id(id: &str) -> Option<(u32, u32)> {
    let (x, y) = id.strip_prefix("cell:")?.split_once(':')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

pub fn tile_target_id(id: &str) -> String {
    format!("tile:{id}")
}

pub fn rule_target_id(id: &str) -> String {
    format!("rule:{id}")
}

/// 🎯️ The selected cells inside the grid, each once, in row-major order.
pub fn selected_cells(document: &Grid2dSnapshot, ids: &[String]) -> Vec<(u32, u32)> {
    let cells: BTreeSet<(u32, u32)> = ids.iter().filter_map(|id| parse_cell_id(id)).filter(|(x, y)| *x < document.width && *y < document.height).map(|(x, y)| (y, x)).collect();
    cells.into_iter().map(|(y, x)| (x, y)).collect()
}
//#endregion 🔖️Identity

//#region 🔖️Geometry
/// 🧭️ The cell one step from `(x, y)`, wrapping on a periodic axis; `None` past an open boundary.
pub fn neighbour(document: &Grid2dSnapshot, x: u32, y: u32, direction: WfcDirection2d) -> Option<(u32, u32)> {
    let (dx, dy) = direction.offset();
    let step = |value: u32, delta: i32, extent: u32, periodic: bool| {
        let next = i64::from(value) + i64::from(delta);
        match periodic {
            true if extent > 0 => Some(next.rem_euclid(i64::from(extent)) as u32),
            _ => (next >= 0 && next < i64::from(extent)).then_some(next as u32),
        }
    };
    Some((step(x, dx, document.width, document.periodic_x)?, step(y, dy, document.height, document.periodic_y)?))
}

/// ⌨️ Where the keyboard cursor lands: the neighbour, or the cell itself at an open boundary.
pub fn moved(document: &Grid2dSnapshot, cursor: (u32, u32), direction: WfcDirection2d) -> (u32, u32) {
    neighbour(document, cursor.0, cursor.1, direction).unwrap_or(cursor)
}

/// 🧲️ Every cell a world-space rectangle touches, in row-major order.
pub fn cells_in_rect(document: &Grid2dSnapshot, from: (f64, f64), to: (f64, f64)) -> Vec<(u32, u32)> {
    let span = |low: f64, high: f64, size: f64, extent: u32| {
        let size = if size > 0.0 { size } else { 1.0 };
        let first = (low / size).floor().max(0.0);
        let last = (high / size).floor().min(f64::from(extent) - 1.0);
        (first <= last).then(|| first as u32..=last as u32)
    };
    let columns = span(from.0.min(to.0), from.0.max(to.0), document.cell_width, document.width);
    let rows = span(from.1.min(to.1), from.1.max(to.1), document.cell_height, document.height);
    match (columns, rows) {
        (Some(columns), Some(rows)) => rows.flat_map(|y| columns.clone().map(move |x| (x, y))).collect(),
        _ => Vec::new(),
    }
}

/// 🔳️ Columns and rows of the candidate mosaic of `count` tiles inside one cell.
pub fn mosaic_shape(count: usize) -> (usize, usize) {
    let columns = (count as f64).sqrt().ceil().max(1.0) as usize;
    (columns, count.div_ceil(columns).max(1))
}

/// 📍️ The unit-square rectangle `[x, y, width, height]` of mosaic slot `slot` among `count`, inset so the cell border stays readable.
pub fn mosaic_slot(count: usize, slot: usize) -> [f64; 4] {
    let (columns, rows) = mosaic_shape(count);
    let (width, height) = (0.84 / columns as f64, 0.68 / rows as f64);
    [0.08 + (slot % columns) as f64 * width, 0.26 + (slot / columns) as f64 * height, width * 0.9, height * 0.9]
}

/// 👆️ The mosaic slot under a point of the unit square.
pub fn mosaic_hit(count: usize, u: f64, v: f64) -> Option<usize> {
    (0..count).find(|&slot| {
        let [x, y, width, height] = mosaic_slot(count, slot);
        u >= x && u <= x + width && v >= y && v <= y + height
    })
}
//#endregion 🔖️Geometry

//#region 🔖️Hand
/// ✋️ What a person has fixed by hand, indexed once per render or command.
pub struct Hand<'a> {
    pub pinned: HashMap<(u32, u32), &'a str>,
    pub restricted: HashMap<(u32, u32), &'a [String]>,
    pub masked: HashSet<(u32, u32)>,
}

impl<'a> Hand<'a> {
    pub fn of(document: &'a Grid2dSnapshot) -> Self {
        Self {
            pinned: document.pinned.iter().map(|cell| ((cell.x, cell.y), cell.tile_id.as_str())).collect(),
            restricted: document.restricted.iter().map(|cell| ((cell.x, cell.y), cell.tile_ids.as_slice())).collect(),
            masked: document.masked.iter().map(|cell| (cell.x, cell.y)).collect(),
        }
    }
}
//#endregion 🔖️Hand

//#region 🔖️Domains
/// 🎭️ The candidates of one cell. `tiles` holds ascending tile indices; an open cell known only by its count holds none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellDomain {
    pub count: u32,
    pub tiles: Vec<u32>,
}

impl CellDomain {
    pub fn full(tiles: usize) -> Self {
        Self { count: tiles as u32, tiles: (0..tiles as u32).collect() }
    }

    /// 🎯️ The one remaining tile of a decided cell.
    pub fn decided(&self) -> Option<u32> {
        (self.count == 1).then(|| self.tiles.first().copied()).flatten()
    }
}

/// 📏️ The largest mask record block one payload carries before it degrades to candidate counts.
pub const MAXIMUM_MASK_BYTES: usize = 1 << 17;
pub const ENCODING_MASK: &str = "mask";
pub const ENCODING_COUNT: &str = "count";

/// 🔐️ Narrowed cells only, as base64 records: a little-endian `u16` cell index followed by either a little-endian candidate mask of `⌈tiles/8⌉` bytes (`mask`) or a `u16` candidate count and a `u16` first candidate (`count`). A cell without a record still allows every tile.
pub fn encode_domains<'a>(tiles: usize, cells: impl Iterator<Item = (u32, &'a wfc::bitset::PatternSet)>) -> (&'static str, String) {
    let narrowed: Vec<(u32, &wfc::bitset::PatternSet)> = cells.filter(|(_, domain)| tiles < 2 || (domain.count_ones() as usize) < tiles).collect();
    let width = tiles.div_ceil(8);
    let masks = narrowed.len().saturating_mul(width + 2) <= MAXIMUM_MASK_BYTES;
    let mut bytes = Vec::with_capacity(narrowed.len() * if masks { width + 2 } else { 6 });
    for (index, domain) in narrowed {
        bytes.extend_from_slice(&(index as u16).to_le_bytes());
        if masks {
            bytes.extend((0..width).map(|byte| (domain.words()[byte / 8] >> (8 * (byte % 8))) as u8));
        } else {
            bytes.extend_from_slice(&(domain.count_ones() as u16).to_le_bytes());
            bytes.extend_from_slice(&(domain.first_set().map_or(0, wfc::ids::PatternId::get) as u16).to_le_bytes());
        }
    }
    (if masks { ENCODING_MASK } else { ENCODING_COUNT }, encode_palette_indices(&bytes))
}

/// 🔓️ The narrowed cells of one `encode_domains` block, by cell index.
pub fn decode_domains(encoding: &str, tiles: usize, records: &str) -> BTreeMap<u32, CellDomain> {
    decode_domains_where(encoding, tiles, records, |_| true)
}

/// 🔎️ [`decode_domains`] of the cells `wanted` names; no candidate list is built for any other record.
pub fn decode_domains_where(encoding: &str, tiles: usize, records: &str, wanted: impl Fn(u32) -> bool) -> BTreeMap<u32, CellDomain> {
    let bytes = decode_palette_indices(records);
    let masks = encoding == ENCODING_MASK;
    let width = if masks { tiles.div_ceil(8) } else { 4 };
    bytes
        .chunks_exact(width + 2)
        .filter(|record| wanted(u32::from(u16::from_le_bytes([record[0], record[1]]))))
        .map(|record| {
            let index = u32::from(u16::from_le_bytes([record[0], record[1]]));
            let domain = if masks {
                let members: Vec<u32> = (0..tiles as u32).filter(|tile| record[2 + *tile as usize / 8] & (1 << (tile % 8)) != 0).collect();
                CellDomain { count: members.len() as u32, tiles: members }
            } else {
                let count = u32::from(u16::from_le_bytes([record[2], record[3]]));
                let decided = (count == 1).then(|| u32::from(u16::from_le_bytes([record[4], record[5]])));
                CellDomain { count, tiles: decided.into_iter().collect() }
            };
            (index, domain)
        })
        .collect()
}

/// 🗂️ The narrowed cells of a running solve, kept between ticks so a tick costs what changed.
#[derive(Debug, Default)]
pub struct DomainRecords {
    tiles: usize,
    narrowed: BTreeMap<u32, wfc::bitset::PatternSet>,
    decided: usize,
}

impl DomainRecords {
    pub fn new(tiles: usize) -> Self {
        Self { tiles, ..Self::default() }
    }

    /// ✍️ Records the candidates of one cell and reports whether its record changed.
    pub fn set(&mut self, index: u32, domain: &wfc::bitset::PatternSet) -> bool {
        let keep = self.tiles < 2 || (domain.count_ones() as usize) < self.tiles;
        if self.narrowed.get(&index) == keep.then_some(domain) {
            return false;
        }
        let previous = if keep { self.narrowed.insert(index, domain.clone()) } else { self.narrowed.remove(&index) };
        self.decided -= usize::from(previous.is_some_and(|previous| previous.count_ones() == 1));
        self.decided += usize::from(keep && domain.count_ones() == 1);
        true
    }

    /// 🧷️ The cells with exactly one candidate left, each with that tile.
    pub fn singletons(&self) -> Vec<(u32, u32)> {
        self.narrowed.iter().filter(|(_, domain)| domain.count_ones() == 1).filter_map(|(index, domain)| domain.iter_ones().next().map(|tile| (*index, tile.get()))).collect()
    }

    /// 🎯️ How many recorded cells have exactly one candidate left.
    pub fn decided(&self) -> usize {
        self.decided
    }

    pub fn encode(&self) -> (&'static str, String) {
        encode_domains(self.tiles, self.narrowed.iter().map(|(index, domain)| (*index, domain)))
    }
}
//#endregion 🔖️Domains

//#region 🔖️Scope
/// 🎯️ A collapse scope as the window keeps it: ascending cell indices joined by commas.
pub fn encode_scope(cells: &[u32]) -> String {
    cells.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
}

pub fn decode_scope(scope: &str) -> Option<Vec<u32>> {
    let cells: Vec<u32> = scope.split(',').filter_map(|index| index.parse().ok()).collect();
    (!cells.is_empty()).then_some(cells)
}
//#endregion 🔖️Scope

//#region 🔖️Consistency
/// 🌐️ The candidates every cell keeps after propagating pins, restrictions, masks and rules, without collapsing anything.
#[derive(Debug, Default)]
pub struct Consistent {
    pub domains: Vec<CellDomain>,
    pub entropy: Vec<f64>,
    pub contradiction: Option<u32>,
    pub unsatisfiable: bool,
}

thread_local! {
    static CONSISTENT: std::cell::RefCell<Option<(Grid2dSnapshot, Rc<Consistent>)>> = const { std::cell::RefCell::new(None) };
}

fn propagate(document: &Grid2dSnapshot) -> Consistent {
    let Some((job, pulse)) = problem::propagated(document) else {
        return Consistent { unsatisfiable: document.tiles.is_empty(), ..Consistent::default() };
    };
    let cells = document.width as usize * document.height as usize;
    let domains = (0..cells)
        .map(|index| {
            job.domain(wfc::ids::NodeId::from_index(index)).map_or_else(CellDomain::default, |domain| {
                let tiles: Vec<u32> = domain.iter_ones().map(wfc::ids::PatternId::get).collect();
                CellDomain { count: tiles.len() as u32, tiles }
            })
        })
        .collect();
    let entropy = (0..cells).map(|index| job.entropy(wfc::ids::NodeId::from_index(index)).unwrap_or(0.0)).collect();
    Consistent { domains, entropy, contradiction: job.activity().contradiction.map(wfc::ids::NodeId::get), unsatisfiable: pulse == wfc::job::SearchPulse::Unsatisfiable }
}

/// 🗃️ [`propagate`] of the last document asked for, so the panes and the inspector of one revision share one pass.
pub fn consistent(document: &Grid2dSnapshot) -> Rc<Consistent> {
    CONSISTENT.with(|slot| {
        if let Some((_, result)) = slot.borrow().as_ref().filter(|(cached, _)| cached == document) {
            return Rc::clone(result);
        }
        let result = Rc::new(propagate(document));
        *slot.borrow_mut() = Some((document.clone(), Rc::clone(&result)));
        result
    })
}

/// 🧭️ The tiles that may sit on the `direction` side of the tile at `tile`, under the authored rules and their symmetric variants.
pub fn allowed_neighbours(document: &Grid2dSnapshot, tile: usize) -> Option<[Vec<u32>; 4]> {
    let (model, relations, _) = problem::model(document)?;
    Some(WfcDirection2d::ALL.map(|direction| {
        model.allowed(relations[crate::schema::inferences::relation_slot(direction)], wfc::ids::PatternId::from_index(tile)).iter_ones().map(wfc::ids::PatternId::get).collect()
    }))
}
//#endregion 🔖️Consistency

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
