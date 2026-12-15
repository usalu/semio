"""ws13 P1: adds the 3D continuum load kinds and support springs to every generated schema file (JSON, GraphQL, proto), editing only the matching unions."""
import copy, json, os, sys, re
ROOT = sys.argv[1]

def num(en, de, desc_en, desc_de, unit, step, order, precision=2, minimum=None):
    ui = {"widget": "stepper", "role": "value", "label": {"en": en, "de": de}}
    if desc_en: ui["description"] = {"en": desc_en, "de": desc_de}
    if unit: ui["unit"] = unit
    ui.update({"step": step, "precision": precision, "group": "load", "order": order})
    p = {"type": "number", "format": "double"}
    if minimum is not None: p["minimum"] = minimum
    p["x-semio-ui"] = ui
    return p

TRACTION = ("Traction in Pa along the global axis.", "Flächenlast in Pa entlang der globalen Achse.")
FORCE = ("Force in N along the global axis.", "Kraft in N entlang der globalen Achse.")
COORD = ("Global coordinate in m of a point inside the solid.", "Globale Koordinate in m eines Punkts im Volumenkörper.")

def solid_ref(template, order):
    p = copy.deepcopy(template); p["x-semio-ui"]["order"] = order; return p

def build(area_variant, nodal_variant, udl_variant):
    props = area_variant["properties"]
    solid = props["solidId"]; node = nodal_variant["properties"]["nodeId"]; dof = nodal_variant["properties"]["dof"]; element = udl_variant["properties"]["elementId"]
    def ref(p, order): p = copy.deepcopy(p); p["x-semio-ui"]["order"] = order; return p
    def variant(kind, label, fields):
        props = {"kind": {"const": kind, "x-semio-ui": {"widget": "hidden", "role": "discriminator", "label": {"en": "Load type", "de": "Lastart"}}}}
        if "id" in nodal_variant["properties"]: props["id"] = copy.deepcopy(nodal_variant["properties"]["id"])
        props.update(fields)
        return {"type": "object", "additionalProperties": False, "required": ["kind", "id", *fields.keys()], "properties": props, "x-semio-ui": {"label": label}}
    face = {"type": "integer", "format": "uint64", "minimum": 0, "x-semio-ui": {"widget": "stepper", "role": "value", "label": {"en": "Solid face", "de": "Körperfläche"}, "description": {"en": "Index of the face: 0 the base, 1 the top, 2 and up the side walls over the footprint edges (outline first, then holes).", "de": "Index der Fläche: 0 die Basis, 1 die Oberseite, ab 2 die Seitenwände über den Grundrisskanten (zuerst die Aussenkanten, dann die Löcher)."}, "step": 1, "precision": 0, "group": "load", "order": 40}}
    ax = lambda a: ("Traction " + a, "Flächenlast " + a)
    out = [
        variant("face", {"en": "Face load", "de": "Flächenlast"}, {"solidId": ref(solid, 30), "face": face,
            "fx": num("Traction x", "Flächenlast x", *TRACTION, "Pa", 1000, 50), "fy": num("Traction y", "Flächenlast y", *TRACTION, "Pa", 1000, 60), "fz": num("Traction z", "Flächenlast z", *TRACTION, "Pa", 1000, 70)}),
        variant("point", {"en": "Point load in solid", "de": "Punktlast im Volumenkörper"}, {"solidId": ref(solid, 30),
            "x": num("Position x", "Position x", *COORD, "m", 0.1, 40), "y": num("Position y", "Position y", *COORD, "m", 0.1, 50), "z": num("Position z", "Position z", *COORD, "m", 0.1, 60),
            "fx": num("Force x", "Kraft x", *FORCE, "N", 1000, 70), "fy": num("Force y", "Kraft y", *FORCE, "N", 1000, 80), "fz": num("Force z", "Kraft z", *FORCE, "N", 1000, 90)}),
        variant("thermal", {"en": "Temperature change of a solid", "de": "Temperaturänderung eines Volumenkörpers"}, {"solidId": ref(solid, 30),
            "deltaT": num("Temperature change", "Temperaturänderung", "Uniform temperature change in K, above absolute zero.", "Gleichmässige Temperaturänderung in K, oberhalb des absoluten Nullpunkts.", "K", 1, 40)}),
        variant("memberThermal", {"en": "Temperature change of a member", "de": "Temperaturänderung eines Stabs"}, {"elementId": ref(element, 30),
            "deltaT": num("Temperature change", "Temperaturänderung", "Uniform temperature change in K, above absolute zero.", "Gleichmässige Temperaturänderung in K, oberhalb des absoluten Nullpunkts.", "K", 1, 40)}),
        variant("prescribed", {"en": "Prescribed displacement", "de": "Vorgegebene Verschiebung"}, {"nodeId": ref(node, 30), "dof": ref(dof, 40),
            "value": num("Displacement", "Verschiebung", "Displacement in m or rotation in rad of a DOF that a support restrains.", "Verschiebung in m oder Verdrehung in rad eines Freiheitsgrads, den ein Auflager sperrt.", "m", 0.001, 50)}),
    ]
    return out

