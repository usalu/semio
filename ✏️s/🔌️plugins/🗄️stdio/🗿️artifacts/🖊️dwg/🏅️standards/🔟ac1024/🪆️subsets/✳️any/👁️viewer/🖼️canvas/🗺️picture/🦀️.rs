//! 🗺️ One window's cached picture of one space: head, selection and background records followed by content-defined groups of
//! entity records, so a repaint sends only the groups that changed.
//! [Content-defined chunking](https://www.usenix.org/system/files/conference/atc16/atc16-paper-xia.pdf)

use super::{changes, item_nodes, quoted, DwgCanvasStyle};
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::{BuiltNode, CanvasManifest, CanvasRecordGroup, Canvas2dScene, UiAssemblyResult, UiText};
use semio_s_artifact_stdio_dwg_scene::{DwgScene, DwgSceneItem};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

const PICTURES_KEPT: usize = 4;
/// ✂️ A group ends before a handle whose hash has this many leading zero bits: 64 entities on average.
const GROUP_BITS: u32 = 6;
const HEAD_GROUPS: usize = 3;
/// 📏️ Pictures up to this size travel inline, where the host can still read the entry line of the head record.
pub const INLINE_PICTURE_BYTES: usize = 256 * 1024;

struct Group {
    first: u64,
    members: Vec<u64>,
    records: String,
    count: usize,
}

/// 🧠️ What one window shows of one space and the records it was built from.
#[derive(Default)]
pub struct DwgPicture {
    manifest: CanvasManifest,
    build: Option<u64>,
    style: Option<(DwgCanvasStyle, Vec<u64>)>,
    head: String,
    selected: Vec<u64>,
    background: String,
    groups: Vec<Group>,
    painted: u64,
}

thread_local! {
    static PICTURES: RefCell<Vec<((String, u64), DwgPicture)>> = const { RefCell::new(Vec::new()) };
}

/// 🗃️ Runs `run` on the picture `window` keeps of `space`.
pub fn with_picture<T>(window: &str, space: u64, run: impl FnOnce(&mut DwgPicture) -> T) -> T {
    PICTURES.with(|cell| {
        let mut kept = cell.borrow_mut();
        let entry = match kept.iter().position(|(key, _)| key.0 == window && key.1 == space) {
            Some(at) => kept.remove(at),
            None => ((window.to_owned(), space), DwgPicture::default()),
        };
        kept.insert(0, entry);
        kept.truncate(PICTURES_KEPT);
        run(&mut kept[0].1)
    })
}

fn starts_group(handle: u64) -> bool {
    handle.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> (64 - GROUP_BITS) == 0
}

/// ✂️ The runs of `items` that are published together; a boundary depends on the handle alone.
fn runs(items: &[DwgSceneItem]) -> impl Iterator<Item = &[DwgSceneItem]> {
    let mut rest = items;
    std::iter::from_fn(move || {
        if rest.is_empty() { return None; }
        let end = (1..rest.len()).find(|&at| rest[at].handle != rest[at - 1].handle && starts_group(rest[at].handle)).unwrap_or(rest.len());
        let (run, tail) = rest.split_at(end);
        rest = tail;
        Some(run)
    })
}

fn paint(items: &[DwgSceneItem], origin: [f64; 2], style: DwgCanvasStyle, hidden: &[u64]) -> (String, usize) {
    let pixel = if style.detail { 0.0 } else { 1.0 / style.zoom };
    let (mut records, mut count) = (String::new(), 0);
    for item in items.iter().filter(|item| !hidden.contains(&item.layer_handle) && item.drawable(pixel)) {
        count += item_nodes(&mut records, origin, item, style);
    }
    if !records.is_empty() { records.remove(0); }
    (records, count)
}

fn record_group(name: &str, records: &str, count: usize) -> CanvasRecordGroup {
    CanvasRecordGroup { name: name.to_owned(), records: records.to_owned(), count: if records.is_empty() { 0 } else { count } }
}

fn selection_record(selection: &[u64]) -> String {
    if selection.is_empty() { return String::new(); }
    let ids: Vec<String> = selection.iter().map(|handle| quoted(&handle.to_string())).collect();
    format!("{{\"id\":\"meta:selection\",\"role\":\"meta\",\"selectionIds\":[{}]}}", ids.join(","))
}

