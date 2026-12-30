import json
from pathlib import Path

import jsonschema
import numpy as np
from openpyxl.utils.cell import coordinate_to_tuple

root = Path(__file__).resolve().parents[7]
directory = root / "🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine"
schema = json.loads((directory / "reveal-band-viewport.schema.json").read_text())
mounted = json.loads((directory / "frozen-reveal-mounted.json").read_text())
for key in ("covered", "offscreen"):
    target = mounted[key]
    row, column = coordinate_to_tuple(target["scope"].split("!", 1)[1])
    assert (row - 1, column - 1) == (target["row"], target["column"]), key
for line in (directory / "reveal-band-viewport.tsv").read_text().splitlines():
    name, lo, hi, fixed_lo, fixed_hi, reverse, expected_lo, expected_hi = line.split("\t")
    frame = np.array([float(lo), float(hi)])
    fixed = np.array([float(fixed_lo), float(fixed_hi)])
    visible = np.array([frame[0], min(frame[1], fixed[0])]) if reverse == "true" else np.array([max(frame[0], fixed[1]), frame[1]])
    result = visible.tolist() if visible[0] < visible[1] else None
    jsonschema.validate({"frame": frame.tolist(), "fixed": fixed.tolist(), "reverse": reverse == "true", "visible": result}, schema)
    assert result == (None if expected_lo == "-" else [float(expected_lo), float(expected_hi)]), name
for line in (directory / "reveal-band-scroll.tsv").read_text().splitlines():
    name, current, maximum, lo, hi, fixed_lo, fixed_hi, reverse, item_lo, item_hi, expected = line.split("\t")
    current, maximum, lo, hi, item_lo, item_hi, expected = map(float, (current, maximum, lo, hi, item_lo, item_hi, expected))
    visible = [lo, hi]
    if fixed_lo != "-":
        visible = [lo, min(hi, float(fixed_lo))] if reverse == "true" else [max(lo, float(fixed_hi)), hi]
    item = [item_lo, item_hi]
    if reverse == "true":
        current = -current
        visible = [hi - visible[1], hi - visible[0]]
        item = [hi - item[1], hi - item[0]]
    delta = item[0] - visible[0] if item[0] < visible[0] or item[1] - item[0] > visible[1] - visible[0] else max(0, item[1] - visible[1])
    result = float(np.clip(current + delta, 0, maximum))
    assert (-result if reverse == "true" else result) == expected, name
print("numpy and jsonschema verified frozen reveal viewports and offsets")
