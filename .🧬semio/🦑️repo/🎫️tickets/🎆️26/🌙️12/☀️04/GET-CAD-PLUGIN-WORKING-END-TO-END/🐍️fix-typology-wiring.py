"""Wires unlisted actions/interactions into typologies: new object typologies for tools that produce a typed object, concrete typologies for the concrete actions, and shared `command.*` actions into every typology whose interaction invokes them."""
import json, glob, os, re
S = "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any"
B = S + "/📚️examples/🖼️assets/🏗️modelDefinitions"
CAT = S + "/✏️editor/🗂️catalog"
INC = '    ("%s", include_str!("../../../../../../../../../🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/%s/🗂️typologies/%s/🔣️typology.json")),\n'
def L(en, de): return {"native": {"en": en, "de": de}, "reuse": {"en": en, "de": de}}
def row(l): return '{ "en": %s, "de": %s }' % (json.dumps(l["native"]["en"], ensure_ascii=False), json.dumps(l["native"]["de"], ensure_ascii=False))
def dump(t):
    f = lambda k: '  "%s": {\n    "native": %s,\n    "reuse": %s\n  }' % (k, row(t[k]), row(t[k]))
    a = json.dumps(t["actions"], ensure_ascii=False); i = json.dumps(t["interactions"], ensure_ascii=False); p = json.dumps(t["primitiveKinds"])
    return '{\n  "schema": "spatial.typology",\n  "id": "%s",\n  "version": "1.0.0",\n%s,\n%s,\n  "actions": %s,\n  "interactions": %s,\n  "primitiveKinds": %s\n}\n' % (t["id"], f("label"), f("description"), a, i, p)
def produced(what): return L(f"Typology produced by {what}.", f"Typologie, die von {what} erzeugt wird.")
NEW = [
 ("📐️spatial.shape", "📐️shape", "spatial.shape", "⚓️Anchor", "spatial.shape.entity.anchor", L("Anchor", "Anker"), L("Reference point anchored to a host geometry, produced by entity.createAnchor.", "Referenzpunkt, der an einer Hostgeometrie verankert ist, erzeugt von entity.createAnchor."), ["entity.createAnchor"], ["entity.createAnchor"], ["anchor"]),
 ("📐️spatial.shape", "📐️shape", "spatial.shape", "🟨️AreaMeasurement", "spatial.shape.measure.area", L("Area Measurement", "Flächenmessung"), L("Measured area of a face, produced by measure.area.", "Gemessene Fläche eines Flächenelements, erzeugt von measure.area."), ["measure.faceArea"], ["measure.area"], ["anchor"]),
 ("📐️spatial.shape", "📐️shape", "spatial.shape", "↔️DistanceMeasurement", "spatial.shape.measure.distance", L("Distance Measurement", "Abstandsmessung"), L("Measured distance between two points, produced by measure.distance.", "Gemessener Abstand zwischen zwei Punkten, erzeugt von measure.distance."), ["measure.vertexDistance"], ["measure.distance"], ["anchor"]),
 ("📐️spatial.shape", "📐️shape", "spatial.shape", "🧴️VolumeMeasurement", "spatial.shape.measure.volume", L("Volume Measurement", "Volumenmessung"), L("Measured volume of a solid, produced by measure.solidVolume.", "Gemessenes Volumen eines Volumenkörpers, erzeugt von measure.solidVolume."), ["measure.solidVolume"], ["measure.volume"], ["anchor"]),
 ("📐️spatial.shape", "📐️shape", "spatial.shape", "➕️BooleanUnion", "spatial.shape.solid.boolean-union", L("Boolean Union", "Boolesche Vereinigung"), produced("solid.booleanUnion"), [], ["solid.booleanUnion"], ["solid"]),
 ("📐️spatial.shape", "📐️shape", "spatial.shape", "✖️BooleanIntersection", "spatial.shape.solid.boolean-intersection", L("Boolean Intersection", "Boolesche Schnittmenge"), produced("solid.booleanIntersection"), [], ["solid.booleanIntersection"], ["solid"]),
 ("📐️spatial.shape", "📐️shape", "spatial.shape", "➖️BooleanDifference", "spatial.shape.solid.boolean-difference", L("Boolean Difference", "Boolesche Differenz"), produced("solid.booleanDifference"), [], ["solid.booleanDifference"], ["solid"]),
 ("📐️spatial.shape", "📐️shape", "spatial.shape", "🧱️ExtrudeWire", "spatial.shape.feature.extrude-wire", L("Extrude Wire", "Linienzug extrudieren"), produced("feature.extrudeWire"), ["feature.extrudeWireToSolid"], ["feature.extrudeWire"], ["solid"]),
 ("📐️spatial.shape", "📐️shape", "spatial.shape", "🧭️OffsetSurface", "spatial.shape.feature.offset-surface", L("Offset Surface", "Fläche versetzen"), produced("feature.offsetSurface"), ["feature.offsetFaces"], ["feature.offsetSurface"], ["surface"]),
 ("🧱️aec.building.concrete", "🏛️structure", "aec.building.concrete", "🧱️Wall", "building.wall", L("Wall", "Wand"), L("Concrete wall constructed vertically, from bottom and top, or from a horizontal path and profile.", "Betonwand, senkrecht, aus Unter- und Oberkante oder aus horizontalem Pfad und Profil konstruiert."), ["building.wall.constructVerticalConcreteWall", "building.wall.constructWallFromBottomAndTop", "building.wall.constructWallFromHorizontalPathAndProfile", "building.wall.constructWallFromHorizontalPathAndProfiles"], [], ["solid"]),
 ("🧱️aec.building.concrete", "🏛️structure", "aec.building.concrete", "🍄️MushroomColumn", "building.mushroomcolumn", L("Mushroom Column", "Pilzstütze"), L("Concrete column with a widened head that carries the slab: extruded, quadratic or rectangular.", "Betonstütze mit verbreitertem Kopf, der die Decke trägt: extrudiert, quadratisch oder rechteckig."), ["building.mushroomcolumn.constructExtrudedMushroomColumn", "building.mushroomcolumn.constructFullyQuadraticMushroomColumn", "building.mushroomcolumn.constructMushroomColumn", "building.mushroomcolumn.constructRectangularMushroomColumnWithQuadraticSlab"], [], ["solid"]),
]
for md, cat, owner, folder, tid, label, desc, acts, ints, kinds in NEW:
    d = os.path.join(B, md, "🗂️typologies", folder); os.makedirs(d, exist_ok=True)
    open(os.path.join(d, "🔣️typology.json"), "w", encoding="utf-8").write(dump({"id": tid, "label": label, "description": desc, "actions": acts, "interactions": ints, "primitiveKinds": kinds}))
    rs = os.path.join(CAT, cat, "🦀️.rs"); s = open(rs, encoding="utf-8").read()
    entry = INC % (owner, md, folder)
    if entry not in s:
        i = s.index("pub const TYPOLOGIES"); j = s.index("];", i)
        s = s[:j] + entry + s[j:]; open(rs, "w", encoding="utf-8").write(s)

