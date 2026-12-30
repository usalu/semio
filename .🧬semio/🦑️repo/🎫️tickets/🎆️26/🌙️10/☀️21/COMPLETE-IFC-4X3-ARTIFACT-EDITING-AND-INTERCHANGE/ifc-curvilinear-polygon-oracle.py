"""🔎 Independently validate bounded sampled circle boundaries with Shapely."""
import importlib.util
import json
import math
from pathlib import Path
import sys

sys.path.insert(0,sys.argv[1])
from shapely.geometry import Polygon
from shapely.validation import explain_validity

paths=sys.argv[2:]
sys.argv=sys.argv[:1]
spec=importlib.util.spec_from_file_location('curve_audit',Path(__file__).with_name('ifc-curvilinear-triangle-audit.py'))
audit=importlib.util.module_from_spec(spec)
spec.loader.exec_module(audit)
for path in map(Path,paths):
    text=path.read_text()
    factor=float(audit.re.search(r'IFCPLANEANGLEMEASURE\(([^)]+)\)',audit.fields(text,26,'IFCMEASUREWITHUNIT')).group(1)) if "PLANEANGLEUNIT.,'DEGREE'" in text else 1
    arcs=[audit.arc(text,103,104,audit.point(text,100),audit.direction(text,102),factor),audit.arc(text,109,110,audit.point(text,106),audit.direction(text,108),factor),audit.arc(text,115,116,audit.point(text,112),audit.direction(text,114),factor)]
    for steps in [8,16,32,64,128]:
        points=[]
        for arc in arcs:
            for i in range(steps):
                t=arc['a']+arc['span']*i/steps
                points.append((arc['center'][0]+arc['radius']*math.cos(t),arc['center'][1]+arc['radius']*math.sin(t)))
        polygon=Polygon(points)
        turns=[]
        for i,b in enumerate(points):
            a=points[i-1];c=points[(i+1)%len(points)]
            turns.append((b[0]-a[0])*(c[1]-b[1])-(b[1]-a[1])*(c[0]-b[0]))
        print(json.dumps({'file':path.name,'stepsPerArc':steps,'valid':polygon.is_valid,'reason':explain_validity(polygon),'ccw':polygon.exterior.is_ccw,'areaM2':polygon.area*1e-6,'minTurn':min(turns),'maxTurn':max(turns)}))
