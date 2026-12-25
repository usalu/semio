//! 🎬️ The display scene of a DWG drawing: stable-handle items of one space with incremental update.
//! [Open Design DWG specification](https://www.opendesign.com/files/guestdownloads/OpenDesign_Specification_for_.dwg_files.pdf)

use std::collections::{HashMap, HashSet};
use std::task::Poll;

use semio_s_artifact_stdio_dwg_snapshot_document::standards::v_ac1024::subsets::any::schema::snapshot::document::header::DwgHeaderVariables;
use semio_s_artifact_stdio_dwg_snapshot_drawing::standards::v_ac1024::subsets::any::schema::snapshot::drawing::DwgLogicalDrawing;
use semio_s_artifact_stdio_dwg_snapshot_objects::{DwgLogicalObject, DwgLogicalObjectBody, DwgPlotPaperUnit, DwgPlotRotation};
use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityMode;
use semio_s_artifact_stdio_dwg_snapshot_objects_tables::{DwgTableControlBody, DwgTableRecordBody};

#[path = "🧮️math/🦀️.rs"]
mod math;
#[path = "〰️curves/🦀️.rs"]
mod curves;
#[path = "🎨️style/🦀️.rs"]
mod style;
#[path = "🔤️text/🦀️.rs"]
mod text;
#[path = "🌲️index/🦀️.rs"]
mod index;
#[path = "🏗️project/🦀️.rs"]
mod project;
#[path = "📐️dimension/🦀️.rs"]
mod dimension;
#[path = "🧱️hatch/🦀️.rs"]
mod hatch;
#[path = "✂️clip/🦀️.rs"]
mod clip;
#[path = "🎯️query/🦀️.rs"]
mod query;
#[path = "🖼️svg/🦀️.rs"]
mod svg;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

pub use style::aci;
pub use svg::{DwgSvgOptions, DWG_PREVIEW_CANVAS};
pub use text::{mtext_lines, text_runs, DwgTextRun};

use curves::Curve;
use math::Rect;
use project::{body, segments_of, subordinate, Lookup, Output, Projector, Settings};

/// 🗺️ Which space a scene shows; a layout is named by its LAYOUT or block record handle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DwgSpace {
    #[default]
    Model,
    Layout(u64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DwgSegment {
    Move([f64; 2]),
    Line([f64; 2]),
    Cubic([f64; 2], [f64; 2], [f64; 2]),
    Close,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DwgTextAlign {
    #[default]
    Left,
    Center,
    Right,
}

/// 🔤️ One placed line of text; `anchor` lies on the baseline, `corners` estimate its box.
#[derive(Clone, Debug, PartialEq)]
pub struct DwgSceneText {
    pub anchor: [f64; 2],
    pub align: DwgTextAlign,
    pub height: f64,
    pub rotation: f64,
    pub width_factor: f64,
    pub oblique: f64,
    pub mirrored: bool,
    pub fit_width: Option<f64>,
    pub runs: Vec<DwgTextRun>,
    pub corners: [[f64; 2]; 4],
}

/// 🪣️ The paint of an item's interior (even-odd).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DwgFill {
    pub color: [f64; 4],
    pub foreground: bool,
}

/// 🧱️ One uniformly styled piece of an entity.
#[derive(Clone, Debug, PartialEq)]
pub struct DwgSceneItem {
    pub handle: u64,
    pub source: u64,
    pub layer_handle: u64,
    pub color: [f64; 4],
    pub foreground: bool,
    pub width: f64,
    pub dashes: Vec<f64>,
    pub segments: Vec<DwgSegment>,
    pub stroke: bool,
    pub fill: Option<DwgFill>,
    pub texts: Vec<DwgSceneText>,
    pub bounds: [f64; 4],
    pub clip: Option<[f64; 4]>,
    pub locked: bool,
    pub plottable: bool,
    curves: Vec<Curve>,
    loops: Vec<Vec<[f64; 2]>>,
    marks: Vec<(DwgSnapKind, [f64; 2])>,
    unbounded: bool,
}

impl DwgSceneItem {
    /// 🎨️ The stroke colour on a light or dark background.
    pub fn resolved_color(&self, dark: bool) -> [f64; 4] {
        self.resolved(self.color, self.foreground, dark)
    }

    /// 🔍️ Whether the item is worth drawing when one pixel spans `pixel_size`; `0` keeps everything.
    pub fn drawable(&self, pixel_size: f64) -> bool {
        pixel_size <= 0.0 || (self.bounds[2] - self.bounds[0]).max(self.bounds[3] - self.bounds[1]) >= pixel_size || self.marks.iter().any(|mark| mark.0 == DwgSnapKind::Node)
    }

    fn resolved(&self, color: [f64; 4], foreground: bool, dark: bool) -> [f64; 4] {
        if foreground && dark { [1.0, 1.0, 1.0, color[3]] } else { color }
    }
}

/// 🧲️ The enabled object snaps; `grid` is the spacing of grid snapping.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DwgSnapKinds {
    pub endpoint: bool,
    pub midpoint: bool,
    pub center: bool,
    pub quadrant: bool,
    pub intersection: bool,
    pub perpendicular: bool,
    pub tangent: bool,
    pub nearest: bool,
    pub node: bool,
    pub insertion: bool,
    pub grid: Option<f64>,
}

