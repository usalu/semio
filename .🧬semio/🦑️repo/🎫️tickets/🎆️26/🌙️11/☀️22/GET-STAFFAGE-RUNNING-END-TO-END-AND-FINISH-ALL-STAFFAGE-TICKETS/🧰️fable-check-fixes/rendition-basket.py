"""🎨 Typifies the wire basket of a style rendition of `mobility-scooter-user` at 1:500 by hand, as `scooter-basket.py` does in the asset: floor sheet, rim wires, posts and wires become the one closed tapered box `basket` in the styled body and the three drawings, in the swatch of the basket; a decision text that names an open or wire basket says box. Edits the text in place so that no other byte of the file changes, and refuses a file that already carries the change.
Usage: `python3 rendition-basket.py <rendition document json>...`."""
import json
import sys

from basket import typify
from spans import retext, span

TEXTS = {
    "manga": [("volumes.500.decisions.essence.en", "a white wire basket", "a white basket box"), ("volumes.500.decisions.essence.de", "ein weißer Drahtkorb", "ein weißer Korbkasten")],
    "futuristic": [("volumes.500.decisions.essence.en", "open basket", "closed basket box"), ("volumes.500.decisions.essence.de", "offener Korb", "geschlossener Korbkasten")],
}

for file in sys.argv[1:]:
    text = open(file, encoding="utf8").read()
    at = span(text, "rendition")[0]
    before = json.loads(text)
    for path, solid in [("volumes.500.body", True), ("representations.500.geometry.plan", False), ("representations.500.geometry.front", False), ("representations.500.geometry.elevation", False)]:
        text = text[:at] + typify(text[at:], path, solid)
    for path, old, new in TEXTS.get(before["rendition"]["style"], []):
        text = retext(text, path, old, new, at)
    after = json.loads(text)
    for part in ("volumes", "representations"):
        assert {k: v for k, v in after["rendition"][part].items() if k != "500"} == {k: v for k, v in before["rendition"][part].items() if k != "500"}
    assert {k: v for k, v in after["rendition"].items() if k not in ("volumes", "representations")} == {k: v for k, v in before["rendition"].items() if k not in ("volumes", "representations")}
    open(file, "w", encoding="utf8").write(text)
    print("typified", before["rendition"]["style"], len(before["rendition"]["volumes"]["500"]["body"]), "->", len(after["rendition"]["volumes"]["500"]["body"]), "solids")
