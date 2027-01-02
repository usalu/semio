//! 🪟️ Surface tree assembly: built node to runtime tree transfer, paged text carriers, scene surfaces and window kind definitions.
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_os_kernel as pack;
use semio_framework::{ActionDefinition, WindowKindDefinition};
use semio_ui_contract::BuiltNode;
/// 🧬️ SEMANTIC-UI-CONTRACT-AND-RENDERER-FAMILY (`sdk-flip`, 26/08/20): the choke point. Every
/// UI-bearing plugin in the fleet imports its UI vocabulary through THIS block, so flipping it
/// here redirects all 33 at once — `ui_wgpu` leaves the guest dependency graph entirely
/// (registrar-request: drop it from this crate's `Cargo.toml`, add `semio-ui-contract`
/// and `semio-ui-runtime` in its place). `Ui*Node`/`UiPresence`/`UiControlNode`/
/// `ActionDescriptor` have no drop-in replacement of the same name — see
/// `📓️recipe-plugin.md` in this ticket's folder for the variant-by-variant mechanical
/// translation (`UiNode::Text{..}` → `ui::text(..)`, `ActionDescriptor` → `ActionBinding`, …).
/// `ui::*` is the contract crate's own builder DSL (`ui::stack()`, `ui::button()`, …); the bare
/// glob brings every contract type (`Component`, `UiPatch`, `Label`, `ActionId`, …) into scope
/// too, since this module already used every one of the old wgpu-target types unqualified.
use semio_ui_contract::*;
use semio_ui_runtime::{ComponentTree, TreeNode};
use semio_ui_locale::LocalizedLabel;
use semio_ui_layout::layout::WindowOptions;
use semio_plugin_ownership::sdk_fault::PluginAssemblyError;



/// 🌉️ Transfers the contract builder's fixed node owner to the runtime tree without a recursive
/// copy or a second uncensused tree allocation.
pub fn built_to_tree(node: BuiltNode) -> TreeNode {
    node
}

/// 🌉️ Transfers a complete fixed root into the runtime tree owner.
pub fn built_to_component_tree(node: BuiltNode) -> ComponentTree {
    ComponentTree::new(built_to_tree(node))
}

/// 🧩️ One numbered text leaf of a paged text carrier. The key is explicit rather than positional
/// because `try_build` stamps every unparented builder with the SAME `"#0"` fallback, which siblings
/// may not share.
// 🚫️async: E1 pure node construction consumed synchronously by `section_text_chunks` — see R9.
fn section_leaf(value: Label, index: usize, attributes: Option<UiFixedMap<UiText>>) -> UiAssemblyResult<BuiltNode> {
    let mut node = text(value).try_id(format!("c{index}")).map_err(|_| ui_assembly_error("section-chunk-id"))?.try_build().map_err(|_| ui_assembly_error("section-chunk-build"))?;
    if let (Some(attributes), Component::Text(props)) = (attributes, &mut node.component) {
        props.data_attributes = Some(attributes);
    }
    Ok(node)
}

/// 🧩️ Packs UTF-8 slices that each fit `UI_TEXT_MAX_BYTES` into ONE text node: the first slice is
/// `TextProps.value`, the rest ride as ascending `data_attributes` (`01`..`32`) so a leaf holds
/// `UI_TEXT_MAX_BYTES * (1 + UI_FIXED_LIST_ITEMS)` bytes without another tree node. A 512-byte
/// leaf per slice made Nakagin's instances lane ~112 nodes and the world surface one over
/// `UI_DOCUMENT_NODES`.
// 🚫️async: E1 pure in-memory projection consumed synchronously by `section_component_tree` — see R9.
fn section_text_chunks(payload: &str) -> UiAssemblyResult<Vec<BuiltNode>> {
    let pack = 1 + UI_FIXED_LIST_ITEMS;
    let mut slices = Vec::with_capacity(payload.len().div_ceil(UI_TEXT_MAX_BYTES).max(1));
    let mut start = 0;
    while start < payload.len() {
        let mut end = (start + UI_TEXT_MAX_BYTES).min(payload.len());
        while end > start && !payload.is_char_boundary(end) {
            end -= 1;
        }
        if end == start {
            return Err(ui_assembly_error("section-chunk-boundary"));
        }
        slices.push(payload[start..end].to_string());
        start = end;
    }
    if slices.is_empty() {
        slices.push(String::new());
    }
    let mut chunks = Vec::with_capacity(slices.len().div_ceil(pack));
    for pack_slices in slices.chunks(pack) {
        let Ok(value) = Label::try_from(pack_slices[0].clone()) else { return Err(ui_assembly_error("section-chunk-label")) };
        let mut attributes = UiFixedMap::default();
        for (offset, slice) in pack_slices.iter().enumerate().skip(1) {
            let Some(key) = UiText::try_from_str(&format!("{offset:02}")) else { return Err(ui_assembly_error("section-chunk-attr-key")) };
            let Some(attr) = UiText::try_from_str(slice) else { return Err(ui_assembly_error("section-chunk-attr")) };
            attributes.try_push(key, attr).map_err(|refusal| ui_assembly_error_because("section-chunk-attr", refusal))?;
        }
        chunks.push(section_leaf(value, chunks.len(), if attributes.is_empty() { None } else { Some(attributes) })?);
    }
    Ok(chunks)
}

/// 🪪️ Names one complete publication of a semantic input value.
pub fn input_value_body_key(value: &str) -> String {
    format!("framework.input.value.{}.{}", value.len(), semio_ui_scene::scene_lane_hash(value))
}

/// 🧱️ Bytes one packed text leaf always holds.
const TEXT_LEAF_BYTES: usize = (UI_TEXT_MAX_BYTES - 3) * (1 + UI_FIXED_LIST_ITEMS);

/// 🧱️ The `(key, text)` leaves of a layer payload: its record chunks, after a leaf of its own for the length header an
/// overlay wire carries, so a changed length leaves the records' chunks alone.
fn keyed_layer_chunks(payload: &str) -> Vec<(String, &str)> {
    let records = if payload.starts_with('[') { 0 } else { payload.find('\n').map_or(0, |end| end + 1) };
    let (header, body) = payload.split_at(records);
    let header = (!header.is_empty()).then(|| ("h".to_owned(), header));
    header.into_iter().chain(semio_ui_scene::canvas2d_layer_chunks(body, TEXT_LEAF_BYTES)).collect()
}

/// 🧱️ The carrier of canvas layers: one text leaf per record chunk, keyed by the chunk, so the retained reconciler
/// patches only the chunks an edit touched and reorders the rest by key. Its depth-first concatenation is `payload`.
pub fn keyed_layers_carrier(root_key: &str, payload: &str) -> UiAssemblyResult<BuiltNode> {
    keyed_carrier(root_key, keyed_layer_chunks(payload))
}

fn keyed_carrier(root_key: &str, chunks: Vec<(String, &str)>) -> UiAssemblyResult<BuiltNode> {
    let mut level = Vec::new();
    for (key, chunk) in chunks {
        let mut leaves = section_text_chunks(chunk)?;
        if leaves.len() != 1 { return Err(ui_assembly_error("section-chunk-boundary")); }
        let Some(mut leaf) = leaves.pop() else { return Err(ui_assembly_error("section-chunk-build")) };
        leaf.key = UiText::try_from_str(&key).ok_or_else(|| ui_assembly_error("section-chunk-id"))?;
        level.push(leaf);
    }
    carrier_root(root_key, level)
}

/// 📉️ Smallest average size of a content chunk.
const CONTENT_CHUNK_FLOOR: usize = 2048;
/// 🎯️ Chunks a lane payload stays near while its average can still grow.
const CONTENT_CHUNK_TARGET: usize = 16;
/// 🪟️ Bytes before a record end that decide whether a chunk ends there.
const CONTENT_CHUNK_WINDOW: usize = 32;

fn content_hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// ✂️ Selects UTF-8-safe lane slices. When one scalar exceeds the target capacity, that scalar forms its own slice. The usual resource capacities fit every scalar. See the shared fixture in `🧪️tests/🧩️lane-chunks`.
fn content_chunk_slices(payload: &str, capacity: usize) -> Vec<&str> {
    let bytes = payload.as_bytes();
    let capacity = capacity.max(1);
    let average = (payload.len() / CONTENT_CHUNK_TARGET).max(CONTENT_CHUNK_FLOOR).next_power_of_two().min(capacity / 4).max(1) as u64;
    let mut chunks = Vec::new();
    let (mut start, mut record) = (0, 0);
    for end in 1..=bytes.len() {
        let ends_record = matches!(bytes[end - 1], b'}' | b']');
        while end.saturating_sub(start) > capacity {
            let mut cut = if record > start { record } else { start + capacity };
            while !payload.is_char_boundary(cut) { cut -= 1; }
            if cut == start {
                cut += payload[start..].chars().next().expect("chunk start has text").len_utf8();
            }
            chunks.push(&payload[start..cut]);
            start = cut;
        }
        if !ends_record { continue; }
        let pick = content_hash(&bytes[end.saturating_sub(CONTENT_CHUNK_WINDOW)..end]).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32;
        if end > start && pick * average < ((end - record) as u64) << 32 {
            chunks.push(&payload[start..end]);
            start = end;
        }
        record = end;
    }
    if start < payload.len() || chunks.is_empty() { chunks.push(&payload[start..]); }
    chunks
}

/// ✂️ Cuts lane text into content-keyed chunks for retained reconciliation.
pub fn content_chunks(payload: &str, capacity: usize) -> Vec<(String, &str)> {
    let mut seen = std::collections::BTreeMap::<u64, usize>::new();
    content_chunk_slices(payload, capacity).into_iter().map(|chunk| {
        let hash = content_hash(chunk.as_bytes());
        let repeat = seen.entry(hash).or_insert(0);
        let key = if *repeat == 0 { format!("k{hash:016x}") } else { format!("k{hash:016x}.{repeat}") };
        *repeat += 1;
        (key, chunk)
    }).collect()
}

