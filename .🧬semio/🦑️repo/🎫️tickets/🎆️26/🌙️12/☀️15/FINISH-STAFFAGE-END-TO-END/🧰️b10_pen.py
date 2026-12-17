"""🖋️ Pen of batch b10: writes one hand-authored scale object into an asset or rendition file as text.

Only the text of the one `"<scale>": {...}` object is replaced or inserted; every other byte of the file stays as it is.
It carries no geometry: every number comes from the per-asset sheet `🧰️<slug>.py` that calls it.
"""
import json
import os

ROOT = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
RANGES = {200: {"minDenominator": 150, "maxDenominator": 350}, 500: {"minDenominator": 350, "maxDenominator": 1000}}


def _end(text, start):
    """Index after the object or array that opens at `start`."""
    depth, i, string = 0, start, False
    while i < len(text):
        ch = text[i]
        if string:
            if ch == "\\":
                i += 1
            elif ch == '"':
                string = False
        elif ch == '"':
            string = True
        elif ch in "{[":
            depth += 1
        elif ch in "}]":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    raise ValueError("unbalanced")


def _members(text, start):
    """(key, key start, value start, value end) of every member of the object that opens at `start`."""
    out, i, end = [], start + 1, _end(text, start)
    while i < end - 1:
        ch = text[i]
        if ch == '"':
            j = i + 1
            while text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            key = text[i + 1:j]
            k = text.index(":", j) + 1
            while text[k] in " \n\t":
                k += 1
            if text[k] in "{[":
                stop = _end(text, k)
            elif text[k] == '"':
                stop = k + 1
                while text[stop] != '"':
                    stop += 2 if text[stop] == "\\" else 1
                stop += 1
            else:
                stop = k
                while text[stop] not in ",}\n":
                    stop += 1
            out.append((key, i, k, stop))
            i = stop
        else:
            i += 1
    return out


def _member(text, start, key):
    for name, at, value, stop in _members(text, start):
        if name == key:
            return at, value, stop
    return None


def _line(value):
    return json.dumps(value, ensure_ascii=False)


def _views(geometry, pad):
    rows = []
    for view in ("elevation", "front", "plan"):
        shapes = ",\n".join(f"{pad}    {_line(shape)}" for shape in geometry[view])
        rows.append(f'{pad}  "{view}": [\n{shapes}\n{pad}  ]')
    return "{\n" + ",\n".join(rows) + f"\n{pad}}}"


def _texts(decisions, pad):
    rows = ",\n".join(f'{pad}  "{name}": {_line(text)}' for name, text in decisions.items())
    return "{\n" + rows + f"\n{pad}}}"


def _write(path, before, after, keep):
    old, new = json.loads(before), json.loads(after)
    keep(old, new)
    tmp = path + ".b10"
    with open(tmp, "w", encoding="utf-8") as handle:
        handle.write(after)
    os.replace(tmp, path)


def realistic(category, slug, scale, pens, geometry, decisions):
    """Replace `asset.representations[scale]` by the authored drawing."""
    path = f"{ROOT}/{category}/{slug}/🔣️.json"
    text = open(path, encoding="utf-8").read()
    asset = _member(text, text.index("{"), "asset")[1]
    reps = _member(text, asset, "representations")[1]
    at, value, stop = _member(text, reps, str(scale))
    pad = "      "
    body = (
        "{\n"
        f'{pad}  "status": "authored",\n{pad}  "denominator": {scale},\n{pad}  "validRange": {_line(RANGES[scale])},\n'
        f'{pad}  "pens": {_line(pens)},\n{pad}  "hatches": [],\n'
        f'{pad}  "geometry": {_views(geometry, pad + "  ")},\n{pad}  "decisions": {_texts(decisions, pad + "  ")}\n{pad}}}'
    )
    after = text[:value] + body + text[stop:]

    def keep(old, new):
        old["asset"]["representations"].pop(str(scale))
        got = new["asset"]["representations"].pop(str(scale))
        assert got["status"] == "authored" and old == new, "another part of the file changed"

    _write(path, text, after, keep)


