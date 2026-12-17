from pathlib import Path
import difflib
root = Path(__file__).resolve().parents[7]
ticket = Path(__file__).parent
pending = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🦀️.rs"
producer = root / "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🎞️raster-reservation-and-producer/🦀️.rs"
changes = {}
def replace(path, before, after):
    s = changes.get(path, path.read_text())
    assert s.count(before) == 1, (path, before, s.count(before))
    changes[path] = s.replace(before, after, 1)
replace(pending, "    pub(crate) checked_out: Option<PendingRasterQueueToken>,", "    pub(crate) checked_out: Option<PendingRasterQueueToken>,\n    batch_reservation: Option<PendingRasterBatchToken>,")
replace(pending, "head: 0, len: 0, checked_out: None }", "head: 0, len: 0, checked_out: None, batch_reservation: None }")
replace(pending, "self.len() == RASTER_UPLOADS_PER_SURFACE_CAPACITY", "self.len() + self.batch_reservation.map_or(0, |token| usize::from(token.count)) >= RASTER_UPLOADS_PER_SURFACE_CAPACITY")
replace(pending, "#[derive(Default)]\npub struct PendingRasterSurface", (ticket / "pending-raster-batch-dec13.rs").read_text() + "\n#[derive(Default)]\npub struct PendingRasterSurface")
replace(pending, "impl PendingRasterSurface {\n", "impl PendingRasterSurface {\n    pub fn reserve_batch(&mut self, count: usize) -> Option<PendingRasterBatchToken> {\n        if self.admission.is_some() || self.rejected.is_some() || self.retiring.is_some() || self.closing.is_some() { return None }\n        self.queue.reserve_batch(count)\n    }\n\n")
replace(pending, "            self.surface.queue.head = 0;", "            self.surface.queue.batch_reservation = None;\n            self.surface.queue.head = 0;")
replace(pending, "            && self.surface.queue.checked_out.is_none()", "            && self.surface.queue.checked_out.is_none()\n            && self.surface.queue.batch_reservation.is_none()")
replace(producer, "impl PreparedRasterProducer {\n", "impl PreparedRasterProducer {\n    pub fn key(&self) -> &str { &self.key }\n\n")
patch=[]
for path, candidate in changes.items():
    name=str(path.relative_to(root))
    patch.extend(difflib.unified_diff(path.read_text().splitlines(True), candidate.splitlines(True), fromfile="a/"+name,tofile="b/"+name))
(ticket / "pending-raster-batch-dec13.guarded.patch").write_text("".join(patch))
print("guarded",len(changes),"paths")
