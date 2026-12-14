import hashlib, json, pathlib
import ifcopenshell
root=pathlib.Path(__file__).parent
for capture in json.loads((root/"ground-bay-history.vectors.json").read_text())["captures"]:
    p=root/capture["path"]
    assert hashlib.sha256(p.read_bytes()).hexdigest()==capture["sha256"]
    model=ifcopenshell.open(str(p))
    names=[v.Name for v in model.by_type("IfcPropertySetTemplate")]
    assert names.count("Pset_WallCommon")==1
    assert "Semio_Authoring" not in names
    print(json.dumps({"capture":capture["path"],"count":len(names),"wall_template":names.index("Pset_WallCommon")},sort_keys=True))
