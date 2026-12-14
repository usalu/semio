"""🧊️ Authors the contact schedule of the fridge-freezer by exact text replacement (the document keeps its hand-set layout): author-fridge.py <asset json>.

The mover's hands become pins (they pull the handle back while the load is still ahead of the axle, and push up once it is behind), the carton corners stop carrying when the tilt begins (2.4 s, the event `Feet leave the carton`), and `set-down`, which never touches the carton, loses its corner spans. Every replacement must match exactly once, otherwise nothing is written."""
import sys

path = sys.argv[1]
source = open(path, encoding="utf-8").read()
text = source


def once(old, new, scope=None):
    global text
    start, end = 0, len(text)
    if scope is not None:
        start = text.index(scope[0])
        end = text.index(scope[1], start)
    if text.count(old, start, end) != 1:
        raise SystemExit(f"expected exactly one match in {scope}: {old[:60]!r} ({text.count(old, start, end)})")
    text = text[:start] + text[start:end].replace(old, new) + text[end:]


for side_en, side_de in (("right", "rechts"), ("left", "links")):
    title = f'''    "title": {{
     "en": "Mover's hand on the grip, {side_en}",
     "de": "Hand des Trägers am Griff, {side_de}"
    }},
'''
    once(
        f'''    "kind": "contact",
{title}    "support": "contact",
    "normalDeg": 90,
    "footprintLengthM": 0.09,
    "footprintWidthM": 0.035,
    "frictionCoefficient": 0.8
''',
        f'''    "kind": "support",
{title}    "support": "pin"
''',
    )

CARRY = ('    "id": "carry",', '    "id": "set-down",')
SET_DOWN = ('    "id": "set-down",', '    "id": "door-cycle",')
for corner in ("fr", "fl", "rr", "rl"):
    once(
        f'''      "anchor": "carton-corner-{corner}",
      "fromS": 0,
      "toS": 7
''',
        f'''      "anchor": "carton-corner-{corner}",
      "fromS": 0,
      "toS": 2.4
''',
        CARRY,
    )
    once(
        f'''     {{
      "anchor": "carton-corner-{corner}",
      "fromS": 0,
      "toS": 6
     }},
''',
        "",
        SET_DOWN,
    )
once(
    '''      "t": 2.6,
      "kind": "motion",
      "title": {
       "en": "Feet leave the carton",
       "de": "Füße lösen sich vom Karton"
      }
''',
    '''      "t": 2.4,
      "kind": "contact-off",
      "title": {
       "en": "Feet leave the carton",
       "de": "Füße lösen sich vom Karton"
      },
      "target": "carton-corner-fr"
''',
    CARRY,
)
once(
    "the two pneumatic wheels carry most of the weight and the mover's hands on the grip the rest (compression contacts pushing up, within the 25 kg one person may hold per DGUV 208-033).",
    "the two pneumatic wheels carry most of the weight and the mover's hands on the grip the rest (pins: they push up here, within the 25 kg one person may hold per DGUV 208-033, and pull the grip back while the load is tilted over the axle).",
)
once(
    "die zwei Luftreifen tragen den größten Teil, die Hände des Trägers am Griff den Rest (nach oben drückende Kontakte, innerhalb der 25 kg, die eine Person nach DGUV 208-033 halten darf).",
    "die zwei Luftreifen tragen den größten Teil, die Hände des Trägers am Griff den Rest (Gelenke: hier drücken sie nach oben, innerhalb der 25 kg, die eine Person nach DGUV 208-033 halten darf, und ziehen den Griff zurück, solange die Last über die Achse gekippt wird).",
)
if open(path, encoding="utf-8").read() != source:
    raise SystemExit("the document changed while it was authored: run again")
open(path, "w", encoding="utf-8").write(text)
print(f"written {path}")
