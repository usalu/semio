import ifcopenshell
from pathlib import Path

here = Path(__file__).parent
model = ifcopenshell.open(str(here / "ifc-wall-body-centered.ifc"))
storey = model.by_type("IfcBuildingStorey")[0]
placement = storey.ObjectPlacement
context = model.by_type("IfcGeometricRepresentationContext")[0]
origin2 = model.create_entity("IfcAxis2Placement2D", model.create_entity("IfcCartesianPoint", (0.0,0.0)), None)
up = model.create_entity("IfcDirection",(0.0,0.0,1.0))
def axis(x,y,z,rotation=False):
    pos=model.create_entity("IfcCartesianPoint",(float(x),float(y),float(z)))
    ref=model.create_entity("IfcDirection",(0.0,1.0,0.0)) if rotation else None
    return model.create_entity("IfcAxis2Placement3D",pos,None,ref)
def local(x,y,z,rotation=False):
    return model.create_entity("IfcLocalPlacement",placement,axis(x,y,z,rotation))
def box(cx,cy,z,width,depth,thick):
    profile=model.create_entity("IfcRectangleProfileDef","AREA",None,origin2,float(width),float(depth))
    return model.create_entity("IfcExtrudedAreaSolid",profile,axis(cx,cy,z),up,float(thick))
def body(items):
    return model.create_entity("IfcProductDefinitionShape",None,None,[model.create_entity("IfcShapeRepresentation",context,"Body","SweptSolid",items)])
first=[box((n+.5)*.32,0,(n+1)*.15-.04,.32,1,.04) for n in range(3)]
second=[box((n+.5)*.32,0,(n+1)*.15-.04,.32,1,.04) for n in range(3)]
flight1=model.create_entity("IfcStairFlight","0000000000000000000501",None,"First stepped flight",None,None,local(0,0,0),body(first),None,4,3,.15,.32,"STRAIGHT")
flight2=model.create_entity("IfcStairFlight","0000000000000000000502",None,"Second stepped flight",None,None,local(1.46,.5,.6,True),body(second),None,4,3,.15,.32,"STRAIGHT")
landing=model.create_entity("IfcSlab","0000000000000000000503",None,"Landing",None,None,local(0,0,0),body([box(1.46,0,.56,1,1,.04)]),None,"LANDING")
stair=model.create_entity("IfcStair","0000000000000000000500",None,"Two-flight quarter turn",None,None,placement,None,None,"QUARTER_TURN_STAIR")
model.create_entity("IfcRelAggregates","0000000000000000000504",None,None,None,stair,[flight1,landing,flight2])
model.create_entity("IfcRelContainedInSpatialStructure","0000000000000000000505",None,None,None,[stair],storey)
model.write(str(here / "ifc-stepped-quarter-turn.ifc"))
