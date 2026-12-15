"""🛵 Typifies the wire basket of `mobility-scooter-user` at 1:500 by hand: the floor sheet, eight rim wires, four posts and four wires become one closed tapered box `basket`, in the body solids, the thermal list and the three drawings; the decision texts say so. Edits the text in place so that no other byte of the file changes, and refuses a file that already carries the change.
Usage: `python3 scooter-basket.py <asset document json>`."""
import json
import sys

from basket import typify
from spans import retext, span

TEXTS = [
    ("representations.500.decisions.merged.en", "fenders into a 75 mm block.", "fenders into a 75 mm block; the wire basket (floor, rims, posts and wires) into one closed tapered box, 212 x 306 mm at the floor and 240 x 356 mm at the rim, 258 mm high."),
    ("representations.500.decisions.merged.de", "Kotflügel zu einem 75-mm-Block.", "Kotflügel zu einem 75-mm-Block; der Drahtkorb (Boden, Ränder, Pfosten und Drähte) zu einem geschlossenen, sich verjüngenden Kasten, 212 x 306 mm am Boden und 240 x 356 mm am Rand, 258 mm hoch."),
    ("volumes.500.decisions.0.en", "a handlebar block and the basket; no armrests.", "a handlebar block and the basket as one closed tapered box (212 x 306 mm at the floor, 240 x 356 mm at the rim, 258 mm high) in place of its 5 to 8 mm wires; no armrests."),
    ("volumes.500.decisions.0.de", "ein Lenkerblock und der Korb; ohne Armlehnen.", "ein Lenkerblock und der Korb als ein geschlossener, sich verjüngender Kasten (212 x 306 mm am Boden, 240 x 356 mm am Rand, 258 mm hoch) anstelle seiner 5 bis 8 mm starken Drähte; ohne Armlehnen."),
]

file = sys.argv[1]
text = open(file, encoding="utf8").read()
asset_at = span(text, "asset")[0]
before = json.loads(text)
for path, solid in [("volumes.500.thermal", None), ("volumes.500.body", True), ("representations.500.geometry.plan", False), ("representations.500.geometry.front", False), ("representations.500.geometry.elevation", False)]:
    text = text[:asset_at] + typify(text[asset_at:], path, solid)
for path, old, new in TEXTS:
    text = retext(text, path, old, new, asset_at)
after = json.loads(text)
for scale in ("50", "100", "200"):
    assert after["asset"]["volumes"][scale] == before["asset"]["volumes"][scale] and after["asset"]["representations"][scale] == before["asset"]["representations"][scale]
assert {k: v for k, v in after["asset"].items() if k not in ("volumes", "representations")} == {k: v for k, v in before["asset"].items() if k not in ("volumes", "representations")}
open(file, "w", encoding="utf8").write(text)
print("typified", file, len(json.dumps(before)), "->", len(json.dumps(after)))
