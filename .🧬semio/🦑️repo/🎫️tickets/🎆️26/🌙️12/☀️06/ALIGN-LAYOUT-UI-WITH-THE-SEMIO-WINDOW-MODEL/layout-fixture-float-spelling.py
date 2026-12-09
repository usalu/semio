#!/usr/bin/env python3
"""🔤️ Also adds the `spread_id: null` row of every page patch (PagePatch grew `spread_id` after `name`).

Respell whole-number binary64/binary32 fields of the layout mutation fixtures with an explicit `.0`.

The pack-json float writer (ee3a328d0bc, 2026-12-02) always spells a float with a decimal point so
`12` and `12.0` never collapse; the committed fixtures predate it. Usage: script.py <fixtures-root>."""
import json, os, sys

FLOAT_KEYS = {
    "baselineGrid", "baselineOffset", "gutter", "x", "y", "w", "h", "rotation", "top", "bottom", "left", "right",
    "fontSize", "leading", "tracking", "dx", "dy", "sx", "sy", "pivotX", "pivotY", "newX", "newY", "newWidth", "newHeight",
    "newRotation", "angle", "insetX", "insetY", "insetWidth", "insetHeight", "strokeWidth",
    "margin_top", "margin_bottom", "margin_left", "margin_right", "columns_gutter",
}
SIZE_KEYS = {"width", "height"}
FLOAT_ARRAYS = {"fill", "stroke", "newFill", "newStroke"}

def is_number(v): return isinstance(v, (int, float)) and not isinstance(v, bool)

def fix(v, ancestors, key, link=False):
    if isinstance(v, dict) and {"columns_count", "guides", "overrides"} <= v.keys() and "spread_id" not in v:
        v = {k2: x2 for k, x in v.items() for k2, x2 in ([(k, x), ("spread_id", None)] if k == "name" else [(k, x)])}
    if isinstance(v, dict):
        is_link = link or "dpi" in v or "hash" in v
        return {k: fix(x, ancestors + [k], k, is_link) for k, x in v.items()}
    if isinstance(v, list): return [fix(x, ancestors, key, link) for x in v]
    if is_number(v):
        size = key in SIZE_KEYS
        if size and (link or "links" in ancestors): return int(v)
        floaty = key in FLOAT_KEYS or key in FLOAT_ARRAYS or size
        return float(v) if floaty else v
    return v

changed = 0
for root, _, files in os.walk(sys.argv[1]):
    for name in files:
        if not name.endswith(".json"): continue
        path = os.path.join(root, name)
        text = open(path, encoding="utf8").read()
        out = json.dumps(fix(json.loads(text), [], ""), indent=2, ensure_ascii=False) + ("\n" if text.endswith("\n") else "")
        if out != text:
            open(path, "w", encoding="utf8").write(out); changed += 1
print("rewrote", changed)