/// 🧱️ The carrier of a node graph lane: one text leaf per content chunk, so the retained reconciler sends only the chunks an edit touched.
pub fn keyed_content_carrier(root_key: &str, payload: &str) -> UiAssemblyResult<BuiltNode> {
    keyed_carrier(root_key, content_chunks(payload, TEXT_LEAF_BYTES))
}

/// 📏️ Upper bound on the record count of an owned carrier, including its root.
pub fn paged_text_carrier_nodes(payload: &str) -> usize {
    let width = (UI_TEXT_MAX_BYTES - 3) * (1 + UI_FIXED_LIST_ITEMS);
    let mut pages = payload.len().div_ceil(width).max(1);
    let mut nodes = 1 + pages;
    while pages > UI_BUILT_CHILDREN_MAX {
        pages = pages.div_ceil(UI_BUILT_CHILDREN_MAX);
        nodes += pages;
    }
    nodes
}

/// 🧩️ Builds ONE paged text carrier: a root container keyed by `root_key`, over a balanced
/// `UI_BUILT_CHILDREN_MAX`-ary tree of packed text leaves whose depth-first concatenation is
/// `payload`.
///
/// The payload rides as text rather than as a `Component::Extension`'s `UiValue` because
/// `UiValue`'s owned collections are capped at `UI_VALUE_MAX_ITEMS` entries each and are credited
/// against the ONE live arena page (`UI_VALUE_LIVE_PAGES`) the virtualised panel author needs — a
/// whole measures map would either fail admission or starve that author. Each leaf is still a
/// node so the reconciler pages it through `SURFACE_RECONCILE_PAGE_BYTES`, but packing
/// `data_attributes` keeps the node envelope `O(lanes + ceil(bytes / pack))` so a Nakagin-scale
/// world surface stays inside `UI_DOCUMENT_NODES`.
///
/// Two carriers share this one shape: a reserved refresh section (`section_component_tree`) and a
/// world-3d scene lane (`scene_surface`'s out-of-doc payloads). Both are bounded by their number
/// of packed pages, never by a fixed byte ceiling.
// 🚫️async: E1 pure in-memory projection called from `plugin_render_surface`'s locked instance — see R9.
pub fn paged_text_carrier(root_key: &str, payload: &str) -> UiAssemblyResult<BuiltNode> {
    carrier_root(root_key, section_text_chunks(payload)?)
}

/// ✅️ Marks the last packed scene page leaf with the exact number of payload leaves.
fn sealed_scene_page_carrier(root_key: &str, payload: &str) -> UiAssemblyResult<BuiltNode> {
    let mut leaves = section_text_chunks(payload)?;
    let seal = format!("{}{}", window_resource::WINDOW_RESOURCE_SCENE_PAGE_SEAL_PREFIX, leaves.len());
    let last = leaves.last_mut().ok_or_else(|| ui_assembly_error("scene-resource.empty-page"))?;
    last.key = UiText::try_from_str(&seal).ok_or_else(|| ui_assembly_error("scene-resource.page-seal"))?;
    carrier_root(root_key, leaves)
}

/// 🌳️ Roots `level` under `root_key`, nesting pages of at most `UI_BUILT_CHILDREN_MAX` children.
fn carrier_root(root_key: &str, mut level: Vec<BuiltNode>) -> UiAssemblyResult<BuiltNode> {
    let mut generation = 0usize;
    while level.len() > UI_BUILT_CHILDREN_MAX {
        let mut source = level.into_iter();
        let mut next = Vec::new();
        loop {
            let page: Vec<BuiltNode> = source.by_ref().take(UI_BUILT_CHILDREN_MAX).collect();
            if page.is_empty() {
                break;
            }
            let id = format!("p{generation}-{}", next.len());
            next.push(column().try_id(id).map_err(|_| ui_assembly_error("section-page-id"))?.try_children(page).map_err(|_| ui_assembly_error("section-page"))?.try_build().map_err(|_| ui_assembly_error("section-page-build"))?);
        }
        level = next;
        generation += 1;
    }
    column().try_id(root_key).map_err(|_| ui_assembly_error("section-root-id"))?.try_children(level).map_err(|_| ui_assembly_error("section-root"))?.try_build().map_err(|_| ui_assembly_error("section-root-build"))
}

/// 🖼️ Builds an accessible image with an inline or retained source URI.
pub fn image_with_source(id: &str, source: &str, alt: Label) -> UiAssemblyResult<BuiltNode> {
    if let Some(src) = UiText::try_from_str(source) {
        return image(src).alt(alt).try_id(id).map_err(|_| ui_assembly_error("image.id"))?
            .try_build().map_err(|_| ui_assembly_error("image.build"));
    }
    let key = format!("framework.ui.image.source.{}", semio_ui_scene::scene_lane_hash(source));
    image_with_retained_source(id, &key, source, alt)
}

fn image_with_retained_source(id: &str, key: &str, source: &str, alt: Label) -> UiAssemblyResult<BuiltNode> {
    let src = UiText::try_from_str(key).ok_or_else(|| ui_assembly_error("image.source-key"))?;
    let bytes = u32::try_from(source.len()).map_err(|_| ui_assembly_error("image.source-size"))?;
    let carrier = paged_text_carrier(key, source)?;
    image(src).alt(alt).try_id(id).map_err(|_| ui_assembly_error("image.id"))?
        .try_source_body(bytes, carrier).map_err(|_| ui_assembly_error("image.source-body"))?
        .try_build().map_err(|_| ui_assembly_error("image.build"))
}

fn borrowed_carrier_pack(slices: &mut Vec<String>, chunks: &mut Vec<BuiltNode>) -> UiAssemblyResult<()> {
    if slices.is_empty() { return Ok(()); }
    let value = Label::try_from(std::mem::take(&mut slices[0])).map_err(|_| ui_assembly_error("section-chunk-label"))?;
    let mut attributes = UiFixedMap::default();
    for (offset, slice) in slices.iter().enumerate().skip(1) {
        let key = UiText::try_from_str(&format!("{offset:02}")).ok_or_else(|| ui_assembly_error("section-chunk-attr-key"))?;
        let value = UiText::try_from_str(slice).ok_or_else(|| ui_assembly_error("section-chunk-attr"))?;
        attributes.try_push(key, value).map_err(|refusal| ui_assembly_error_because("section-chunk-attr", refusal))?;
    }
    chunks.push(section_leaf(value, chunks.len(), if attributes.is_empty() { None } else { Some(attributes) })?);
    slices.clear();
    Ok(())
}

fn borrowed_carrier_slice(partial: &mut String, slices: &mut Vec<String>, chunks: &mut Vec<BuiltNode>) -> UiAssemblyResult<()> {
    if partial.is_empty() { return Ok(()); }
    slices.push(std::mem::take(partial));
    if slices.len() == 1 + UI_FIXED_LIST_ITEMS { borrowed_carrier_pack(slices, chunks)?; }
    Ok(())
}

/// 🖼️ Builds an accessible image from borrowed UTF-8 chunks under a trusted source identity.
/// The caller must change `key` whenever the URI changes within the same surface session. One call accepts at most one window-resource page.
pub fn image_with_paged_source(id: &str, key: &str, source: &(dyn semio_framework_value::paged::Utf8Text + Sync), alt: Label) -> UiAssemblyResult<BuiltNode> {
    let size = source.text_bytes();
    let bytes = u32::try_from(size).map_err(|_| ui_assembly_error("image.source-size"))?;
    if bytes == 0 || size > window_resource::WINDOW_RESOURCE_PAGE_BYTES { return Err(ui_assembly_error("image.source-size")); }
    let src = UiText::try_from_str(key).ok_or_else(|| ui_assembly_error("image.source-key"))?;
    let mut partial = String::new();
    let mut slices = Vec::new();
    let mut chunks = Vec::new();
    let mut seen = 0usize;
    for index in 0..source.text_chunk_count() {
        let mut rest = source.text_chunk(index).ok_or_else(|| ui_assembly_error("image.source-chunk"))?;
        seen = seen.checked_add(rest.len()).filter(|length| *length <= size).ok_or_else(|| ui_assembly_error("image.source-size"))?;
        while !rest.is_empty() {
            let mut end = (UI_TEXT_MAX_BYTES - partial.len()).min(rest.len());
            while end > 0 && !rest.is_char_boundary(end) { end -= 1; }
            if end == 0 {
                if partial.is_empty() { return Err(ui_assembly_error("section-chunk-boundary")); }
                borrowed_carrier_slice(&mut partial, &mut slices, &mut chunks)?;
                continue;
            }
            partial.push_str(&rest[..end]);
            rest = &rest[end..];
            if partial.len() == UI_TEXT_MAX_BYTES { borrowed_carrier_slice(&mut partial, &mut slices, &mut chunks)?; }
        }
    }
    if seen != size { return Err(ui_assembly_error("image.source-size")); }
    borrowed_carrier_slice(&mut partial, &mut slices, &mut chunks)?;
    borrowed_carrier_pack(&mut slices, &mut chunks)?;
    let carrier = carrier_root(key, chunks)?;
    image(src).alt(alt).try_id(id).map_err(|_| ui_assembly_error("image.id"))?
        .try_source_body(bytes, carrier).map_err(|_| ui_assembly_error("image.source-body"))?
        .try_build().map_err(|_| ui_assembly_error("image.build"))
}

