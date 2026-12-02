"""🐈 Place the wrapped tail and seated hocks just above the floor in their bone frames."""
import json
from pathlib import Path
from board import ROOT,dump

p=Path(ROOT)/"🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🐕️animals/domestic-cat/🎭️styles/goofy/🔣️.json"
doc=json.loads(p.read_text())
r=doc["rendition"]
for scale,hose,tip,hock in [("50",.0037,.0132,0),("100",.0037,.0145,0),("200",.0070,.0200,0),("500",.0117,.0224,.0044)]:
    parts=[*r["volumes"][scale]["body"]]
    for view in r["representations"].get(scale,{}).get("geometry",{}).values():parts.extend(view)
    for part in parts:
        name=part["id"]
        y=tip if name=="tail-tip" else hose if name in {"tail-1","tail-2","tail-3","tail-4"} else hock if name in {"metatarsus-hf","metatarsus-hn"} else 0
        if not y:continue
        if part["kind"]=="loft":
            for section in part["sections"]:section["at"][1]=y
        elif part["kind"]=="capsule":
            part["p0"][1]=part["p1"][1]=y
        elif part["kind"]=="ellipsoid":part["transform"]["translation"][1]=y
        else:raise ValueError((scale,name,part["kind"]))
p.write_text(dump(doc))
