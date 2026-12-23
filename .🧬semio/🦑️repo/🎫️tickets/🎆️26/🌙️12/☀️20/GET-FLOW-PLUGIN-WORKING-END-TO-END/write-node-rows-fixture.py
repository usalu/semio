"""🧫️ Writes the example label frame of the node-rows contract, widths measured from the glyph table: `write-node-rows-fixture.py <table.json> <frame.json>`."""
import json, sys

table = json.load(open(sys.argv[1], encoding="utf-8"))

def width(text, px):
    units = sum(table["glyphs"].get(str(ord(ch)), table["fallbackAdvance"]) for ch in text)
    return units * px / table["unitsPerEm"]

def row(key, node, role, text, x, y, px, align, tone="primary", **extra):
    found = {"key": f"{node}/{key}", "id": node, "role": role, "text": text, "x": x, "y": y, "w": extra.pop("w", None) or width(text, px), "h": extra.pop("h", None) or px * table["lineHeight"], "px": px, "align": align, "tone": tone, "opacity": 1, "level": "normal", "ghost": False}
    found.update(extra)
    return found

frame = {
    "camera": {"x": 0, "y": 0, "zoom": 1},
    "lod": "normal",
    "width": 800,
    "height": 600,
    "glyphTable": "semio.canvas.glyph-advances/v1",
    "labels": [
        row("icon", "add", "icon", "🔢️", -52, -27, 0, "left", w=16, h=16),
        row("title", "add", "title", "Add", -30, -27, 14, "left"),
        row("in/a", "add", "port", "A", -52, -7, 14, "left", port="a", side="input"),
        row("in/b", "add", "port", "B", -52, 11, 14, "left", port="b", side="input"),
        row("out/sum", "add", "port", "Σ", 52, -7, 14, "right", port="sum", side="output"),
        row("control", "width", "control", "", 120, -7, 14, "center", w=104, h=17, control="slider", value="42.25"),
    ],
}
json.dump(frame, open(sys.argv[2], "w", encoding="utf-8"), ensure_ascii=False, indent=1)