impl DwgSnapKinds {
    pub fn all() -> Self {
        Self { endpoint: true, midpoint: true, center: true, quadrant: true, intersection: true, perpendicular: true, tangent: true, nearest: true, node: true, insertion: true, grid: None }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DwgSnapKind {
    Endpoint,
    Midpoint,
    Center,
    Quadrant,
    Intersection,
    Perpendicular,
    Tangent,
    Nearest,
    Node,
    Insertion,
    Grid,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DwgSnap {
    pub point: [f64; 2],
    pub kind: DwgSnapKind,
    pub handle: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DwgGripKind {
    Vertex(usize),
    Midpoint(usize),
    Center,
    Quadrant(usize),
    Insertion,
    Control(usize),
    Node,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DwgGrip {
    pub handle: u64,
    pub kind: DwgGripKind,
    pub point: [f64; 2],
}

#[derive(Clone, Debug, Default)]
struct Entry {
    handle: u64,
    start: usize,
    count: usize,
    grips: Vec<DwgGrip>,
    closed: bool,
    area: Option<f64>,
    dependencies: Vec<u64>,
}

/// ⚓️ The drift from the origin an edit may always cause without moving it.
const ORIGIN_DRIFT: f64 = 4096.0;

/// 🎬️ Display items of one space, indexed for picking and updated per changed handle.
#[derive(Clone, Debug, Default)]
pub struct DwgScene {
    space: DwgSpace,
    settings: Option<Settings>,
    block: u64,
    origin: [f64; 2],
    anchors: u32,
    items: Vec<DwgSceneItem>,
    entries: Vec<Entry>,
    free: Vec<u32>,
    order: Vec<u32>,
    slots: HashMap<u64, u32>,
    dependents: HashMap<u64, HashSet<u32>>,
    index: index::Grid,
    lookup: Lookup,
}

fn record<'a>(lookup: &Lookup, objects: &'a [DwgLogicalObject], handle: u64) -> Option<&'a DwgTableRecordBody> {
    match lookup.get(objects, handle)?.body.as_ref()? {
        DwgLogicalObjectBody::TableRecord(record) => Some(record),
        _ => None,
    }
}

/// 🗂️ The model (`paper == false`) or active paper space block record.
fn space_block(objects: &[DwgLogicalObject], lookup: &Lookup, paper: bool) -> Option<u64> {
    let control = objects.iter().find_map(|object| match object.body.as_ref()? {
        DwgLogicalObjectBody::TableControl(DwgTableControlBody::Block(control)) => {
            if paper { control.paper_space_handle } else { control.model_space_handle }
        }
        _ => None,
    });
    let name = if paper { "*Paper_Space" } else { "*Model_Space" };
    control.filter(|handle| record(lookup, objects, *handle).is_some()).or_else(|| {
        objects.iter().find(|object| matches!(&object.body, Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(block))) if block.common.name.eq_ignore_ascii_case(name))).map(|object| object.handle)
    })
}

fn model_block(objects: &[DwgLogicalObject], lookup: &Lookup) -> Option<u64> {
    space_block(objects, lookup, false)
}

/// 🗂️ The block record that owns a top-level entity.
fn owner_block(object: &DwgLogicalObject, model: u64, paper: u64) -> u64 {
    match body(object).map(|body| body.common().mode) {
        Some(DwgEntityMode::ModelSpace) => model,
        Some(DwgEntityMode::PaperSpace) => paper,
        _ => object.owner_handle.unwrap_or_default(),
    }
}

/// 📚️ The drawable entities of a space block in draw order (block order, overridden by SORTENTSTABLE).
fn space_members(objects: &[DwgLogicalObject], lookup: &Lookup, block: u64) -> Vec<u64> {
    let (model, paper) = (model_block(objects, lookup).unwrap_or_default(), space_block(objects, lookup, true).unwrap_or(u64::MAX));
    let drawable = |handle: u64| lookup.get(objects, handle).and_then(body).is_some_and(|body| !subordinate(body));
    let owned = match record(lookup, objects, block) {
        Some(DwgTableRecordBody::BlockHeader(header)) => header.owned_entity_handles.as_slice(),
        _ => &[],
    };
    let mut seen: HashSet<u64> = HashSet::with_capacity(objects.len());
    let mut members: Vec<u64> = owned.iter().copied().filter(|handle| drawable(*handle) && seen.insert(*handle)).collect();
    members.extend(objects.iter().filter(|object| body(object).is_some_and(|body| !subordinate(body)) && owner_block(object, model, paper) == block && !seen.contains(&object.handle)).map(|object| object.handle));
    let order: HashMap<u64, u64> = objects
        .iter()
        .filter_map(|object| match object.body.as_ref()? {
            DwgLogicalObjectBody::SortEntitiesTable(table) if table.block_header_handle == block => Some(table),
            _ => None,
        })
        .flat_map(|table| table.entries.iter().map(|entry| (entry.entity_handle, entry.sort_handle)))
        .collect();
    if !order.is_empty() {
        members.sort_by_key(|handle| order.get(handle).copied().unwrap_or(*handle));
    }
    members
}

/// 📄️ The paper rectangle of a layout in paper units, its origin at the printable lower-left corner.
fn paper_outline(layout: &semio_s_artifact_stdio_dwg_snapshot_objects::DwgLayout) -> Option<Rect> {
    let unit = if matches!(layout.paper_unit, DwgPlotPaperUnit::Inches) { 25.4 } else { 1.0 };
    let value = |values: &[f64], i: usize| values.get(i).copied().filter(|value| value.is_finite()).unwrap_or_default() / unit;
    let (mut width, mut height) = (value(&layout.paper_size, 0), value(&layout.paper_size, 1));
    let mut left = value(&layout.margins, 0);
    let mut bottom = value(&layout.margins, 1);
    if matches!(layout.rotation, DwgPlotRotation::QuarterTurn) {
        std::mem::swap(&mut width, &mut height);
        std::mem::swap(&mut left, &mut bottom);
    }
    let min = [-left - value(&layout.plot_origin, 0), -bottom - value(&layout.plot_origin, 1)];
    (width > 0.0 && height > 0.0).then(|| [min[0], min[1], min[0] + width, min[1] + height])
}

/// ⏳️ A cooperative scene build: step it in slices, show progress, drop it to cancel.
pub struct DwgSceneBuild {
    scene: DwgScene,
    members: Vec<u64>,
    next: usize,
}

impl DwgSceneBuild {
    pub fn new(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgSpace) -> Self {
        Self::with(drawing, Settings::new(header), space)
    }