/// 🪟️ Addresses resource requests to the rendered body without changing the visible form page.
pub struct WindowResourceRequests<'a> {
    pub window_id: &'a str,
    pub body_key: &'a str,
    pub requests: &'a [semio_framework::TreeWindowRequest],
}

impl WindowResourceRequests<'_> {
    /// 📡️ Binds scene paging to a renderer that has advertised its page receiver on this body.
    pub fn scene<'a>(view: &'a semio_framework::ViewModel, body_key: &'a str) -> Option<WindowResourceRequests<'a>> {
        let window_id = view.window_id.as_deref()?;
        view.tree_windows.iter().any(|request| request.body_key == body_key
            && request.node_key == window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY
            && request.open.is_none() && request.offset <= window_resource::WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET && request.rows == 0)
            .then_some(WindowResourceRequests { window_id, body_key, requests: &view.tree_windows })
    }

    /// 🤝️ Whether the receiver of this body also asks for content.
    pub fn receives_content(&self) -> bool {
        self.requests.iter().any(|request| request.body_key == self.body_key && request.node_key == window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY && request.offset == window_resource::WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET)
    }

    fn paged(source: &str, inline_carrier_nodes: usize) -> bool {
        source.starts_with("data:image/") && source.len() <= window_resource::WINDOW_RESOURCE_MAX_BYTES
            && paged_text_carrier_nodes(source) > inline_carrier_nodes
    }

    /// 📮️ These requests with a first-page request added for every part of the content `references` of the surface `surface_id`, so content a publication names for the first time arrives with it.
    pub fn with_content_pushed<'r>(&self, surface_id: &str, references: impl IntoIterator<Item = &'r str>) -> Vec<semio_framework::TreeWindowRequest> {
        let owner = window_resource::WindowResource::owner_digest(self.window_id, &format!("{surface_id}/{}", window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY));
        let mut asked = self.requests.to_vec();
        for part in references.into_iter().flat_map(|reference| reference.split('+')) {
            let Some((digest, bytes)) = part.split_once('.') else { continue };
            let (Ok(digest), Ok(bytes)) = (u64::from_str_radix(digest, 16), bytes.parse()) else { continue };
            let node_key = window_resource::WindowResource { owner, digest, bytes }.request_key();
            if !asked.iter().any(|request| request.body_key == self.body_key && request.node_key == node_key) {
                asked.push(semio_framework::TreeWindowRequest { body_key: self.body_key.to_owned(), node_key, open: None, offset: 1, rows: 1 });
            }
        }
        asked
    }

    /// 📏️ Bounds the retained nodes owned by this image's pending page.
    pub fn image_body_nodes(source: &str) -> usize {
        Self::image_body_nodes_up_to(source, TREE_WINDOW_BODY_NODE_BUDGET - 3)
    }

    /// 📐️ Prices the retained carrier with the caller's stable inline-node allowance.
    pub fn image_body_nodes_up_to(source: &str, inline_carrier_nodes: usize) -> usize {
        if UiText::try_from_str(source).is_some() { return 0; }
        if !Self::paged(source, inline_carrier_nodes) { return paged_text_carrier_nodes(source); }
        Self::image_page_nodes()
    }

    /// 📄️ Maximum carrier records belonging to one exact resource page.
    pub fn image_page_nodes() -> usize {
        let leaf_width = (UI_TEXT_MAX_BYTES - 3) * (1 + UI_FIXED_LIST_ITEMS);
        1 + (window_resource::WINDOW_RESOURCE_PAGE_BYTES + 3).div_ceil(leaf_width)
    }

    /// 🖼️ Publishes an exact revision-bound image page for the requested window.
    pub fn image(&self, id: &str, source: &str, alt: Label) -> UiAssemblyResult<BuiltNode> {
        self.image_up_to(id, source, alt, TREE_WINDOW_BODY_NODE_BUDGET - 3)
    }

    /// 🎞️ Chooses the inline carrier or a resource page using a stable caller allowance.
    pub fn image_up_to(&self, id: &str, source: &str, alt: Label, inline_carrier_nodes: usize) -> UiAssemblyResult<BuiltNode> {
        if !Self::paged(source, inline_carrier_nodes) { return image_with_source(id, source, alt); }
        let resource = window_resource::WindowResource::new(self.window_id, id, source).ok_or_else(|| ui_assembly_error("image.source-size"))?;
        let key = resource.request_key();
        let index = self.requests.iter().find(|request| request.body_key == self.body_key && request.node_key == key && request.open.is_none() && request.rows == 1)
            .map_or(1, |request| request.offset.clamp(1, resource.pages()));
        let page = window_resource::WindowResourcePage { resource, index };
        image_with_retained_source(id, &page.key(), page.text(source).ok_or_else(|| ui_assembly_error("image.source-page"))?, alt)
    }
}

/// 🧩️ Builds one reserved refresh section's retained surface tree — [`paged_text_carrier`] rooted
/// at the section's own reserved body key.
// 🚫️async: E1 pure in-memory projection called from `plugin_render_surface`'s locked instance — see R9.
pub fn section_component_tree(section: semio_framework::UiRefreshSection, payload: &str) -> UiAssemblyResult<ComponentTree> {
    paged_text_carrier(section.body_key(), payload).map(built_to_component_tree)
}

/// 🎬️ Encodes a typed product scene behind the semantic surface contract: the scene's SPINE inside
/// the fixed-capacity `SurfaceProps.doc`, and every payload lane the scene declares
/// (`SceneDoc::split_lanes`) beside it as its own [`paged_text_carrier`] child of the surface node.
/// An overlay lane (`SceneDoc::overlay_lane`) publishes its self-describing `SceneDoc::carrier_text` instead of the raw payload and is never resource-paged.
///
/// A scene that declares no lanes (the default — a bounded per-frame descriptor like
/// `Canvas2dScene`) still publishes exactly one childless surface node, byte-identical to what
/// this produced before lanes existed. A scene that does declare them (`World3dScene`) is bounded
/// by its number of carrier pages instead of by `UI_FIXED_BYTES` — which is what a 57 281-byte
/// Nakagin world needs, since the 32 KiB `UiFixedBytes` doc cannot page and refused it outright.
///
/// ♿️ A canvas paints into a texture with no accessible children, so `name` (localized by the caller, see [`surface_name`])
/// is the only thing assistive technology learns about it and is required; `description` is optional.
pub fn scene_surface<T: semio_ui_scene::SceneDoc>(id: &str, kind: SurfaceKind, scene: &T, name: &str, description: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let (spine, lanes) = scene.split_lanes();
    scene_surface_from_lanes(id, kind, spine, lanes, name, description)
}

/// 📦️ Publishes a newly built scene by moving its lanes into carriers without cloning the source scene.
pub fn scene_surface_owned<T: semio_ui_scene::SceneDoc>(id: &str, kind: SurfaceKind, scene: T, name: &str, description: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let (spine, lanes) = scene.into_lanes();
    scene_surface_from_lanes(id, kind, spine, lanes, name, description)
}

fn scene_surface_from_lanes<T: semio_ui_scene::SceneDoc>(id: &str, kind: SurfaceKind, spine: T, lanes: Vec<semio_ui_scene::SceneLanePayload>, name: &str, description: Option<&str>) -> UiAssemblyResult<BuiltNode> {
    let props = semio_ui_scene::encode(kind, &spine).map_err(|error| ui_assembly_error_because("scene-surface.encode", error))?;
    let layers = semio_ui_scene::Canvas2dSceneLane::Layers.body_key();
    let overlay = semio_ui_scene::Canvas2dSceneLane::OverlayLayers.body_key();
    let carriers = lanes.into_iter().map(|lane| {
        let carry = if lane.key == layers || lane.key == overlay {
            keyed_layers_carrier
        } else if lane.key.starts_with(NODE_GRAPH_LANE_PREFIX) {
            keyed_content_carrier
        } else {
            paged_text_carrier
        };
        carry(lane.key, &T::carrier_text(lane.key, lane.payload))
    }).collect::<UiAssemblyResult<Vec<BuiltNode>>>()?;
    let surface = surface(props).try_id(id).map_err(|_| ui_assembly_error("scene-surface.id"))?.try_label(name).map_err(|_| ui_assembly_error("scene-surface.label"))?;
    let surface = match description {
        Some(description) => surface.try_describe(description).map_err(|_| ui_assembly_error("scene-surface.description"))?,
        None => surface,
    };
    surface.try_children(carriers).map_err(|_| ui_assembly_error("scene-surface.lanes"))?.try_build().map_err(|_| ui_assembly_error("scene-surface.build"))
}

/// 🕸️ The body keys of the node graph lanes start with this.
const NODE_GRAPH_LANE_PREFIX: &str = "framework.scene.nodeGraph.";

/// 🪶️ [`scene_surface`] of a scene whose lanes all travel inline, or `None` when it would overdraw one publication's node, item or byte credits; the producer then shows a coarser scene.
pub fn scene_surface_within_credits<T: semio_ui_scene::SceneDoc>(id: &str, kind: SurfaceKind, scene: &T, name: &str, description: Option<&str>) -> UiAssemblyResult<Option<BuiltNode>> {
    let surface = scene_surface(id, kind, scene, name, description)?;
    let usage = surface_usage(&surface)?;
    if usage.nodes + trace_reserve(T::SCHEMA)?.nodes > TREE_WINDOW_BODY_NODE_BUDGET || !SceneRoom::new(T::SCHEMA)?.fits(usage) { return Ok(None); }
    Ok(Some(surface))
}

