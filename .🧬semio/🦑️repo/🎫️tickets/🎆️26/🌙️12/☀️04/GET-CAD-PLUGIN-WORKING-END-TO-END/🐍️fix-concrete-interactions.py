"""Gives the concrete typologies (building.wall, building.mushroomcolumn) their place interaction (copied from building.building.placeWall with its own ids/labels), a From2PointsAndHeight commit action, the manifest kinds, the Rust embedding and the native commit fixture cases; also fills the boolean typology actions (idempotent)."""
import json, os, re
S = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/"
B = S + "📚️examples/🖼️assets/🏗️modelDefinitions/"
C = B + "🧱️aec.building.concrete/"
T = open(B + "🏢️aec.building/🕹️interactions/🛡️placeWall.json", encoding="utf-8").read()
ACT = open(B + "📐️spatial.shape/🎬️actions/📍️addPoint.json", encoding="utf-8").read()
SPECS = [
 ("🧱️placeConcreteWall.json", "🧱️placeConcreteWallFrom2PointsAndHeight.json", "building.wall", "building.wall.placeConcreteWall", "Place Wall", "Place Concrete Wall", "Betonwand platzieren", "Wand platzieren", "Wand", "Place Concrete Wall", "wall", "🧱️Wall"),
 ("🍄️placeMushroomColumn.json", "🍄️placeMushroomColumnFrom2PointsAndHeight.json", "building.mushroomcolumn", "building.mushroomcolumn.placeMushroomColumn", "Place Wall", "Place Mushroom Column", "Pilzstütze platzieren", "Wand platzieren", "Wand", "Place Mushroom Column", "mushroom column", "🍄️MushroomColumn"),
]
os.makedirs(C + "🕹️interactions", exist_ok=True)
for fi, fa, typ, iid, _, en, de, _, _, _, _, folder in SPECS:
    s = T.replace("building.building.placeWallFrom2PointsAndHeight", iid + "From2PointsAndHeight").replace("building.building.placeWall", iid).replace("building.building.wall", typ)
    s = s.replace("Place Wall", en).replace("Wand platzieren", de)
    s = s.replace("Wand anklicken", "anklicken")
    open(C + "🕹️interactions/" + fi, "w", encoding="utf-8").write(s)
    a = ACT.replace("command.addPoint", iid + "From2PointsAndHeight").replace("Add Point", en + " From 2 Points And Height").replace("Punkt hinzufügen", de.replace(" platzieren", "") + " aus 2 Punkten und Höhe platzieren")
    open(C + "🎬️actions/" + fa, "w", encoding="utf-8").write(a)
    tp = C.replace("🧱️aec.building.concrete/", "") + "🧱️aec.building.concrete/🗂️typologies/" + folder + "/🔣️typology.json"
    t = json.load(open(tp, encoding="utf-8"))
    for k, v in (("actions", iid + "From2PointsAndHeight"), ("interactions", iid)):
        if v not in t[k]: t[k].append(v)
    src = open(tp, encoding="utf-8").read()
    src = re.sub(r'"actions": \[[^\]]*\]', '"actions": ' + json.dumps(t["actions"], ensure_ascii=False), src, count=1)
    src = re.sub(r'"interactions": \[[^\]]*\]', '"interactions": ' + json.dumps(t["interactions"], ensure_ascii=False), src, count=1)
    open(tp, "w", encoding="utf-8").write(src)
mp = C + "🔣️modelDefinition.json"; m = open(mp, encoding="utf-8").read()
open(mp, "w", encoding="utf-8").write(m.replace('"kinds": ["action"]', '"kinds": ["action", "interaction", "typology"]'))
rs = S + "✏️editor/🗂️catalog/🏛️structure/🦀️.rs"; s = open(rs, encoding="utf-8").read()
i = s.index("pub const INTERACTIONS"); j = s.index("];", i)
for fi, *_ in SPECS:
    e = '    ("aec.building.concrete", include_str!("../../../../../../../../../🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🧱️aec.building.concrete/🕹️interactions/%s")),\n' % fi
    if e not in s:
        s = s[:j] + e + s[j:]; j = s.index("];", s.index("pub const INTERACTIONS"))
open(rs, "w", encoding="utf-8").write(s)
for folder, acts in (("➕️BooleanUnion", ["command.addSelection", "command.finish"]), ("✖️BooleanIntersection", ["command.addSelection", "command.finish"]), ("➖️BooleanDifference", ["command.addSelection", "command.finish"])):
    p = B + "📐️spatial.shape/🗂️typologies/" + folder + "/🔣️typology.json"; src = open(p, encoding="utf-8").read()
    open(p, "w", encoding="utf-8").write(re.sub(r'"actions": \[[^\]]*\]', '"actions": ' + json.dumps(acts), src, count=1))
fp = S + "✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🧾️interaction-commits/🔣️.json"
raw = open(fp, encoding="utf-8").read(); f = json.loads(raw)
have = {c["interaction"] for c in f["cases"]}
for _, _, _, iid, *_ in SPECS:
    if iid not in have:
        f["cases"].append({"interaction": iid, "steps": [{"event": "start"}, {"event": "pointer.down", "point": [1.5, 1, 0]}, {"event": "pointer.down", "point": [3, 2, 0]}], "expect": {"outcomes": ["objects"], "created": 1}})
indent = 1
open(fp, "w", encoding="utf-8").write(json.dumps(f, ensure_ascii=False, indent=indent) + ("\n" if raw.endswith("\n") else ""))
print("ok", raw[:12].replace("\n", "\\n"))