    fn with(drawing: &DwgLogicalDrawing, settings: Settings, space: DwgSpace) -> Self {
        let objects = drawing.objects.as_slice();
        let lookup = Lookup::new(objects);
        let mut scene = DwgScene { space, settings: Some(settings), lookup, ..DwgScene::default() };
        let layout = match space {
            DwgSpace::Model => None,
            DwgSpace::Layout(handle) => match scene.lookup.get(objects, handle).and_then(|object| object.body.as_ref()) {
                Some(DwgLogicalObjectBody::Layout(layout)) => Some((handle, layout)),
                _ => objects.iter().find_map(|object| match object.body.as_ref()? {
                    DwgLogicalObjectBody::Layout(layout) if layout.block_header_handle == handle => Some((object.handle, layout)),
                    _ => None,
                }),
            },
        };
        scene.block = match space {
            DwgSpace::Model => model_block(objects, &scene.lookup).unwrap_or_default(),
            DwgSpace::Layout(handle) => layout.map_or(handle, |(_, layout)| layout.block_header_handle),
        };
        if let Some((handle, rect)) = layout.and_then(|(handle, layout)| Some((handle, paper_outline(layout)?))) {
            let corners = [[rect[0], rect[1]], [rect[2], rect[1]], [rect[2], rect[3]], [rect[0], rect[3]]];
            let mut item = DwgSceneItem::blank(0, handle);
            item.color = [0.5, 0.5, 0.5, 1.0];
            item.foreground = false;
            item.curves = (0..4).map(|i| Curve::Segment(corners[i], corners[(i + 1) % 4])).collect();
            item.segments = segments_of(&item.curves, true);
            item.measure();
            scene.append(Output { items: vec![item], dependencies: vec![handle], ..Output::default() }, 0);
        }
        let mut members = space_members(objects, &scene.lookup, scene.block);
        if matches!(space, DwgSpace::Layout(_)) {
            if let Some(first) = members.iter().position(|handle| matches!(scene.lookup.get(objects, *handle).and_then(body), Some(semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody::Viewport(_)))) {
                members.remove(first);
            }
        }
        Self { scene, members, next: 0 }
    }