/// 🚧️ [`scene_surface`] of a scene that is the whole body of its window, or `None` when the retained reconciler could refuse it for its node, item or byte limit; the producer then tells the person instead of publishing a surface that never arrives. A payload too large to fit the node limit is refused without being built.
pub fn scene_surface_within_limits<T: semio_ui_scene::SceneDoc>(id: &str, kind: SurfaceKind, scene: &T, name: &str, description: Option<&str>) -> UiAssemblyResult<Option<BuiltNode>> {
    let limits = semio_ui_runtime::SurfaceReconcileLimits::default();
    let (spine, lanes) = scene.split_lanes();
    if 1 + lanes.iter().map(|lane| paged_text_carrier_nodes(&lane.payload)).sum::<usize>() > limits.max_nodes { return Ok(None); }
    let surface = scene_surface_from_lanes(id, kind, spine, lanes, name, description)?;
    let mut usage = surface_usage(&surface)?;
    let reserve = trace_reserve(T::SCHEMA)?;
    if !usage.include(reserve.nodes, reserve.items, reserve.bytes) || !usage.fits(limits) { return Ok(None); }
    Ok(Some(surface))
}

const CONTENT_MEMBER: &str = "\"content\":\"";

/// 🧩️ The content-addressed texts a scene's meshes lane names as `"content":"<reference>"`, each held once and shared by reference with the caller. A reference is one `<digest>.<bytes>` key, or several joined by `+` for a text beyond one resource.
#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
pub struct SceneContent<S = std::sync::Arc<str>> {
    references: std::collections::BTreeMap<String, S>,
    resources: std::collections::BTreeMap<String, SceneContentSpan<S>>,
}

#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
struct SceneContentSpan<S> {
    text: S,
    start: usize,
    end: usize,
    references: usize,
}

impl<S> Default for SceneContent<S> {
    fn default() -> Self { Self { references: Default::default(), resources: Default::default() } }
}

fn content_reference(text: &str) -> String {
    let mut keys = Vec::new();
    let mut start = 0;
    while start < text.len() {
        let mut end = (start + window_resource::WINDOW_RESOURCE_MAX_BYTES).min(text.len());
        while !text.is_char_boundary(end) { end -= 1; }
        keys.push(window_resource::window_content_key(&text[start..end]));
        start = end;
    }
    keys.join("+")
}

impl<S: Clone + AsRef<str>> SceneContent<S> {
    /// ➕️ Registers `text` and returns the reference the lane entry carries.
    pub fn insert(&mut self, text: S) -> UiAssemblyResult<String> {
        let key = content_reference(text.as_ref());
        self.register(key.clone(), text)?;
        Ok(key)
    }

    /// ♻️ [`Self::insert`] with the reference an earlier insert of the same text returned, without hashing it again. Debug and test builds verify it.
    pub fn insert_keyed(&mut self, key: String, text: S) -> UiAssemblyResult<()> {
        debug_assert_eq!(key, content_reference(text.as_ref()), "content reference of another text");
        self.register(key, text)
    }

    fn register(&mut self, reference: String, text: S) -> UiAssemblyResult<()> {
        if let Some(known) = self.references.get(&reference) {
            return if known.as_ref() == text.as_ref() { Ok(()) } else { Err(ui_assembly_error("scene-content.reference-collision")) };
        }
        let mut start = 0usize;
        let mut spans = Vec::new();
        for key in reference.split('+') {
            let bytes = key.rsplit_once('.').and_then(|(_, bytes)| bytes.parse::<usize>().ok()).filter(|bytes| *bytes > 0).ok_or_else(|| ui_assembly_error("scene-content.reference"))?;
            let end = start.checked_add(bytes).filter(|end| text.as_ref().is_char_boundary(*end)).ok_or_else(|| ui_assembly_error("scene-content.extent"))?;
            if self.get(key).is_some_and(|known| known != &text.as_ref()[start..end]) {
                return Err(ui_assembly_error("scene-content.resource-collision"));
            }
            spans.push((key, start, end));
            start = end;
        }
        if start != text.as_ref().len() { return Err(ui_assembly_error("scene-content.extent")); }
        for (key, start, end) in spans {
            let span = self.resources.entry(key.to_owned()).or_insert_with(|| SceneContentSpan {
                text: text.clone(), start, end, references: 0,
            });
            span.references += 1;
        }
        self.references.insert(reference, text);
        Ok(())
    }

    pub fn is_empty(&self) -> bool { self.references.is_empty() }

    /// 📇️ Every reference held.
    pub fn references(&self) -> impl Iterator<Item = &str> {
        self.references.keys().map(String::as_str)
    }

    /// ➖️ Forgets the text of `reference`.
    pub fn remove(&mut self, reference: &str) {
        if self.references.remove(reference).is_some() {
            for key in reference.split('+') {
                if let Some(span) = self.resources.get_mut(key) {
                    span.references -= 1;
                    if span.references == 0 { self.resources.remove(key); }
                }
            }
        }
    }

    fn bytes(&self) -> usize { self.references.values().map(|text| text.as_ref().len()).sum() }

    fn get(&self, key: &str) -> Option<&str> {
        self.resources.get(key).and_then(|span| span.text.as_ref().get(span.start..span.end))
    }

    /// 🫳️ `lane` with every held reference replaced by its text as `"data"`, for a receiver that asks for no content.
    fn inline(&self, lane: &str) -> String {
        let mut out = String::with_capacity(lane.len() + self.bytes());
        let mut rest = lane;
        while let Some(at) = rest.find(CONTENT_MEMBER) {
            let value = &rest[at + CONTENT_MEMBER.len()..];
            let held = value.split_once('"').and_then(|(reference, tail)| self.references.get(reference).map(|text| (text, tail)));
            out.push_str(&rest[..at]);
            match held {
                Some((text, tail)) => {
                    out.push_str("\"data\":");
                    out.push_str(text.as_ref());
                    rest = tail;
                }
                None => {
                    out.push_str(CONTENT_MEMBER);
                    rest = value;
                }
            }
        }
        out.push_str(rest);
        out
    }

    /// 🚚️ The frames answering the content requests of one surface, in request order: `<page key> <bytes>\n<page>` for every page that still fits `capacity` (the first always), `<resource key> gone\n` for a key this scene does not hold.
    fn frames(&self, surface_id: &str, requests: &WindowResourceRequests<'_>, capacity: usize) -> UiAssemblyResult<String> {
        let owner = window_resource::WindowResource::owner_digest(requests.window_id, &format!("{surface_id}/{}", window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY));
        let mut out = String::new();
        for request in requests.requests.iter().filter(|request| request.body_key == requests.body_key && request.open.is_none() && request.rows == 1) {
            let Some(resource) = window_resource::WindowResource::parse_request_key(&request.node_key).filter(|resource| resource.owner == owner) else { continue };
            let Some(text) = self.get(&format!("{:016x}.{}", resource.digest, resource.bytes)) else {
                out.push_str(&request.node_key);
                out.push_str(" gone\n");
                continue;
            };
            for index in request.offset.clamp(1, resource.pages())..=resource.pages() {
                let page = window_resource::WindowResourcePage { resource, index };
                let text = page.text(text).ok_or_else(|| ui_assembly_error("scene-content.page"))?;
                if !out.is_empty() && out.len() + text.len() > capacity { break; }
                out.push_str(&format!("{} {}\n", page.key(), text.len()));
                out.push_str(text);
            }
        }
        Ok(out)
    }
}

#[path="native-scene-lane.rs"]
mod native_scene_lane;
pub use semio_ui_contract::window_resource::WindowResource;
pub use semio_framework_job_native_decode::OriginalNativeDecodeOutcome;
pub use semio_framework_pack_json_output_receiving::{OriginalJsonOutputClose,OriginalJsonOutputOutcome};
pub use native_scene_lane::{OriginalScenePagedText,OriginalSceneLaneCopy,OriginalSceneLaneDigest,OriginalSceneResourceCursor,OriginalSceneRecordGrammar,OriginalSceneGrammarStep,OriginalSceneGrammarClose,OriginalSceneLane,OriginalSceneLaneRead,OriginalSceneRecord,OriginalSceneRecordMeshMatch,OriginalSceneInstanceRecordReceipt,OriginalSceneInstanceLaneProof,OriginalSceneInstanceLaneWitness,OriginalSceneInstanceProofStep,OriginalSceneRecordFrames,OriginalSceneRecordSpan,OriginalSceneRecordStep};

/// 🧊️ One scene split for one window: the lane-free spine, every lane and the exact resource segment of each, derived once so consecutive page requests of one scene pay for the requested page only (the split clones, serialises and hashes the whole lane, seconds for a 6.7 MB document).
pub struct PreparedScenePages<T: semio_ui_scene::SceneDoc, S = std::sync::Arc<str>> {
    id: String,
    window_id: String,
    spine: T,
    lanes: Vec<(&'static str, String)>,
    segments: Vec<SceneResourceSegment>,
    content: SceneContent<S>,
    inlined: std::sync::OnceLock<Box<PreparedScenePages<T, S>>>,
}

struct SceneResourceSegment {
    lane: usize,
    start: usize,
    end: usize,
    resource: window_resource::WindowResource,
}

impl<T: semio_ui_scene::SceneDoc, S: Clone + AsRef<str>> PreparedScenePages<T, S> {
    /// 🪟️ The window these pages were hashed for.
    pub fn window_id(&self) -> &str { &self.window_id }

    /// 📏️ Total bytes of every lane and content.
    pub fn payload_bytes(&self) -> usize { self.lanes.iter().map(|(_, payload)| payload.len()).sum::<usize>() + self.content.bytes() }

