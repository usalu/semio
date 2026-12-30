"""🧮️ Independent SQLite/struct check of neutral PSD layer-metadata expectations."""
import json
import re
import sqlite3
import struct
from pathlib import Path

ticket = Path(__file__).parent
law = json.loads((ticket / "psd-layer-metadata.json").read_text())
model = json.loads((ticket / "psd-model-projection.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE blend(tag TEXT PRIMARY KEY, mode TEXT NOT NULL)")
db.executemany("INSERT INTO blend VALUES (?,?)", law["supportedBlends"])
root = ticket.resolve().parents[6]
psd = (root / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs").read_text()
raster = (root / "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️layer-model/🦀️.rs").read_text()
tags = {"norm": "normal", **{tag: name for _, tag, name in re.findall(r'(\w+) b"(.{4})" "([^"]+)"', psd)}}
blend_names = set(re.findall(r'Self::\w+ => "([^"]+)"', raster[raster.index("impl RasterBlendMode"):raster.index("/// 🧩️ The compositor")]))
assert len(blend_names) == 16
for tag, mode in law["supportedBlends"]:
    assert db.execute("SELECT mode FROM blend WHERE tag=?", (tag,)).fetchone() == (mode,)
    assert tags[tag] == mode and mode in blend_names, (tag, mode)
pixel = next(case for case in law["cases"] if case["id"] == "pixel-offset")
reference = next(case for case in model["cases"] if case["id"] == "pixel-offset")
assert [pixel["rect"][1], pixel["rect"][0], pixel["opacity"]] == [reference["x"], reference["y"], reference["opacity"]]
mask = next(case for case in law["cases"] if case["id"] == "mask-outside")
mask_reference = next(case for case in model["cases"] if case["id"] == "mask-outside")
assert [not bool(mask["mask"]["flags"] & 2), mask["mask"]["outside"]] == [mask_reference["enabled"], mask_reference["outside"]]
for case in law["cases"]:
    losses = set()
    flags = case.get("flags", 0)
    alpha = bool(flags & 1)
    locked = False
    blocks = case.get("blocks", [])
    protects = [block for block in blocks if block["key"] == "lspf"]
    rect = case.get("rect", [0, 0, 1, 1])
    malformed = rect[2] < rect[0] or rect[3] < rect[1] or len(protects) > 1 or any(len(block["data"]) != 4 for block in protects)
    if protects and not malformed:
        bits, = struct.unpack(">I", bytes(protects[0]["data"]))
        alpha |= bool(bits & 1)
        locked = bool(bits & 0x80000000)
        if bits & 0x7ffffffe:
            losses.add("partial-protection")
    if flags & ~3:
        losses.add("layer-flags")
    if any(block["key"] != "lspf" for block in blocks):
        losses.add("opaque-block")
    blend = case.get("blend", "norm")
    found = db.execute("SELECT mode FROM blend WHERE tag=?", (blend,)).fetchone()
    mode = found[0] if found else "normal"
    if blend == "pass":
        losses.add("pass-through")
    elif not found:
        losses.add("blend-unsupported")
    kind = case["kind"]
    if kind != "pixel" and alpha:
        losses.add("alpha-lock-unrepresented")
    mask = case.get("mask")
    planes = case.get("planes", [])
    malformed |= planes.count(-2) > 1 or planes.count(-3) > 1
    if mask:
        losses.add("mask-not-projected")
        if mask.get("flags", 0) & ~2 or mask.get("parameters") or -3 in planes:
            losses.add("mask-refinement")
        if -2 not in planes:
            losses.add("mask-plane-missing")
    elif -2 in planes or -3 in planes:
        malformed = True
    if "error" in case:
        limited = len(blocks) > case.get("maximumBlocks", 64) or len(planes) > case.get("maximumPlanes", 64)
        assert case["error"] == ("limit" if limited else "cancelled" if "cancelAfter" in case else "malformed")
        if case["error"] == "cancelled":
            assert 0 <= case["cancelAfter"] < len(blocks) + len(planes) + 1
        assert case["error"] != "malformed" or malformed, case["id"]
        continue
    assert not malformed
    expected = case["expect"]
    assert [not bool(flags & 2), alpha if kind == "pixel" else None, locked, mode, sorted(losses)] == [expected["visible"], expected["alphaLocked"], expected["locked"], expected["mode"], expected["losses"]], case["id"]
    if "maskEnabled" in expected:
        assert [not bool(mask["flags"] & 2), mask["outside"]] == [expected["maskEnabled"], expected["outside"]]
    if "x" in expected:
        top, left, bottom, right = case["rect"]
        origin = case.get("canvas", [0, 0])
        assert [origin[0] + (left + right) / 2, origin[1] + (top + bottom) / 2] == [expected["x"], expected["y"]]
db.close()
print(f"{len(law['cases'])} metadata cases and {len(law['supportedBlends'])} blend tags matched SQLite/struct oracle")
