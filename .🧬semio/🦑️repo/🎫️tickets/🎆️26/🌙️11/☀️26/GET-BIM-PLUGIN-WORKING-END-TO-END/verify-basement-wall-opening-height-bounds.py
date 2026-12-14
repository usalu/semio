from pathlib import Path
import json, ifcopenshell
ticket=Path(__file__).parent
source=json.loads((ticket/"house-zone-and-wall-frontier.vectors.json").read_text())["source"]
model=json.loads(Path(source).read_text()); keys=sorted(model["walls"])
for capture in json.loads((ticket/"ground-bay-history.vectors.json").read_text())["captures"]:
 f=ifcopenshell.open(str(ticket/capture["path"]))
 products={x.Tag:x for x in f.by_type("IfcWindow")+f.by_type("IfcDoor") if x.Tag}
 for ordinal in range(4,11):
  wall=keys[ordinal]; openings=[(key,row) for key,row in model["openings"].items() if row["host"]==wall]
  heights=[]
  for key,row in openings:
   kind,fields=next(iter(row["kind"].items()))
   if kind=="Window": expected=model["window_types"][fields["window_type"]]["height"]
   elif kind=="Door": expected=model["door_types"][fields["door_type"]]["height"]
   else: raise AssertionError((key,kind))
   assert key in products and abs(products[key].OverallHeight-expected)<1e-9,(key,expected)
   heights.append(expected)
  assert sum(heights)<2.3,(wall,heights)
  print(capture["path"],ordinal,wall,"heights",heights,"total",sum(heights))