    /// 🫳️ These pages with their content inlined into the lanes, built once for a receiver that asks for no content.
    fn inlined(&self) -> UiAssemblyResult<&Self> {
        if let Some(pages) = self.inlined.get() { return Ok(pages); }
        let mut scene = self.spine.clone();
        for (key, payload) in &self.lanes {
            let text = if payload.contains(CONTENT_MEMBER) { self.content.inline(payload) } else { payload.clone() };
            if !scene.merge_carrier(key, &text) { return Err(ui_assembly_error("scene-content.inline")); }
        }
        let pages = Box::new(prepare_scene_pages_typed(&self.id, scene, &self.window_id)?);
        Ok(self.inlined.get_or_init(|| pages))
    }
}

fn scene_overhead(lanes: &[(&'static str, String)]) -> usize {
    1 + lanes.len() + lanes.iter().filter(|(_, payload)| payload.is_empty()).count() + WindowResourceRequests::image_page_nodes()
}

/// 🧊️ Splits `scene` once, moving every lane payload out of it, and hashes every resource segment for `window_id`; see [`scene_surface_from_pages`].
/// A lane longer than a page is cut where [`content_chunks`] cuts it, so an edit leaves every segment it did not touch as it
/// was and a receiver that kept that text does not ask for it again.
pub fn prepare_scene_pages<T: semio_ui_scene::SceneDoc>(id: &str, scene: T, window_id: &str) -> UiAssemblyResult<PreparedScenePages<T>> {
    prepare_scene_pages_typed(id, scene, window_id)
}

fn prepare_scene_pages_typed<T: semio_ui_scene::SceneDoc, S>(id: &str, scene: T, window_id: &str) -> UiAssemblyResult<PreparedScenePages<T, S>> {
    let (spine, split) = scene.into_lanes();
    let lanes: Vec<(&'static str, String)> = split.into_iter().map(|lane| (lane.key, T::carrier_text(lane.key, lane.payload))).collect();
    let resource_limit = TREE_WINDOW_BODY_NODE_BUDGET.checked_sub(scene_overhead(&lanes)).ok_or_else(|| ui_assembly_error("scene-resource.metadata-capacity"))?;
    let mut segments = Vec::new();
    for (lane_index, (key, payload)) in lanes.iter().enumerate() {
        if T::overlay_lane(key) || payload.is_empty() { continue; }
        let parts = if payload.len() > window_resource::WINDOW_RESOURCE_PAGE_BYTES { content_chunks(payload, window_resource::WINDOW_RESOURCE_MAX_BYTES).into_iter().map(|(_, part)| part).collect() } else { vec![payload.as_str()] };
        let mut start = 0;
        for (segment, part) in parts.into_iter().enumerate() {
            if segments.len() >= resource_limit || segment >= UI_BUILT_CHILDREN_MAX {
                return Err(ui_assembly_error("scene-resource.metadata-capacity"));
            }
            let end = start + part.len();
            let owner = format!("{id}/{key}/{segment}");
            let resource = window_resource::WindowResource::new(window_id, &owner, part).ok_or_else(|| ui_assembly_error("scene-resource.size"))?;
            segments.push(SceneResourceSegment { lane: lane_index, start, end, resource });
            start = end;
        }
    }
    Ok(PreparedScenePages { id: id.to_owned(), window_id: window_id.to_owned(), spine, lanes, segments, content: SceneContent::default(), inlined: std::sync::OnceLock::new() })
}

/// 🧩️ [`prepare_scene_pages`] of a scene whose meshes lane names `content`: a receiver that asks for content gets each text on request, any other gets it inline.
pub fn prepare_scene_pages_with_content<T: semio_ui_scene::SceneDoc, S: Clone + AsRef<str>>(id: &str, scene: T, content: SceneContent<S>, window_id: &str) -> UiAssemblyResult<PreparedScenePages<T, S>> {
    Ok(PreparedScenePages { content, ..prepare_scene_pages_typed(id, scene, window_id)? })
}

/// 🚚️ Publishes one bounded resource page across all scene lanes for an addressed window.
pub fn scene_surface_with_resources<T: semio_ui_scene::SceneDoc>(id: &str, kind: SurfaceKind, scene: T, name: &str, description: Option<&str>, requests: &WindowResourceRequests<'_>) -> UiAssemblyResult<BuiltNode> {
    scene_surface_from_pages(id, kind, &prepare_scene_pages(id, scene, requests.window_id)?, name, description, requests)
}

/// 🧮️ How often the [`ScenePageSlots`] of one owner kept newly built pages and how often a render reused them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScenePageCensus {
    pub built: u64,
    pub reused: u64,
}

/// 🗃️ At most one [`PreparedScenePages`] per window, each kept for as long as its key, which names everything the scene depends on, stays equal. An app instance's operation owner holds it, so the pages are dropped with the instance.
pub struct ScenePageSlots<K, T: semio_ui_scene::SceneDoc> {
    slots: std::collections::BTreeMap<String, (K, std::sync::Arc<PreparedScenePages<T>>)>,
    census: ScenePageCensus,
}

impl<K, T: semio_ui_scene::SceneDoc> Default for ScenePageSlots<K, T> {
    fn default() -> Self { Self { slots: std::collections::BTreeMap::new(), census: ScenePageCensus::default() } }
}

impl<K: PartialEq, T: semio_ui_scene::SceneDoc> ScenePageSlots<K, T> {
    /// 🎯️ The pages of `window` when they were kept for `key`; any other pages of the window are dropped here, before their successor is built.
    pub fn reuse(&mut self, window: &str, key: Option<&K>) -> Option<std::sync::Arc<PreparedScenePages<T>>> {
        match self.slots.get(window) {
            Some((kept, pages)) if Some(kept) == key => {
                self.census.reused += 1;
                Some(pages.clone())
            }
            _ => {
                self.slots.remove(window);
                None
            }
        }
    }

    pub fn keep(&mut self, window: &str, key: K, pages: std::sync::Arc<PreparedScenePages<T>>) {
        self.census.built += 1;
        self.slots.insert(window.to_owned(), (key, pages));
    }

    pub fn census(&self) -> ScenePageCensus { self.census }

    pub fn is_empty(&self) -> bool { self.slots.is_empty() }

    pub fn clear(&mut self) { self.slots.clear(); }
}

/// ♻️ The pages of `window` for `key`: the ones kept when the key still holds, else the ones `build` makes, then kept. `lend` hands the owner's slots to its argument, or does nothing while the owner is busy or absent, and the pages are built without being kept. No key means the scene has no sound identity: it is built every time and nothing stays kept.
pub fn scene_pages_once<K: PartialEq, T: semio_ui_scene::SceneDoc>(lend: impl Fn(&mut dyn FnMut(&mut ScenePageSlots<K, T>)), window: &str, key: Option<K>, build: impl FnOnce() -> UiAssemblyResult<PreparedScenePages<T>>) -> UiAssemblyResult<std::sync::Arc<PreparedScenePages<T>>> {
    let mut hit = None;
    lend(&mut |slots| hit = slots.reuse(window, key.as_ref()));
    if let Some(pages) = hit { return Ok(pages); }
    let pages = std::sync::Arc::new(build()?);
    let mut key = key;
    lend(&mut |slots| if let Some(key) = key.take() { slots.keep(window, key, pages.clone()) });
    Ok(pages)
}

/// 🚚️ Publishes the page `requests` ask for from scene pages prepared once ([`prepare_scene_pages`]); refuses pages prepared for another surface or window.
pub fn scene_surface_from_pages<T: semio_ui_scene::SceneDoc, S: Clone + AsRef<str>>(id: &str, kind: SurfaceKind, pages: &PreparedScenePages<T, S>, name: &str, description: Option<&str>, requests: &WindowResourceRequests<'_>) -> UiAssemblyResult<BuiltNode> {
    scene_surface_from_pages_with_inline(id, kind, pages, name, description, requests, None, |_| None)
}

/// ♿️ Publishes a bounded current outline beside retained Canvas2d geometry prepared without an outline.
pub fn canvas2d_surface_from_pages_with_outline(id: &str, pages: &PreparedScenePages<semio_ui_scene::Canvas2dScene>, name: &str, description: Option<&str>, outline: Option<&str>, requests: &WindowResourceRequests<'_>) -> UiAssemblyResult<BuiltNode> {
    let lane = semio_ui_scene::Canvas2dSceneLane::SelectionOutline;
    if pages.lanes.iter().any(|(key, _)| *key == lane.body_key()) {
        return Err(ui_assembly_error("scene-resource.duplicate-outline"));
    }
    if outline.is_some_and(|text| text.len() > window_resource::WINDOW_RESOURCE_PAGE_BYTES) {
        return Err(ui_assembly_error("scene-resource.outline-size"));
    }
    scene_surface_from_pages_with_inline(id, SurfaceKind::Canvas2d, pages, name, description, requests, None, |spine| {
        let payload = outline?;
        let mut spine = spine.clone();
        spine.lanes.push(semio_ui_scene::SceneLaneRef {
            lane: lane.name().to_owned(), bytes: payload.len() as u32, hash: semio_ui_scene::scene_lane_hash(payload),
        });
        Some((spine, lane.body_key(), payload))
    })
}

fn active_scene_resource(requests: &WindowResourceRequests<'_>, mut locate: impl FnMut(window_resource::WindowResource) -> Option<usize>) -> Option<(usize, u32, u32)> {
    requests.requests.iter().enumerate()
        .filter(|(_, request)| request.body_key == requests.body_key && request.open.is_none() && request.rows == 1)
        .filter_map(|(order, request)| {
            let attempt = window_resource::WindowResourceAttempt::parse_request_key(&request.node_key)?;
            Some((order, (locate(attempt.resource)?, request.offset, attempt.generation)))
        })
        .max_by_key(|(order, (_, _, generation))| (*generation, std::cmp::Reverse(*order)))
        .map(|(_, selected)| selected)
}

fn scene_surface_from_pages_with_inline<'a, T: semio_ui_scene::SceneDoc, S: Clone + AsRef<str>>(id: &str, kind: SurfaceKind, pages: &PreparedScenePages<T, S>, name: &str, description: Option<&str>, requests: &WindowResourceRequests<'_>, requested_content: Option<&SceneContent<S>>, inline_lane: impl FnOnce(&T) -> Option<(T, &'static str, &'a str)>) -> UiAssemblyResult<BuiltNode> {
    if pages.id != id || pages.window_id != requests.window_id { return Err(ui_assembly_error("scene-resource.prepared-owner")); }
    let pages = if pages.content.is_empty() || requests.receives_content() { pages } else { pages.inlined()? };
    let content = requested_content.unwrap_or(&pages.content);
    let (lanes, segments) = (&pages.lanes, &pages.segments);
    let supplied = inline_lane(&pages.spine);
    let spine = supplied.as_ref().map(|(spine, _, _)| spine).unwrap_or(&pages.spine);
    let supplied_nodes = supplied.as_ref().map_or(0, |(_, _, payload)| paged_text_carrier_nodes(payload));
    let props = semio_ui_scene::encode(kind, spine).map_err(|error| ui_assembly_error_because("scene-surface.encode", error))?;
    let resource_limit = TREE_WINDOW_BODY_NODE_BUDGET.checked_sub(scene_overhead(lanes) + supplied_nodes)
        .filter(|limit| *limit >= segments.len()).ok_or_else(|| ui_assembly_error("scene-resource.metadata-capacity"))?;
    let mut inline = vec![false; lanes.len()];
    let mut remaining = (resource_limit - segments.len()).min(WindowResourceRequests::image_page_nodes());
    let mut room = SceneRoom::new(T::SCHEMA)?;
    room.spend(surface_usage(&surface(semio_ui_scene::encode(kind, spine).map_err(|error| ui_assembly_error_because("scene-surface.encode", error))?).try_id(id).map_err(|_| ui_assembly_error("scene-surface.id"))?.try_build().map_err(|_| ui_assembly_error("scene-surface.build"))?)?);
    let content_page = if requests.receives_content() && !content.is_empty() { page_usage()? } else { Default::default() };
    room.spend(content_page);
    if !segments.is_empty() { room.spend(page_usage()?); }
    for (index, (_, payload)) in lanes.iter().enumerate().filter(|(_, (key, _))| T::overlay_lane(key)) {
        remaining = remaining.checked_sub(paged_text_carrier_nodes(payload).saturating_sub(1)).ok_or_else(|| ui_assembly_error("scene-resource.metadata-capacity"))?;
        inline[index] = true;
        room.spend(surface_usage(&paged_text_carrier("overlay", payload)?)?);
    }
    let mut carriers = Vec::new();
    if let Some((_, key, payload)) = supplied {
        let carrier = paged_text_carrier(key, payload)?;
        let usage = semio_ui_runtime::surface_subtree_usage(&carrier).map_err(|fault| ui_assembly_error_because("scene-resource.census", format!("{fault:?}")))?;
        if !room.fits(usage) { return Err(ui_assembly_error("scene-resource.outline-capacity")); }
        room.spend(usage);
        carriers.push(carrier);
    }
    let mut candidates: Vec<_> = lanes.iter().enumerate().filter(|(index, (_, payload))| !inline[*index] && !payload.is_empty()).map(|(index, (_, payload))| {
        let owned = segments.iter().filter(|segment| segment.lane == index).count();
        (paged_text_carrier_nodes(payload).saturating_sub(1 + owned), index)
    }).collect();
    candidates.sort_unstable();
    for (cost, index) in candidates {
        if cost > remaining { continue; }
        let (key, payload) = &lanes[index];
        let usage = surface_usage(&paged_text_carrier(key, payload)?)?;
        if room.fits(usage) { inline[index] = true; remaining -= cost; room.spend(usage); }
    }
    let paged = |lane: usize| !inline[lane];
    let active = active_scene_resource(requests, |resource| segments.iter().position(|segment| paged(segment.lane) && segment.resource == resource))
        .or_else(|| segments.iter().position(|segment| paged(segment.lane)).map(|index| (index, 1, 0)));
    for (lane_index, (key, payload)) in lanes.iter().enumerate() {
        if payload.is_empty() || inline[lane_index] {
            let manifest = *key == semio_ui_scene::Canvas2dSceneLane::Layers.body_key() && payload.starts_with("[{\"id\":\"chunk:");
            carriers.push(if manifest { keyed_layers_carrier(key, payload)? } else { paged_text_carrier(key, payload)? });
            continue;
        }
        let mut children = Vec::new();
        for (index, segment) in segments.iter().enumerate().filter(|(_, segment)| segment.lane == lane_index) {
            let selected = active.filter(|(current, _, _)| *current == index);
            let (_, offset, generation) = selected.unwrap_or((index, 1, 0));
            let page = window_resource::WindowResourcePage { resource: segment.resource, index: offset.clamp(1, segment.resource.pages()) };
            let child = if selected.is_some() {
                let key = window_resource::WindowResourceAttempt { resource: page.resource, generation }.page_key(page.index);
                sealed_scene_page_carrier(&key, page.text(&payload[segment.start..segment.end]).ok_or_else(|| ui_assembly_error("scene-resource.page"))?)?
            } else {
                column().try_id(page.key()).map_err(|_| ui_assembly_error("scene-resource.id"))?.try_build().map_err(|_| ui_assembly_error("scene-resource.build"))?
            };
            children.push(child);
        }
        carriers.push(column().try_id(*key).map_err(|_| ui_assembly_error("scene-resource.lane"))?.try_children(children).map_err(|_| ui_assembly_error("scene-resource.segments"))?.try_build().map_err(|_| ui_assembly_error("scene-resource.build"))?);
    }
    if requests.receives_content() {
        room.release(content_page);
        carriers.extend(content_carrier(content, id, requests, &carriers, room, trace_reserve(T::SCHEMA)?.nodes)?);
    }
    let surface = surface(props).try_id(id).map_err(|_| ui_assembly_error("scene-surface.id"))?.try_label(name).map_err(|_| ui_assembly_error("scene-surface.label"))?;
    let surface = match description { Some(description) => surface.try_describe(description).map_err(|_| ui_assembly_error("scene-surface.description"))?, None => surface };
    surface.try_children(carriers).map_err(|_| ui_assembly_error("scene-surface.lanes"))?.try_build().map_err(|_| ui_assembly_error("scene-surface.build"))
}

/// 📼️ Longest trace lane text the host appends to a scene surface after its window has rendered it: one full delta, base64url encoded.
pub const TOOL_RUN_TRACE_LANE_TEXT_BYTES: usize = semio_framework_tool_run::TOOL_RUN_TRACE_PAGE_BYTES_MAX.div_ceil(3) * 4;

/// 📎️ What the trace lane of a scene of `schema` may charge beside the lanes its window publishes; nothing for a scene without that lane.
fn trace_reserve(schema: &str) -> UiAssemblyResult<semio_ui_runtime::SurfaceReconcileUsage> {
    if ![<semio_ui_scene::World3dScene as semio_ui_scene::SceneDoc>::SCHEMA, <semio_ui_scene::Canvas2dScene as semio_ui_scene::SceneDoc>::SCHEMA, <semio_ui_scene::Board2dScene as semio_ui_scene::SceneDoc>::SCHEMA].contains(&schema) { return Ok(Default::default()); }
    static USAGE: std::sync::OnceLock<semio_ui_runtime::SurfaceReconcileUsage> = std::sync::OnceLock::new();
    if let Some(usage) = USAGE.get() { return Ok(*usage); }
    let usage = surface_usage(&paged_text_carrier("trace", &"x".repeat(TOOL_RUN_TRACE_LANE_TEXT_BYTES))?)?;
    Ok(*USAGE.get_or_init(|| usage))
}

/// 🧮️ The credits one publication of a scene surface may still spend: every reconcile limit less an eighth left to what a window puts around its surface and less what the host appends to it.
#[derive(Clone, Copy)]
struct SceneRoom {
    items: usize,
    bytes: usize,
}

impl SceneRoom {
    fn new(schema: &str) -> UiAssemblyResult<Self> {
        let limits = semio_ui_runtime::SurfaceReconcileLimits::default();
        let mut room = Self { items: limits.max_items - limits.max_items / 8, bytes: limits.max_bytes - limits.max_bytes / 8 };
        room.spend(trace_reserve(schema)?);
        Ok(room)
    }

    fn fits(self, usage: semio_ui_runtime::SurfaceReconcileUsage) -> bool {
        usage.items <= self.items && usage.bytes <= self.bytes
    }

    fn spend(&mut self, usage: semio_ui_runtime::SurfaceReconcileUsage) {
        self.items = self.items.saturating_sub(usage.items);
        self.bytes = self.bytes.saturating_sub(usage.bytes);
    }

    fn release(&mut self, usage: semio_ui_runtime::SurfaceReconcileUsage) {
        self.items += usage.items;
        self.bytes += usage.bytes;
    }

    /// 🍃️ How many full text leaves still fit.
    fn leaves(self, leaf: semio_ui_runtime::SurfaceReconcileUsage) -> usize {
        (self.items / leaf.items.max(1)).min(self.bytes / leaf.bytes.max(1))
    }
}

fn surface_usage(node: &BuiltNode) -> UiAssemblyResult<semio_ui_runtime::SurfaceReconcileUsage> {
    semio_ui_runtime::surface_subtree_usage(node).map_err(|fault| ui_assembly_error_because("scene-resource.census", format!("{fault:?}")))
}

/// 🍃️ What one full text leaf of a carrier charges.
fn leaf_usage() -> UiAssemblyResult<semio_ui_runtime::SurfaceReconcileUsage> {
    static USAGE: std::sync::OnceLock<semio_ui_runtime::SurfaceReconcileUsage> = std::sync::OnceLock::new();
    if let Some(usage) = USAGE.get() { return Ok(*usage); }
    let usage = surface_usage(&paged_text_carrier("leaf", &"x".repeat(TEXT_LEAF_BYTES))?)?;
    Ok(*USAGE.get_or_init(|| usage))
}

/// 📄️ What the carrier of one resource page charges.
fn page_usage() -> UiAssemblyResult<semio_ui_runtime::SurfaceReconcileUsage> {
    static USAGE: std::sync::OnceLock<semio_ui_runtime::SurfaceReconcileUsage> = std::sync::OnceLock::new();
    if let Some(usage) = USAGE.get() { return Ok(*usage); }
    let usage = surface_usage(&paged_text_carrier("page", &"x".repeat(window_resource::WINDOW_RESOURCE_PAGE_BYTES + 3))?)?;
    Ok(*USAGE.get_or_init(|| usage))
}

/// 🧊️ The carrier of the content frames a surface answers with, sized to what the other carriers leave of the node, item and byte credits; its first page is always sent.
fn content_carrier<S: Clone + AsRef<str>>(content: &SceneContent<S>, id: &str, requests: &WindowResourceRequests<'_>, carriers: &[BuiltNode], room: SceneRoom, appended: usize) -> UiAssemblyResult<Option<BuiltNode>> {
    let used = 2 + appended + carriers.iter().map(built_nodes).sum::<usize>();
    let free = TREE_WINDOW_BODY_NODE_BUDGET.saturating_sub(used).max(WindowResourceRequests::image_page_nodes());
    let leaves = (free - 1).min(room.leaves(leaf_usage()?));
    let frames = content.frames(id, requests, window_resource::WINDOW_RESOURCE_CONTENT_BATCH_BYTES.min(leaves * TEXT_LEAF_BYTES))?;
    if frames.is_empty() { return Ok(None); }
    paged_text_carrier(window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY, &frames).map(Some)
}

fn built_nodes(node: &BuiltNode) -> usize {
    1 + node.children.iter().map(built_nodes).sum::<usize>()
}

/// 🧩 A segment digest prepared incrementally with its immutable scene lane.
pub trait ScenePageSegment {
    fn start(&self) -> usize;
    fn end(&self) -> usize;
    fn digest(&self) -> u64;
}

/// 📚️ Immutable scene text with bounded random access to one requested resource page.
pub trait ScenePageSource {
    fn byte_len(&self) -> usize;
    fn is_text_boundary(&self, index: usize) -> bool;
    fn page_text(&self, range: std::ops::Range<usize>) -> Option<std::borrow::Cow<'_, str>>;
}

impl ScenePageSource for str {
    fn byte_len(&self) -> usize { self.len() }
    fn is_text_boundary(&self, index: usize) -> bool { self.is_char_boundary(index) }
    fn page_text(&self, range: std::ops::Range<usize>) -> Option<std::borrow::Cow<'_, str>> {
        self.get(range).map(std::borrow::Cow::Borrowed)
    }
}

impl ScenePageSource for String {
    fn byte_len(&self) -> usize { self.len() }
    fn is_text_boundary(&self, index: usize) -> bool { self.is_char_boundary(index) }
    fn page_text(&self, range: std::ops::Range<usize>) -> Option<std::borrow::Cow<'_, str>> {
        self.as_str().page_text(range)
    }
}

