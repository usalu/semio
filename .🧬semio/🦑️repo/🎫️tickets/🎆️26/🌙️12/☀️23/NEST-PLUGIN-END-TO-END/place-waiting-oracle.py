import json, math
from pathlib import Path
p = next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any/*editor/*modes/*edit/*tools/*nest/*tests/*fixtures/*place-waiting.json"))
f = json.loads(p.read_text())
def parse(text):
    try:
        target,x,y,z = text.rsplit(";",3)
        identity,copy = target.rsplit("#",1)
        if not copy.strip().isdigit(): return None
        number = int(copy)
        if not identity or not 1 <= number <= 4294967295: return None
        values = [float(x),float(y),float(z)]
        if not all(math.isfinite(v) for v in values): return None
        return {"id":identity,"copy":number-1,"position":values}
    except (ValueError, OverflowError): return None
for case in f["valid"]:
    assert parse(case["text"]) == {k: case[k] for k in ("id","copy","position")}
for text in f["invalid"]: assert parse(text) is None
print("checked", len(f["valid"]), "valid and", len(f["invalid"]), "invalid cases")
