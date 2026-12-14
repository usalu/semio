"""🚴️ The hand edit of the cyclist's clip `pedal-cycle`, as a trial copy and never a write of the catalog: pedal.py <catalog file> <out file>. The clip did not loop and eased `linear` between keys 0.025 s apart, so every limb changed speed in a step at each key and the acceleration the structure solve measures across a key (1/240 s each side) was six times the real one: 810 N at the tyres against the 775 N their friction holds, at 0.25 s and every half second after it. The clip is a steady cycle whose last key repeats the first up to whole turns of cranks, pedals and wheels, so the edit makes it loop and lets every key ease `smooth`, as `push-cycle` of `wheelchair-user` does: the tangents wrap, speed is continuous across every key and across the turn. No key value changes."""
import json, re, sys

source, out = sys.argv[1], sys.argv[2]
text = open(source, encoding="utf8").read()
start, stop = text.index('"id": "pedal-cycle"'), text.index('"id": "brake-and-stop"')
part = text[start:stop]
part, loops = re.subn(r'"loop": false', '"loop": true', part)
part, eases = re.subn(r'"ease": "linear"', '"ease": "smooth"', part)
assert loops == 1 and eases == 161, (loops, eases)
result = text[:start] + part + text[stop:]
before, after = json.loads(text)["asset"], json.loads(result)["asset"]
for key in before:
    assert key == "clips" or before[key] == after[key], key
for a, b in zip(before["clips"], after["clips"]):
    assert a["id"] == "pedal-cycle" or a == b, a["id"]
    assert [{**k, "ease": ""} for k in a["keys"]] == [{**k, "ease": ""} for k in b["keys"]]
open(out, "w", encoding="utf8").write(result)
print(f"pedal-cycle loops, {eases} keys ease smooth")
