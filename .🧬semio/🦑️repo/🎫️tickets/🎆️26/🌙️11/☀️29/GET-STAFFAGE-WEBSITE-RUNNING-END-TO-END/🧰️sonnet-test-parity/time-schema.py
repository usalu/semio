import json, sys, time
from pathlib import Path
from jsonschema import Draft7Validator
from referencing import Registry, Resource
from referencing.jsonschema import DRAFT7
R = Path(sys.argv[1])
MAIN = json.loads((R / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))
STYLE = json.loads((R / "🧬️schema/🎭️style/🔣️.json").read_text(encoding="utf-8"))
reg = Registry().with_resources([(s["$id"], Resource.from_contents(s, default_specification=DRAFT7)) for s in (MAIN, STYLE)])
v = Draft7Validator({"$ref": STYLE["$id"] + "#/$defs/RenditionDocument"}, registry=reg)
files = sorted((R / "🗂️catalog").glob("*/*/🎭️styles/*/🔣️.json"))[:30]
tot = 0; t0 = time.time()
for f in files:
    t = time.time(); d = json.loads(f.read_text(encoding="utf-8")); tl = time.time() - t
    t = time.time(); ok = v.is_valid(d); tv = time.time() - t
    tot += f.stat().st_size
    print(f.parent.parent.parent.name, f.parent.name, f.stat().st_size, round(tl, 2), round(tv, 2), ok, flush=True)
print("total", tot, round(time.time() - t0, 1))
