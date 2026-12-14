"""🚌️ The hand edit of the bus's clip `depart`, as a trial copy and never a write of the catalog: city-bus.py <catalog file> <out file>. The clip accelerates with ease `in` (u²) over 8 m in 4 s, which ends at 2 · 8 / 4 = 4 m/s as its text says, and then cruises for 2 s to the key pose `pull-away-18`: 10 m in 2 s are 5 m/s, a step of 1 m/s at the key of 9 s (2.9 MN on the 12 t bus within 1/240 s, seen only at the key itself). At the stated 4 m/s the bus is 16 m from the stop after 11 s, so the key pose becomes `pull-away-16` at x = 16 m with the wheels turned by 16 m / 0.48 m = 1909.86°. Nothing else changes."""
import hashlib, json, sys

source, out = sys.argv[1], sys.argv[2]
text = open(source, encoding="utf8").read()
result = text
for old, new, times in (
    ('"pull-away-18"', '"pull-away-16"', 2),
    ('"en": "Pulled away 18 m"', '"en": "Pulled away 16 m"', 1),
    ('"de": "Nach 18 m angefahren"', '"de": "Nach 16 m angefahren"', 1),
    ("Technical key of depart: 18 m from the stop at constant 4 m/s.", "Technical key of depart: 16 m from the stop at constant 4 m/s.", 1),
    ("Technische Schlüsselstellung von Abfahrt: 18 m von der Haltestelle bei konstant 4 m/s.", "Technische Schlüsselstellung von Abfahrt: 16 m von der Haltestelle bei konstant 4 m/s.", 1),
    ('"angleDeg": -2148.59', '"angleDeg": -1909.86', 2),
):
    assert result.count(old) == times, (old, result.count(old))
    result = result.replace(old, new)
before, after = json.loads(text)["asset"], json.loads(result)["asset"]
pose = next(p for p in after["poses"] if p["id"] == "pull-away-16")
assert pose["root"]["x"] == 18, pose["root"]
at = result.index('"id": "pull-away-16"')
start = result.index('"root": {', at)
end = result.index("}", start)
assert result[start:end].count('"x": 18') == 1
result = result[:start] + result[start:end].replace('"x": 18', '"x": 16') + result[end:]
after = json.loads(result)["asset"]
for key in before:
    assert key in ("poses", "clips") or before[key] == after[key], key
assert [p for p in before["poses"] if p["id"] != "pull-away-18"] == [p for p in after["poses"] if p["id"] != "pull-away-16"]
assert [c for c in before["clips"] if c["id"] != "depart"] == [c for c in after["clips"] if c["id"] != "depart"]
open(out, "w", encoding="utf8").write(result)
open(out.removesuffix(".json") + ".base", "w").write(hashlib.sha256(text.encode("utf8")).hexdigest()[:16] + "\n")
print("pull-away-16:", json.dumps(next(p for p in after["poses"] if p["id"] == "pull-away-16")["root"]), "keys", [(k["t"], k["pose"], k["ease"]) for k in next(c for c in after["clips"] if c["id"] == "depart")["keys"]][-2:])
