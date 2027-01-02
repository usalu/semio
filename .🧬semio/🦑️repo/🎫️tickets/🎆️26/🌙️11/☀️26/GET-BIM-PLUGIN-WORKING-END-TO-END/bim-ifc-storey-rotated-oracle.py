import hashlib
from pathlib import Path
import numpy as np
import ifcopenshell
import ifcopenshell.geom
import ifcopenshell.util.placement
import ifcopenshell.util.unit
import ifcopenshell.validate

here=Path(__file__).parent
source=ifcopenshell.open(str(here/"ifc-storey-placement-no-elevation.ifc"))
building=source.by_guid("0000000000000000000601")
axis=source.create_entity("IfcAxis2Placement3D",source.create_entity("IfcCartesianPoint",(10.,20.,5.)),None,source.create_entity("IfcDirection",(0.,1.,0.)))
building.ObjectPlacement.RelativePlacement=axis
rotated=here/"ifc-storey-placement-rotated.ifc"
source.write(str(rotated))
mm=ifcopenshell.util.unit.convert_file_length_units(source,"MILLIMETER")
mmfile=here/"ifc-storey-placement-rotated-mm.ifc"
mm.write(str(mmfile))
settings=ifcopenshell.geom.settings()
settings.set(settings.USE_WORLD_COORDS,True)
def points(model,guid):
    shape=ifcopenshell.geom.create_shape(settings,model.by_guid(guid))
    return np.array(shape.geometry.verts).reshape(-1,3)
for model in (source,mm):
    log=ifcopenshell.validate.json_logger()
    ifcopenshell.validate.validate(model,log)
    assert not log.statements,log.statements
    factor=ifcopenshell.util.unit.calculate_unit_scale(model)
    frame=ifcopenshell.util.placement.get_local_placement(model.by_guid("0000000000000000000601").ObjectPlacement).copy()
    frame[:3,3]*=factor
    base=model.by_guid("0000000000000000000602")
    upper=model.by_guid("0000000000000000000605")
    for storey,expected in [(base,0.),(upper,3.2)]:
        world=ifcopenshell.util.placement.get_local_placement(storey.ObjectPlacement).copy()
        world[:3,3]*=factor
        local=np.linalg.inv(frame)@world
        assert np.allclose(local[:3,3],(0.,0.,expected),atol=1e-9)
    p=points(model,"0000000000000000000607")
    local=(np.linalg.inv(frame)@np.column_stack((p,np.ones(len(p)))).T).T[:,:3]
    assert np.allclose(local.min(axis=0),(-.2,-.2,3.2),atol=1e-8)
    assert np.allclose(local.max(axis=0),(.2,.2,5.6),atol=1e-8)
print("rotated SHA256",hashlib.sha256(rotated.read_bytes()).hexdigest())
print("rotated mm SHA256",hashlib.sha256(mmfile.read_bytes()).hexdigest())
print("IFC4 valid: translated/yaw-rotated building preserves local z and upper product bounds in metres and mm")
