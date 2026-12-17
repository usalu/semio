"""🧪 Independently interpret the source fixture with the standard XML parser."""
from pathlib import Path
import json
import xml.etree.ElementTree as ET
cases = json.loads(Path(__file__).with_name("occupied-cell-projection-fixture.json").read_text())
for case in cases:
    cell = ET.fromstring(case["cell"])
    formula = cell.find("{urn:x}f")
    value = cell.find("{urn:x}v")
    if formula is not None:
        kind, text = "formula", "".join(formula.itertext())
    elif cell.get("t") == "e":
        kind, text = "error", "".join(value.itertext()) if value is not None else ""
    else:
        kind, text = "other", None
    assert (kind, text) == (case["kind"], case["value"]), case["id"]
print(f"ElementTree formula/error oracle: {len(cases)} cases passed")
