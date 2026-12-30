"""📐 Independently mesh a conforming orientation of the official ellipse sector."""
import hashlib
import json
from pathlib import Path
import sys

sys.path.insert(0,sys.argv[1])
import ifcopenshell
import ifcopenshell.geom
from ifcopenshell.util.shape import get_volume

for path in map(Path,sys.argv[2:]):
    source=path.read_text()
    source=source.replace('#159= IFCTRIMMEDCURVE(#158,(IFCPARAMETERVALUE(0.0)),(IFCPARAMETERVALUE(790.569415042095)),.F.,.PARAMETER.);','#159= IFCTRIMMEDCURVE(#158,(IFCPARAMETERVALUE(0.0)),(IFCPARAMETERVALUE(790.569415042095)),.T.,.PARAMETER.);')
    source=source.replace('#160= IFCCOMPOSITECURVESEGMENT(.CONTINUOUS.,.T.,#159);','#160= IFCCOMPOSITECURVESEGMENT(.CONTINUOUS.,.F.,#159);')
    model=ifcopenshell.file.from_string(source)
    settings=ifcopenshell.geom.settings()
    settings.set('use-world-coords',True)
    shape=ifcopenshell.geom.create_shape(settings,model.by_id(180))
    points=list(zip(*[iter(shape.geometry.verts)]*3))
    print(json.dumps({'file':path.name,'originalSha256':hashlib.sha256(path.read_bytes()).hexdigest(),'conformingSha256':hashlib.sha256(source.encode()).hexdigest(),'ifcopenshell':ifcopenshell.version,'product':180,'vertices':len(points),'triangles':len(shape.geometry.faces)//3,'bounds':[[min(p[i] for p in points) for i in range(3)],[max(p[i] for p in points) for i in range(3)]],'volumeM3':get_volume(shape.geometry)}))
