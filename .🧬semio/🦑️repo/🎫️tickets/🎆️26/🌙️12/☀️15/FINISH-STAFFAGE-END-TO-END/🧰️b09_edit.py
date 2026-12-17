"""🧰️ Text surgery of batch b09: puts one hand-typed `representations[k]` object into an asset file (or a rendition file) and leaves every other byte as it is.

No geometry lives here: every number is typed in the per-asset script beside this file (`🧰️<slug>.py`).
Usage in a script: `put_realistic("🔌️appliances", "electric-kettle", 500, representation)`.
"""
import json
import os
import re

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../../.."))
CATALOG = os.path.join(ROOT, "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog")
DECODER = json.JSONDecoder()


def text(en, de):
    return {"en": en, "de": de}


def decisions(**entries):
    """The eight decision texts of a realistic drawing, each given as (en, de)."""
    keys = ("silhouette", "retained", "merged", "omitted", "thinElements", "hatching", "styles", "overlays")
    assert set(entries) == set(keys), sorted(set(keys) ^ set(entries))
    return {key: text(*entries[key]) for key in keys}


def _span(source, key, wanted):
    """The (start, end) of the value of `"key": {…}` whose decoded object satisfies `wanted`."""
    found = []
    for match in re.finditer(r'"%s"\s*:\s*\{' % key, source):
        obj, end = DECODER.raw_decode(source, match.end() - 1)
        if wanted(obj):
            found.append((match.end() - 1, end, match.start()))
    assert len(found) == 1, f"{len(found)} candidates for {key}"
    return found[0]


def _pretty(obj, indent):
    """Indented like the asset files: two spaces a level, one shape and one decision on one line each."""
    pad = " " * indent
    flat = lambda value: json.dumps(value, ensure_ascii=False)
    lines = ["{"]
    items = list(obj.items())
    for at, (key, value) in enumerate(items):
        comma = "," if at < len(items) - 1 else ""
        if key == "geometry":
            lines.append(f'{pad}  "geometry": {{')
            views = list(value.items())
            for v, (view, shapes) in enumerate(views):
                lines.append(f'{pad}    "{view}": [')
                lines += [f"{pad}      {flat(shape)}{',' if s < len(shapes) - 1 else ''}" for s, shape in enumerate(shapes)]
                lines.append(f"{pad}    ]{',' if v < len(views) - 1 else ''}")
            lines.append(f"{pad}  }}{comma}")
        elif key == "decisions":
            lines.append(f'{pad}  "decisions": {{')
            entries = list(value.items())
            lines += [f'{pad}    "{name}": {flat(entry)}{"," if e < len(entries) - 1 else ""}' for e, (name, entry) in enumerate(entries)]
            lines.append(f"{pad}  }}{comma}")
        else:
            lines.append(f'{pad}  "{key}": {flat(value)}{comma}')
    lines.append(pad + "}")
    return "\n".join(lines)


def put_realistic(category, slug, k, representation):
    """Replaces the one `representations[k]` object of the asset (unavailable, or the authored one of an earlier run of this script)."""
    path = os.path.join(CATALOG, category, slug, "🔣️.json")
    with open(path, encoding="utf8") as file:
        source = file.read()
    start, end, key_at = _span(source, str(k), lambda o: o.get("denominator") == k and ("cause" in o or "pens" in o))
    indent = key_at - (source.rfind("\n", 0, key_at) + 1)
    result = source[:start] + _pretty(representation, indent) + source[end:]
    document = json.loads(result)
    assert document["asset"]["representations"][str(k)] == representation
    before = json.loads(source)
    before["asset"]["representations"][str(k)] = representation
    assert before == document, "something else changed"
    with open(path, "w", encoding="utf8") as file:
        file.write(result)
    counts = {view: len(shapes) for view, shapes in representation["geometry"].items()}
    print(f"{slug} 1:{k}: realistic drawing written, shapes {counts}")


PENS_500 = {"body": 0.13, "detail": None, "texture": None, "glazing": None, "ground": 0.18}
RANGE_500 = {"minDenominator": 350, "maxDenominator": 1000}


def authored_500(geometry, texts, pens=None):
    return {"status": "authored", "denominator": 500, "validRange": dict(RANGE_500), "pens": dict(pens or PENS_500), "hatches": [], "geometry": geometry, "decisions": texts}
