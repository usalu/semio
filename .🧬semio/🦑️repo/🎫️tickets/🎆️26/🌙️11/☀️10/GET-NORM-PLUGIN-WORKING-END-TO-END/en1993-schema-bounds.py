"""📏️ Writes the number bounds of rule 9 into the EN 1993 snapshot schema, the root schema and the schemas of the `change-*` mutations. A field whose sign has a meaning stays free. Dry run without `--apply`; a second run changes nothing. Usage: en1993-schema-bounds.py <any-root> [--apply]"""
import json, os, re, sys

ROOT, APPLY = sys.argv[1], "--apply" in sys.argv
FREE = {
    "CaseNumber": "value", "DesignAction": "n vy vz my mz t", "ForceAction": "force", "JointForceAction": "shear tension", "FrameNode": "x z loadX loadZ", "Placement": "x y z yaw",
    "SteelMember": "endMomentRatioPsi designTemperature radiationShift stressShift marginShift strainRateShift",
    "SteelJoint": "columnWebStress momentDemand baseNormalForce baseMoment weldForceLongitudinal weldForceTransverse",
    "FireExposure": "designTemperature", "ColdFormedMember": "psi purlinLateralRatio", "PlatedPanel": "compressionStress stressX stressZ designTemperature",
    "SiloShell": "meridionalStress hoopStress temperatureChange ringOffset", "TowerLeg": "guyAngle", "CraneRunway": "longitudinalStress", "Restraint": "loadHeight designAxial",
    "WeldGroup": "shearForce eccentricity", "HollowJoint": "chordStress brace1Force brace2Force gap", "FrameAction": "fx fz my", "FatigueStress": "fibreZ fibreY", "FastenedJoint": "shearForce tensionForce",
}
POSITIVE = {
    "SteelMaterial": "fy fu eModulus gModulus", "SteelSection": "h b tw tf area iy iz it wElY wElZ wPlY wPlZ", "SteelMember": "length bucklingLengthY bucklingLengthZ deflectionLimitRatio",
    "FireExposure": "sectionFactor mu0", "ColdFormedMember": "bBar thickness kSigma fy grossResistance", "PlatedPanel": "a b thickness fy kSigma", "SiloShell": "thickness radius fy", "CraneRunway": "webThickness fy phi",
    "Storey": "height verticalLoad horizontalLoad drift buildingHeight", "ParametricSection": "height webThickness tolerance",
    "HollowJoint": "chordWidth chordHeight chordThickness chordFy brace1Width brace1Height brace1Thickness brace1Angle brace2Width brace2Height brace2Thickness brace2Angle braceFy",
    "FoundationBlock": "blockLength blockWidth concreteFck groutFck", "FatigueStress": "cycles", "MaterialDuctility": "elongation ultimateStrain", "FastenedJoint": "diameter headThickness baseThickness headStrength baseStrength",
}
SHARE = {"SteelMember": "torquePosition", "FrameAction": "startRatio endRatio"}


def rule(definition, field):
    inside = lambda table: field in table.get(definition, "").split()
    if inside(FREE):
        return {}
    return {"exclusiveMinimum": 0} if inside(POSITIVE) else {"minimum": 0, "maximum": 1} if inside(SHARE) else {"minimum": 0}


def numbers(schema):
    return {(d, f): v for d, body in schema["$defs"].items() for f, v in body.get("properties", {}).items() if v.get("type") == "number"}


def bounded(path):
    text = open(path, encoding="utf-8").read()
    tree = json.loads(text)
    for (definition, field), value in numbers(tree).items():
        want = rule(definition, field)
        have = {k: value[k] for k in ("minimum", "exclusiveMinimum", "maximum") if k in value}
        if want == have:
            continue
        assert not have, (path, definition, field, have)
        start = re.search(r'\n    "%s":\{' % definition, text).start()
        at = text.index('"properties":{', start)
        head = '"%s":{"type":"number"' % field
        at = text.index(head, at) + len(head)
        text = text[:at] + "".join(',"%s":%d' % kv for kv in want.items()) + text[at:]
        value.update(want)
    assert json.loads(text) == tree
    return text, tree


def collections(tree):
    return {k: (v.get("items") or v).get("$ref", "").split("/")[-1] for k, v in tree["properties"].items()}


def changed_leaf(tree, before, after):
    """The (definition, field) pairs that differ between two documents."""
    found = set()

    def rows(definition, a, b):
        for x, y in zip(a, b):
            for k, v in x.items():
                if v == y.get(k) or not isinstance(x, dict):
                    continue
                nested = (tree["$defs"][definition]["properties"][k].get("items") or tree["$defs"][definition]["properties"][k]).get("$ref", "").split("/")[-1]
                if isinstance(v, list):
                    rows(nested, v, y[k])
                elif isinstance(v, dict):
                    rows(nested, [v], [y[k]])
                else:
                    found.add((definition, k))

    names = collections(tree)
    for k, v in before.items():
        if v != after[k] and isinstance(v, list):
            rows(names[k], v, after[k])
    return found


def main():
    out, schema = {}, ROOT + "/🧬️schema"
    for name in ("/📸️snapshot/🔣️.json", "/🔣️.json"):
        text, tree = bounded(schema + name)
        out[schema + name] = text
        if "snapshot" in name:
            snapshot = tree
    fields = numbers(snapshot)
    unmapped, leaves = [], 0
    for folder in sorted(os.listdir(schema + "/🧬️mutations")):
        path = f"{schema}/🧬️mutations/{folder}/🧬️schema/🔣️.json"
        if "change-" not in folder or not os.path.isfile(path):
            continue
        text = open(path, encoding="utf-8").read()
        props = [k for k, v in json.loads(text)["properties"].items() if v.get("type") == "number"]
        if not props:
            continue
        fixture = f"{ROOT}/🧪️tests/🧫️fixtures/🧬️mutations/{folder}/✅apply"
        load = lambda n: json.load(open(f"{fixture}/🔣️.{n}.json", encoding="utf-8"))
        found = [f for f in changed_leaf(snapshot, load("before"), load("after")) if f in fields] if os.path.isdir(fixture) else []
        if len(props) != 1 or len(found) != 1:
            unmapped.append((folder, props, sorted(found)))
            continue
        leaves += 1
        want = rule(*found[0])
        value = json.loads(text)["properties"][props[0]]
        have = {k: value[k] for k in ("minimum", "exclusiveMinimum", "maximum") if k in value}
        if want == have:
            continue
        assert not have, (folder, have)
        head = '    "%s": {\n      "type": "number"' % props[0]
        assert text.count(head) == 1, folder
        out[path] = text.replace(head, head + "".join(',\n      "%s": %d' % kv for kv in want.items()))
    changed = {p: t for p, t in out.items() if open(p, encoding="utf-8").read() != t}
    bound = [k for k in fields if rule(*k)]
    print("numbers", len(fields), "bounded", len(bound), "positive", sum("exclusiveMinimum" in rule(*k) for k in fields), "free", len(fields) - len(bound), "mutation leaves", leaves, "unmapped", unmapped, "files changed", len(changed))
    known = lambda t: [(d, f) for d, fs in t.items() for f in fs.split() if (d, f) not in fields]
    print("unknown names", known(FREE), known(POSITIVE), known(SHARE))
    if APPLY:
        for p, t in changed.items():
            json.loads(t)
            open(p, "w", encoding="utf-8").write(t)
        print("applied")


main()
