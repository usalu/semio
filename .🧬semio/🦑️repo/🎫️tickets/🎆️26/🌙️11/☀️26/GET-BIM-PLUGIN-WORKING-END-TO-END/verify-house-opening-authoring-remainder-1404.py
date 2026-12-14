"""🏡 Verify the authored House opening order against both IFC4 exports."""
import ifcopenshell, json, hashlib, sys
from pathlib import Path
ticket=Path(sys.argv[1])
vectors=json.loads((ticket/"ground-bay-history.vectors.json").read_text())["captures"]
source=json.loads(Path(json.loads((ticket/"remaining-ceiling-vectors.json").read_text())["source"]).read_text())
keys=sorted(source["openings"])
wall_keys=sorted(source["walls"])
def project(capture):
    path=ticket/capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest()==capture["sha256"]
    model=ifcopenshell.open(str(path))
    out=[]
    for relation in model.by_type("IfcRelDefinesByProperties"):
        if relation.id()<5294: continue
        pset=relation.RelatingPropertyDefinition
        if pset.Name!="Semio_Authoring" or len(relation.RelatedObjects)!=1: continue
        related,=relation.RelatedObjects
        if not (related.is_a("IfcDoor") or related.is_a("IfcWindow")): continue
        key=related.Tag
        opening=source["openings"][key]
        host=opening["host"]
        fields=[(p.id(),p.Name,p.NominalValue.wrappedValue) for p in pset.HasProperties]
        out.append((keys.index(key),key,wall_keys.index(host),source["walls"][host]["phase"],related.id(),relation.id(),fields))
    return out
a,b=map(project,vectors)
assert a==b
if len(sys.argv)>2:
    fixture=Path(sys.argv[2]).read_text()
    for ordinal,key,host,phase,_,last,fields in a[1:]:
        assert phase=="New"
        kind="true" if  "Door" in source["openings"][key]["kind"] else "false"
        first=fields[0][0]
        assert f"({ordinal},{host},{first},{last},{kind})" in fixture, key
print(f"{len(a)} relations across {len(vectors)} IFC4 captures")
