import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.validate
import ifcopenshell.util.placement
from pathlib import Path
import hashlib

path=Path(__file__).with_name("ifc-storey-placement-no-elevation.ifc")
data="""ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('ViewDefinition [ReferenceView_V1.2]'),'2;1');
FILE_NAME('storey-placement.ifc','2026-12-26T00:00:00',(''),(''),'semio acceptance','semio acceptance','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCCARTESIANPOINT((0.,0.,0.));
#2=IFCAXIS2PLACEMENT3D(#1,$,$);
#3=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-05,#2,$);
#4=IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.);
#5=IFCUNITASSIGNMENT((#4));
#6=IFCPROJECT('0000000000000000000600',$,'Storey placement',$,$,$,$,(#3),#5);
#7=IFCLOCALPLACEMENT($,#2);
#8=IFCBUILDING('0000000000000000000601',$,'Building',$,$,#7,$,$,.ELEMENT.,$,$,$);
#9=IFCLOCALPLACEMENT(#7,#2);
#10=IFCBUILDINGSTOREY('0000000000000000000602',$,'Ground',$,$,#9,$,$,.ELEMENT.,$);
#11=IFCRELAGGREGATES('0000000000000000000603',$,$,$,#6,(#8));
#12=IFCRELAGGREGATES('0000000000000000000604',$,$,$,#8,(#10,#20));
#13=IFCDIRECTION((0.,0.,1.));
#14=IFCCARTESIANPOINT((0.,0.));
#15=IFCAXIS2PLACEMENT2D(#14,$);
#16=IFCCARTESIANPOINT((0.,0.,3.2));
#17=IFCAXIS2PLACEMENT3D(#16,$,$);
#19=IFCLOCALPLACEMENT(#7,#17);
#20=IFCBUILDINGSTOREY('0000000000000000000605',$,'Upper',$,$,#19,$,$,.ELEMENT.,$);
#21=IFCRECTANGLEPROFILEDEF(.AREA.,$,#15,0.4,0.4);
#22=IFCEXTRUDEDAREASOLID(#21,#2,#13,2.4);
#23=IFCSHAPEREPRESENTATION(#3,'Body','SweptSolid',(#22));
#24=IFCPRODUCTDEFINITIONSHAPE($,$,(#23));
#25=IFCCOLUMN('0000000000000000000606',$,'Ground column',$,$,#9,#24,$,.COLUMN.);
#26=IFCCOLUMN('0000000000000000000607',$,'Upper column',$,$,#19,#24,$,.COLUMN.);
#27=IFCRELCONTAINEDINSPATIALSTRUCTURE('0000000000000000000608',$,$,$,(#25),#10);
#28=IFCRELCONTAINEDINSPATIALSTRUCTURE('0000000000000000000609',$,$,$,(#26),#20);
ENDSEC;
END-ISO-10303-21;
"""
path.write_text(data)
model=ifcopenshell.open(str(path))
log=ifcopenshell.validate.json_logger()
ifcopenshell.validate.validate(model,log)
assert not log.statements,log.statements
storeys=[model.by_guid("0000000000000000000602"),model.by_guid("0000000000000000000605")]
elevations=[ifcopenshell.util.placement.get_local_placement(row.ObjectPlacement)[2,3] for row in storeys]
assert all(row.Elevation is None for row in storeys)
assert all(abs(a-b)<1e-8 for a,b in zip(elevations,[0.,3.2]))
settings=ifcopenshell.geom.settings()
settings.set(settings.USE_WORLD_COORDS,True)
def bounds(guid):
    shape=ifcopenshell.geom.create_shape(settings,model.by_guid(guid))
    z=shape.geometry.verts[2::3]
    return (min(z),max(z))
assert all(abs(a-b)<1e-8 for a,b in zip(bounds("0000000000000000000606"),(0.,2.4)))
assert all(abs(a-b)<1e-8 for a,b in zip(bounds("0000000000000000000607"),(3.2,5.6)))
print("SHA256",hashlib.sha256(path.read_bytes()).hexdigest())
print("IFC4 schema valid, placed storeys",elevations,"column z ranges",bounds("0000000000000000000606"),bounds("0000000000000000000607"))