    pub fn progress(&self) -> (usize, usize) {
        (self.next, self.members.len())
    }

    /// 👣️ Projects up to `entities` more entities; `Ready` hands over the finished scene.
    pub fn step(&mut self, drawing: &DwgLogicalDrawing, entities: usize) -> Poll<DwgScene> {
        let end = self.members.len().min(self.next.saturating_add(entities.max(1)));
        for i in self.next..end {
            let handle = self.members[i];
            let output = self.scene.project(&drawing.objects, handle);
            self.scene.append(output, handle);
        }
        self.next = end;
        if end < self.members.len() {
            return Poll::Pending;
        }
        let mut scene = std::mem::take(&mut self.scene);
        if let Some(bounds) = scene.bounds() {
            scene.origin = [bounds[0].floor(), bounds[1].floor()];
        }
        Poll::Ready(scene)
    }
}

fn key(slot: u32, sub: usize) -> u64 {
    u64::from(slot) << 32 | sub as u64
}

impl DwgScene {
    pub fn build(drawing: &DwgLogicalDrawing, header: &DwgHeaderVariables, space: DwgSpace) -> Self {
        let mut build = DwgSceneBuild::new(drawing, header, space);
        loop {
            if let Poll::Ready(scene) = build.step(drawing, usize::MAX) {
                return scene;
            }
        }
    }