# shared command.* actions: list each in every typology whose interaction invokes it
acts_unlisted = {}
typ = {}
for p in glob.glob(B + "/*/🗂️typologies/*/🔣️typology.json"):
    typ[p] = json.load(open(p, encoding="utf-8"))
listed = {a for t in typ.values() for a in t["actions"]}
cmds = {}
for p in glob.glob(B + "/*/🎬️actions/*.json"):
    d = json.load(open(p, encoding="utf-8"))
    if d["id"].startswith("command.") and d["id"] not in listed: cmds[d["id"]] = True
for p in glob.glob(B + "/*/🕹️interactions/*.json"):
    raw = open(p, encoding="utf-8").read(); d = json.loads(raw)
    used = [c for c in cmds if '"%s"' % c in raw]
    if not used: continue
    for tp, t in typ.items():
        if d["id"] in t["interactions"]:
            new = [c for c in used if c not in t["actions"]]
            if new:
                src = open(tp, encoding="utf-8").read()
                t["actions"] = t["actions"] + new
                src2 = re.sub(r'"actions": \[[^\]]*\]', '"actions": ' + json.dumps(t["actions"], ensure_ascii=False), src, count=1)
                open(tp, "w", encoding="utf-8").write(src2)

# construct-kit typologies must keep exactly their three mode actions (typologyHasNativeConstructKit), so shared commands stay out of the non-shape definitions
for p, t in typ.items():
    if "/📐️spatial.shape/" in p: continue
    kept = [a for a in t["actions"] if not a.startswith("command.")]
    if kept != t["actions"]:
        src = open(p, encoding="utf-8").read()
        open(p, "w", encoding="utf-8").write(re.sub(r'"actions": \[[^\]]*\]', '"actions": ' + json.dumps(kept, ensure_ascii=False), src, count=1))
