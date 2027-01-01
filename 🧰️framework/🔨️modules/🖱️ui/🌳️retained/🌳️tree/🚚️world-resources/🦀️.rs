//! 🚚️ Borrowed, bounded inspection of scene resource manifests and page text.
use semio_ui_retained_tree_tree::UiDocumentTree;
use ui_contract::{UiNodeId, UiNodeRecord, UI_DOCUMENT_NODES};
use ui_contract::window_resource::{WindowResourcePage, WINDOW_RESOURCE_SCENE_PAGE_SEAL_PREFIX};
#[path = "🧵️manifest/🦀️.rs"]
mod manifest;
pub use manifest::{WorldManifestCursor, WorldManifestStep};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorldResourceScanFault { Identity, Manifest, Marker, Extent, Tree }

pub enum WorldResourceLane<'a> { Inline, Pending, Resource(WorldResourceView<'a>) }

pub struct WorldResourceView<'a> {
    document: &'a UiDocumentTree,
    root: &'a UiNodeRecord,
    pub reference: &'a ui_scene::SceneLaneRef,
    window: &'a str,
    surface: &'a str,
    lane: &'static str,
}

/// 🪪️ Borrows the exact semantic owner key without allocating a String.
pub fn with_world_resource_owner<R>(surface: &str, lane: &str, ordinal: usize, f: impl FnOnce(&str) -> R) -> Option<R> {
    use std::fmt::Write;
    struct Buffer { bytes: [u8; 2 * ui_contract::UI_TEXT_MAX_BYTES + 32], len: usize }
    impl std::fmt::Write for Buffer {
        fn write_str(&mut self, text: &str) -> std::fmt::Result {
            let end = self.len.checked_add(text.len()).ok_or(std::fmt::Error)?;
            if end > self.bytes.len() { return Err(std::fmt::Error); }
            self.bytes[self.len..end].copy_from_slice(text.as_bytes()); self.len = end; Ok(())
        }
    }
    let mut buffer = Buffer { bytes: [0; 2 * ui_contract::UI_TEXT_MAX_BYTES + 32], len: 0 };
    write!(&mut buffer, "{surface}/{lane}/{ordinal}").ok()?;
    Some(f(std::str::from_utf8(&buffer.bytes[..buffer.len]).ok()?))
}

impl<'a> WorldResourceView<'a> {
    /// 📄️ Traverses only the markers validated during inspection, in their semantic order.
    pub fn segments(&self) -> impl Iterator<Item = (WindowResourcePage, UiNodeId, bool)> + '_ {
        self.root.children.iter().map(|id| {
            let record = self.document.record(*id).expect("inspected scene marker");
            (WindowResourcePage::parse(record.key.as_str()).expect("inspected canonical marker"), *id, !record.children.is_empty())
        })
    }
    /// 🪪️ Supplies the same owner path whose resource was checked at inspection.
    pub fn with_owner<R>(&self, ordinal: usize, f: impl FnOnce(&str, &str) -> R) -> Option<R> {
        if ordinal >= self.root.children.len() { return None; }
        with_world_resource_owner(self.surface, self.lane, ordinal, |owner| f(self.window, owner))
    }
}

