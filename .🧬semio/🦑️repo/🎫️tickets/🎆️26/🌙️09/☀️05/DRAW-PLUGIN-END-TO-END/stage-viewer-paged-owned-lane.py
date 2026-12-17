"""🧺️ Stages Draw scene lane storage against the paged JSON producer contract."""
from difflib import unified_diff
from pathlib import Path
import sys

ticket = Path(sys.argv[1])
drawing = Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any")
mounted = drawing / "🧬️schema/🎬️scene/🧵️mounted"
lane = mounted / "📦owned-lane/🦀️.rs"
patch = []

def replace(source, old, updated, count=1):
    assert source.count(old) == count, old[:160]
    return source.replace(old, updated)

def stage(path, original, changed):
    assert original != changed
    patch.extend(unified_diff(original.splitlines(keepends=True), changed.splitlines(keepends=True),
                              fromfile="a/"+str(path), tofile="b/"+str(path)))

original = lane.read_text()
source = replace(original, "use semio_ui_contract::window_resource::WINDOW_RESOURCE_MAX_BYTES;", """use semio_ui_contract::window_resource::WINDOW_RESOURCE_MAX_BYTES;
use semio_plugin::ScenePageSource;
use semio_framework_value::paged::PagedBytes;""")
source = replace(source, "const QUANTUM:usize=1024;", """const QUANTUM:usize=1024;
pub type SceneLaneBytes = PagedBytes<{usize::MAX}>;""")
source = replace(source, "lane:String", "lane:SceneLaneBytes", 2)
source = replace(source, "pub lane:&'a str", "pub lane:&'a SceneLaneBytes")
source = replace(source, "(String,Vec<LaneSegment>)", "(SceneLaneBytes,Vec<LaneSegment>)", 3)
source = replace(source, '''fn fault()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"drawing.viewer.lane-invalid")}''', '''fn fault()->ValueError{ValueError::literal(ValueRefusalKind::InvariantViolated,"drawing.viewer.lane-invalid")}

fn segment_end(lane: &SceneLaneBytes, start: usize) -> Option<usize> {
    let end = start.saturating_add(WINDOW_RESOURCE_MAX_BYTES).min(lane.len());
    (end.saturating_sub(3).max(start)..=end).rev().find(|&at| lane.is_text_boundary(at))
}''')
source = replace(source, '''  let mut end=lane.len().min(WINDOW_RESOURCE_MAX_BYTES);while !lane.is_char_boundary(end){end-=1}''', '''  let Some(end) = segment_end(&lane, 0) else { return Err((lane, segments)); };''')
before = '''  let work=if self.at<self.end{let n=units.min(QUANTUM).min(self.end-self.at);for byte in &self.lane.as_bytes()[self.at..self.at+n]{self.whole=(self.whole^u64::from(*byte)).wrapping_mul(PRIME);self.part=(self.part^u64::from(*byte)).wrapping_mul(PRIME)}self.at+=n;n}else{
   self.segments.push(LaneSegment{start:self.start,end:self.end,digest:self.part});self.start=self.end;self.at=self.start;self.part=OFFSET;self.end=self.start.saturating_add(WINDOW_RESOURCE_MAX_BYTES).min(self.lane.len());while !self.lane.is_char_boundary(self.end){self.end-=1}1};'''
after = '''  let work = if self.at < self.end {
   let Some(chunk) = self.lane.retained_bytes().contiguous_at(self.at) else { return RetainedWorkOutcome{result:Err(fault()),work:0}; };
   let count = units.min(QUANTUM).min(self.end - self.at).min(chunk.len());
   debug_assert!(count > 0);
   for &byte in &chunk[..count] {
    self.whole = (self.whole ^ u64::from(byte)).wrapping_mul(PRIME);
    self.part = (self.part ^ u64::from(byte)).wrapping_mul(PRIME);
   }
   self.at += count;
   count
  } else {
   let Some(end) = segment_end(&self.lane, self.end) else { return RetainedWorkOutcome{result:Err(fault()),work:0}; };
   self.segments.push(LaneSegment{start:self.start,end:self.end,digest:self.part});
   self.start = self.end;
   self.at = self.start;
   self.part = OFFSET;
   self.end = end;
   1
  };'''
source = replace(source, before, after)
stage(lane, original, source)
scratch = ticket / "🗑️generated/canvas-page-proof"
scratch.mkdir(parents=True, exist_ok=True)
(scratch / "owned-lane.rs").write_text(source)

root = mounted / "🦀️.rs"
original = root.read_text()
source = replace(original, "OwnedLane,LaneSegment,LaneView", "OwnedLane,LaneSegment,LaneView,SceneLaneBytes")
source = replace(source, "json:Option<String>,json_retire:Option<ControlledRetirement<String>>", "json:Option<SceneLaneBytes>,json_retire:Option<ControlledRetirement<SceneLaneBytes>>")
source = replace(source, "std::mem::size_of::<Option<String>>()", "std::mem::size_of::<Option<SceneLaneBytes>>()", 2)
stage(root, original, source)

canvas = drawing / "👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🦀️.rs"
original = canvas.read_text()
source = replace(original, "render_mounted_pages<S: semio_plugin::ScenePageSegment>(payload:&str", "render_mounted_pages<S: semio_plugin::ScenePageSegment, P: semio_plugin::ScenePageSource + ?Sized>(payload:&P")
stage(canvas, original, source)
(ticket / "viewer-paged-owned-lane.guarded.patch").write_text("".join(patch))