def as_patch(v):
    v = copy.deepcopy(v); v["required"] = ["kind"]; v["properties"].pop("id", None); return v

def spring_prop():
    names = [("tx", "Spring X", "Feder x", "N/m"), ("ty", "Spring Y", "Feder y", "N/m"), ("tz", "Spring Z", "Feder z", "N/m"), ("rx", "Rotational spring about X", "Drehfeder um x", "N*m"), ("ry", "Rotational spring about Y", "Drehfeder um y", "N*m"), ("rz", "Rotational spring about Z", "Drehfeder um z", "N*m")]
    props = {n: {"type": "number", "format": "double", "minimum": 0, "default": 0, "x-semio-ui": {"widget": "stepper", "role": "value", "label": {"en": en, "de": de}, "unit": u, "step": 1000, "precision": 2, "group": "spring", "order": 0}} for n, en, de, u in names}
    return {"type": "object", "additionalProperties": False, "properties": props, "default": {}, "x-semio-ui": {"role": "value", "label": {"en": "Elastic support", "de": "Elastische Lagerung"}, "group": "record", "order": 40}}

def spring_patch_props():
    names = [("springTx", "Spring X", "Feder x"), ("springTy", "Spring Y", "Feder y"), ("springTz", "Spring Z", "Feder z"), ("springRx", "Rotational spring about X", "Drehfeder um x"), ("springRy", "Rotational spring about Y", "Drehfeder um y"), ("springRz", "Rotational spring about Z", "Drehfeder um z")]
    return {n: {"type": "number", "format": "double", "minimum": 0, "x-semio-ui": {"label": {"en": en, "de": de}, "widget": "stepper"}} for n, en, de in names}

changed = []
def edit(o):
    n = 0
    if isinstance(o, dict):
        one = o.get("oneOf")
        if isinstance(one, list) and one and all(isinstance(v, dict) for v in one):
            kinds = {v.get("properties", {}).get("kind", {}).get("const"): v for v in one}
            if "area" in kinds and "nodal" in kinds and "memberUdl" in kinds and "face" not in kinds and "solidId" in kinds["area"]["properties"]:
                full = build(kinds["area"], kinds["nodal"], kinds["memberUdl"])
                patch_style = "id" not in kinds["area"]["properties"]
                one.extend(as_patch(v) if patch_style else v for v in full)
                n += 1
        props = o.get("properties")
        if isinstance(props, dict) and "fixed" in props and "nodeId" in props and "spring" not in props:
            props["spring"] = spring_prop(); n += 1
        if isinstance(props, dict) and "tx" in props and "rz" in props and "nodeId" in props and "springTx" not in props:
            props.update(spring_patch_props()); n += 1
        for v in list(o.values()): n += edit(v)
    elif isinstance(o, list):
        for v in o: n += edit(v)
    return n

for dp, dn, fn in os.walk(ROOT):
    if "node_modules" in dp: continue
    for f in fn:
        if f != "🔣️.json": continue
        p = os.path.join(dp, f)
        try: raw = open(p, encoding="utf-8", newline="").read(); crlf = "\r\n" in raw; d = json.loads(raw)
        except Exception: continue
        n = edit(d)
        if n:
            text = json.dumps(d, ensure_ascii=False, indent=2) + ("\n" if raw.endswith("\n") else "")
            text = re.sub(r"e([+-])0(\d)\b", r"e\1\2", text).replace("e+", "e+")
            if crlf: text = text.replace("\n", "\r\n")
            open(p, "w", encoding="utf-8", newline="").write(text)
            changed.append((p.replace(ROOT, ""), n))
for c in changed: print(c)