/// 🔎️ Validates one declared lane and every ordered segment without allocating or reading page data.
pub fn inspect_world3d_lane<'a>(document: &'a UiDocumentTree, surface: &'a UiNodeRecord, scene: &'a ui_scene::World3dScene, window: &'a str, lane: ui_scene::World3dSceneLane) -> Result<WorldResourceLane<'a>, WorldResourceScanFault> {
    if window.is_empty() || document.record(surface.id).is_none_or(|record| !std::ptr::eq(record, surface)) || !matches!(&surface.component, ui_contract::Component::Surface(props) if props.kind == ui_contract::SurfaceKind::World3d) { return Err(WorldResourceScanFault::Identity); }
    let mut references = scene.lanes.iter().filter(|reference| reference.lane == lane.name());
    let reference = references.next().ok_or(WorldResourceScanFault::Manifest)?;
    if references.next().is_some() || reference.hash.len() != 16 || !reference.hash.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) { return Err(WorldResourceScanFault::Manifest); }
    let mut root = None;
    for id in surface.children.iter() {
        let Some(child) = document.record(*id) else { return Ok(WorldResourceLane::Pending) };
        if child.key.as_str() == lane.body_key() {
            if root.replace(child).is_some() { return Err(WorldResourceScanFault::Manifest); }
        }
    }
    let Some(root) = root else { return Ok(WorldResourceLane::Pending) };
    if root.children.is_empty() { return Ok(WorldResourceLane::Pending); }
    let mut bytes = 0usize;
    let mut resource = None;
    let mut active = 0usize;
    for (ordinal, id) in root.children.iter().enumerate() {
        let Some(marker) = document.record(*id) else { return Ok(WorldResourceLane::Pending) };
        let parsed = WindowResourcePage::parse(marker.key.as_str());
        if parsed.is_none() && marker.key.as_str().starts_with("framework.resource.") { return Err(WorldResourceScanFault::Marker); }
        if resource.is_none() { resource = Some(parsed.is_some()); }
        if resource == Some(false) {
            if parsed.is_some() { return Err(WorldResourceScanFault::Marker); }
            continue;
        }
        let page = parsed.ok_or(WorldResourceScanFault::Marker)?;
        if !matches!(&marker.component, ui_contract::Component::Container(_)) { return Err(WorldResourceScanFault::Marker); }
        let owned = with_world_resource_owner(surface.key.as_str(), lane.body_key(), ordinal, |owner| page.resource.matches_owner(window, owner)).ok_or(WorldResourceScanFault::Identity)?;
        if !owned { return Err(WorldResourceScanFault::Identity); }
        bytes = bytes.checked_add(page.resource.bytes as usize).ok_or(WorldResourceScanFault::Extent)?;
        if !marker.children.is_empty() { active += 1; }
    }
    if resource == Some(false) { return Ok(WorldResourceLane::Inline); }
    if bytes != reference.bytes as usize || active > 1 { return Err(WorldResourceScanFault::Extent); }
    Ok(WorldResourceLane::Resource(WorldResourceView { document, root, reference, window, surface: surface.key.as_str(), lane: lane.body_key() }))
}

#[derive(Clone, Copy, Default)]
struct TextFrame { id: UiNodeId, lookup: u8, record_index: Option<u8>, piece: u8, child: u8, entered: bool }

#[derive(Default)]
struct ScenePageSeal {
    leaves: u8,
    declared_leaves: Option<u8>,
}

impl ScenePageSeal {
    fn record_leaf(&mut self, key: &str) -> Result<(), WorldResourceScanFault> {
        if self.declared_leaves.is_some() { return Err(WorldResourceScanFault::Marker); }
        self.leaves += 1;
        if let Some(text) = key.strip_prefix(WINDOW_RESOURCE_SCENE_PAGE_SEAL_PREFIX) {
            if text.len() > 3 || text.starts_with('0') || !text.bytes().all(|byte| byte.is_ascii_digit()) {
                return Err(WorldResourceScanFault::Marker);
            }
            let count = text.parse::<u8>().map_err(|_| WorldResourceScanFault::Marker)?;
            if count < self.leaves || usize::from(count) >= UI_DOCUMENT_NODES {
                return Err(WorldResourceScanFault::Marker);
            }
            self.declared_leaves = Some(count);
        }
        Ok(())
    }

    fn complete(&self) -> bool { self.declared_leaves == Some(self.leaves) }
}

/// 🧵️ A fixed-stack DFS cursor bound to one exact admitted document revision and page marker.
pub struct WorldResourceTextCursor {
    source: usize,
    generation: u64,
    revision: ui_contract::UiRevision,
    marker: UiNodeId,
    page: Option<WindowResourcePage>,
    content_surface: Option<UiNodeId>,
    stack: [TextFrame; UI_DOCUMENT_NODES],
    depth: usize,
    visited: usize,
    awaiting: bool,
    scene_seal: Option<ScenePageSeal>,
    waiting_for_revision: bool,
}

pub enum WorldResourceText<'a> { Advanced(semio_framework_value::retained_clone::RetainedCloneProgress), Chunk(&'a str), Pending, End }

impl WorldResourceTextCursor {
    /// 📏️ The caller reserves this fixed owner before constructing the cursor.
    pub const fn birth_copy_bytes() -> usize { std::mem::size_of::<Self>() }
    /// 📏️ The selected marker's canonical parsing reads at most this many bytes once.
    pub const fn marker_scan_bytes() -> usize { ui_contract::UI_TEXT_MAX_BYTES }
    /// ⛽️ Bounds work of the next transition, including the passes over page and seal keys.
    pub fn next_work(&self) -> u64 {
        let Some(frame) = self.depth.checked_sub(1).map(|index| &self.stack[index]) else { return 1 };
        if frame.record_index.is_none() || frame.entered { return 1; }
        if self.depth == 1 { return 1 + 6 * Self::marker_scan_bytes() as u64; }
        if self.scene_seal.is_some() { return 1 + WINDOW_RESOURCE_SCENE_PAGE_SEAL_PREFIX.len() as u64 + 9; }
        1
    }

