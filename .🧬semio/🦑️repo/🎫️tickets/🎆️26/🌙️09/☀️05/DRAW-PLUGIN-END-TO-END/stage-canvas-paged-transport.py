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
stage(window, source, updated[:start] + body + updated[end:])
source = root.read_text()
stage(root,source,replace(source,"    ScenePageSegment,\n","    ScenePageSegment,\n    ScenePageSource,\n"))
(ticket / "canvas-paged-transport.guarded.patch").write_text("".join(patch))
scratch = ticket / "🗑️generated/canvas-page-proof"
scratch.mkdir(parents=True, exist_ok=True)
resource_tests = str((resource.parent / "🧪️tests/🦀️.rs").resolve())
native_resource = replace(resource.read_text(), '#[path = "🧪️tests/🦀️.rs"]', '#[path = "'+resource_tests+'"]')
(scratch / "resource.rs").write_text(replace(native_resource,resource_before,resource_after))
(scratch / "page-source.rs").write_text(definition)
