"""🌙 Verify the Ground and Upper Bay cut wall quantities in both IFC captures."""
from pathlib import Path
import math
import ifcopenshell

root=Path(__file__).parent / "🗑️generated"
captures=[root/"acceptance-1796802184244-64b136ad/previous-Family-House.ifc",root/"acceptance-1796803866284-2d4b3063/Family-House.ifc"]
walls=[(11,706,"w-g-bay",[3.477357068,0.37,2.8,1.284784468,9.736599789,5.416599789,3.597396511,1.998996511],[1086,1113,1134]),
       (22,847,"w-u-bay",[3.477357068,0.37,2.7,1.284784468,9.388864082,5.068864082,3.468918064,1.870518064],[1493,1511,1529])]
names=["Length","Width","Height","GrossFootprintArea","GrossSideArea","NetSideArea","GrossVolume","NetVolume"]
classes=["IfcQuantityLength"]*3+["IfcQuantityArea"]*3+["IfcQuantityVolume"]*2
signatures=[]
for path in captures:
    model=ifcopenshell.open(str(path)); result=[]
    for ordinal,wall_id,tag,expected,opening_ids in walls:
        wall=model.by_id(wall_id); assert wall.is_a("IfcWall") and wall.Tag==tag
        openings=[link.RelatedOpeningElement for link in wall.HasOpenings]
        assert [x.id() for x in openings]==opening_ids
        windows=[link.RelatedBuildingElement for opening in openings for link in opening.HasFillings]
        assert len(windows)==3 and all(w.is_a("IfcWindow") and w.OverallWidth==0.9 and w.OverallHeight==1.6 for w in windows)
        start=4243+10*ordinal
        for i,(name,kind,value) in enumerate(zip(names,classes,expected)):
            row=model.by_id(start+i); assert row.is_a()==kind and row.Name==name
            field={"IfcQuantityLength":"LengthValue","IfcQuantityArea":"AreaValue","IfcQuantityVolume":"VolumeValue"}[kind]
            assert math.isclose(getattr(row,field),value,rel_tol=0,abs_tol=1e-12)
        q,r=model.by_id(start+8),model.by_id(start+9)
        assert [item.id() for item in q.Quantities]==list(range(start,start+8))
        assert r.RelatingPropertyDefinition.id()==q.id() and [x.id() for x in r.RelatedObjects]==[wall_id]
        assert math.isclose(expected[4]-expected[5],4.32,abs_tol=1e-9)
        result.append((wall.GlobalId,q.GlobalId,r.GlobalId))
    signatures.append(result)
    print(f"{path.name}: both curved bay quantity groups and three windows per wall verified")
assert signatures[0]==signatures[1]
print("PASS: curved bay quantity and opening records match")
