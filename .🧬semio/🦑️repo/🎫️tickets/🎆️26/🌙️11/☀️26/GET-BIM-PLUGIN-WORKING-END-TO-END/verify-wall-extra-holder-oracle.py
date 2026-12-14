import hashlib, json, pathlib
import ifcopenshell
root=pathlib.Path(__file__).parent
snapshot=pathlib.Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json")
data=json.loads(snapshot.read_text())
keys=sorted(data["properties"])
assert "wt-ext-37" in keys and "wt-attic-34" not in keys
assert list(data["properties"]["wt-ext-37"])==["Pset_WallCommon"]
for capture in json.loads((root/"ground-bay-history.vectors.json").read_text())["captures"]:
    p=root/capture["path"]
    assert hashlib.sha256(p.read_bytes()).hexdigest()==capture["sha256"]
    model=ifcopenshell.open(str(p))
    wall=[x for x in model.by_type("IfcWallType") if x.Tag=="wt-ext-37"]
    assert len(wall)==1 and any(x.Name=="Pset_WallCommon" for x in wall[0].HasPropertySets)
    print(json.dumps({"capture":capture["path"],"holder_rank":keys.index("wt-ext-37"),"holder_count":len(keys),"wall_type":wall[0].id()},sort_keys=True))
