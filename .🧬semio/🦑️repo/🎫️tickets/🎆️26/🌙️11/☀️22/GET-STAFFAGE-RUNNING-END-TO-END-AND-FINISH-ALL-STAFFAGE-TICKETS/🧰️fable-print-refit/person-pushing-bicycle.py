"""🚲️ The 1:500 and 1:200 refit of `person-pushing-bicycle` for the office-laser print profile: `person-pushing-bicycle.py <catalog file> <out>`.

Findings: `suitability-feature 1:500 forearm-r: 0.190 mm < 0.2 mm` and `suitability-feature 1:200 tail-lamp: 0.198 mm < 0.2 mm`. The shapes are those of the drawing proven on 25 November; the six parking poses added on 2 December show them in a way that drawing never met.

1:500, side elevation, poses `parking-touchdown`, `parking-takes-weight`, `parking-raises-wheel`: the walker stands close behind the handlebar, the upper arm hangs over the elbow and the swept-back near grip (`handlebar-r-4`, `handlebar-r-5`, 24 to 32 mm tube with a 0.15 mm outline) runs along the right forearm, so only a strip of sleeve 0.06 mm high is left under the grip. The arm is 3D true and its place is right, so nothing is moved: as for the tubes, the fork, the pelvis and the toes of this drawing, the outline carries the thin part. Both forearms of the side elevation take a 0.16 mm pen (one line weight for the pair), the strip prints at 0.22 mm. Silhouette and volume are unchanged.

1:200, plan: the 40 mm deep tail lamp on the rear mudguard stands only 25 mm (0.13 mm) proud of the mudguard as seen from above, of which the outline of the mudguard inks 0.075 mm: 0.05 mm of lamp are left. Typified as a draughtsman thickens a small part at 1:200: the lamp housing is drawn 50 mm deep, 10 mm more to the rear along its own axis (20 degrees above the horizontal), so 0.1 mm stand proud. The drawing (one profile for the three views) and the body box of 1:200 take the same 10 mm, so drawing and volume stay one body; the thermal solid refers to the body box.

Nothing else of the file changes: clips, poses, rig and every other shape are kept byte for byte.
"""
import json
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from splice import splice

FOREARM_PEN_MM = 0.16
LAMP_DEEPER_M = 0.01
LAMP_AXIS = (math.cos(math.radians(160)), math.sin(math.radians(160)))

source, out = sys.argv[1:3]
text = Path(source).read_text(encoding="utf-8")
doc = json.loads(text)
asset = doc["asset"]
paths = []


def index_of(items, identifier):
    found = [i for i, item in enumerate(items) if item["id"] == identifier]
    if len(found) != 1:
        raise ValueError(f"{identifier}: {len(found)} entries")
    return found[0]


def reword(base, path, old_en, new_en, old_de, new_de):
    pair = base
    for step in path:
        pair = pair[step]
    if pair["en"].count(old_en) != 1 or pair["de"].count(old_de) != 1:
        raise ValueError(f"text not found once: {old_en} / {old_de}")
    pair["en"] = pair["en"].replace(old_en, new_en)
    pair["de"] = pair["de"].replace(old_de, new_de)
    paths.append(["asset", *path])


elevation = asset["representations"]["500"]["geometry"]["elevation"]
for identifier in ("forearm-l", "forearm-r"):
    i = index_of(elevation, identifier)
    if "penMm" in elevation[i]:
        raise ValueError(f"{identifier} already has a pen")
    elevation[i]["penMm"] = FOREARM_PEN_MM
    paths.append(["asset", "representations", "500", "geometry", "elevation", i])
