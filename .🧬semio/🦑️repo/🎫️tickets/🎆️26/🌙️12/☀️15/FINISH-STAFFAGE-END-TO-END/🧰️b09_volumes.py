"""🧊️ Batch b09: the few fields of `asset.volumes["500"]` that the rule `volumes-feature` demands once the 1:500 drawing exists.

A solid may not be thinner than min(75 mm, the thinnest filled shape drawn for its bone). Where a thin part is drawn, the drawing shows it at its
true depth (see the sheets `🧰️<slug>.py`) and the solid stays as it is. What is left is typed here, per solid:
- `texture`: a part the 1:500 drawing leaves out because it is below the feature (a switch, a spindle, a flame, an inner wheel, a wall screw);
  it stays in the model, outside the generalised mass;
- `sheet`: a true thin sheet (a floor plate, a back panel, a shell half);
- a size, where a schematic member, support or mass marker was a few millimetres thinner than the part drawn for its bone.
Only the named solids change, as text; everything else of the file stays byte for byte.
Run: python3 "<this file>" [write] [slug …]   (without `write` it only lists the edits)"""
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "../../../../../../.."))
CATALOG = os.path.join(ROOT, "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🔌️appliances")
DECODER = json.JSONDecoder()
TEXTURE, SHEET = {"texture": True}, {"sheet": True}

EDITS = {
    "electric-kettle": {  # the base, the grip and the spout are drawn at their depth; rocker and water marker are not drawn
        ("structure", "member-switch"): TEXTURE,
        ("structure", "member-water"): TEXTURE,
    },
    "electricity-meter": {  # the wall plate is drawn 26 mm deep; the two screw points are not drawn
        ("structure", "support-wall-screw-top"): TEXTURE,
        ("structure", "support-wall-screw-bottom"): TEXTURE,
    },
    "gas-boiler": {  # panel 16 mm, collar 50 mm and stubs 40 mm are drawn; the flue-gas ring is a 4.5 mm skin inside the collar
        ("thermal", "th-flue-gas"): TEXTURE,
        ("structure", "member-connections"): {"size": [0.34, 0.06, 0.04]},
    },
    "gas-hob": {  # plate 20 mm, burner 35 mm, pan support 20 mm and knob 30 mm are drawn; the flame is not
        ("thermal", "th-burner"): {"=": {"id": "th-burner", "of": "burner", "region": "burner", "sectionFaces": ["-v"]}},  # the drawn burner itself, as at 1:200
        ("thermal", "th-flame"): TEXTURE,
        ("thermal", "th-flame-plume"): TEXTURE,
        ("structure", "member-knob-spindle"): {"size": [0.03, 0.03, 0.06]},
        ("structure", "member-flame"): TEXTURE,
        ("structure", "member-flame-crown"): TEXTURE,
        ("structure", "member-flame-tip"): TEXTURE,
    },
    "gas-meter": {  # the pressed seam is drawn 9 mm high; the index pointer is not drawn
        ("structure", "member-pointer-spindle"): TEXTURE,
    },
    "kitchen-extractor-hood": {  # the rolled rim is drawn 45 mm high; the damper leaves inside the shaft are not drawn
        ("structure", "support-wall-hook"): {"size": [0.045, 0.045, 0.31], "transform": {"translation": [-0.0225, 0.19, 0]}},
        ("structure", "support-wall-rest"): {"size": [0.045, 0.045, 0.31], "transform": {"translation": [-0.0225, 0.03, 0]}},
        ("structure", "member-damper-left-leaf"): TEXTURE,
        ("structure", "member-damper-right-leaf"): TEXTURE,
    },
    "laptop": {  # base 10.5 mm and lid 6.5 mm are drawn at their depth
        ("thermal", "th-underside"): SHEET,
        ("thermal", "th-deck"): SHEET,
        ("structure", "floor-plate"): SHEET,
        ("structure", "back-plate"): SHEET,
        ("structure", "mass-base"): {"radii": [0.025, 0.00525, 0.045]},
        ("structure", "mass-lid"): {"radii": [0.025, 0.00325, 0.045]},
    },
    "mvhr-unit": {  # casing and spigot row are drawn; the wheel, the filters, the air skins, the duct joints and the wall rails are inside or behind
        ("body", "impeller"): TEXTURE,
        ("thermal", "th-filters"): TEXTURE,
        ("thermal", "th-supply-air"): TEXTURE,
        ("thermal", "th-extract-air"): TEXTURE,
        ("structure", "member-back"): SHEET,
        ("structure", "joint-impeller-shaft"): TEXTURE,
        ("structure", "joint-spigot-a"): TEXTURE,
        ("structure", "joint-spigot-b"): TEXTURE,
        ("structure", "support-wall-hook"): TEXTURE,
        ("structure", "support-wall-rest"): TEXTURE,
    },
}