    /// 🪪️ Binds traversal to the inspected marker; its canonical page is rechecked on entry.
    pub fn new(document: &UiDocumentTree, marker: UiNodeId, page: WindowResourcePage, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<Option<(Self, semio_framework_value::retained_clone::RetainedCloneProgress)>, WorldResourceScanFault> {
        if grant.maximum_items < 1 || grant.maximum_depth < 1 || grant.maximum_copy_bytes < Self::birth_copy_bytes() { return Ok(None); }
        if UI_DOCUMENT_NODES >= u8::MAX as usize || ui_contract::UI_FIXED_LIST_ITEMS + 1 >= u8::MAX as usize { return Err(WorldResourceScanFault::Extent); }
        let mut stack = [TextFrame::default(); UI_DOCUMENT_NODES];
        stack[0].id = marker;
        let cursor = Self { source: document as *const UiDocumentTree as usize, generation: document.generation(), revision: document.revision(), marker, page: Some(page), content_surface: None, stack, depth: 1, visited: 0, awaiting: false, scene_seal: None, waiting_for_revision: false };
        let progress = semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, copied_bytes: Self::birth_copy_bytes(), ..Default::default() };
        Ok(Some((cursor, progress)))
    }

    /// ✅️ Traverses an authored scene page whose final packed text leaf declares its completeness.
    pub fn new_scene(document: &UiDocumentTree, marker: UiNodeId, page: WindowResourcePage, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<Option<(Self, semio_framework_value::retained_clone::RetainedCloneProgress)>, WorldResourceScanFault> {
        let Some((mut cursor, progress)) = Self::new(document, marker, page, grant)? else { return Ok(None) };
        cursor.scene_seal = Some(ScenePageSeal::default());
        Ok(Some((cursor, progress)))
    }

    /// ⏸️ The current scene revision cannot make further page progress.
    pub fn waits_for_scene_revision(&self) -> bool { self.waiting_for_revision }

    /// ⛽️ Maximum document probes needed to bind a content carrier to its surface.
    pub const fn content_birth_work() -> u64 { (UI_DOCUMENT_NODES as u64) * 2 + ui_contract::UI_FIXED_LIST_ITEMS as u64 + 64 }

    /// 🧊️ Binds packed content-carrier leaves to their exact World3d surface and document.
    pub fn new_content(document: &UiDocumentTree, surface: UiNodeId, marker: UiNodeId, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<Option<(Self, semio_framework_value::retained_clone::RetainedCloneProgress)>, WorldResourceScanFault> {
        if grant.maximum_items < 1 || grant.maximum_depth < 1 || grant.maximum_copy_bytes < Self::birth_copy_bytes() { return Ok(None); }
        if UI_DOCUMENT_NODES >= u8::MAX as usize || ui_contract::UI_FIXED_LIST_ITEMS + 1 >= u8::MAX as usize { return Err(WorldResourceScanFault::Extent); }
        let owner = document.record(surface).ok_or(WorldResourceScanFault::Identity)?;
        let root = document.record(marker).ok_or(WorldResourceScanFault::Identity)?;
        if !matches!(&owner.component, ui_contract::Component::Surface(props) if props.kind == ui_contract::SurfaceKind::World3d) || !owner.children.iter().any(|id| *id == marker) || root.key.as_str() != ui_contract::window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY || !matches!(&root.component, ui_contract::Component::Container(_)) { return Err(WorldResourceScanFault::Identity); }
        let mut stack = [TextFrame::default(); UI_DOCUMENT_NODES];
        stack[0].id = marker;
        let cursor = Self { source: document as *const UiDocumentTree as usize, generation: document.generation(), revision: document.revision(), marker, page: None, content_surface: Some(surface), stack, depth: 1, visited: 0, awaiting: false, scene_seal: None, waiting_for_revision: false };
        let progress = semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, copied_bytes: Self::birth_copy_bytes(), ..Default::default() };
        Ok(Some((cursor, progress)))
    }

    /// 📄️ Identifies the selected page; a content-carrier cursor has no page marker.
    pub fn page(&self) -> Option<WindowResourcePage> { self.page }
    /// 🪪️ Returns the inspected World3d owner of a content carrier.
    pub fn content_surface(&self) -> Option<UiNodeId> { self.content_surface }
    pub fn marker(&self) -> UiNodeId { self.marker }

    /// 🛡️ Checks whether a later turn still borrows the exact originating document.
    pub fn matches_document(&self, document: &UiDocumentTree) -> bool {
        self.source == document as *const UiDocumentTree as usize && self.generation == document.generation() && self.revision == document.revision()
    }
    /// 📏️ One cursor transition's fixed metadata copy allowance.
    pub const fn step_copy_bytes() -> usize { std::mem::size_of::<TextFrame>() + 2 * std::mem::size_of::<usize>() }
    fn credit(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Option<semio_framework_value::retained_clone::RetainedCloneProgress> {
        (grant.maximum_items >= 1 && grant.maximum_depth >= 1 && grant.maximum_copy_bytes >= Self::step_copy_bytes()).then_some(semio_framework_value::retained_clone::RetainedCloneProgress { copied_items: 1, copied_bytes: Self::step_copy_bytes(), ..Default::default() })
    }

    fn wait_for_scene_records(&mut self, progress: semio_framework_value::retained_clone::RetainedCloneProgress) -> WorldResourceText<'static> {
        if self.scene_seal.is_none() { return WorldResourceText::Pending; }
        self.waiting_for_revision = true;
        WorldResourceText::Advanced(progress)
    }

    /// 📜️ Advances at most one node, link, or field; a yielded fragment stays current until committed.
    pub fn step<'a>(&mut self, document: &'a UiDocumentTree, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<WorldResourceText<'a>, WorldResourceScanFault> {
        if !self.matches_document(document) { return Err(WorldResourceScanFault::Identity); }
        let Some(progress) = Self::credit(grant) else { return Ok(WorldResourceText::Pending) };
        if self.waiting_for_revision { return Ok(WorldResourceText::Pending); }
        if self.depth == 0 {
            if self.scene_seal.as_ref().is_some_and(|seal| !seal.complete()) { return Ok(self.wait_for_scene_records(progress)); }
            return Ok(WorldResourceText::End);
        }
        let frame = &mut self.stack[self.depth - 1];
        if frame.record_index.is_none() {
            let Some(candidate) = document.nodes.get_index(usize::from(frame.lookup)) else {
                return Ok(self.wait_for_scene_records(progress));
            };
            if candidate.id == frame.id { frame.record_index = Some(frame.lookup); } else { frame.lookup += 1; }
            return Ok(WorldResourceText::Advanced(progress));
        }
        let record = document.nodes.get_index(usize::from(frame.record_index.unwrap())).ok_or(WorldResourceScanFault::Identity)?;
        if record.id != frame.id { return Err(WorldResourceScanFault::Identity); }
        if !frame.entered {
            if self.visited >= UI_DOCUMENT_NODES { return Err(WorldResourceScanFault::Tree); }
            if self.depth == 1 {
                let matches = match self.page { Some(page) => WindowResourcePage::parse(record.key.as_str()) == Some(page), None => record.key.as_str() == ui_contract::window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY };
                if !matches || !matches!(&record.component, ui_contract::Component::Container(_)) { return Err(WorldResourceScanFault::Marker); }
                if record.children.is_empty() {
                    return Ok(self.wait_for_scene_records(progress));
                }
            }
            if let Some(seal) = self.scene_seal.as_mut() {
                if matches!(&record.component, ui_contract::Component::Text(_)) { seal.record_leaf(record.key.as_str())?; }
            }
            self.visited += 1; frame.entered = true;
            return Ok(WorldResourceText::Advanced(progress));
        }
        if let ui_contract::Component::Text(text) = &record.component {
            let piece = if frame.piece == 0 { Some(text.value.0.as_str()) } else { text.data_attributes.as_ref().and_then(|attributes| attributes.get(usize::from(frame.piece - 1)).map(|(_, value)| value.as_str())) };
            if let Some(piece) = piece {
                if piece.is_empty() { frame.piece += 1; return Ok(WorldResourceText::Advanced(progress)); }
                if !self.awaiting {
                    self.awaiting = true;
                    return Ok(WorldResourceText::Advanced(progress));
                }
                return Ok(WorldResourceText::Chunk(piece));
            }
        }
        if self.awaiting { return Err(WorldResourceScanFault::Tree); }
        if let Some(child) = record.children.get(usize::from(frame.child)).copied() {
            if self.depth >= UI_DOCUMENT_NODES { return Err(WorldResourceScanFault::Tree); }
            frame.child += 1;
            self.stack[self.depth] = TextFrame { id: child, ..Default::default() };
            self.depth += 1;
        } else { self.depth -= 1; }
        Ok(WorldResourceText::Advanced(progress))
    }