def styled(category, slug, style, scale, geometry, decisions):
    """Insert (or replace) `rendition.representations[scale]` of one style."""
    path = f"{ROOT}/{category}/{slug}/🎭️styles/{style}/🔣️.json"
    text = open(path, encoding="utf-8").read()
    rendition = _member(text, text.index("{"), "rendition")[1]
    reps = _member(text, rendition, "representations")[1]
    pad = "      "
    body = (
        "{\n"
        f'{pad}  "status": "authored",\n{pad}  "denominator": {scale},\n{pad}  "validRange": {_line(RANGES[scale])},\n'
        f'{pad}  "geometry": {_views(geometry, pad + "  ")},\n{pad}  "decisions": {_texts(decisions, pad + "  ")}\n{pad}}}'
    )
    found = _member(text, reps, str(scale))
    if found is not None:
        after = text[:found[1]] + body + text[found[2]:]
    else:
        members = _members(text, reps)
        later = [m for m in members if int(m[0]) > scale]
        if later:
            at = later[0][1]
            after = text[:at] + f'"{scale}": {body},\n{pad}' + text[at:]
        else:
            stop = members[-1][3]
            after = text[:stop] + f',\n{pad}"{scale}": {body}' + text[stop:]

    def keep(old, new):
        old["rendition"]["representations"].pop(str(scale), None)
        got = new["rendition"]["representations"].pop(str(scale))
        assert got["denominator"] == scale and old == new, "another part of the file changed"
        assert list(json.loads(after)["rendition"]["representations"]) == sorted(json.loads(after)["rendition"]["representations"], key=int)

    _write(path, text, after, keep)


def volume(category, slug, scale, kind, ident, key, old, new):
    """Replace one value of the solid `ident` in `asset.volumes[scale][kind]` where a validator demands it; `key` may be dotted (`transform.translation`) and `old` must be the value that stands there; with `old` None the key is added as the last member of the solid. Only the text of that value changes."""
    path = f"{ROOT}/{category}/{slug}/🔣️.json"
    text = open(path, encoding="utf-8").read()
    asset = _member(text, text.index("{"), "asset")[1]
    volumes = _member(text, asset, "volumes")[1]
    solids = _member(text, _member(text, volumes, str(scale))[1], kind)[1]
    i, end, found = solids + 1, _end(text, solids), None
    while i < end:
        if text[i] == "{":
            name = _member(text, i, "id")
            if json.loads(text[name[1]:name[2]]) == ident:
                found = i
                break
            i = _end(text, i)
        else:
            i += 1
    assert found is not None, f"no solid {ident} in volumes.{scale}.{kind}"
    at = found
    if old is None and _member(text, found, key) is None:
        last = _members(text, found)[-1]
        line = text.rfind("\n", 0, last[1]) + 1
        after = text[:last[3]] + f',\n{text[line:last[1]]}"{key}": {_line(new)}' + text[last[3]:]
    else:
        for step in key.split("."):
            _, at, stop = _member(text, at, step)
        now = json.loads(text[at:stop])
        if now == new:
            return
        assert now == old, f"{ident}.{key} is {now}, expected {old}"
        after = text[:at] + _line(new) + text[stop:]

    def keep(before, since):
        def value(doc):
            node = next(solid for solid in doc["asset"]["volumes"][str(scale)][kind] if solid["id"] == ident)
            for step in key.split(".")[:-1]:
                node = node[step]
            return node

        value(before)[key.split(".")[-1]] = new
        assert before == since, "another part of the file changed"

    _write(path, text, after, keep)


def both(en, de):
    return {"en": en, "de": de}


# ── notation only (no geometry of its own): the words a sheet spells its shapes with ──
def mark(ident, bone, swatch, tone, role="body", **geometry):
    """One styled shape; `geometry` is its kind and its hand-set numbers."""
    return {"id": ident, "bone": bone, "role": role, "z": 0, "filled": True, "tone": tone, "swatch": swatch, **geometry}


def part(ident, bone, tone, material, role="body", **more):
    """One realistic shape (no swatch); `more` is region(s), kind and numbers."""
    return {"id": ident, "bone": bone, "role": role, "z": 0, "filled": True, "tone": tone, "material": material, **more}


def sections(rows, rotation=None):
    """Loft sections from rows `(at, rx, ry)` or `(at, rx, ry, exponent)`, all with one section rotation."""
    out = []
    for row in rows:
        section = {"at": list(row[0]), "rx": row[1], "ry": row[2]}
        if len(row) > 3:
            section["exponent"] = row[3]
        if rotation is not None:
            section["rotation"] = rotation
        out.append(section)
    return {"kind": "loft", "sections": out}


def poly(points, **solid):
    return {"kind": "poly", "points": [list(p) for p in points], "closed": True, **({"solid": solid} if solid else {})}


def rect(x, y, w, h, r=None):
    return {"kind": "rect", "x": x, "y": y, "w": w, "h": h, **({"r": r} if r else {})}


def order(shapes, ranks):
    """The shapes of one view in paint order, each with the `z` of that view."""
    return [{**shapes[name], "z": z} for name, z in ranks]

