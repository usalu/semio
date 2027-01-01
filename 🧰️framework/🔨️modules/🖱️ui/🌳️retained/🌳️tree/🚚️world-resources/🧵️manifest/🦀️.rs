//! 🧵️ Paid incremental scene resource manifest inspection.
use super::*;
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use ui_contract::window_resource::{WindowResource, WindowResourcePage, WINDOW_RESOURCE_MAX_BYTES};

#[derive(Clone, Copy, Default)]
struct Marker { page: Option<WindowResourcePage>, id: UiNodeId, active: bool }

/// 🧵️ Fixed owner for one inspected lane; every turn inspects at most one node or one marker/owner byte.
pub struct WorldManifestCursor {
    source: usize, generation: u64, revision: ui_contract::UiRevision, window_generation: u64,
    surface_id: UiNodeId, target: UiNodeId, window: ui_contract::UiText, surface: ui_contract::UiText,
    lane: ui_scene::SceneResourceLane, bytes: usize, expected_hash: u64,
    phase: u8, search: usize, surface_index: usize, child: usize, root_index: usize, root_found: bool,
    marker_index: usize, ordinal: usize, count: usize, active: usize, total: usize,
    pos: usize, part: u8, digits: usize, number: u64, owner: u64, digest: u64, extent: u32,
    owner_hash: u64, owner_pos: usize, ordinal_digits: [u8; 3], ordinal_len: usize,
    markers: [Marker; UI_DOCUMENT_NODES],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorldManifestStep { Advanced(RetainedCloneProgress), Pending, Inline, Complete }

impl WorldManifestCursor {
    pub const fn birth_copy_bytes() -> usize { std::mem::size_of::<Self>() }
    pub const fn step_copy_bytes() -> usize { 4 * std::mem::size_of::<usize>() }
    /// ⛽️ Bounds the next probe and its possible fixed-size key comparison.
    pub fn next_work(&self) -> u64 {
        match self.phase {
            0 => 1 + self.surface.len() as u64,
            2 => 1 + self.lane.body_key().len() as u64,
            4 => 1 + "framework.resource.".len() as u64,
            _ => 1,
        }
    }
    fn credit(grant: RetainedCloneGrant) -> Option<RetainedCloneProgress> {
        (grant.maximum_items >= 1 && grant.maximum_depth >= 1 && grant.maximum_copy_bytes >= Self::step_copy_bytes()).then_some(RetainedCloneProgress { copied_items: 1, copied_bytes: Self::step_copy_bytes(), ..Default::default() })
    }
    /// 🪪️ The caller authenticates the scene reference against this exact mounted surface before birth.
    pub fn new(document: &UiDocumentTree, window_generation: u64, surface_id: UiNodeId, window: &str, surface: &str, lane: impl Into<ui_scene::SceneResourceLane>, reference: &ui_scene::SceneLaneRef, grant: RetainedCloneGrant) -> Result<Option<(Self, RetainedCloneProgress)>, WorldResourceScanFault> {
        if grant.maximum_items < 1 || grant.maximum_depth < 1 || grant.maximum_copy_bytes < Self::birth_copy_bytes() { return Ok(None); }
        let lane = lane.into();
        if window_generation == 0 || window.is_empty() || reference.lane != lane.name() || reference.hash.len() != 16 || !reference.hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) { return Err(WorldResourceScanFault::Identity); }
        let window = ui_contract::UiText::try_from_str(window).ok_or(WorldResourceScanFault::Identity)?;
        let surface = ui_contract::UiText::try_from_str(surface).ok_or(WorldResourceScanFault::Identity)?;
        let expected_hash = u64::from_str_radix(&reference.hash,16).map_err(|_| WorldResourceScanFault::Manifest)?;
        let cursor = Self { source: document as *const UiDocumentTree as usize, generation: document.generation(), revision: document.revision(), window_generation, surface_id, target: UiNodeId(0), window, surface, lane, bytes: reference.bytes as usize, expected_hash, phase: 0, search: 0, surface_index: 0, child: 0, root_index: 0, root_found: false, marker_index: 0, ordinal: 0, count: 0, active: 0, total: 0, pos: 0, part: 0, digits: 0, number: 0, owner: 0, digest: 0, extent: 0, owner_hash: 0xcbf29ce484222325, owner_pos: 0, ordinal_digits: [0;3], ordinal_len: 0, markers: [Marker::default(); UI_DOCUMENT_NODES] };
        Ok(Some((cursor, RetainedCloneProgress { copied_items: 1, copied_bytes: Self::birth_copy_bytes(), ..Default::default() })))
    }
    /// 🪪️ Checks the source document and mounted window generation before accessing a completed manifest.
    pub fn matches(&self, document: &UiDocumentTree, window_generation: u64) -> bool { self.bound(document, window_generation) }
    /// 🖼️ Identifies the surface whose record supplied this manifest.
    pub fn surface_id(&self) -> UiNodeId { self.surface_id }
    /// 🔑️ Borrows the semantic surface key authenticated at cursor birth.
    pub fn surface_key(&self) -> &str { self.surface.as_str() }
    /// 🛤️ Identifies the lane authenticated at manifest birth.
    pub fn lane(&self) -> ui_scene::SceneResourceLane { self.lane }
    pub fn expected_hash(&self) -> u64 { self.expected_hash }
    pub fn bytes(&self) -> usize { self.bytes }
    pub fn len(&self) -> usize { self.count }
    pub fn segment(&self, index: usize) -> Option<(WindowResourcePage, UiNodeId, bool)> {
        if self.phase != 7 || index >= self.count { return None; }
        let marker = self.markers[index]; Some((marker.page?, marker.id, marker.active))
    }
    pub fn with_owner<R>(&self, ordinal: usize, f: impl FnOnce(&str, &str) -> R) -> Option<R> {
        if self.phase != 7 || ordinal >= self.count { return None; }
        with_world_resource_owner(self.surface.as_str(), self.lane.body_key(), ordinal, |owner| f(self.window.as_str(),owner))
    }
    fn bound(&self, document: &UiDocumentTree, window_generation: u64) -> bool {
        self.source == document as *const UiDocumentTree as usize && self.generation == document.generation() && self.revision == document.revision() && self.window_generation == window_generation
    }
    fn read_owner_byte(&self, i: usize) -> Option<u8> {
        let w = self.window.as_str().as_bytes(); let s = self.surface.as_str().as_bytes(); let l = self.lane.body_key().as_bytes();
        if i < w.len() { return Some(w[i]); } let i = i-w.len(); if i == 0 { return Some(0); } let i = i-1;
        if i < s.len() { return Some(s[i]); } let i = i-s.len(); if i == 0 { return Some(b'/'); } let i = i-1;
        if i < l.len() { return Some(l[i]); } let i = i-l.len(); if i == 0 { return Some(b'/'); } let i = i-1;
        self.ordinal_digits.get(i).copied().filter(|_| i < self.ordinal_len)
    }
    fn begin_ordinal(&mut self) {
        let mut n = self.ordinal; let mut reversed = [0u8;3]; let mut len = 0;
        loop { reversed[len] = b'0' + (n % 10) as u8; len += 1; n /= 10; if n == 0 { break; } }
        self.ordinal_len = len; for i in 0..len { self.ordinal_digits[i] = reversed[len-i-1]; }
        self.owner_hash = 0xcbf29ce484222325; self.owner_pos = 0;
    }
    /// ⏭️ Runs one paid probe or byte. Any document/window generation change refuses the old cursor.
    pub fn step(&mut self, document: &UiDocumentTree, window_generation: u64, grant: RetainedCloneGrant) -> Result<WorldManifestStep, WorldResourceScanFault> {
        if !self.bound(document,window_generation) { return Err(WorldResourceScanFault::Identity); }
        let Some(progress) = Self::credit(grant) else { return Ok(WorldManifestStep::Pending) };
        match self.phase {
            0 => {
                let Some(record) = document.nodes.get_index(self.search) else { return Ok(WorldManifestStep::Pending) };
                if record.id == self.surface_id {
                    if record.key != self.surface || !matches!(&record.component, ui_contract::Component::Surface(props) if matches!((self.lane.kind(), props.kind), (ui_scene::SceneResourceKind::World3d, ui_contract::SurfaceKind::World3d) | (ui_scene::SceneResourceKind::Canvas2d, ui_contract::SurfaceKind::Canvas2d) | (ui_scene::SceneResourceKind::Board2d, ui_contract::SurfaceKind::Board2d) | (ui_scene::SceneResourceKind::IconRender, ui_contract::SurfaceKind::IconRender))) { return Err(WorldResourceScanFault::Identity); }
                    self.surface_index = self.search; self.child = 0; self.phase = 1;
                } else { self.search += 1; }
            }
            1 => {
                let surface = document.nodes.get_index(self.surface_index).ok_or(WorldResourceScanFault::Identity)?;
                let Some(id) = surface.children.get(self.child) else {
                    if !self.root_found { return Ok(WorldManifestStep::Pending); }
                    self.ordinal = 0; self.phase = 3; return Ok(WorldManifestStep::Advanced(progress));
                };
                self.target = *id; self.search = 0; self.phase = 2;
            }
            2 => {
                let Some(record) = document.nodes.get_index(self.search) else { return Ok(WorldManifestStep::Pending) };
                if record.id == self.target {
                    if record.key.as_str() == self.lane.body_key() {
                        if self.root_found { return Err(WorldResourceScanFault::Manifest); }
                        self.root_index = self.search; self.root_found = true;
                    }
                    self.child += 1; self.phase = 1;
                } else { self.search += 1; }
            }
            3 => {
                let root = document.nodes.get_index(self.root_index).ok_or(WorldResourceScanFault::Identity)?;
                let Some(id) = root.children.get(self.ordinal) else {
                    if self.count == 0 { return Ok(WorldManifestStep::Pending); }
                    if self.total != self.bytes || self.active > 1 { return Err(WorldResourceScanFault::Extent); }
                    self.phase = 7; return Ok(WorldManifestStep::Advanced(progress));
                };
                self.target = *id; self.search = 0; self.phase = 4;
            }
            4 => {
                let Some(record) = document.nodes.get_index(self.search) else { return Ok(WorldManifestStep::Pending) };
                if record.id == self.target {
                    if !matches!(&record.component, ui_contract::Component::Container(_)) { if self.ordinal == 0 { self.phase = 8; return Ok(WorldManifestStep::Inline); } return Err(WorldResourceScanFault::Marker); }
                    if self.ordinal == 0 && !record.key.as_str().starts_with("framework.resource.") { self.phase = 8; return Ok(WorldManifestStep::Inline); }
                    self.marker_index = self.search; self.pos = 0; self.part = 0; self.digits = 0; self.number = 0; self.phase = 5;
                } else { self.search += 1; }
            }
            5 => {
                let marker = document.nodes.get_index(self.marker_index).ok_or(WorldResourceScanFault::Identity)?;
                let text = marker.key.as_str().as_bytes();
                const PREFIX: &[u8] = b"framework.resource.v1.";
                if self.pos < PREFIX.len() {
                    if text.get(self.pos) != Some(&PREFIX[self.pos]) { return Err(WorldResourceScanFault::Marker); }
                    self.pos += 1; return Ok(WorldManifestStep::Advanced(progress));
                }
                let byte = text.get(self.pos).copied();
                if self.part < 2 {
                    if self.digits < 16 {
                        let digit = match byte { Some(b'0'..=b'9') => byte.unwrap()-b'0', Some(b'a'..=b'f') => byte.unwrap()-b'a'+10, _ => return Err(WorldResourceScanFault::Marker) };
                        self.number = (self.number << 4) | u64::from(digit); self.digits += 1; self.pos += 1;
                    } else {
                        if byte != Some(b'.') { return Err(WorldResourceScanFault::Marker); }
                        if self.part == 0 { self.owner = self.number; } else { self.digest = self.number; }
                        self.part += 1; self.digits = 0; self.number = 0; self.pos += 1;
                    }
                } else if let Some(b'0'..=b'9') = byte {
                    let digit = byte.unwrap()-b'0'; if self.digits == 0 && digit == 0 { return Err(WorldResourceScanFault::Marker); }
                    self.number = self.number.checked_mul(10).and_then(|n| n.checked_add(u64::from(digit))).ok_or(WorldResourceScanFault::Marker)?;
                    if self.number > u64::from(u32::MAX) { return Err(WorldResourceScanFault::Marker); }
                    self.digits += 1; self.pos += 1;
                } else if self.part == 2 && byte == Some(b'.') && self.digits > 0 {
                    self.extent = self.number as u32; self.part = 3; self.number = 0; self.digits = 0; self.pos += 1;
                } else if self.part == 3 && byte.is_none() && self.digits > 0 {
                    let resource = WindowResource { owner: self.owner, digest: self.digest, bytes: self.extent };
                    let index = self.number as u32;
                    if self.extent == 0 || self.extent as usize > WINDOW_RESOURCE_MAX_BYTES || index == 0 || index > resource.pages() { return Err(WorldResourceScanFault::Marker); }
                    self.markers[self.count] = Marker { page: Some(WindowResourcePage { resource, index }), id: marker.id, active: !marker.children.is_empty() };
                    self.begin_ordinal(); self.phase = 6;
                } else { return Err(WorldResourceScanFault::Marker); }
            }
            6 => {
                if let Some(byte) = self.read_owner_byte(self.owner_pos) {
                    self.owner_hash = (self.owner_hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3); self.owner_pos += 1;
                } else {
                    let marker = self.markers[self.count]; let page = marker.page.ok_or(WorldResourceScanFault::Marker)?;
                    if self.owner_hash != page.resource.owner { return Err(WorldResourceScanFault::Identity); }
                    self.total = self.total.checked_add(page.resource.bytes as usize).ok_or(WorldResourceScanFault::Extent)?;
                    self.active += usize::from(marker.active); self.count += 1; self.ordinal += 1; self.phase = 3;
                }
            }
            7 => return Ok(WorldManifestStep::Complete),
            8 => return Ok(WorldManifestStep::Inline),
            _ => return Err(WorldResourceScanFault::Tree),
        }
        Ok(WorldManifestStep::Advanced(progress))
    }
}
