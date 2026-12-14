"""🕳 Verify retained IFC4 Cellar Door and an independently parsed IFC2X3 projection."""
from pathlib import Path
import json
import ifcopenshell

ticket = Path(__file__).parent
generated = ticket / '🗑️generated'
captures = [generated / 'acceptance-1796802184244-64b136ad/previous-Family-House.ifc', generated / 'acceptance-1796803866284-2d4b3063/Family-House.ifc']
results=[]
for path in captures:
    doc=ifcopenshell.open(str(path))
    matches=[o for o in doc.by_type('IfcOpeningElement') if o.Tag=='o-b-door']
    assert len(matches)==1
    opening=matches[0]
    voids=list(opening.VoidsElements)
    assert len(voids)==1 and voids[0].RelatingBuildingElement.Tag=='w-b-spine'
    host=voids[0].RelatingBuildingElement
    assert opening.ObjectPlacement.PlacementRelTo == host.ObjectPlacement
    axis=opening.ObjectPlacement.RelativePlacement
    solid=opening.Representation.Representations[0].Items[0]
    assert solid.is_a('IfcExtrudedAreaSolid') and solid.SweptArea.is_a('IfcRectangleProfileDef')
    profile=solid.SweptArea
    item={'tag':opening.Tag,'name':opening.Name,'guid':opening.GlobalId,'host':host.Tag,'point':list(axis.Location.Coordinates),'axis':list(axis.Axis.DirectionRatios) if axis.Axis else None,'ref':list(axis.RefDirection.DirectionRatios) if axis.RefDirection else None,'width':profile.XDim,'thickness':profile.YDim,'height':solid.Depth,'void_guid':voids[0].GlobalId}
    assert len(opening)==9 and len(voids[0])==6
    results.append(item)
assert results[0]==results[1],results
r=results[0]
projection=ifcopenshell.file(schema='IFC2X3')
owner=projection.create_entity('IfcOwnerHistory')
host=projection.create_entity('IfcWall',GlobalId=ifcopenshell.guid.new(),OwnerHistory=owner,Name='Host',Tag=r['host'])
point=projection.create_entity('IfcCartesianPoint',Coordinates=r['point'])
up=projection.create_entity('IfcDirection',DirectionRatios=r['axis']) if r['axis'] else None
ref=projection.create_entity('IfcDirection',DirectionRatios=r['ref']) if r['ref'] else None
axis=projection.create_entity('IfcAxis2Placement3D',Location=point,Axis=up,RefDirection=ref)
hostpoint=projection.create_entity('IfcCartesianPoint',Coordinates=[0.,0.,0.])
hostaxis=projection.create_entity('IfcAxis2Placement3D',Location=hostpoint)
hostplacement=projection.create_entity('IfcLocalPlacement',RelativePlacement=hostaxis)
host.ObjectPlacement=hostplacement
placement=projection.create_entity('IfcLocalPlacement',PlacementRelTo=hostplacement,RelativePlacement=axis)
origin2=projection.create_entity('IfcCartesianPoint',Coordinates=[0.,0.])
axis2=projection.create_entity('IfcAxis2Placement2D',Location=origin2)
profile=projection.create_entity('IfcRectangleProfileDef',ProfileType='AREA',Position=axis2,XDim=r['width'],YDim=r['thickness'])
zero3=projection.create_entity('IfcCartesianPoint',Coordinates=[0.,0.,0.])
origin3=projection.create_entity('IfcAxis2Placement3D',Location=zero3)
solid_up=projection.create_entity('IfcDirection',DirectionRatios=[0.,0.,1.])
solid=projection.create_entity('IfcExtrudedAreaSolid',SweptArea=profile,Position=origin3,ExtrudedDirection=solid_up,Depth=r['height'])
context=projection.create_entity('IfcGeometricRepresentationContext',CoordinateSpaceDimension=3,WorldCoordinateSystem=origin3)
body=projection.create_entity('IfcShapeRepresentation',ContextOfItems=context,RepresentationIdentifier='Body',RepresentationType='SweptSolid',Items=[solid])
shape=projection.create_entity('IfcProductDefinitionShape',Representations=[body])
opening=projection.create_entity('IfcOpeningElement',GlobalId=r['guid'],OwnerHistory=owner,Name=r['name'],ObjectPlacement=placement,Representation=shape,Tag=r['tag'])
void=projection.create_entity('IfcRelVoidsElement',GlobalId=r['void_guid'],OwnerHistory=owner,RelatingBuildingElement=host,RelatedOpeningElement=opening)
serialized=projection.to_string()
parsed=ifcopenshell.file.from_string(serialized)
o=parsed.by_type('IfcOpeningElement')[0]; v=parsed.by_type('IfcRelVoidsElement')[0]
assert len(o)==8 and len(v)==6 and o.Tag==r['tag'] and v.RelatingBuildingElement.Tag==r['host'] and v.RelatedOpeningElement==o
assert o.ObjectPlacement.PlacementRelTo == v.RelatingBuildingElement.ObjectPlacement
s=o.Representation.Representations[0].Items[0]
assert [s.SweptArea.XDim,s.SweptArea.YDim,s.Depth]==[r['width'],r['thickness'],r['height']]
assert list(o.ObjectPlacement.RelativePlacement.Location.Coordinates)==r['point']
print(json.dumps({'ifc4_capture':r,'ifc2x3_projection':{'opening_arity':len(o),'void_arity':len(v),'opening_guid':o.GlobalId,'host':v.RelatingBuildingElement.Tag,'projection_is_not_an_export':True}},sort_keys=True))
