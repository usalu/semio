"""📢️ Mounts the stroke refusals: two EN/DE notices and two internal classifications. Run with the second-wave mount."""
import pathlib
import sys

root = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else pathlib.Path(__file__).resolve().parents[7]
base = root / "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any"
table = base / "🧬️schema/📢️fault-notices/🦀️.rs"
fixture = base / "🧪️tests/🧫️fixtures/📢️fault-notices/🔣️.json"
notices = [
    ("raster.outline.settings-invalid", "A stroke needs a width from 1 to 256 pixels, an opacity from 1 to 100 percent and the position inside, centre or outside.", "Eine Kontur braucht eine Breite von 1 bis 256 Pixeln, eine Deckkraft von 1 bis 100 Prozent und die Lage innen, mittig oder außen."),
    ("raster.outline.nothing-to-stroke", "There is no outline to stroke on this layer. Select an area on the layer and try again.", "Auf dieser Ebene gibt es keinen Umriss für eine Kontur. Einen Bereich der Ebene auswählen und erneut versuchen."),
]
internal = ["raster.stroke-selection-requires-retained-work", "raster.stroke-shape-requires-retained-work"]

source = table.read_text(encoding="utf-8")
anchor = '            ("raster.internal.invariant",'
assert source.count(anchor) == 1, "notice anchor"
rows = "".join(f'            ("{code}", LocalizedLabel::native("{en}", "{de}")),\n' for code, en, de in notices if f'("{code}"' not in source)
text = fixture.read_text(encoding="utf-8")
head = '"internal": [\n'
assert text.count(head) == 1, "fixture anchor"
indent = text.split(head, 1)[1].split('"', 1)[0]
entries = "".join(f'{indent}"{code}",\n' for code in internal if f'"{code}"' not in text)
table.write_text(source.replace(anchor, rows + anchor), encoding="utf-8")
fixture.write_text(text.replace(head, head + entries), encoding="utf-8")
