"""📦 Stage bounded batching of already-funded Draw export output actions."""
from hashlib import sha256
import difflib
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-draw-export-output-batch-dec13"
packed = generated / "wgpu-mounted-draw-editor-and-raster-dec13.zip"
capture = generated / "wgpu-mounted-draw-editor-and-raster-dec13-export-output-dependencies-peer.zip"
assert sha256(packed.read_bytes()).hexdigest() == "292095158199d178aeb0249c0bb1492dd0e91ef30d31c3576109a9c3dcd66492"

def digest(data):
    return sha256(data).hexdigest()

def replace(text, old, updated):
    assert text.count(old) == 1, old[:100]
    return text.replace(old, updated, 1)

with ZipFile(packed) as source, ZipFile(capture) as peer:
    manifest = json.loads(source.read("stage.json"))
    guard = json.loads(peer.read("manifest.json"))
    assert not guard["guardFailures"]
    path, = (part for part in guard["supplemental"] if part.endswith("📤️export-document/🧵️export/🦀️.rs"))
    previous_hash = guard["effective"][path]["sha256"]
    previous = peer.read("peer/" + previous_hash)
    assert digest(previous) == previous_hash and path not in manifest["bases"]
    original = previous.decode()
    updated = replace(original, 'const ENCODING:&str="base64";', 'const ENCODING:&str="base64";\nconst OUTPUT_SLICE_STEPS:usize=16;')
    updated = replace(updated, """ fn download_demands() -> RetirementDemand {""", """ fn advance_output_batch(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
  let maximum_steps = if cx.semantic_step_limit().is_some() { 1 } else { OUTPUT_SLICE_STEPS };
  let start = cx.retained_progress();
  let reserved = cx.reserved_return_progress();
  for _ in 0..maximum_steps {
   if self.phase != "output" || cx.should_yield() || cx.is_cancelled() { break; }
   let preceding = cx.fresh_retained_progress_since(start, reserved)?;
   let before = cx.retained_progress();
   let fuel = cx.fuel_remaining();
   if let Err(mut failure) = self.advance_output(cx) {
    failure.effects = preceding.saturating_add(failure.effects);
    return Err(failure);
   }
   if cx.retained_progress() == before && cx.fuel_remaining() == fuel { break; }
  }
  Ok(())
 }
 fn download_demands() -> RetirementDemand {""")
    updated = replace(updated, """        if self.phase == "output" {
            let before = cx.retained_progress();
            self.advance_output(cx)?;
            let stage = self.phase;
            return Ok(if cx.retained_progress() == before {""", """        if self.phase == "output" {
            let before = cx.retained_progress();
            let fuel = cx.fuel_remaining();
            self.advance_output_batch(cx)?;
            let stage = self.phase;
            return Ok(if cx.retained_progress() == before && cx.fuel_remaining() == fuel {""")
    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": digest(packed.read_bytes())}}
    final["bases"] = {**manifest["bases"], path: previous_hash}
    final["outputs"] = {**manifest["outputs"], path: digest(updated.encode())}
    result = generated / f"{name}.zip"
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, expected in sorted(final["outputs"].items()):
            value = updated.encode() if part == path else source.read("tree/" + part)
            assert digest(value) == expected
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
    with (ticket / "draw-export-output-batch-dec13.guarded.patch").open("x", encoding="utf-8") as patch:
        patch.writelines(difflib.unified_diff(
            original.splitlines(keepends=True), updated.splitlines(keepends=True), "a/" + path, "b/" + path
        ))
print(name, digest(result.read_bytes()), previous_hash, digest(updated.encode()))
