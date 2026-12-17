"""📦 Settle measured entropy work under the original bounded loan."""
from hashlib import sha256
import difflib
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-entropy-work-dec13"
packed = generated / "wgpu-mounted-canvas-raster-idct-dec13.zip"
expected_parent = "329cdc035634eccf4ef2885c98acf12182d76a20b904af8f85c795af0b614874"
replacement = "  let marker = *effect.actual();\n  let before = effect.performed_work();\n  let entropy = self.phase == \"entropy\";\n  let at = self.at;\n  let prepaid = if entropy { Ok(()) } else { Self::record(effect, quote) };\n  if let Err(error) = prepaid {\n   let work = effect.performed_work().saturating_sub(before);\n   self.work = self.work.saturating_add(work as u64);\n   self.failure = Some(error);\n   return JpegDecodeTurn { result: Err(error), progress: Default::default(), actual: *effect.actual(), work, reconciled: false };\n  }\n  let action = self.step();\n  let measured = match &action {\n   Ok(work) => *work,\n   Err(_) if entropy => self.read_since(at),\n   Err(_) => quote,\n  };\n  let settlement = if measured > quote {\n   Err(JpegDecodeError::WorkLimit)\n  } else if entropy {\n   Self::record(effect, measured)\n  } else {\n   Ok(())\n  };\n  let work = effect.performed_work().saturating_sub(before);\n  self.work = self.work.saturating_add(work as u64);\n  if let Err(error) = settlement {\n   self.failure = Some(error);\n   return JpegDecodeTurn { result: Err(error), progress: Default::default(), actual: *effect.actual(), work, reconciled: false };\n  }\n  let result = match action {\n   Ok(_) => Ok(self.progress()),\n   Err(error) => { self.failure = Some(error); Err(error) }\n  };\n  JpegDecodeTurn {\n   result,\n   progress: RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() },\n   actual: *effect.actual(),\n   work,\n   reconciled: marker == *effect.actual(),\n  }\n"

def digest(data):
    return sha256(data).hexdigest()

assert digest(packed.read_bytes()) == expected_parent
with ZipFile(packed) as source:
    manifest = json.loads(source.read("stage.json"))
    path, = (part for part in manifest["outputs"] if part.endswith("📸️jpeg/📥️decode/🦀️.rs"))
    previous = source.read("tree/" + path)
    assert digest(previous) == manifest["outputs"][path] == "bdd64a463d77d14e7e8a82a0a427a45bc56a3efc793a7f496658f23ed85fe696"
    original = previous.decode()
    begin = original.index("  let marker=*effect.actual();let before=effect.performed_work();if let Err(error)=Self::record(effect,quote)")
    end = original.index("\n }\n /// ⛽️ Runs funded actions", begin)
    updated = (original[:begin] + replacement.rstrip("\n") + original[end:]).encode()
    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": expected_parent}}
    final["outputs"] = {**manifest["outputs"], path: digest(updated)}
    result = generated / f"{name}.zip"
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, expected in sorted(final["outputs"].items()):
            value = updated if part == path else source.read("tree/" + part)
            assert digest(value) == expected
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
    with (ticket / "canvas-jpeg-entropy-work-dec13.guarded.patch").open("x", encoding="utf-8") as patch:
        patch.writelines(difflib.unified_diff(
            original.splitlines(keepends=True), updated.decode().splitlines(keepends=True), "a/" + path, "b/" + path
        ))
print(name, digest(result.read_bytes()), digest(updated))