impl<const N: usize> ScenePageSource for semio_framework_value::paged::PagedBytes<N> {
    fn byte_len(&self) -> usize { self.len() }
    fn is_text_boundary(&self, index: usize) -> bool {
        index == self.len() || self.retained_bytes().get(index).is_some_and(|byte| byte & 0xC0 != 0x80)
    }
    fn page_text(&self, range: std::ops::Range<usize>) -> Option<std::borrow::Cow<'_, str>> {
        if range.is_empty() || range.end > self.len() || range.len() > window_resource::WINDOW_RESOURCE_PAGE_BYTES + 3 {
            return None;
        }
        let mut bytes = Vec::with_capacity(range.len());
        let mut index = range.start;
        while index < range.end {
            let chunk = self.retained_bytes().contiguous_at(index)?;
            let length = chunk.len().min(range.end - index);
            if length == 0 { return None; }
            bytes.extend_from_slice(&chunk[..length]);
            index += length;
        }
        String::from_utf8(bytes).ok().map(std::borrow::Cow::Owned)
    }
}

/// 📏 Maximum segment count admitted by the bounded Canvas2d page tree.
pub fn canvas2d_borrowed_page_segment_limit() -> usize {
    TREE_WINDOW_BODY_NODE_BUDGET.saturating_sub(2 + WindowResourceRequests::image_page_nodes()).min(UI_BUILT_CHILDREN_MAX)
}

