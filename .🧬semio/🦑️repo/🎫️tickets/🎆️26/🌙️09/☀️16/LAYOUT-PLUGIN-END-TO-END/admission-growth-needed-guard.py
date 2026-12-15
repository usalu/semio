import json,sys,collections
p="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json"
raw=open(p,encoding="utf-8").read();d=json.loads(raw,object_pairs_hook=collections.OrderedDict)
h=d["definitions"]["HeadroomV1"]["properties"]
if "growthNeeded" in h: sys.exit(0)
h["growthNeeded"]={"description":"The parent grant can request supplemental capacity when this unit joins admission; the preview itself makes no booking.","const":True}
open(p,"w",encoding="utf-8").write(json.dumps(d,indent=2 if '\n  "' in raw else 1,ensure_ascii=False)+("\n" if raw.endswith("\n") else ""))
print("restored growthNeeded")
