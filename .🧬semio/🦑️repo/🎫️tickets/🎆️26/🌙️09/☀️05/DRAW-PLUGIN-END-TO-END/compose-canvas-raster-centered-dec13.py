"""📦 Integrate verified centered JPEG sampling with bounded original Work."""
import argparse
import difflib
from hashlib import sha256
import json
from pathlib import Path
import runpy
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

parser = argparse.ArgumentParser()
parser.add_argument("patch_hash")
parser.add_argument("decoder_hash")
args = parser.parse_args()
ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-raster-centered-dec13"
packed = generated / "wgpu-mounted-canvas-raster-bounded-work-dec13.zip"
reference = generated / "wgpu-mounted-canvas-raster-jpeg-admitted-dec13.zip"
expected_parent = "de820e29000a5ff0cd1bfe713012c88084e7d1cc5908ef6fa7a8ca7a650ff358"
expected_reference = "2cea99c1ee868c2a93cd5790f76611f1c8265228e093b5c66e07bb282f6d7b56"
overlay = (ticket / "jpeg-centered-sampling-dec13.guarded.patch").read_bytes()
apply = runpy.run_path(str(ticket / "compose-canvas-raster-jpeg-credit-dec13.py"))["apply_exact"]

def digest(data):
    return sha256(data).hexdigest()

def replace(text, old, updated):
    assert text.count(old) == 1, old[:120]
    return text.replace(old, updated, 1)

assert digest(packed.read_bytes()) == expected_parent and digest(reference.read_bytes()) == expected_reference
assert digest(overlay) == args.patch_hash
with ZipFile(packed) as source, ZipFile(reference) as before:
    manifest = json.loads(source.read("stage.json"))
    path, = (part for part in manifest["outputs"] if part.endswith("📸️jpeg/📥️decode/🦀️.rs"))
    previous = source.read("tree/" + path)
    original = before.read("tree/" + path)
    assert digest(previous) == manifest["outputs"][path] == "965bce78d0787c6212b7b12ae843e03455755535d14ee8d3f13292b2392bfa00"
    assert digest(original) == "4c1e8211d3e63f9f3441292eb58eb1995e3c0cba93002a00f3a618d605ff8245"
    old_path, new_path, hunks = overlay.decode().split("\n", 2)
    assert old_path == "--- a/" + path and new_path == "+++ b/" + path
    centered = apply(original.decode(), "--- peer/jpeg-decoder.rs\n+++ peer/jpeg-decoder.rs\n" + hunks)
    assert digest(centered.encode()) == args.decoder_hash
    original_lines = original.decode().splitlines(keepends=True)
    desired_lines = centered.splitlines(keepends=True)
    updated = previous.decode()
    for change, start, end, new_start, new_end in difflib.SequenceMatcher(None, original_lines, desired_lines, autojunk=False).get_opcodes():
        if change == "equal":
            continue
        old = "".join(original_lines[start:end])
        new = "".join(desired_lines[new_start:new_end])
        if change == "insert":
            left, right = original_lines[start - 1:start + 1]
            updated = replace(updated, left + right, left + new + right)
        elif old.startswith(" pub fn next_work_demand("):
            fallback = ',_=>1}}'
            quote = ',"pixels"=>self.pixel_work_demand()'
            assert replace(old, fallback, quote + fallback) == new
            quote_line, = (line for line in updated.splitlines(keepends=True) if line.startswith(" pub fn next_work_demand("))
            updated = replace(updated, quote_line, replace(quote_line, fallback, quote + fallback))
        else:
            assert change == "replace"
            updated = replace(updated, old, new)

    final = {**manifest, "id": name, "parent": {"name": packed.name, "sha256": expected_parent}}
    final["outputs"] = {**manifest["outputs"], path: digest(updated.encode())}
    result = generated / f"{name}.zip"
    with ZipFile(result, "x") as archive:
        archive.writestr(ZipInfo("stage.json"), json.dumps(final, ensure_ascii=False, sort_keys=True).encode(), compress_type=ZIP_DEFLATED)
        for part, expected in sorted(final["outputs"].items()):
            value = updated.encode() if part == path else source.read("tree/" + part)
            assert digest(value) == expected
            archive.writestr(ZipInfo("tree/" + part), value, compress_type=ZIP_DEFLATED)
print(name, digest(result.read_bytes()), digest(updated.encode()))