/// 🚚 Publishes one bounded page of an already authenticated, borrowed Canvas2d lane.
/// The caller retains the exact immutable lane and its original segment digests until the returned tree is consumed.
pub fn canvas2d_surface_from_borrowed_pages<S: ScenePageSegment, P: ScenePageSource + ?Sized>(id: &str, spine: semio_ui_scene::Canvas2dScene, lane: semio_ui_scene::Canvas2dSceneLane, payload: &P, digest: u64, segments: &[S], name: &str, description: Option<&str>, requests: &WindowResourceRequests<'_>) -> UiAssemblyResult<BuiltNode> {
    borrowed_canvas_surface(id, spine, lane, payload, digest, segments, name, description, requests, None::<&SceneContent>)
}

fn borrowed_canvas_surface<S: ScenePageSegment, P: ScenePageSource + ?Sized, C: Clone + AsRef<str>>(id: &str, mut spine: semio_ui_scene::Canvas2dScene, lane: semio_ui_scene::Canvas2dSceneLane, payload: &P, digest: u64, segments: &[S], name: &str, description: Option<&str>, requests: &WindowResourceRequests<'_>, content: Option<&SceneContent<C>>) -> UiAssemblyResult<BuiltNode> {
    let key = lane.body_key();
    if id.is_empty() || requests.window_id.is_empty() || id.len() > UI_TEXT_MAX_BYTES || requests.window_id.len() > UI_TEXT_MAX_BYTES || payload.byte_len() == 0 || spine.tool_run_trace.is_some() || spine.raster_sources_json.is_some() || !spine.lanes.is_empty() {
        return Err(ui_assembly_error("scene-resource.borrowed-owner"));
    }
    let length = u32::try_from(payload.byte_len()).map_err(|_| ui_assembly_error("scene-resource.size"))?;
    let inline_layers = !(spine.layers_json.is_empty() || spine.layers_json == "[]");
    if inline_layers && lane == semio_ui_scene::Canvas2dSceneLane::Layers { return Err(ui_assembly_error("scene-resource.borrowed-owner")); }
    let overlay_key = semio_ui_scene::Canvas2dSceneLane::OverlayLayers.body_key();
    let overlay = spine.overlay_layers_json.take().filter(|layers| !(layers.is_empty() || layers == "[]")).map(|layers| <semio_ui_scene::Canvas2dScene as semio_ui_scene::SceneDoc>::carrier_text(overlay_key, layers));
    let inline_nodes = (if inline_layers { 1 + keyed_layer_chunks(&spine.layers_json).len() } else { 0 }) + overlay.as_deref().map_or(0, |overlay| 1 + keyed_layer_chunks(overlay).len());
    if segments.is_empty() || segments.len().saturating_add(inline_nodes) > canvas2d_borrowed_page_segment_limit() {
        return Err(ui_assembly_error("scene-resource.metadata-capacity"));
    }
    let mut previous = 0;
    for segment in segments {
        let start = segment.start(); let end = segment.end();
        if start != previous || end <= start || end > payload.byte_len() || end - start > window_resource::WINDOW_RESOURCE_MAX_BYTES || !payload.is_text_boundary(start) || !payload.is_text_boundary(end) {
            return Err(ui_assembly_error("scene-resource.segment"));
        }
        previous = end;
    }
    if previous != payload.byte_len() { return Err(ui_assembly_error("scene-resource.segment")); }
    let mut carriers = Vec::with_capacity(3);
    if let Some(overlay) = &overlay { carriers.push(keyed_layers_carrier(overlay_key, overlay)?); }
    let inline = std::mem::replace(&mut spine.layers_json, "[]".into());
    if inline_layers {
        let inline_lane = semio_ui_scene::Canvas2dSceneLane::Layers;
        let bytes = u32::try_from(inline.len()).map_err(|_| ui_assembly_error("scene-resource.size"))?;
        spine.lanes.push(semio_ui_scene::SceneLaneRef { lane: inline_lane.name().into(), bytes, hash: semio_ui_scene::scene_lane_hash(&inline) });
        carriers.push(keyed_layers_carrier(inline_lane.body_key(), &inline)?);
    }
    spine.lanes.push(semio_ui_scene::SceneLaneRef { lane: lane.name().into(), bytes: length, hash: format!("{digest:016x}") });
    let props = semio_ui_scene::encode(SurfaceKind::Canvas2d, &spine).map_err(|error| ui_assembly_error_because("scene-surface.encode", error))?;
    let resource = |index:usize, segment:&S| {
        let owner = format!("{id}/{key}/{index}");
        window_resource::WindowResource { owner: window_resource::WindowResource::owner_digest(requests.window_id, &owner), digest: segment.digest(), bytes: (segment.end() - segment.start()) as u32 }
    };
    let active = active_scene_resource(requests, |requested| segments.iter().enumerate()
        .find(|(index, segment)| resource(*index, segment) == requested).map(|(index, _)| index)).unwrap_or((0, 1, 0));
    let mut children = Vec::with_capacity(segments.len());
    for (index, segment) in segments.iter().enumerate() {
        let resource = resource(index, segment);
        let page = window_resource::WindowResourcePage { resource, index: if active.0 == index { active.1.clamp(1, resource.pages()) } else { 1 } };
        let child = if active.0 == index {
            let start = segment.start();
            let range = page.text_range(segment.end() - start, |offset| payload.is_text_boundary(start + offset))
                .ok_or_else(|| ui_assembly_error("scene-resource.page"))?;
            let text = payload.page_text(start + range.start..start + range.end)
                .ok_or_else(|| ui_assembly_error("scene-resource.page"))?;
            let key = window_resource::WindowResourceAttempt { resource, generation: active.2 }.page_key(page.index);
            sealed_scene_page_carrier(&key, &text)?
        } else {
            column().try_id(page.key()).map_err(|_| ui_assembly_error("scene-resource.id"))?.try_build().map_err(|_| ui_assembly_error("scene-resource.build"))?
        };
        children.push(child);
    }
    let carrier = column().try_id(key).map_err(|_| ui_assembly_error("scene-resource.lane"))?.try_children(children).map_err(|_| ui_assembly_error("scene-resource.segments"))?.try_build().map_err(|_| ui_assembly_error("scene-resource.build"))?;
    let surface = surface(props).try_id(id).map_err(|_| ui_assembly_error("scene-surface.id"))?.try_label(name).map_err(|_| ui_assembly_error("scene-surface.label"))?;
    let surface = match description { Some(description) => surface.try_describe(description).map_err(|_| ui_assembly_error("scene-surface.description"))?, None => surface };
    carriers.push(carrier);
    if let Some(content) = content {
        let mut room = SceneRoom::new(<semio_ui_scene::Canvas2dScene as semio_ui_scene::SceneDoc>::SCHEMA)?;
        room.spend(surface_usage(&self::surface(semio_ui_scene::encode(SurfaceKind::Canvas2d, &spine).map_err(|error| ui_assembly_error_because("scene-surface.encode", error))?).try_id(id).map_err(|_| ui_assembly_error("scene-surface.id"))?.try_build().map_err(|_| ui_assembly_error("scene-surface.build"))?)?);
        for payload in overlay.iter().map(|overlay| &**overlay).chain(inline_layers.then_some(inline.as_str())) {
            room.spend(surface_usage(&paged_text_carrier("lane", payload)?)?);
        }
        room.spend(page_usage()?);
        carriers.extend(content_carrier(content, id, requests, &carriers, room, trace_reserve(<semio_ui_scene::Canvas2dScene as semio_ui_scene::SceneDoc>::SCHEMA)?.nodes)?);
    }
    surface.try_children(carriers).map_err(|_| ui_assembly_error("scene-surface.lanes"))?.try_build().map_err(|_| ui_assembly_error("scene-surface.build"))
}
/// 🏷️ The accessible name of a surface in `locale`: English and German are both required, so a canvas can never ship unnamed
/// in one language. The exhaustive match means adding a locale breaks every caller until it is translated.
pub fn surface_name<'a>(locale: semio_ui_locale::Locale, en: &'a str, de: &'a str) -> &'a str {
    match locale {
        semio_ui_locale::Locale::En => en,
        semio_ui_locale::Locale::De => de,
    }
}

