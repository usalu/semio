//! 🗄️ Store and geometry of the drawing kernel: the drawing store with its node operations plus the primitive segment builders and the scene bounds. See [`super`].

use super::*;
use super::affine_path_geometry::{include, include_segments, transform_segments, Bounds};
use super::kernel_impl::intersect_paths;
use semio_framework_replication_history_index::HistoryFoldIndex;
#[path = "../🔐️scene-read/🦀️.rs"]
mod original_pack_read;
pub use original_pack_read::{decode_rectangle_projection, encode_rectangle_projection, DrawingPackRead, DrawingReadState, DrawingReadStep, DrawingTextRead, DrawingTextSource, DrawingTextDecimal, DrawingTextTransfer, DrawingTextTransferOutput, TextSceneView, RectangleStroke, RectangleView, StrokeDash, RECTANGLE_PROJECTION_MAX_BYTES, STROKE_DASH_CAPACITY};

// #region 🔖️Store
/// 🧬️ What a group hands down to its descendants; `clip` is in the receiver's parent space.
struct Inherited {
    fill: Option<FillStyle>,
    stroke: Option<StrokeStyle>,
    opacity: f64,
    clip: Option<Vec<semio_framework_2d::PathSegment>>,
    fill_rule: Option<FillRule>,
    miter_limit: Option<f64>,
}

impl Default for Inherited {
    fn default() -> Self {
        Self { fill: None, stroke: None, opacity: 1.0, clip: None, fill_rule: None, miter_limit: None }
    }
}

/// ✂️ Narrows two clips of one coordinate space to their overlap; an empty path means nothing stays visible.
pub(super) fn intersect_clips(a: Option<Vec<semio_framework_2d::PathSegment>>, b: Option<Vec<semio_framework_2d::PathSegment>>, placement: Affine2D) -> Result<Option<Vec<semio_framework_2d::PathSegment>>, semio_framework_2d::DrawingError> {
    match (a, b) {
        (Some(a), Some(b)) if a.is_empty() || b.is_empty() => Ok(Some(Vec::new())),
        (Some(a), Some(b)) => intersect_paths(a, b, placement.stretch()).map(Some),
        (a, b) => Ok(a.or(b)),
    }
}

/// 📏️ Deepest group nesting that [`DrawingStore::flatten_scene_sync`] expands.
pub const MAX_GROUP_DEPTH: usize = 256;
/// 📏️ Most nodes (groups and leaves) that one flatten may visit, bounding shared-child expansion.
pub const MAX_SCENE_VISITS: usize = 1 << 16;

/// 🗄️ [`DrawingKernel`] using engine derive through the WIT `engine-derive`/`engine-read` guest↔host
/// boundary (process-local [`semio_framework_2d_compute::EngineCache`]) — flow's own ephemeral node-evaluation kernel,
/// not a persisted artifact store.
struct TextPack { node: StoredNode, content: std::sync::Arc<String> }
struct DrawingPack { bytes: Vec<u8>, rectangle: Option<RectangleView>, text: Option<TextPack>, children: Box<[String]>, serial: u64 }
static NEXT_DRAWING_STORE_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn next_drawing_store_id() -> u64 {
    NEXT_DRAWING_STORE_ID.fetch_update(std::sync::atomic::Ordering::Relaxed, std::sync::atomic::Ordering::Relaxed, |value| value.checked_add(1)).expect("drawing store identity exhausted")
}

pub struct DrawingStore {
    identity: u64,
    epoch: u64,
    cache: semio_framework_2d_compute::EngineCache,
    packs: HistoryFoldIndex<String, DrawingPack>,
    serial: u64,
    claims: std::collections::BTreeMap<u64, Vec<String>>,
    pending: [Option<(u64, u64)>; MAXIMUM_PENDING_CLAIMS],
}

/// 🚦️ How many claimants may be evaluating at once before later ones rely on an older mark, which protects theirs too.
const MAXIMUM_PENDING_CLAIMS: usize = 64;

impl Default for DrawingStore {
    fn default() -> Self {
        Self::new()
    }
}

impl DrawingStore {
    pub fn new() -> Self {
        let mut cache = semio_framework_2d_compute::EngineCache::new(ENGINE_CACHE_BUDGET_BYTES);
        cache.register(DrawingEngine);
        Self { identity: next_drawing_store_id(), epoch: 0, cache, packs: HistoryFoldIndex::new(), serial: 0, claims: Default::default(), pending: [None; MAXIMUM_PENDING_CLAIMS] }
    }

    /// 🧩 Attach to an existing host-owned cache (registers [`DrawingEngine`]).
    pub fn with_engine_cache(mut cache: semio_framework_2d_compute::EngineCache) -> Self {
        cache.register(DrawingEngine);
        Self { identity: next_drawing_store_id(), epoch: 0, cache, packs: HistoryFoldIndex::new(), serial: 0, claims: Default::default(), pending: [None; MAXIMUM_PENDING_CLAIMS] }
    }

