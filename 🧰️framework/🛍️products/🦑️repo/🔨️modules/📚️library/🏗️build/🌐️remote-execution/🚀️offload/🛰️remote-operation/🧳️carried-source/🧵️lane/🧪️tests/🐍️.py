"""🐍️ The independent oracle of the lane of a carried source: reads the declared lane sentence and decides every case of the vectors on its own. Usage: python3 🐍️.py"""
import json, pathlib, re, sys

here = pathlib.Path(__file__).resolve().parent
library = here.parents[6]
read = lambda path: json.loads(path.read_text("utf8"))
native = read(library / "🏃️process" / "🦀️cargo" / "🛤️native" / "🧬️schema" / "🔣️.json")["definitions"]["Messages"]["const"]
schema = read(here.parent / "🧬️schema" / "🔣️.json")
pool = read(library / "⚡️caching" / "🦀️cargo" / "🗃️unit-cache" / "🧬️schema" / "🔣️.json")
vectors = read(here / "🔣️.json")


def pattern(template):
    text = re.escape(template).replace(re.escape("{lane}"), r"([^\s()]+)").replace(re.escape("{choice}"), schema["announcedNew"])
    return re.sub(r"\\\{\w+\\\}", r"\\d+", text)


def announced(text):
    return list(dict.fromkeys(match for language in native.values() for match in re.findall(pattern(language["lane"]), text)))


for case in vectors["announcements"]:
    assert sorted(announced("".join(case["chunks"]))) == sorted(case["lanes"]), case["name"]
def kind_of(lane, blocks):
    if not re.fullmatch(r"[a-z0-9]{1,12}", lane) or lane.startswith("q"):
        return "form"
    if lane == "other":
        return "older"
    if lane not in ("own", "second"):
        return "gone"
    return blocks.get(lane, "removed")


def listing(before, after, stands):
    if before is None or after is None:
        return None
    names = [lane for lane in sorted(before) if re.fullmatch(r"[a-z0-9]{1,12}", lane) and (lane in after) == stands]
    more = len(names) - schema["listedLanes"]
    return ", ".join(names[: schema["listedLanes"]]) + (f" +{more}" if more > 0 else "") if names else None


for case in vectors["listings"]:
    for kind, stands in (("stood", True), ("vanished", False)):
        assert listing(case["before"], case["after"], stands) == case[kind], case["name"]
        assert all("{lanes}" in schema["listings"][language][kind] for language in ("en", "de")), case["name"]
trim = read(library / "⚡️caching" / "🦀️cargo" / "🗃️unit-cache" / "🧵️lane" / "🏊️pool" / "🧹️idle-trim" / "🧬️schema" / "🔣️.json")
fields = lambda record, names: None if record is None else [record.get(name) for name in names]
who = lambda record: fields(record, trim["takerFields"])
whole = lambda record: fields(record, trim["takerFields"] + trim["buildFields"])


for case in vectors["takings"]:
    held = case["announced"]
    again = case["namedAgain"]
    if held is not None and again is not None and who(again) == who(held):
        held = again
    unchanged = held is not None and whole(case["atEnd"]) == whole(held)
    assert ("removed" if unchanged and case["mark"] == "own" else "unproven") == case["kind"], case["name"]
    if case["maintenance"] is not None:
        assert unchanged == case["maintenance"], case["name"]
    assert all(case["kind"] in schema["messages"][language] for language in ("en", "de")), case["name"]
for case in vectors["endings"]:
    lanes = list(dict.fromkeys(lane for lane, choice in case["announced"] if choice == schema["announcedNew"]))
    kinds = [kind_of(lane, case["blocks"]) for lane in lanes] or ["none"]
    assert kinds == case["kinds"], case["name"]
    assert sorted({"own", "second", "other"} - {lane for lane, kind in zip(lanes, kinds) if kind == "removed"}) == case["left"], case["name"]
    assert all(kind in schema["messages"][language] for kind in kinds for language in ("en", "de")), case["name"]
sys.exit(0)