/// 🏷️ Builds one semantic text node from the SDK's retained non-node label type.
pub fn built_text_node(label: semio_ui_locale::Label) -> Result<BuiltNode, semio_ui_locale::Label> {
    let value = label.to_string();
    let Ok(value) = Label::try_from(value) else { return Err(label) };
    text(value).try_build().map_err(|_| label)
}

/// 🩹️ The notice that takes the place of a view the guest cannot assemble: it says that the work is safe and names the view
/// and the refusal, so one view over its capacity never takes the guest and its unsaved work with it.
pub fn refused_view_tree(body_key: &str, locale: semio_ui_locale::Locale, refusal: &PluginAssemblyError) -> UiAssemblyResult<ComponentTree> {
    let sentence = LocalizedLabel::native("This view cannot be shown. Your work is safe and the other views keep working.", "Diese Ansicht kann nicht angezeigt werden. Deine Arbeit ist sicher und die anderen Ansichten funktionieren weiter.");
    let sentence = sentence.resolve(semio_ui_locale::Terminology::Native, locale);
    built_text_to_component_tree(semio_ui_locale::Label::data(format!("{sentence} ({body_key}: {})", refusal.code)))
}

/// 🧩️ Admits a dynamic text root into the fixed-capacity UI tree and preserves admission
/// failure at the plugin assembly boundary.
pub fn built_text_to_component_tree(label: semio_ui_locale::Label) -> UiAssemblyResult<ComponentTree> {
    built_text_node(label).map(built_to_component_tree).map_err(|_| ui_assembly_error("built-text-root"))
}

pub use semio_plugin_interaction::{ui_assembly_error, UiAssemblyResult};

/// 🩺️ [[ui_assembly_error]] with the refusing cause preserved. `SurfaceEncodeError` already
/// distinguishes a pack failure from a payload-capacity overflow from a schema overflow, and
/// discarding it leaves every fixed-capacity refusal reporting the same stage name — indistinguishable
/// at runtime and unactionable in a browser console.
#[doc(hidden)]
pub fn ui_assembly_error_because(stage: &'static str, cause: impl std::fmt::Display) -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", format!("fixed UI admission failed at {stage}: {cause}"))
}

#[doc(hidden)]
pub fn ui_label<T: TryInto<Label>>(value: T, stage: &'static str) -> UiAssemblyResult<Label> {
    value.try_into().map_err(|_| ui_assembly_error(stage))
}

#[doc(hidden)]
pub fn ui_text<T: TryInto<UiText>>(value: T, stage: &'static str) -> UiAssemblyResult<UiText> {
    value.try_into().map_err(|_| ui_assembly_error(stage))
}

#[cfg(test)]
include!("../🧪️tests/🔬️app-tree-convert/🦀️.rs");

/// 🔀️ Bridges the two SurfaceKind enums that currently coexist: the contract owns the semantic
/// one, while the ui crate still carries the original for the window-kit and descriptor paths
/// this program has not migrated yet. Both carry the same 15 variants with the same serde names,
/// so the mapping goes through that shared wire name and is total rather than lossy. It is
/// deleted with the legacy enum in the deletion wave; it exists because two names for one concept
/// briefly overlap, not as a compatibility layer.
// 🚫️async: E1 pure total mapping consumed by sync struct-literal call sites — see R9.
#[doc(hidden)]
pub fn contract_surface_kind(kind: semio_ui_declaration::ui::SurfaceKind) -> SurfaceKind {
    let name = serde_json::to_string(&kind).unwrap_or_default();
    serde_json::from_str(&name).unwrap_or(SurfaceKind::Canvas2d)
}

/// 🔀️ The inverse of contract_surface_kind, for descriptor paths still speaking the old enum.
// 🚫️async: E1 pure total mapping — see R9.
#[doc(hidden)]
pub fn legacy_surface_kind(kind: SurfaceKind) -> semio_ui_declaration::ui::SurfaceKind {
    let name = serde_json::to_string(&kind).unwrap_or_default();
    serde_json::from_str(&name).unwrap_or(semio_ui_declaration::ui::SurfaceKind::Canvas2d)
}

// 🪟️ The seven framework window kits (ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET
// §2.6) — each pairs a `WindowKindDefinition` (read-only + editable variants) with a `render`
// function turning a plain owned view-model into a semantic `BuiltNode`. Frozen kind ids/labels/command ids,
// not app-declared: apps compose these kits into their own `AppDefinition.window_kinds` rather
// than each app hand-rolling a text/table/tree/image/mesh/document/media window from scratch.

/// 🏗️ Shared `WindowKindDefinition` scaffold — every kit differs only in id/label/surface/icon/actions.
#[doc(hidden)]
pub fn window_kind_definition(id: &'static str, en: &'static str, de: &'static str, surface_kind: SurfaceKind, icon_id: &'static str, mut actions: Vec<ActionDefinition>) -> WindowKindDefinition {
    for action in &mut actions {
        action.semantics.execution.interactive_job = semio_framework::InteractiveJobClassification::Migrated;
    }
    WindowKindDefinition {
        initial_utility_id: None,
        id: id.into(),
        label: LocalizedLabel::native(en, de),
        body_key: id.into(),
        surface_kind: legacy_surface_kind(surface_kind),
        icon_id: icon_id.into(),
        options: WindowOptions::default(),
        actions,
        utilities: Vec::new(),
        interactions: Vec::new(),
        params_schema: None,
        artifact_snapshot_schema: None,
        input_event_schema: None,
        output_schema: None,
        capabilities: Vec::new(),
    }
}

#[doc(hidden)]
pub use semio_os_kernel as __kernel;
#[doc(hidden)]
pub use semio_framework_pack_json as __pack_json;
#[path = "🎛️engagement/🦀️.rs"]
pub mod engagement;
#[path = "📬️mutation/🦀️.rs"]
pub mod window_mutation;
#[path = "🫧️transient/🦀️.rs"]
pub mod window_transient;

#[cfg(test)]
#[path = "🧪️tests/🧩️lane-chunks/🦀️.rs"]
mod lane_chunk_tests;

#[cfg(test)]
#[path = "🧪️tests/🚚️scene-resources/🦀️.rs"]
mod scene_resource_tests;
#[path = "🗺️canvas-manifest/🦀️.rs"]
mod canvas_manifest;
pub use canvas_manifest::*;

#[cfg(test)]
#[path = "🧪️tests/🩹️refused-view/🦀️.rs"]
mod refused_view_tests;