    /// 🧠 Mutable engine cache backing the WIT `engine-derive`/`engine-read` guest↔host boundary.
    pub fn engine_cache_mut(&mut self) -> &mut semio_framework_2d_compute::EngineCache {
        &mut self.cache
    }

    fn derive_node(&mut self, mut node: StoredNode) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        let pack = StoredNode::encode_pack(&node).map_err(semio_framework_2d::DrawingError::InvalidInput)?;
        let compute_handle = self.cache.derive(DrawingEngine::ENGINE_ID, &pack).map_err(map_engine_fault)?;
        let drawing = drawing_handle_from_key(compute_handle.key);
        self.serial += 1;
        if let Some(existing) = self.packs.get_mut(drawing.as_str()) {
            if existing.bytes != pack { return Err(semio_framework_2d::DrawingError::Operation("drawing content-key collision".into())); }
            existing.serial = self.serial;
        } else {
            let rectangle = original_pack_read::rectangle_view(&node);
            let children = match &node.node { DrawingNode::Group { children } => children.clone().into_boxed_slice(), _ => Box::default() };
            let content = match &mut node.node { DrawingNode::Text { content, .. } => Some(std::mem::take(content)), _ => None };
            let text = content.map(|content| TextPack { node, content: std::sync::Arc::new(content) });
            self.packs.insert(drawing.as_str().to_string(), DrawingPack { bytes: pack, rectangle, text, children, serial: self.serial });
        }
        Ok(drawing)
    }

    pub(super) fn register(&mut self, kind: DrawingKind, node: DrawingNode) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        self.derive_node(StoredNode { kind, node, transform: Affine2D::identity(), fill: None, stroke: None, clip: None, opacity: 1.0, fill_rule: None, miter_limit: None })
    }

    pub(super) fn fork(&mut self, source: &DrawingHandle) -> Result<DrawingHandle, semio_framework_2d::DrawingError> {
        let entry = self.entry(source)?;
        self.derive_node(entry)
    }

    pub(super) fn with_mutated<F>(&mut self, source: &DrawingHandle, mutate: F) -> Result<DrawingHandle, semio_framework_2d::DrawingError>
    where
        F: FnOnce(&mut StoredNode),
    {
        let mut entry = self.entry(source)?;
        mutate(&mut entry);
        self.derive_node(entry)
    }

    pub fn entry(&self, handle: &DrawingHandle) -> Result<StoredNode, semio_framework_2d::DrawingError> {
        let pack = self.packs.get(handle.as_str()).ok_or_else(|| semio_framework_2d::DrawingError::MissingHandle(handle.as_str().to_string()))?;
        StoredNode::decode_pack(&pack.bytes).map_err(semio_framework_2d::DrawingError::InvalidInput)
    }

    /// 🖼️ Borrows the fixed projection of an exact stored drawing.
    pub fn rectangle_projection(&self, handle: &DrawingHandle) -> Option<RectangleView> {
        self.packs.get(handle.as_str()).and_then(|row| row.rectangle)
    }

    pub fn registry_len(&self) -> usize {
        self.packs.len()
    }

    /// 🚦️ Marks that `owner` started an evaluation: drawings made from now on survive every sweep until it claims.
    pub fn begin_claim_sync(&mut self, owner: u64) {
        if self.pending.iter().flatten().any(|(pending, _)| *pending == owner) { return; }
        if let Some(slot) = self.pending.iter_mut().find(|slot| slot.is_none()) { *slot = Some((owner, self.serial + 1)); }
    }

    /// 🤲️ Whether `owner` currently keeps any drawing alive.
    pub fn has_claim(&self, owner: u64) -> bool {
        self.claims.contains_key(&owner)
    }

    /// 🧽️ Replaces what `owner` still needs and drops every drawing that no claim and no running evaluation reaches.
    pub fn claim_sync(&mut self, owner: u64, live: Vec<String>) {
        self.release_sync(owner);
        if !live.is_empty() {
            self.claims.insert(owner, live);
        }
        let mut roots: HashSet<String> = self.claims.values().flatten().cloned().collect();
        if let Some(since) = self.pending.iter().flatten().map(|(_, since)| *since).min() {
            roots.extend(self.packs.iter().filter(|(_, pack)| pack.serial >= since).map(|(handle, _)| handle.clone()));
        }
        self.retain_sync(&roots);
    }

    /// 👋️ Forgets `owner`; its drawings go with the next claim of another owner.
    pub fn release_sync(&mut self, owner: u64) {
        self.claims.remove(&owner);
        for slot in &mut self.pending {
            if slot.is_some_and(|(pending, _)| pending == owner) { *slot = None; }
        }
    }

    pub fn dispose_sync(&mut self, handle: &DrawingHandle) {
        self.epoch = self.epoch.wrapping_add(1);
        drop(self.packs.remove_entry(handle.as_str()));
    }

    pub fn retain_sync(&mut self, live: &HashSet<String>) {
        self.epoch = self.epoch.wrapping_add(1);
        let mut reachable: HashSet<&str> = HashSet::new();
        let mut pending: Vec<&str> = live.iter().map(String::as_str).collect();
        while let Some(handle) = pending.pop() {
            if reachable.insert(handle) {
                pending.extend(self.packs.get(handle).into_iter().flat_map(|pack| pack.children.iter().map(String::as_str)));
            }
        }
        let reachable: HashSet<String> = reachable.into_iter().map(str::to_string).collect();
        for slot in 0..self.packs.slot_count() {
            drop(self.packs.extract_slot_if(slot, |handle, _| reachable.contains(handle)));
        }
    }

    pub(super) fn node_to_segments(node: &DrawingNode) -> Vec<semio_framework_2d::PathSegment> {
        match node {
            DrawingNode::Rect { x, y, width, height } => rect_segments(*x, *y, *width, *height),
            DrawingNode::Ellipse { cx, cy, rx, ry } => ellipse_segments(*cx, *cy, *rx, *ry),
            DrawingNode::Circle { cx, cy, r } => ellipse_segments(*cx, *cy, *r, *r),
            DrawingNode::Line { x1, y1, x2, y2 } => vec![semio_framework_2d::PathSegment::Move { to: [*x1, *y1] }, semio_framework_2d::PathSegment::Line { to: [*x2, *y2] }],
            DrawingNode::Polygon { points } => polygon_segments(points),
            DrawingNode::Path { segments } => segments.clone(),
            DrawingNode::Text { .. } => Vec::new(),
            DrawingNode::Group { .. } => Vec::new(),
        }
    }

    fn flatten_handle(&self, handle: &DrawingHandle, parent: Affine2D, inherited: &Inherited, depth: usize, visits: &mut usize, out: &mut Vec<SceneNode>) -> Result<(), semio_framework_2d::DrawingError> {
        if depth > MAX_GROUP_DEPTH || *visits == 0 {
            return Err(semio_framework_2d::DrawingError::Operation("scene flatten exceeds its group depth or node bound".into()));
        }
        *visits -= 1;
        let entry = self.entry(handle)?;
        let transform = parent.multiply(entry.transform);
        let clip = match &inherited.clip {
            Some(clip) if entry.transform != Affine2D::identity() => match entry.transform.inverse() {
                Some(inverse) => Some(transform_segments(clip, inverse)),
                None => return Ok(()),
            },
            clip => clip.clone(),
        };
        let clip = intersect_clips(clip, entry.clip, transform)?;
        if clip.as_ref().is_some_and(Vec::is_empty) {
            return Ok(());
        }
        let style = Inherited { fill: entry.fill.or_else(|| inherited.fill.clone()), stroke: entry.stroke.or_else(|| inherited.stroke.clone()), opacity: inherited.opacity * entry.opacity, clip, fill_rule: entry.fill_rule.or(inherited.fill_rule), miter_limit: entry.miter_limit.or(inherited.miter_limit) };
        match entry.node {
            DrawingNode::Group { children } => children.iter().try_for_each(|child| self.flatten_handle(&DrawingHandle(child.clone()), transform, &style, depth + 1, visits, out)),
            node => {
                let fill = style.fill.or_else(|| matches!(node, DrawingNode::Text { .. }).then(|| FillStyle::Solid { color: [0.0, 0.0, 0.0, 1.0] }));
                out.push(SceneNode { transform, node, fill, stroke: style.stroke, opacity: style.opacity, clip: style.clip, fill_rule: style.fill_rule, miter_limit: style.miter_limit });
                Ok(())
            }
        }
    }

    /// 🍃️ The painted leaves of a handle in its parent space, each with its inherited style and clip.
    pub(super) fn leaves(&self, handle: &DrawingHandle) -> Result<Vec<SceneNode>, semio_framework_2d::DrawingError> {
        let mut nodes = Vec::new();
        let mut visits = MAX_SCENE_VISITS;
        self.flatten_handle(handle, Affine2D::identity(), &Inherited::default(), 0, &mut visits, &mut nodes)?;
        Ok(nodes)
    }

    /// 🧱️ Flattens a handle into scene nodes, refusing a group chain deeper than [`MAX_GROUP_DEPTH`] or a shared-child expansion beyond [`MAX_SCENE_VISITS`] visited nodes.
    pub fn flatten_scene_sync(&self, handle: &DrawingHandle) -> Result<DrawingScene, semio_framework_2d::DrawingError> {
        let nodes = self.leaves(handle)?;
        let [_, _, width, height] = scene_bounds(&nodes);
        Ok(DrawingScene { width, height, nodes })
    }

    pub fn export_svg_sync(&self, handle: &DrawingHandle) -> Result<String, semio_framework_2d::DrawingError> {
        let scene = self.flatten_scene_sync(handle)?;
        Ok(serialize_svg(&scene))
    }

    pub fn export_pdf_sync(&self, handle: &DrawingHandle) -> Result<Vec<u8>, semio_framework_2d::DrawingError> {
        let scene = self.flatten_scene_sync(handle)?;
        Ok(serialize_pdf(&scene))
    }


}
// #endregion 🔖️Store