def volume_span(source, scale):
    """(start, end) of the value of `asset.volumes[scale]` in the text."""
    for match in re.finditer(r'"volumes"\s*:\s*\{', source):
        value, _ = DECODER.raw_decode(source, match.end() - 1)
        if isinstance(value.get(scale), dict) and "body" in value[scale] and "structure" in value[scale]:
            inner = re.compile(r'"%s"\s*:\s*\{' % scale).search(source, match.end())
            _, end = DECODER.raw_decode(source, inner.end() - 1)
            return inner.end() - 1, end
    raise ValueError("no volumes")


def solid_span(source, start, end, lst, sid):
    at = re.compile(r'"%s"\s*:\s*\[' % lst).search(source, start, end).end()
    while True:
        at = re.compile(r"[\s,]*").match(source, at).end()
        if source[at] == "]":
            raise KeyError(f"{lst}/{sid}")
        value, stop = DECODER.raw_decode(source, at)
        if value.get("id") == sid:
            return at, stop, value
        at = stop


def members(text):
    """The members of one object text: key -> (key start, value start, value end)."""
    out, at = {}, 1
    while True:
        at = re.compile(r"[\s,]*").match(text, at).end()
        if text[at] == "}":
            return out
        key, stop = DECODER.raw_decode(text, at)
        value_at = re.compile(r"\s*:\s*").match(text, stop).end()
        _, value_end = DECODER.raw_decode(text, value_at)
        out[key] = (at, value_at, value_end)
        at = value_end


def put(text, fields):
    """The object text with the fields set: a present value is replaced in place (nested objects field by field), a new member goes on a line of its own at the end."""
    for key, value in fields.items():
        spans = members(text)
        if key in spans:
            _, value_at, value_end = spans[key]
            old = text[value_at:value_end]
            new = put(old, value) if isinstance(value, dict) else json.dumps(value, ensure_ascii=False)
            text = text[:value_at] + new + text[value_end:]
        else:
            last = max(end for _, _, end in spans.values())
            first = min(start for start, _, _ in spans.values())
            lead = text[1:first]  # the line break and indent in front of a member
            text = text[:last] + "," + lead + json.dumps(key) + ": " + json.dumps(value, ensure_ascii=False) + text[last:]
    return text


def restate(text, value):
    """The object text reduced to the members of `value`, each kept as it was written where it is unchanged."""
    spans, old = members(text), json.loads(text)
    first = min(start for start, _, _ in spans.values())
    last = max(end for _, _, end in spans.values())
    lead = text[1:first]
    parts = [json.dumps(k) + ": " + (text[spans[k][1]:spans[k][2]] if k in old and old[k] == v else json.dumps(v, ensure_ascii=False)) for k, v in value.items()]
    return "{" + lead + ("," + lead).join(parts) + text[last:]


def merged(value, fields):
    out = dict(value)
    for key, new in fields.items():
        out[key] = merged(out[key], new) if isinstance(new, dict) and isinstance(out.get(key), dict) else new
    return out


def apply(slug, edits, write):
    path = os.path.join(CATALOG, slug, "🔣️.json")
    source = open(path, encoding="utf8").read()
    before = json.loads(source)
    for (lst, sid), fields in edits.items():
        start, end = volume_span(source, "500")
        at, stop, value = solid_span(source, start, end, lst, sid)
        new = dict(fields["="]) if "=" in fields else merged(value, fields)
        if new == value:
            print(f"  {slug} {lst}/{sid}: already so")
            continue
        text = restate(source[at:stop], new) if "=" in fields else put(source[at:stop], fields)
        assert json.loads(text) == new, f"{slug} {lst}/{sid}"
        print(f"  {slug} {lst}/{sid}: " + ("restated as " + json.dumps(new) if "=" in fields else ", ".join(f"{k} {json.dumps(value.get(k))} -> {json.dumps(new[k])}" for k in fields)))
        source = source[:at] + text + source[stop:]
        solids = before["asset"]["volumes"]["500"][lst]
        solids[next(i for i, s in enumerate(solids) if s["id"] == sid)] = new
    assert json.loads(source) == before, "something else changed"
    if write:
        open(path, "w", encoding="utf8").write(source)
        print(f"written {slug}")


if __name__ == "__main__":
    only = [a for a in sys.argv[1:] if a != "write"]
    for slug, edits in EDITS.items():
        if not only or slug in only:
            apply(slug, edits, "write" in sys.argv)