    /// 🎚️ Whether a scene built earlier still draws under `header`, so [`DwgScene::update`] suffices.
    pub fn accepts(&self, header: &DwgHeaderVariables) -> bool {
        self.settings.as_ref() == Some(&Settings::new(header))
    }

    /// 🧱️ Every item in draw order.
    pub fn items(&self) -> &[DwgSceneItem] {
        &self.items
    }

    /// 📍️ A point near the drawing to subtract before narrowing coordinates to single precision.
    pub fn origin(&self) -> [f64; 2] {
        self.origin
    }

    /// 🔁️ How often an update moved the origin.
    pub fn anchors(&self) -> u32 {
        self.anchors
    }

    /// ⚓️ Moves the origin when the drawing drifted so far from it that narrowed coordinates would lose precision. Small edits
    /// keep it, so the published canvas coordinates of everything else stay as they are.
    fn reanchor(&mut self) -> bool {
        let Some(bounds) = self.bounds() else { return false };
        let reach = (bounds[2] - bounds[0]).max(bounds[3] - bounds[1]).max(ORIGIN_DRIFT);
        if (bounds[0] - self.origin[0]).abs().max((bounds[1] - self.origin[1]).abs()) <= reach {
            return false;
        }
        self.origin = [bounds[0].floor(), bounds[1].floor()];
        self.anchors += 1;
        true
    }

    fn position(&self, key: u64) -> usize {
        self.entries[(key >> 32) as usize].start + (key & 0xffff_ffff) as usize
    }

    /// 🧩️ The items of one top-level entity, without searching the others.
    pub fn items_of(&self, handle: u64) -> &[DwgSceneItem] {
        self.slots.get(&handle).map_or(&[], |&slot| {
            let entry = &self.entries[slot as usize];
            &self.items[entry.start..entry.start + entry.count]
        })
    }

    fn project(&self, objects: &[DwgLogicalObject], handle: u64) -> Output {
        let settings = self.settings.as_ref().expect("a built scene has settings");
        let mut projector = Projector { objects, lookup: &self.lookup, settings, top: handle, out: Output::default() };
        projector.entity(handle, &project::Context::default());
        let mut output = projector.out;
        output.dependencies.sort_unstable();
        output.dependencies.dedup();
        output
    }

    /// 🎫️ Records an entry for `handle` and links its dependencies; returns its slot.
    fn enter(&mut self, handle: u64, output: &mut Output) -> u32 {
        let slot = self.slots.get(&handle).copied().unwrap_or_else(|| {
            let slot = self.free.pop().unwrap_or_else(|| {
                self.entries.push(Entry::default());
                (self.entries.len() - 1) as u32
            });
            self.slots.insert(handle, slot);
            slot
        });
        self.unlink(slot);
        for dependency in &output.dependencies {
            self.dependents.entry(*dependency).or_default().insert(slot);
        }
        let entry = &mut self.entries[slot as usize];
        entry.handle = handle;
        entry.grips = std::mem::take(&mut output.grips);
        entry.closed = output.closed;
        entry.area = output.area;
        entry.dependencies = std::mem::take(&mut output.dependencies);
        slot
    }

    fn unlink(&mut self, slot: u32) {
        for dependency in std::mem::take(&mut self.entries[slot as usize].dependencies) {
            if let Some(slots) = self.dependents.get_mut(&dependency) {
                slots.remove(&slot);
                if slots.is_empty() {
                    self.dependents.remove(&dependency);
                }
            }
        }
    }

    fn file(&mut self, slot: u32, start: usize, count: usize) {
        for sub in 0..count {
            self.index.insert(key(slot, sub), self.items[start + sub].reach());
        }
    }

    fn unfile(&mut self, slot: u32) {
        let Entry { start, count, .. } = self.entries[slot as usize];
        for sub in 0..count {
            self.index.remove(key(slot, sub), self.items[start + sub].reach());
        }
    }

