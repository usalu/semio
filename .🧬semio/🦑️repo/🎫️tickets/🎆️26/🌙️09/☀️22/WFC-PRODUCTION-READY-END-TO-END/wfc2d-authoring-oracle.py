"""Independent oracle for the wfc2d authoring-media fixture: re-derives each shape/colour verdict with a regex and a Pillow-free table, no Rust involved."""
import json, re, sys, pathlib
fixture = json.loads(pathlib.Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🧪️tests/🧫️wfc2d-authoring-media/🔣️.json").read_text())
SEGMENTS = {"square": 5, "diamond": 5, "triangle": 4}
def colour(text):
    digits = (text or "").lstrip("#") or "94a3b8"
    if not re.fullmatch(r"[0-9a-fA-F]{6}([0-9a-fA-F]{2})?", digits):
        return None
    pairs = [int(digits[i:i + 2], 16) for i in range(0, len(digits), 2)]
    return pairs + ([255] if len(pairs) == 3 else [])
def verdict(shape, text):
    if shape in ("", "empty"):
        return {"kind": "Empty"}
    fill = colour(text)
    if fill is None or shape not in (*SEGMENTS, "bitmap"):
        return None
    return {"kind": "Bitmap", "fill": fill} if shape == "bitmap" else {"kind": "Vector", "fill": fill, "segments": SEGMENTS[shape]}
bad = 0
for case in fixture["accepted"]:
    got = verdict(case["shape"], case["color"])
    want = {key: case[key] for key in ("kind", "fill", "segments") if key in case}
    if got != want:
        bad += 1; print("DIVERGE", case["id"], got, want)
for case in fixture["refused"]:
    if verdict(case["shape"], case["color"]) is not None:
        bad += 1; print("DIVERGE (should refuse)", case["id"])
print(f"wfc2d authoring oracle: {len(fixture['accepted'])} accepted, {len(fixture['refused'])} refused, {bad} divergence(s)")
sys.exit(1 if bad else 0)
