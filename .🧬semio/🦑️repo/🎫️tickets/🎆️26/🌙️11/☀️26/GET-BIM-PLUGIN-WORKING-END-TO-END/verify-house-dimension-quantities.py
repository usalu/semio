from pathlib import Path
import json, ifcopenshell
root=Path(__file__).parent
for cap in json.loads((root/"ground-bay-history.vectors.json").read_text())["captures"]:
    m=ifcopenshell.open(str(root/cap["path"]))
    for i,(product,value) in enumerate([(3434,10.0),(3457,10.0),(3498,10.0),(3522,0.37),(3545,8.0)]):
        n=5107+3*i
        row,q,rel=m[n],m[n+1],m[n+2]
        assert row.is_a("IfcQuantityLength") and row.Name=="Total" and abs(row[3]-value)<1e-12
        assert q.Name=="Semio_DimensionValue" and [v.id() for v in q.Quantities]==[n]
        assert rel.RelatingPropertyDefinition==q and [v.id() for v in rel.RelatedObjects]==[product]
    print(cap["path"],"five dimension quantities match")