// #region 🔖️Geometry
pub(super) fn rect_segments(x: f64, y: f64, width: f64, height: f64) -> Vec<semio_framework_2d::PathSegment> {
    use semio_framework_2d::PathSegment;
    vec![PathSegment::Move { to: [x, y] }, PathSegment::Line { to: [x + width, y] }, PathSegment::Line { to: [x + width, y + height] }, PathSegment::Line { to: [x, y + height] }, PathSegment::Close]
}

fn polygon_segments(points: &[semio_framework_2d::Vec2]) -> Vec<semio_framework_2d::PathSegment> {
    use semio_framework_2d::PathSegment;
    let mut segments = Vec::new();
    if let Some(first) = points.first() {
        segments.push(PathSegment::Move { to: *first });
        for point in points.iter().skip(1) {
            segments.push(PathSegment::Line { to: *point });
        }
        if points.len() > 2 {
            segments.push(PathSegment::Close);
        }
    }
    segments
}

fn ellipse_segments(cx: f64, cy: f64, rx: f64, ry: f64) -> Vec<semio_framework_2d::PathSegment> {
    use semio_framework_2d::PathSegment;
    const K: f64 = 0.5522847498;
    let ox = rx * K;
    let oy = ry * K;
    vec![
        PathSegment::Move { to: [cx, cy - ry] },
        PathSegment::Cubic { ctrl1: [cx + ox, cy - ry], ctrl2: [cx + rx, cy - oy], to: [cx + rx, cy] },
        PathSegment::Cubic { ctrl1: [cx + rx, cy + oy], ctrl2: [cx + ox, cy + ry], to: [cx, cy + ry] },
        PathSegment::Cubic { ctrl1: [cx - ox, cy + ry], ctrl2: [cx - rx, cy + oy], to: [cx - rx, cy] },
        PathSegment::Cubic { ctrl1: [cx - rx, cy - oy], ctrl2: [cx - ox, cy - ry], to: [cx, cy - ry] },
        PathSegment::Close,
    ]
}

