"""🧺 The one closed tapered box that stands for the wire basket of `mobility-scooter-user` at 1:500 (the envelope of the wire basket: floor underside to rim top, rim to rim): `typify` reduces a list of solids or shapes to it in the text of a document, so that no other byte changes."""
import json
import re

from spans import children, span

WIRES = re.compile(r"^basket-(rim|post|wire)-")
BOTTOM = {"rx": "0.106", "ry": "0.153"}
TOP = {"y": "0.622808", "rx": "0.119808", "ry": "0.177808"}


def widen(part, size):
    """↔️ The text of one section with the half sizes of the floor sheet replaced."""
    for key, old in (("rx", "0.104"), ("ry", "0.151")):
        part, count = re.subn(rf'("{key}":\s*){re.escape(old)}\b', rf"\g<1>{size[key]}", part)
        assert count == 1, (key, part[:80])
    return part


def typify(text, path, solid):
    """🧺 The text with the list at `path` reduced to the one basket box (`solid`: None for a list that only loses the wires, True for body solids, False for drawn shapes)."""
    start, _ = span(text, path)
    items = [(json.loads(text[s:e]), s, e) for _, s, e in children(text, start)]
    wires = [(s, e) for item, s, e in items if WIRES.match(item.get("of", item["id"]))]
    assert len(wires) == 16, (path, len(wires))
    for s, e in reversed(wires):
        text = text[: text.rindex(",", 0, s)] + text[e:]
    if solid is None:
        return text
    item, s, e = next(found for found in items if found[0]["id"] == "basket")
    body = text[s:e]
    assert [section["at"][1] for section in item["sections"]] == [0.365, 0.374] and all(section["rx"] == 0.104 and section["ry"] == 0.151 for section in item["sections"]), path
    first, second = body.index('"at"'), body.rindex('"at"')
    head, low, high = body[:first], widen(body[first:second], BOTTOM), body[second:]
    high, count = re.subn(r"0\.374(\s*,\s*0\s*\])", TOP["y"] + r"\1", high, count=1)
    assert count == 1, path
    high = widen(high, TOP)
    if solid:
        assert item.get("sheet") is True, path
        high = re.sub(r',\s*"sheet":\s*true', "", high)
    return text[:s] + head + low + high + text[e:]
