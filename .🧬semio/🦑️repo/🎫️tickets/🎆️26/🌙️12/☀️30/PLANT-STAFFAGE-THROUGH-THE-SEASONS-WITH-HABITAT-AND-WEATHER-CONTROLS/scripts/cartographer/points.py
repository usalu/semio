"""📍️ Writes the known points of `points.txt` into the fixture `🧫️fixtures/🗺️world/🔣️.json`, one point per line; ids must be unique."""
import json, pathlib
HERE = pathlib.Path(__file__).resolve().parent
OUT = HERE.parents[8] / "🎓️teaching/🏛️architecture/🧍️staffage/🧫️fixtures/🗺️world/🔣️.json"
points = []
for line in (HERE / "points.txt").read_text().splitlines():
    if line[:1] in "LS" and line[1:2] == " ":
        words = line[2:].split()
        points += [{"id": a, "at": [float(b), float(c)], "land": line[0] == "L"} for a, b, c in zip(words[::3], words[1::3], words[2::3])]
ids = [p["id"] for p in points]
assert len(set(ids)) == len(ids), [i for i in ids if ids.count(i) > 1]
dump = lambda v: json.dumps(v, ensure_ascii=False, separators=(",", ":"))
OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_text('{"limits":{"pointsFrom":6000,"pointsTo":9000,"decimals":2},\n"points":[\n' + ",\n".join(dump(p) for p in points) + '\n],\n"expected":{"land":' + dump([p["land"] for p in points]) + "}}\n")
print(len(points), "points,", sum(p["land"] for p in points), "land,", sum(not p["land"] for p in points), "sea")
