"""🔎 Observe original IFC2x3 I-profile through the independently installed IfcOpenShell."""
import json,sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).parent/'🗑️generated/ifc-cube-oracle-lib'))
import ifcopenshell,ifcopenshell.geom,ifcopenshell.util.shape
source=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🏥️wellness-center-sama-street-level/🏥️wellness-center-sama-street-level.ifc')
model=ifcopenshell.open(str(source));settings=ifcopenshell.geom.settings();settings.set('use-world-coords',True);shape=ifcopenshell.geom.create_shape(settings,model.by_id(619887));geom=shape.geometry;verts=ifcopenshell.util.shape.get_vertices(geom);faces=ifcopenshell.util.shape.get_faces(geom);print(json.dumps({'version':ifcopenshell.version,'product':619887,'vertices':len(verts),'triangles':len(faces),'volume':ifcopenshell.util.shape.get_volume(geom),'bounds':[[float(verts[:,i].min()),float(verts[:,i].max())] for i in range(3)]}))
