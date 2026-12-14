from pathlib import Path
import json, ifcopenshell
root=Path(__file__).parent
names=["GrossFloorArea","NetFloorArea","GrossVolume","FloorFinishArea","WallFinishArea","CeilingFinishArea"]
expected=[[66.884850362,66.884850362,161.795922367,66.884850362,121.044022719,66.884850362],[71.865656612,71.865656612,166.559634238,71.865656612,137.061921562,71.886157879],[151.230600362,151.208433636,356.066747083,151.208433636,211.280590668,151.208433636]]
for cap in json.loads((root/"ground-bay-history.vectors.json").read_text())["captures"]:
 m=ifcopenshell.open(str(root/cap["path"]))
 for i in range(3):
  first=5083+8*i; rows=[m[first+j] for j in range(6)]; q=m[first+6]; r=m[first+7]
  assert [x.Name for x in rows]==names
  assert [x[3] for x in rows]==expected[i]
  assert q.Name=="Semio_ZoneTotals" and [x.id() for x in q.Quantities]==[x.id() for x in rows]
  assert r.RelatingPropertyDefinition==q and [x.id() for x in r.RelatedObjects]==[3356+5*i]
 print(cap["path"],"three zone groups exact",expected)
