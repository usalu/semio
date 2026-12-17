"""🚚️ Stages page-source transport while preserving current source and wire bytes."""
from difflib import unified_diff
from pathlib import Path
import sys

ticket = Path(sys.argv[1])
plugin = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin")
window = plugin / "🪟️window/🦀️.rs"
resource = Path("🧰️framework/🔨️modules/🖱️ui/🧬️contract/🚚️window-resource/🦀️.rs")
root = plugin / "🦀️.rs"
patch = []

def replace(source, old, updated):
    assert source.count(old) == 1, old[:140]
    return source.replace(old, updated)

def stage(path, original, changed):
    assert original != changed
    patch.extend(unified_diff(original.splitlines(keepends=True), changed.splitlines(keepends=True),
                              fromfile="a/"+str(path), tofile="b/"+str(path)))

source = resource.read_text()
old = '''    /// ✂️ Borrows one page without cutting a UTF-8 scalar.
    pub fn text(self, source: &str) -> Option<&str> {
        if self.index == 0 || self.index > self.resource.pages() || source.len() != self.resource.bytes as usize {
            return None;
        }
        let boundary = |index: usize| {
            let mut end = index.min(source.len());
            while !source.is_char_boundary(end) {
                end -= 1;
            }
            end
        };
        let start = boundary((self.index - 1) as usize * WINDOW_RESOURCE_PAGE_BYTES);
        let end = boundary(self.index as usize * WINDOW_RESOURCE_PAGE_BYTES);
        source.get(start..end)
    }'''
new = '''    /// ✂️ Selects an exact bounded page without splitting a UTF-8 scalar.
    pub fn text_range(self, source_len: usize, is_char_boundary: impl Fn(usize) -> bool) -> Option<std::ops::Range<usize>> {
        if self.index == 0 || self.index > self.resource.pages() || source_len != self.resource.bytes as usize {
            return None;
        }
        let boundary = |index: usize| {
            let end = index.min(source_len);
            (end.saturating_sub(3)..=end).rev().find(|&at| is_char_boundary(at))
        };
        let start = boundary((self.index - 1) as usize * WINDOW_RESOURCE_PAGE_BYTES)?;
        let end = boundary((self.index as usize).saturating_mul(WINDOW_RESOURCE_PAGE_BYTES))?;
        (start < end).then_some(start..end)
    }

    /// 🧵️ Borrows the selected page of a contiguous UTF-8 source.
    pub fn text(self, source: &str) -> Option<&str> {
        source.get(self.text_range(source.len(), |at| source.is_char_boundary(at))?)
    }'''
resource_before, resource_after = old, new
stage(resource, source, replace(source, old, new))

source = window.read_text()
definition = '''/// 📚️ Immutable scene text with bounded random access to one requested resource page.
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

'''
marker = "/// 📏 Maximum segment count admitted by the bounded Canvas2d page tree."
updated = replace(source, marker, definition + marker)
start = updated.index("pub fn canvas2d_surface_from_borrowed_pages")
end = updated.index("/// 🏷️ The accessible name", start)
body = updated[start:end]
for before, after in [
    ("<S: ScenePageSegment>", "<S: ScenePageSegment, P: ScenePageSource + ?Sized>"),
    ("payload: &str,", "payload: &P,"),
    ("payload.is_empty()", "payload.byte_len() == 0"),
    ("payload.len()", "payload.byte_len()"),
    ("payload.is_char_boundary", "payload.is_text_boundary"),
]:
    assert before in body, before
    body = body.replace(before, after)
old = '''            paged_text_carrier(&page.key(), page.text(&payload[segment.start()..segment.end()]).ok_or_else(|| ui_assembly_error("scene-resource.page"))?)?'''
new = '''            let start = segment.start();
            let range = page.text_range(segment.end() - start, |offset| payload.is_text_boundary(start + offset))
                .ok_or_else(|| ui_assembly_error("scene-resource.page"))?;
            let text = payload.page_text(start + range.start..start + range.end)
                .ok_or_else(|| ui_assembly_error("scene-resource.page"))?;
            paged_text_carrier(&page.key(), &text)?'''
body = replace(body, old, new)
for before, after in [
    ("mut spine: semio_ui_scene::Canvas2dScene, payload:", "mut spine: semio_ui_scene::Canvas2dScene, lane: semio_ui_scene::Canvas2dSceneLane, payload:"),
    ("    let lane = semio_ui_scene::Canvas2dSceneLane::Layers;\n", ""),
    (" || !spine.lanes.is_empty() || !(spine.layers_json.is_empty() || spine.layers_json == \"[]\")", " || spine.raster_sources_json.is_some() || !spine.lanes.is_empty()"),
    ('    if segments.is_empty() || segments.len() > canvas2d_borrowed_page_segment_limit() { return Err(ui_assembly_error("scene-resource.metadata-capacity")); }', """    let inline_layers = !(spine.layers_json.is_empty() || spine.layers_json == "[]");
    if inline_layers && lane == semio_ui_scene::Canvas2dSceneLane::Layers { return Err(ui_assembly_error("scene-resource.borrowed-owner")); }
    let inline_nodes = if inline_layers { paged_text_carrier_nodes(&spine.layers_json) } else { 0 };
    if segments.is_empty() || segments.len().saturating_add(inline_nodes) > canvas2d_borrowed_page_segment_limit() {
        return Err(ui_assembly_error("scene-resource.metadata-capacity"));
    }"""),
    ('    spine.layers_json = "[]".into();', """    let mut carriers = Vec::with_capacity(2);
    let inline = std::mem::replace(&mut spine.layers_json, "[]".into());
    if inline_layers {
        let inline_lane = semio_ui_scene::Canvas2dSceneLane::Layers;
        let bytes = u32::try_from(inline.len()).map_err(|_| ui_assembly_error("scene-resource.size"))?;
        spine.lanes.push(semio_ui_scene::SceneLaneRef { lane: inline_lane.name().into(), bytes, hash: semio_ui_scene::scene_lane_hash(&inline) });
        carriers.push(paged_text_carrier(inline_lane.body_key(), &inline)?);
    }"""),
    ("    surface.try_children(vec![carrier])", "    carriers.push(carrier);\n    surface.try_children(carriers)"),
]:
    body = replace(body, before, after)