    fn append(&mut self, mut output: Output, handle: u64) {
        let slot = self.enter(handle, &mut output);
        let (start, count) = (self.items.len(), output.items.len());
        self.entries[slot as usize].start = start;
        self.entries[slot as usize].count = count;
        self.items.append(&mut output.items);
        self.order.push(slot);
        self.file(slot, start, count);
    }

    /// 🔁️ Applies put and removed object handles; only they and their dependents are projected again.
    /// A scene that was never built (`default`) stays empty. Returns the top-level handles whose items may differ, or `None`
    /// when everything was projected again.
    pub fn update(&mut self, drawing: &DwgLogicalDrawing, changed: &[u64]) -> Option<Vec<u64>> {
        if self.settings.is_none() {
            return Some(Vec::new());
        }
        let objects = drawing.objects.as_slice();
        let outline = self.slots.get(&0).map(|&slot| &self.entries[slot as usize].dependencies);
        if outline.is_some_and(|dependencies| changed.iter().any(|handle| dependencies.contains(handle))) {
            let mut build = DwgSceneBuild::with(drawing, self.settings.take().expect("a built scene has settings"), self.space);
            loop {
                if let Poll::Ready(scene) = build.step(drawing, usize::MAX) {
                    *self = scene;
                    return None;
                }
            }
        }
        if !self.lookup.current(objects, changed) {
            self.lookup = Lookup::new(objects);
        }
        let mut blocks = None;
        let mut dirty: HashSet<u32> = HashSet::new();
        let mut removed: HashSet<u32> = HashSet::new();
        let mut added: Vec<u64> = Vec::new();
        let mut reorder = false;
        for &handle in changed {
            if let Some(slots) = self.dependents.get(&handle) {
                dirty.extend(slots);
            }
            let slot = self.slots.get(&handle).copied();
            let Some(object) = self.lookup.get(objects, handle) else {
                removed.extend(slot);
                continue;
            };
            match object.body.as_ref() {
                Some(DwgLogicalObjectBody::Entity(entity)) => {
                    let (model, paper) = *blocks.get_or_insert_with(|| (model_block(objects, &self.lookup).unwrap_or_default(), space_block(objects, &self.lookup, true).unwrap_or(u64::MAX)));
                    let owner = owner_block(object, model, paper);
                    if owner == self.block && !subordinate(entity) {
                        match slot {
                            Some(slot) => {
                                dirty.insert(slot);
                            }
                            None => added.push(handle),
                        }
                    } else {
                        removed.extend(slot);
                        dirty.extend(self.slots.get(&owner));
                        dirty.extend(self.dependents.get(&owner).into_iter().flatten());
                    }
                }
                Some(DwgLogicalObjectBody::SortEntitiesTable(table)) => reorder |= table.block_header_handle == self.block,
                Some(DwgLogicalObjectBody::TableRecord(DwgTableRecordBody::BlockHeader(_))) => reorder |= handle == self.block,
                _ => {}
            }
        }
        dirty.retain(|slot| !removed.contains(slot));
        added.sort_unstable();
        added.dedup();
        let mut members = None;
        if reorder {
            let listed = space_members(objects, &self.lookup, self.block);
            let kept: HashSet<u64> = listed.iter().copied().collect();
            removed.extend(self.slots.iter().filter(|(handle, _)| **handle != 0 && !kept.contains(*handle)).map(|(_, slot)| *slot));
            added = listed.iter().copied().filter(|handle| !self.slots.contains_key(handle)).collect();
            dirty.retain(|slot| !removed.contains(slot));
            members = Some(listed);
        }
        let mut rebuilt: HashMap<u32, Output> = dirty.into_iter().filter(|&slot| self.entries[slot as usize].handle != 0).map(|slot| (slot, self.project(objects, self.entries[slot as usize].handle))).collect();
        let mut touched: Vec<u64> = removed.iter().chain(rebuilt.keys()).map(|&slot| self.entries[slot as usize].handle).chain(added.iter().copied()).collect();
        touched.sort_unstable();
        touched.dedup();
        let shifts = !removed.is_empty() || rebuilt.iter().any(|(slot, output)| output.items.len() != self.entries[*slot as usize].count);
        if members.is_none() && !shifts {
            for (slot, mut output) in rebuilt {
                self.unfile(slot);
                let Entry { handle, start, count, .. } = self.entries[slot as usize];
                self.enter(handle, &mut output);
                self.items[start..start + count].iter_mut().zip(output.items).for_each(|(old, new)| *old = new);
                self.file(slot, start, count);
            }
        } else {
            let previous = std::mem::take(&mut self.order);
            for &slot in rebuilt.keys().chain(&removed) {
                self.unfile(slot);
            }
            let mut old = std::mem::take(&mut self.items).into_iter();
            let mut kept: HashMap<u32, Vec<DwgSceneItem>> = HashMap::with_capacity(previous.len());
            for &slot in &previous {
                kept.insert(slot, old.by_ref().take(self.entries[slot as usize].count).collect());
            }
            for &slot in &removed {
                self.unlink(slot);
                self.slots.remove(&self.entries[slot as usize].handle);
                self.entries[slot as usize] = Entry::default();
                self.free.push(slot);
            }
            let order: Vec<u32> = match &members {
                Some(listed) => previous.iter().copied().filter(|&slot| self.entries[slot as usize].handle == 0 && !removed.contains(&slot)).chain(listed.iter().filter_map(|handle| self.slots.get(handle).copied())).collect(),
                None => previous.iter().copied().filter(|slot| !removed.contains(slot)).collect(),
            };
            let mut fresh: Vec<(u32, usize)> = Vec::new();
            for slot in order {
                let start = self.items.len();
                match rebuilt.remove(&slot) {
                    Some(mut output) => {
                        let handle = self.entries[slot as usize].handle;
                        self.enter(handle, &mut output);
                        self.items.append(&mut output.items);
                        fresh.push((slot, self.items.len() - start));
                    }
                    None => self.items.extend(kept.remove(&slot).into_iter().flatten()),
                }
                self.entries[slot as usize].start = start;
                self.entries[slot as usize].count = self.items.len() - start;
                self.order.push(slot);
            }
            for (slot, count) in fresh {
                self.file(slot, self.entries[slot as usize].start, count);
            }
        }
        let added_outputs: Vec<(u64, Output)> = added.into_iter().map(|handle| (handle, self.project(objects, handle))).collect();
        for (handle, output) in added_outputs {
            self.append(output, handle);
        }
        if let Some(listed) = members {
            self.arrange(&listed);
        }
        if self.reanchor() {
            return None;
        }
        Some(touched)
    }

    /// 🔀️ Moves appended entries to their place in the listed draw order.
    fn arrange(&mut self, listed: &[u64]) {
        let target: Vec<u32> = self.order.iter().copied().filter(|&slot| self.entries[slot as usize].handle == 0).chain(listed.iter().filter_map(|handle| self.slots.get(handle).copied())).collect();
        if target == self.order {
            return;
        }
        let mut old = std::mem::take(&mut self.items).into_iter();
        let mut kept: HashMap<u32, Vec<DwgSceneItem>> = HashMap::with_capacity(self.order.len());
        for &slot in &self.order {
            kept.insert(slot, old.by_ref().take(self.entries[slot as usize].count).collect());
        }
        for &slot in &target {
            self.entries[slot as usize].start = self.items.len();
            self.items.extend(kept.remove(&slot).into_iter().flatten());
        }
        self.order = target;
    }
}

/// 🖼️ A light 800×600 SVG of the drawing's model space.
pub fn preview_svg(drawing: &DwgLogicalDrawing) -> String {
    DwgScene::build(drawing, &DwgHeaderVariables::default(), DwgSpace::Model).svg(DwgSvgOptions::default())
}
