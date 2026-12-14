from pathlib import Path
import json, ifcopenshell
r=Path(__file__).parent
for c in json.loads((r/"ground-bay-history.vectors.json").read_text())["captures"]:
 m=ifcopenshell.open(str(r/c["path"]))
 print(c["path"])
 for i in range(5134,5182): print(m[i])