stage(window, source, updated[:start] + body + updated[end:])
source = root.read_text()
updated = replace(source,"    ScenePageSegment,\n","    ScenePageSegment,\n    ScenePageSource,\n")
updated = replace(updated,"Canvas2dFraming, Canvas2dScene, IconRenderScene","Canvas2dFraming, Canvas2dScene, Canvas2dSceneLane, IconRenderScene")
stage(root,source,updated)
tests = window.parent / "🧪️tests/🚚️scene-resources/🦀️.rs"
source = tests.read_text()
assert source.count('canvas2d_surface_from_borrowed_pages("scene",blank(),&source,') == 4
updated = source.replace('canvas2d_surface_from_borrowed_pages("scene",blank(),&source,','canvas2d_surface_from_borrowed_pages("scene",blank(),semio_ui_scene::Canvas2dSceneLane::Layers,&source,')
two_lanes = '\n#[test]\nfn addressed_raster_pages_keep_the_same_inline_layers_and_scene_manifest() {\n    struct Segment { bytes: usize, digest: u64 }\n    impl ScenePageSegment for Segment {\n        fn start(&self) -> usize { 0 }\n        fn end(&self) -> usize { self.bytes }\n        fn digest(&self) -> u64 { self.digest }\n    }\n    let fixture: serde_json::Value = serde_json::from_str(include_str!("canvas.json")).unwrap();\n    let id = fixture["rasterAssetId"].as_str().unwrap();\n    let layers = serde_json::json!([{"id":"layer","image":{"assetId":id}}]).to_string();\n    let text = fixture["text"].as_str().unwrap().repeat(fixture["repetitions"].as_u64().unwrap() as usize);\n    let source = serde_json::json!([[id,text]]).to_string();\n    let lane = semio_ui_scene::Canvas2dSceneLane::RasterSources;\n    let resource = window_resource::WindowResource::new("window", "scene/framework.scene.canvas2d.rasterSources/0", &source).unwrap();\n    let segment = Segment { bytes: source.len(), digest: resource.digest };\n    let digest = u64::from_str_radix(&semio_ui_scene::scene_lane_hash(&source), 16).unwrap();\n    let mut reader = window_resource::WindowResourceReader::new(resource);\n    while let Some(index) = reader.next() {\n        let request = semio_framework::TreeWindowRequest { body_key:"body".into(), node_key:resource.request_key(), open:None, offset:index, rows:1 };\n        let requests = WindowResourceRequests { window_id:"window", body_key:"body", requests:&[request] };\n        let scene = semio_ui_scene::Canvas2dScene::base(0.0, 0.0, 1.0, layers.clone());\n        let sealed = canvas2d_surface_from_borrowed_pages("scene", scene, lane, &source, digest, std::slice::from_ref(&segment), "Drawing", None, &requests).unwrap();\n        assert!(nodes(&sealed) <= TREE_WINDOW_BODY_NODE_BUDGET);\n        let Component::Surface(props) = &sealed.component else { panic!("expected scene surface") };\n        let spine: semio_ui_scene::Canvas2dScene = semio_ui_scene::decode(props).unwrap();\n        assert_eq!(spine.layers_json, "[]");\n        assert!(spine.raster_sources_json.is_none());\n        assert_eq!(spine.lanes.iter().map(|lane| lane.lane.as_str()).collect::<Vec<_>>(), ["layers","rasterSources"]);\n        assert_eq!(spine.lanes[1].bytes as usize, source.len());\n        assert_eq!(spine.lanes[1].hash, format!("{digest:016x}"));\n        let mut inline = String::new();\n        payload(&sealed.children[0], &mut inline);\n        assert_eq!(inline, layers);\n        let active = &sealed.children[1].children[0];\n        let mut page = String::new();\n        payload(active, &mut page);\n        reader.accept(window_resource::WindowResourcePage::parse(active.key.as_str()).unwrap(), &page).unwrap();\n    }\n    let assembled: Vec<(String, String)> = serde_json::from_str(reader.complete().unwrap()).unwrap();\n    assert_eq!(assembled, [(id.to_string(), text)]);\n}\n'
stage(tests,source,updated+two_lanes)
fixture=tests.parent/"canvas.json"
source=fixture.read_text()
assert source.count('"repetitions":20000')==1
stage(fixture,source,source.replace('"repetitions":20000','"repetitions":20000,"rasterAssetId":"asset:seal"',1))
(ticket / "canvas-borrowed-lane.guarded.patch").write_text("".join(patch))
scratch = ticket / "🗑️generated/canvas-page-proof"
scratch.mkdir(parents=True, exist_ok=True)
resource_tests = str((resource.parent / "🧪️tests/🦀️.rs").resolve())
native_resource = replace(resource.read_text(), '#[path = "🧪️tests/🦀️.rs"]', '#[path = "'+resource_tests+'"]')
(scratch / "resource.rs").write_text(replace(native_resource,resource_before,resource_after))
(scratch / "page-source.rs").write_text(definition)
