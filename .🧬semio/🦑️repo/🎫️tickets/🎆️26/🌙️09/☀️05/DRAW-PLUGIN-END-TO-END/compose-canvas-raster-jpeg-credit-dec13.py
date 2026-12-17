"""📦 Compose peer-tested JPEG allocation with retired Canvas workspace credits."""
from hashlib import sha256
import json
from pathlib import Path
import re
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-jpeg-credit-r2-dec13"
parent = "wgpu-mounted-canvas-raster-workspace-credit-r2-dec13"
parent_hash = "26d53d1fe90049ac17becf84161c577a59b34c8dd6c1f1d71a3f7e567d7d8857"
decoder_hash = "7688a9e9459de6e71cf3c921a8ff13c811e4e56de736e9fcd0002708ed2981b5"
patched_hash = "cd242c4fc6951308797f418452cc09b8ae940d859c5ffb384105d2f13055acd2"
patch_hash = "a4ecc3766380f6bae613375c761adf010f6b133980fc511d441d0f82569a0a66"
suffix = "🔲️pixels/📸️jpeg/📥️decode/🦀️.rs"
packed = generated / f"{parent}.zip"
capture = generated / f"{parent}-jpeg-dependency-dependencies-peer.zip"

def sha(value):
    return sha256(value).hexdigest()

def apply_exact(old, patch):
    previous = old.splitlines(keepends=True)
    records = patch.splitlines(keepends=True)
    assert records[0] == "--- peer/jpeg-decoder.rs\n"
    assert records[1] == "+++ peer/jpeg-decoder.rs\n"
    cursor = 0
    position = 2
    merged = []
    while position < len(records):
        hunk = re.match(r"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", records[position])
        assert hunk is not None, records[position]
        old_start, old_length, new_start, new_length = (int(value or 1) for value in hunk.groups())
        offset = old_start - 1
        assert offset >= cursor
        merged.extend(previous[cursor:offset])
        cursor = offset
        assert len(merged) == new_start - 1
        stop = offset + old_length
        written = len(merged) + new_length
        position += 1
        while position < len(records) and records[position][0] in " +-":
            tag, line = records[position][0], records[position][1:]
            if tag != "+":
                assert cursor < stop and previous[cursor] == line, (cursor, line)
                cursor += 1
            if tag != "-":
                merged.append(line)
            position += 1
        assert cursor == stop and len(merged) == written
    merged.extend(previous[cursor:])
    return "".join(merged)

if __name__ == "__main__":
    assert sha(packed.read_bytes()) == parent_hash
    patch_file = ticket / "jpeg-peer-allocation-dec13.guarded.patch"
    patch_bytes = patch_file.read_bytes()
    assert sha(patch_bytes) == patch_hash
    with ZipFile(packed) as source, ZipFile(capture) as peer:
        manifest = json.loads(source.read("stage.json"))
        guard = json.loads(peer.read("manifest.json"))
        assert not guard["guardFailures"]
        decoder, = (path for path in guard["supplemental"] if path.endswith(suffix))
        assert decoder not in manifest["outputs"]
        assert guard["effective"][decoder]["sha256"] == decoder_hash
        original = peer.read("peer/" + decoder_hash)
        assert sha(original) == decoder_hash
        updated = apply_exact(original.decode(), patch_bytes.decode()).encode()
        assert sha(updated) == patched_hash
        final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": parent_hash}}
        final["bases"] = {**manifest["bases"], decoder: decoder_hash}
        final["outputs"] = {**manifest["outputs"], decoder: patched_hash}
        final["jpeg_allocation_patch"] = {"name": patch_file.name, "sha256": patch_hash}
        image_path, = (path for path in manifest["outputs"] if path.endswith("🖼️image/📥️decode/🦀️.rs"))
        image_source = source.read("tree/"+image_path)
        assert sha(image_source) == manifest["outputs"][image_path]
        image_code = image_source.decode()
        original_extent = "  self.png()?.validated_extent()"
        original_workspace = "  self.png()?.scanline_workspace_bytes()"
        assert image_code.count(original_extent) == image_code.count(original_workspace) == 1
        image_code = image_code.replace(original_extent, '''  match self.decoder.as_ref()? {
       ImageDecoder::Png(job) => job.validated_extent(),
       ImageDecoder::Jpeg(job) => job.workspace_extent_demand().map(|(width, height, _)| (width, height)),
      }''')
        image_code = image_code.replace(original_workspace, '''  match self.decoder.as_ref()? {
       ImageDecoder::Png(job) => job.scanline_workspace_bytes(),
       ImageDecoder::Jpeg(job) => job.workspace_extent_demand().map(|(_, _, bytes)| bytes),
      }''')
        image_updated = image_code.encode()
        final["outputs"][image_path] = sha(image_updated)
        result = generated / f"{name}.zip"

        with ZipFile(result, "x") as archive:
            archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
            for path, digest in sorted(final["outputs"].items()):
                value = {decoder: updated, image_path: image_updated}.get(path)
                if value is None:
                    value = source.read("tree/" + path)
                assert sha(value) == digest
                archive.writestr(ZipInfo("tree/" + path), value, compress_type=ZIP_DEFLATED)
    print(name, sha(result.read_bytes()))