pub(super) fn polyline_segments(points: &[semio_framework_2d::Vec2]) -> Vec<semio_framework_2d::PathSegment> {
    use semio_framework_2d::PathSegment;
    let mut segments = Vec::new();
    if let Some(first) = points.first() {
        segments.push(PathSegment::Move { to: *first });
        for point in points.iter().skip(1) {
            segments.push(PathSegment::Line { to: *point });
        }
    }
    segments
}

/// 🔤️ The estimated box of a text block, since the kernel holds no font metrics.
pub(super) fn text_box(x: f64, y: f64, content: &str, size: f64) -> Bounds {
    let (lines, longest) = semio_framework_2d::text::drawing_text_lines(content).fold((0usize, 0usize), |(lines, longest), line| (lines + 1, longest.max(line.chars().count())));
    let advance = (longest as f64 * 0.6).max(4.0) * size;
    let below = lines.saturating_sub(1) as f64 * size * semio_framework_2d::text::DRAWING_TEXT_LINE_HEIGHT + size;
    [x, y - size, x + advance, y + below]
}

/// 🗺️ The box holding the default canvas and every transformed node.
pub(super) fn scene_bounds(nodes: &[SceneNode]) -> Bounds {
    let mut bounds = [0.0, 0.0, 512.0, 512.0];
    for node in nodes {
        match &node.node {
            DrawingNode::Text { x, y, content, size, .. } => {
                let [left, top, right, bottom] = text_box(*x, *y, content, *size);
                for corner in [[left, top], [right, top], [right, bottom], [left, bottom]] {
                    include(&mut bounds, node.transform.transform_point(corner));
                }
            }
            shape => include_segments(&mut bounds, &DrawingStore::node_to_segments(shape), node.transform),
        }
    }
    bounds.map(|value| value + 0.0)
}
// #endregion 🔖️Geometry

#[cfg(test)]
#[path = "../🔐️scene-read/🧪️tests/🦀️index.rs"]
mod original_index_tests;