fn background_record(dark: Option<bool>) -> String {
    let Some(dark) = dark else { return String::new() };
    let color = if dark { "[0.07,0.09,0.11,1]" } else { "[1,1,1,1]" };
    format!("{{\"id\":\"background\",\"segments\":[{{\"kind\":\"move\",\"to\":[-1e7,-1e7]}},{{\"kind\":\"line\",\"to\":[1e7,-1e7]}},{{\"kind\":\"line\",\"to\":[1e7,1e7]}},{{\"kind\":\"line\",\"to\":[-1e7,1e7]}},{{\"kind\":\"close\"}}],\"fill\":{{\"color\":{color}}}}}")
}

impl DwgPicture {
    /// 📜️ The published manifest.
    pub fn manifest(&self) -> &CanvasManifest {
        &self.manifest
    }

    /// 🧮️ Entity groups painted so far.
    pub fn painted(&self) -> u64 {
        self.painted
    }

    fn bytes(&self) -> usize {
        self.head.len() + self.background.len() + self.groups.iter().map(|group| group.records.len()).sum::<usize>()
    }

    /// 🔁️ Brings the manifest to `scene`, `style`, the `hidden` layers, the `head` record and the selection, painting only the
    /// groups an edit touched.
    pub fn update(&mut self, scene: &Rc<DwgScene>, style: DwgCanvasStyle, hidden: &[u64], head: String, selection: &[u64]) -> UiAssemblyResult<()> {
        let known = changes(scene);
        let build = known.as_ref().map(|known| known.0);
        let styled = self.style.as_ref().is_some_and(|(painted, layers)| *painted == style && layers == hidden);
        let fresh = self.manifest.groups() == 0;
        let before: Vec<u64> = self.groups.iter().map(|group| group.first).collect();
        let mut differing = Vec::new();
        if fresh || !styled || build.is_none() || self.build != build {
            let dirty: Option<HashSet<u64>> = known.filter(|known| styled && known.1.is_some() && self.build == known.1).map(|known| known.2.iter().copied().collect());
            let mut old: HashMap<u64, Group> = std::mem::take(&mut self.groups).into_iter().map(|group| (group.first, group)).collect();
            for (at, run) in runs(scene.items()).enumerate() {
                let mut members: Vec<u64> = run.iter().map(|item| item.handle).collect();
                members.dedup();
                let first = members[0];
                let previous = old.remove(&first);
                let group = match previous {
                    Some(group) if dirty.as_ref().is_some_and(|dirty| group.members == members && !members.iter().any(|handle| dirty.contains(handle))) => group,
                    previous => {
                        let (records, count) = paint(run, scene.origin(), style, hidden);
                        self.painted += 1;
                        if previous.is_none_or(|previous| previous.records != records) { differing.push(at); }
                        Group { first, members, records, count }
                    }
                };
                self.groups.push(group);
            }
            self.build = build;
            self.style = Some((style, hidden.to_vec()));
        }
        let background = background_record(style.dark);
        let mut heads = Vec::new();
        if fresh || head != self.head {
            self.head = head;
            heads.push((0, record_group("meta:head", &self.head, 1)));
        }
        if fresh || selection != self.selected {
            self.selected = selection.to_vec();
            let record = selection_record(selection);
            heads.push((1, record_group("meta:selection", &record, 1)));
        }
        if fresh || background != self.background {
            self.background = background;
            heads.push((2, record_group("meta:background", &self.background, 1)));
        }
        let name = |group: &Group| format!("g{:016x}", group.first);
        if !fresh && self.groups.len() == before.len() && self.groups.iter().zip(&before).all(|(group, first)| group.first == *first) {
            heads.extend(differing.into_iter().map(|at| (HEAD_GROUPS + at, record_group(&name(&self.groups[at]), &self.groups[at].records, self.groups[at].count))));
            return self.manifest.patch(heads);
        }
        let selected = selection_record(&self.selected);
        let mut all = vec![record_group("meta:head", &self.head, 1), record_group("meta:selection", &selected, 1), record_group("meta:background", &self.background, 1)];
        all.extend(self.groups.iter().map(|group| record_group(&name(group), &group.records, group.count)));
        self.manifest.rebuild(all)
    }
}

/// 🎞️ The canvas node of `picture`: large pictures as a manifest whose chunks the host asks for, showing its own progress,
/// small ones inline.
pub fn surface(key: &str, scene: Canvas2dScene, picture: &DwgPicture, view: &semio_plugin::ViewModel, name: &str, description: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let requests = semio_plugin::WindowResourceRequests::scene(view, key).filter(|_| picture.bytes() > INLINE_PICTURE_BYTES);
    let mut node = semio_plugin::canvas_manifest_surface(key, scene, &picture.manifest, name, requests.as_ref())?;
    node.accessibility.description = description.map(|description| ui::Label(UiText::clipped(description)));
    Ok(node)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
