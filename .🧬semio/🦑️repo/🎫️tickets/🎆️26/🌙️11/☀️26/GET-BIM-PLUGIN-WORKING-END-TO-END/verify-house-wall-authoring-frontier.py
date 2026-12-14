from pathlib import Path
import json, ifcopenshell

ticket=Path(__file__).parent
source=json.loads((ticket/"house-zone-and-wall-frontier.vectors.json").read_text())["source"]
model_source=json.loads(Path(source).read_text())
wall_keys=sorted(model_source["walls"])
assert wall_keys[4]=="w-b-bay" and model_source["walls"][wall_keys[4]]["phase"]=="Existing"
assert all(opening["host"]!=wall_keys[4] for opening in model_source["openings"].values())
before=None
for capture in json.loads((ticket/"ground-bay-history.vectors.json").read_text())["captures"]:
    model=ifcopenshell.open(str(ticket/capture["path"]))
    out=[]
    for first,product,phase in [(5134,503,None),(5137,529,None),(5140,553,None),(5143,572,None),
                                (5146,611,"Existing"),(5150,623,"Existing"),(5154,635,"Existing"),
                                (5158,647,"Existing"),(5162,659,"Existing"),(5166,675,"Existing"),(5170,685,"Existing")]:
        cursor=first
        if phase:
            row=model[cursor]
            assert row.is_a("IfcPropertySingleValue") and row.Name=="Phase" and row.NominalValue.is_a("IfcLabel") and row.NominalValue.wrappedValue==phase
            cursor+=1
        derived=model[cursor]
        assert derived.is_a("IfcPropertySingleValue") and derived.Name=="DerivedRows" and derived.NominalValue.is_a("IfcLabel")
        assert derived.NominalValue.wrappedValue=="Pset_WallCommon.ThermalTransmittance"
        quantity,relation=model[cursor+1],model[cursor+2]
        assert quantity.is_a("IfcPropertySet") and quantity.Name=="Semio_Authoring"
        assert [p.id() for p in quantity.HasProperties]==list(range(first,cursor+1))
        assert relation.is_a("IfcRelDefinesByProperties") and relation.RelatingPropertyDefinition==quantity
        assert [p.id() for p in relation.RelatedObjects]==[product]
        out.append(tuple(str(model[i]) for i in range(first,cursor+3)))
    if before is not None:assert out==before
    before=out
    print(capture["path"],"eleven wall authoring groups match")
