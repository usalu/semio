"""🧩 The few solids and edits the joins of carried objects are made of, on a `Doc` of `edit.py`: `joint` a capsule of the structure between two members (the fingers or the strap that pass the load of an object on, as `joint-st-cup-metacarpus-r` of the coffee drinker does), `say` a sentence added to a decision text of a scale, `pen` the pen of a drawn shape in the three views."""
import math


def along(a, b, by):
    """The point `by` metres beyond `b` on the line from `a` to `b`."""
    d = [q - p for p, q in zip(a, b)]
    n = math.sqrt(sum(x * x for x in d)) or 1
    return [round(q + x / n * by, 5) for q, x in zip(b, d)]


def joint(doc, scale, ident, bone, a, b, r, member=None, into=0.003, note="", part="joint"):
    """A joint capsule of radius `r` in the frame of `bone` from the surface point `a` of one member to the surface point `b` of the other, each end `into` metres inside its member; a solid with the id is replaced."""
    solid = {"id": ident, "kind": "capsule", "bone": bone, "material": "bone", "role": "body", "tone": 0.85, "p0": along(b, a, into), "p1": along(a, b, into), "r0": r, "r1": r, "member": member or bone, "part": part}
    base = ("asset", "volumes", str(scale), "structure")
    if doc.has(base, ident):
        doc.replace(doc.solid(scale, "structure", ident), solid, note)
    else:
        doc.append(base, solid, note)


def say(doc, scale, index, en, de):
    """Adds a sentence to decision `index` (0 body, 1 thermal, 2 structure) of the volumes of a scale, once."""
    path = ("asset", "volumes", str(scale), "decisions", index)
    text = doc.get(path)
    if en in text["en"]:
        return
    doc.replace(path, {"en": text["en"] + " " + en, "de": text["de"] + " " + de}, "decision")


def note(doc, scale, key, en, de):
    """Adds a sentence to the decision `key` of the representation of a scale, once."""
    path = ("asset", "representations", str(scale), "decisions", key)
    text = doc.get(path)
    if en in text["en"]:
        return
    doc.replace(path, {"en": text["en"] + " " + en, "de": text["de"] + " " + de}, "decision")


def pen(doc, scale, ident, mm):
    """The pen of the shape in every view that draws it: `mm`, or the pen of its role when `mm` is None."""
    for view in ("elevation", "front", "plan"):
        base = ("asset", "representations", str(scale), "geometry", view)
        if not doc.has(base, ident):
            continue
        path = doc.shape(scale, view, ident)
        if mm is None:
            if "penMm" in doc.get(path):
                doc.drop(path, "penMm", "pen of the role")
        elif doc.get(path).get("penMm") != mm:
            doc.set(path, "penMm", mm, "pen")


def grip(doc, scale, ident, z, rx, kind="body"):
    """Closes a mitten hand (a loft along its bone) round what it holds: every section moves to `z` across the palm and the thickest section becomes `rx` thick, the others in proportion, so the back of the hand stays and the palm side reaches the object as the closed fingers do."""
    path = doc.solid(scale, kind, ident)
    sections = doc.get(path)["sections"]
    widest = max(section["rx"] for section in sections)
    if all(section["at"][2] == z for section in sections) and abs(widest - rx) < 1e-9:
        return
    doc.replace(path + ("sections",), [{**section, "at": [section["at"][0], section["at"][1], z], "rx": round(section["rx"] * rx / widest, 5)} for section in sections], "grip")


def carry(doc, scale, ident, of, member, part="joint"):
    """A solid of the structure that is the body solid `of` itself (a clamp, a strap, a handle that passes load on), once."""
    base = ("asset", "volumes", str(scale), "structure")
    if not doc.has(base, ident):
        doc.append(base, {"id": ident, "of": of, "member": member, "part": part})


def move(doc, scale, kind, ident, changes, why=""):
    """Sets fields of a solid (`changes`: field -> value), each only when it differs."""
    path = doc.solid(scale, kind, ident)
    for key, value in changes.items():
        if doc.get(path).get(key) != value:
            doc.set(path, key, value, why)


def section(doc, scale, kind, ident, index, at=None, first=None):
    """A loft section: `at` moves section `index`; `first` puts a new section before section 0 unless the loft already starts with it."""
    path = doc.solid(scale, kind, ident) + ("sections",)
    sections = doc.get(path)
    if first is not None and sections[0] != first:
        doc.insert(path + (0,), first, "section", before=True)
    if at is not None and sections[index]["at"] != at:
        doc.replace(path + (index, "at"), at, "section")


def add(doc, scale, kind, solid, after=None):
    """Adds a solid to a list of a scale (after the solid `after`, else at the end), once."""
    base = ("asset", "volumes", str(scale), kind)
    if doc.has(base, solid["id"]):
        return
    if after is None:
        doc.append(base, solid)
    else:
        doc.insert(doc.solid(scale, kind, after), solid)


R = {50: 0.004, 100: 0.008, 200: 0.015, 500: 0.0375}


def pair(doc, scale, name, bone, a, b, r=None, into=None, part="joint"):
    """The same joint on the left and on the right: `name` and `bone` carry `{s}` for the side, `a` and `b` are the left points and the right ones mirror them in z."""
    for side, sign in (("l", 1), ("r", -1)):
        joint(doc, scale, name.format(s=side), bone.format(s=side), [a[0], a[1], sign * a[2]], [b[0], b[1], sign * b[2]], r or R[scale], into=into if into is not None else min(0.003 * scale / 50, 0.01), part=part)


def from_body(doc, scale, view, ident, of, why=""):
    """Draws the shape of one view from the body solids `of` themselves (`kind: body`), keeping its bone, role, order, tone, region, material and pen."""
    path = doc.shape(scale, view, ident)
    shape = doc.get(path)
    if shape["kind"] == "body":
        return
    kept = {k: v for k, v in shape.items() if k in ("id", "bone", "role", "z", "filled", "tone", "region", "regions", "material", "penMm", "title", "hatch")}
    doc.replace(path, {**kept, "kind": "body", "of": of}, why)