    /// ✅️ Advances the current text field only after its borrowed bytes were accepted by the reader.
    pub fn commit_chunk(&mut self, document: &UiDocumentTree, grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<Option<semio_framework_value::retained_clone::RetainedCloneProgress>, WorldResourceScanFault> {
        if !self.matches_document(document) { return Err(WorldResourceScanFault::Identity); }
        let Some(progress) = Self::credit(grant) else { return Ok(None) };
        if !self.awaiting || self.depth == 0 { return Err(WorldResourceScanFault::Tree); }
        self.stack[self.depth - 1].piece += 1;
        self.awaiting = false;
        Ok(Some(progress))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ui_scene::SceneDoc;

    fn record(id: u64, key: &str, component: ui_contract::Component, children: &[u64]) -> UiNodeRecord {
        let mut value = serde_json::json!({"id":id,"key":key,"children":children,"layout":{"kind":"leaf","width":"hug","height":"hug"},"style":{},"activity":"idle","accessibility":{}});
        value["component"] = serde_json::to_value(component).unwrap();
        serde_json::from_value(value).unwrap()
    }
    fn container() -> ui_contract::Component { serde_json::from_value(serde_json::json!({"type":"container","role":"plain"})).unwrap() }
    fn make_document(rows: Vec<UiNodeRecord>) -> UiDocumentTree {
        let header = ui_contract::UiDocumentLeaseHeader { generation: 1, surface: ui_contract::SurfaceId::try_from("window").unwrap(), revision: ui_contract::UiRevision(1), root: UiNodeId(1), layout_epoch: 0, node_count: rows.len() };
        let mut document = UiDocumentTree::new(header).unwrap();
        for row in rows { document.try_upsert_record(row).unwrap(); }
        document
    }
    #[test]
    fn borrowed_manifest_checks_owner_extent_order_and_packed_text() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let first = fixture["first"].as_str().unwrap(); let second = fixture["second"].as_str().unwrap();
        let mut scene = ui_scene::World3dScene::base("{}".into(), format!("{first}{second}"), "[]".into(), "{}".into());
        scene = scene.split_lanes().0;
        let lane = ui_scene::World3dSceneLane::Meshes;
        let one = with_world_resource_owner("world", lane.body_key(), 0, |owner| ui_contract::window_resource::WindowResource::new("window", owner, first).unwrap()).unwrap();
        let two = with_world_resource_owner("world", lane.body_key(), 1, |owner| ui_contract::window_resource::WindowResource::new("window", owner, second).unwrap()).unwrap();
        let page1 = WindowResourcePage { resource: one, index: 1 }; let page2 = WindowResourcePage { resource: two, index: 1 };
        let props = ui_scene::encode(ui_contract::SurfaceKind::World3d, &scene).unwrap();
        let text: ui_contract::Component = serde_json::from_value(serde_json::json!({"type":"text","value":"a","dataAttributes":{"00":"b","01":"c"}})).unwrap();
        let rows = vec![record(1,"world",ui_contract::Component::Surface(props),&[2]), record(2,lane.body_key(),container(),&[3,4]), record(3,&page1.key(),container(),&[5]), record(4,&page2.key(),container(),&[]), record(5,"leaf",text,&[])];
        let document = make_document(rows); let surface = document.record(UiNodeId(1)).unwrap();
        let view = match inspect_world3d_lane(&document, surface, &scene, "window", lane).unwrap() { WorldResourceLane::Resource(view) => view, _ => panic!("expected resource") };
        assert_eq!(view.segments().collect::<Vec<_>>(), vec![(page1,UiNodeId(3),true),(page2,UiNodeId(4),false)]);
        assert_eq!(view.with_owner(1, |window, owner| two.matches_owner(window, owner)), Some(true));
        let manifest_grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: WorldManifestCursor::birth_copy_bytes().max(WorldManifestCursor::step_copy_bytes()), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let reference = scene.lanes.iter().find(|reference| reference.lane == "meshes").unwrap();
        let (mut scan, _) = WorldManifestCursor::new(&document, 1, surface.id, "window", "world", lane, reference, manifest_grant).unwrap().unwrap();
        assert_eq!(scan.next_work(), 1 + "world".len() as u64);
        assert!(matches!(scan.step(&document, 1, semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 0, ..manifest_grant }).unwrap(), WorldManifestStep::Pending));
        let mut complete = false;
        for _ in 0..4096 {
            match scan.step(&document, 1, manifest_grant).unwrap() {
                WorldManifestStep::Advanced(progress) => assert_eq!(progress.copied_items, 1),
                WorldManifestStep::Complete => { complete = true; break; },
                _ => panic!("manifest stalled or was misclassified"),
            }
        }
        assert!(complete);
        assert_eq!(scan.len(), 2);
        assert_eq!(scan.segment(0), Some((page1,UiNodeId(3),true)));
        assert_eq!(scan.segment(1), Some((page2,UiNodeId(4),false)));
        assert_eq!(scan.with_owner(1, |window, owner| two.matches_owner(window,owner)), Some(true));
        assert!(matches!(scan.step(&document, 2, manifest_grant), Err(WorldResourceScanFault::Identity)));
        let (mut foreign_scan, _) = WorldManifestCursor::new(&document, 1, surface.id, "other", "world", lane, reference, manifest_grant).unwrap().unwrap();
        let mut foreign_refused = false;
        for _ in 0..4096 {
            match foreign_scan.step(&document, 1, manifest_grant) { Err(WorldResourceScanFault::Identity) => { foreign_refused = true; break; }, Ok(WorldManifestStep::Advanced(_)) => {}, _ => panic!("foreign owner was not refused") }
        }
        assert!(foreign_refused);
        let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: WorldResourceTextCursor::step_copy_bytes(), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let denied = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 0, ..grant };
        let birth = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_copy_bytes: WorldResourceTextCursor::birth_copy_bytes(), ..grant };
        assert!(WorldResourceTextCursor::new(&document, UiNodeId(3), page1, grant).unwrap().is_none());
        let (mut cursor, paid) = WorldResourceTextCursor::new(&document, UiNodeId(3), page1, birth).unwrap().unwrap();
        assert_eq!(cursor.next_work(), 1);
        assert_eq!(paid.copied_bytes, WorldResourceTextCursor::birth_copy_bytes());
        assert!(matches!(cursor.step(&document, denied).unwrap(), WorldResourceText::Pending));
        let (mut inactive, _) = WorldResourceTextCursor::new(&document, UiNodeId(4), page2, birth).unwrap().unwrap();
        for _ in 0..8 { if matches!(inactive.step(&document, grant).unwrap(), WorldResourceText::Pending) { break; } }
        assert!(matches!(inactive.step(&document, grant).unwrap(), WorldResourceText::Pending));
        let mut chunks = Vec::new();
        let mut transitions = 0;
        let mut saw_marker_quote = false;
        for _ in 0..128 {
            saw_marker_quote |= cursor.next_work() == 1 + 6 * WorldResourceTextCursor::marker_scan_bytes() as u64;
            match cursor.step(&document, grant).unwrap() {
                WorldResourceText::Advanced(progress) => { assert_eq!(progress.copied_items, 1); transitions += 1; },
                WorldResourceText::Chunk(text) => {
                    chunks.push(text.to_string());
                    assert!(cursor.commit_chunk(&document, denied).unwrap().is_none());
                    assert!(matches!(cursor.step(&document, grant).unwrap(), WorldResourceText::Chunk(again) if again == text));
                    assert!(cursor.commit_chunk(&document, grant).unwrap().is_some());
                }
                WorldResourceText::End => break,
                WorldResourceText::Pending => panic!("complete page stalled"),
            }
        }
        assert!(saw_marker_quote);
        assert!(transitions >= chunks.len());
        assert_eq!(chunks, vec!["a", "b", "c"]);
        assert!(matches!(cursor.step(&document, grant).unwrap(), WorldResourceText::End));
        let (mut restart, _) = WorldResourceTextCursor::new(&document, UiNodeId(3), page1, birth).unwrap().unwrap();
        let mut restarted = None;
        for _ in 0..32 { if let WorldResourceText::Chunk(text) = restart.step(&document, grant).unwrap() { restarted = Some(text); break; } }
        assert_eq!(restarted, Some("a"));
        let (mut wrong_page, _) = WorldResourceTextCursor::new(&document, UiNodeId(3), page2, birth).unwrap().unwrap();
        let mut refused = false;
        for _ in 0..16 { if matches!(wrong_page.step(&document, grant), Err(WorldResourceScanFault::Marker)) { refused = true; break; } }
        assert!(refused);
        assert!(matches!(inspect_world3d_lane(&document, surface, &scene, "other", lane), Err(WorldResourceScanFault::Identity)));
        let mut wrong = scene.clone(); wrong.lanes.iter_mut().find(|reference| reference.lane == "meshes").unwrap().bytes += 1;
        assert!(matches!(inspect_world3d_lane(&document, surface, &wrong, "window", lane), Err(WorldResourceScanFault::Extent)));
        let props = ui_scene::encode(ui_contract::SurfaceKind::World3d, &scene).unwrap();
        let swapped = make_document(vec![record(1,"world",ui_contract::Component::Surface(props),&[2]), record(2,lane.body_key(),container(),&[3,4]), record(3,&page2.key(),container(),&[]), record(4,&page1.key(),container(),&[])]);
        assert!(matches!(cursor.step(&swapped, grant), Err(WorldResourceScanFault::Identity)));
        assert!(matches!(inspect_world3d_lane(&swapped, swapped.record(UiNodeId(1)).unwrap(), &scene, "window", lane), Err(WorldResourceScanFault::Identity)));
        let props = ui_scene::encode(ui_contract::SurfaceKind::World3d, &scene).unwrap();
        let partial = make_document(vec![record(1,"world",ui_contract::Component::Surface(props),&[2]), record(2,lane.body_key(),container(),&[3,4]), record(3,&page1.key(),container(),&[])]);
        assert!(matches!(inspect_world3d_lane(&partial, partial.record(UiNodeId(1)).unwrap(), &scene, "window", lane), Ok(WorldResourceLane::Pending)));
        let props = ui_scene::encode(ui_contract::SurfaceKind::World3d, &scene).unwrap();
        let malformed = make_document(vec![record(1,"world",ui_contract::Component::Surface(props),&[2]), record(2,lane.body_key(),container(),&[3]), record(3,"framework.resource.v1.invalid",container(),&[])]);
        assert!(matches!(inspect_world3d_lane(&malformed, malformed.record(UiNodeId(1)).unwrap(), &scene, "window", lane), Err(WorldResourceScanFault::Marker)));
        let mut changing = make_document(vec![record(3,&page1.key(),container(),&[5]), record(5,"leaf",container(),&[])]);
        let (mut current, _) = WorldResourceTextCursor::new(&changing, UiNodeId(3), page1, birth).unwrap().unwrap();
        changing.revision = ui_contract::UiRevision(2);
        assert!(matches!(current.step(&changing, grant), Err(WorldResourceScanFault::Identity)));
    }
    #[test]
    fn canvas_manifest_preserves_resource_ownership_and_rejects_kind_mismatch() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
        let first = fixture["first"].as_str().unwrap();
        let second = fixture["second"].as_str().unwrap();
        let scene = ui_scene::Canvas2dScene::base(0.0, 0.0, 1.0, format!("{first}{second}")).split_lanes().0;
        let lane = ui_scene::Canvas2dSceneLane::Layers;
        let first_resource = with_world_resource_owner("section", lane.body_key(), 0, |owner| ui_contract::window_resource::WindowResource::new("window", owner, first).unwrap()).unwrap();
        let second_resource = with_world_resource_owner("section", lane.body_key(), 1, |owner| ui_contract::window_resource::WindowResource::new("window", owner, second).unwrap()).unwrap();
        let first_page = WindowResourcePage { resource: first_resource, index: 1 };
        let second_page = WindowResourcePage { resource: second_resource, index: 1 };
        let props = ui_scene::encode(ui_contract::SurfaceKind::Canvas2d, &scene).unwrap();
        let document = make_document(vec![record(1,"section",ui_contract::Component::Surface(props),&[2]), record(2,lane.body_key(),container(),&[3,4]), record(3,&first_page.key(),container(),&[]), record(4,&second_page.key(),container(),&[])]);
        let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: WorldManifestCursor::birth_copy_bytes().max(WorldManifestCursor::step_copy_bytes()), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let reference = scene.lanes.iter().find(|reference| reference.lane == lane.name()).unwrap();
        let (mut scan, _) = WorldManifestCursor::new(&document, 1, UiNodeId(1), "window", "section", lane, reference, grant).unwrap().unwrap();
        let mut complete = false;
        for _ in 0..4096 { match scan.step(&document, 1, grant).unwrap() { WorldManifestStep::Advanced(_) => {}, WorldManifestStep::Complete => { complete = true; break; }, _ => panic!("canvas manifest stalled") } }
        assert!(complete);
        assert_eq!(scan.len(), 2);
        assert_eq!(scan.segment(0), Some((first_page,UiNodeId(3),false)));
        assert_eq!(scan.segment(1), Some((second_page,UiNodeId(4),false)));
        assert_eq!(scan.with_owner(1, |window, owner| second_resource.matches_owner(window,owner)), Some(true));
        assert!(matches!(scan.step(&document, 2, grant), Err(WorldResourceScanFault::Identity)));
        let props = ui_scene::encode(ui_contract::SurfaceKind::World3d, &ui_scene::World3dScene::base("{}".into(), "[]".into(), "[]".into(), "{}".into())).unwrap();
        let foreign = make_document(vec![record(1,"section",ui_contract::Component::Surface(props),&[])]);
        let (mut wrong, _) = WorldManifestCursor::new(&foreign, 1, UiNodeId(1), "window", "section", lane, reference, grant).unwrap().unwrap();
        assert!(matches!(wrong.step(&foreign, 1, grant), Err(WorldResourceScanFault::Identity)));
    }

    #[test]
    fn native_scene_cursor_finishes_only_the_sealed_page_of_its_exact_revision() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/scene-seal.json")).unwrap();
        let resource = ui_contract::window_resource::WindowResource::new("window", "scene/lane/0", "abcdefgh").unwrap();
        let page = WindowResourcePage { resource, index: 1 };
        let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: WorldResourceTextCursor::birth_copy_bytes().max(WorldResourceTextCursor::step_copy_bytes()), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        for case in cases.as_array().unwrap() {
            let keys = case["keys"].as_array().unwrap();
            let children = (0..keys.len()).map(|index| (index + 2) as u64).collect::<Vec<_>>();
            let mut records = vec![record(1, &page.key(), container(), &children)];
            for (id, value) in children.into_iter().zip(keys) {
                let Some(key) = value.as_str() else { continue };
                let leaf = serde_json::from_value(serde_json::json!({"type":"text","value":"page"})).unwrap();
                records.push(record(id, key, leaf, &[]));
            }
            let mut document = make_document(records);
            let (mut cursor, _) = WorldResourceTextCursor::new_scene(&document, UiNodeId(1), page, grant).unwrap().unwrap();
            let mut result = None;
            let mut paid_wait = false;
            for _ in 0..128 {
                match cursor.step(&document, grant) {
                    Ok(WorldResourceText::Advanced(progress)) => { if cursor.waits_for_scene_revision() { assert_eq!(progress.copied_items, 1); paid_wait = true; } },
                    Ok(WorldResourceText::Chunk(_)) => { cursor.commit_chunk(&document, grant).unwrap().unwrap(); },
                    Ok(WorldResourceText::End) => { result = Some("ready"); break; },
                    Ok(WorldResourceText::Pending) if cursor.waits_for_scene_revision() => { assert!(paid_wait); result = Some("waiting"); break; },
                    Ok(WorldResourceText::Pending) => {},
                    Err(WorldResourceScanFault::Marker) => { result = Some("invalid"); break; },
                    Err(error) => panic!("{}: {error:?}", case["name"]),
                }
            }
            assert_eq!(result, case["expected"].as_str(), "{}", case["name"]);
            if result == Some("waiting") {
                document.revision = ui_contract::UiRevision(2);
                assert!(matches!(cursor.step(&document, grant), Err(WorldResourceScanFault::Identity)));
            }
        }
    }

    #[test]
    fn content_cursor_borrows_only_the_selected_world_surface() {
        let scene = ui_scene::World3dScene::base("{}".into(), "[]".into(), "[]".into(), "{}".into());
        let props = ui_scene::encode(ui_contract::SurfaceKind::World3d, &scene).unwrap();
        let text: ui_contract::Component = serde_json::from_value(serde_json::json!({"type":"text","value":"one","dataAttributes":{"00":"two"}})).unwrap();
        let doc = make_document(vec![record(1, "world", ui_contract::Component::Surface(props), &[2]), record(2, ui_contract::window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY, container(), &[3]), record(3, "leaf", text, &[])]);
        let grant = semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: WorldResourceTextCursor::birth_copy_bytes().max(WorldResourceTextCursor::step_copy_bytes()), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        assert!(WorldResourceTextCursor::new_content(&doc, UiNodeId(3), UiNodeId(2), grant).is_err());
        let (mut cursor, _) = WorldResourceTextCursor::new_content(&doc, UiNodeId(1), UiNodeId(2), grant).unwrap().unwrap();
        let mut text = String::new();
        for _ in 0..128 { match cursor.step(&doc, grant).unwrap() {
            WorldResourceText::Chunk(chunk) => { text.push_str(chunk); cursor.commit_chunk(&doc, grant).unwrap().unwrap(); },
            WorldResourceText::End => break,
            _ => {}
        } }
        assert_eq!(text, "onetwo");
        assert!(cursor.page().is_none());
    }

}

#[cfg(test)]
#[path = "🧪️tests/🎟️handoff/🦀️.rs"]
mod paid_scene_handoff_tests;