reword(
    asset,
    ["representations", "500", "decisions", "thinElements"],
    "Walker: as the source figure at this scale.",
    "Walker: as the source figure at this scale; where the walker stands close behind the handlebar (the parking poses) the near grip runs along the right forearm and leaves a strip of sleeve 0.06 mm high in the side elevation, so both forearms of the side elevation are outlined with a 0.16 mm pen and the strip prints at 0.22 mm.",
    "Person: wie die Ausgangsfigur in diesem Maßstab.",
    "Person: wie die Ausgangsfigur in diesem Maßstab; wo die Person dicht hinter dem Lenker steht (die Abstellposen), läuft der vordere Griff am rechten Unterarm entlang und lässt in der Seitenansicht einen 0,06 mm hohen Ärmelstreifen frei, darum erhalten beide Unterarme der Seitenansicht einen 0,16-mm-Umriss und der Streifen druckt mit 0,22 mm.",
)
reword(
    asset,
    ["representations", "500", "decisions", "styles"],
    "Walker: One 0.13 mm pen;",
    "Walker: One 0.13 mm pen, 0.14 mm for the toes, 0.16 mm for the pelvis and for the forearms of the side elevation;",
    "Person: Ein 0,13-mm-Stift;",
    "Person: Ein 0,13-mm-Stift, 0,14 mm für die Zehen, 0,16 mm für das Becken und für die Unterarme der Seitenansicht;",
)

ax, ay = LAMP_AXIS
for view in ("elevation", "front", "plan"):
    shapes = asset["representations"]["200"]["geometry"][view]
    i = index_of(shapes, "tail-lamp")
    points = shapes[i]["points"]
    if len(points) != 4:
        raise ValueError("the tail lamp is not a quadrilateral")
    along = [x * ax + y * ay for x, y in points]
    rear = sorted(range(4), key=lambda k: along[k])[2:]
    if abs(along[rear[0]] - along[rear[1]]) > 1e-4 or abs(max(along) - min(along) - 0.04) > 1e-4:
        raise ValueError("the tail lamp is not the 40 mm housing on its 160 degree axis")
    for k in rear:
        points[k] = [round(points[k][0] + LAMP_DEEPER_M * ax, 4), round(points[k][1] + LAMP_DEEPER_M * ay, 4)]
    paths.append(["asset", "representations", "200", "geometry", view, i])
body = asset["volumes"]["200"]["body"]
i = index_of(body, "tail-lamp")
box = body[i]
if box["kind"] != "box" or box["size"] != [0.04, 0.05, 0.045] or box["transform"]["rotation"] != [0, 0, 0.9848078, 0.1736482]:
    raise ValueError("the tail lamp body is not the 40 x 50 x 45 mm box turned by 160 degrees")
box["size"] = [round(0.04 + LAMP_DEEPER_M, 4), 0.05, 0.045]
t = box["transform"]["translation"]
box["transform"]["translation"] = [round(t[0] + LAMP_DEEPER_M / 2 * ax, 5), round(t[1] + LAMP_DEEPER_M / 2 * ay, 5), t[2]]
paths.append(["asset", "volumes", "200", "body", i])
drawn = asset["representations"]["200"]["geometry"]["plan"][index_of(asset["representations"]["200"]["geometry"]["plan"], "tail-lamp")]["points"]
centre = [sum(p[k] for p in drawn) / 4 for k in (0, 1)]
if max(abs(centre[k] - box["transform"]["translation"][k]) for k in (0, 1)) > 1e-4:
    raise ValueError("the drawn tail lamp and its body box have different centres")

reword(
    asset,
    ["representations", "200", "decisions", "thinElements"],
    "spokes are 0.15 mm strokes.",
    "spokes are 0.15 mm strokes; the tail lamp housing, 40 mm deep, is drawn 50 mm deep to the rear, so 0.1 mm of it stand proud of the mudguard in the plan instead of 0.05 mm.",
    "Speichen sind 0,15-mm-Striche.",
    "Speichen sind 0,15-mm-Striche; das 40 mm tiefe Rücklichtgehäuse ist nach hinten 50 mm tief gezeichnet, sodass es in der Draufsicht 0,1 mm statt 0,05 mm über das Schutzblech vorsteht.",
)
reword(
    asset,
    ["volumes", "200", "decisions", 6],
    "the head lamp with its bracket is one housing;",
    "the head lamp with its bracket is one housing; the tail lamp is one block, 50 mm deep instead of 40 mm as the drawing shows it, so it stands proud of the mudguard from above;",
    "der Scheinwerfer mit seinem Halter ist ein Gehäuse;",
    "der Scheinwerfer mit seinem Halter ist ein Gehäuse; das Rücklicht ist ein Block, 50 mm statt 40 mm tief, wie ihn die Zeichnung zeigt, damit er von oben über das Schutzblech vorsteht;",
)
Path(out).write_text(splice(text, doc, paths), encoding="utf-8")
print(f"wrote {out}: {len(paths)} values rewritten")
