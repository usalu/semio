"""📐 Enumerate source radial traversals without changing the IFC."""
import hashlib
import json
import math
from pathlib import Path
import re
import sys

def point(text, identity, entity):
    match=re.search(rf'#{identity}=\s*{entity}\(\(([^,]+),([^,]+)\)\);',text)
    if not match: raise ValueError(f'missing #{identity}')
    return tuple(map(float,match.groups()))

for path in map(Path,sys.argv[1:]):
    text=path.read_text();factor=0.0174532925199433 if path.name.endswith('degrees.ifc') else 1
    raw=re.search(r'#153=\s*IFCTRIMMEDCURVE\(#152,\(IFCPARAMETERVALUE\(([^)]+)\)\),\(IFCPARAMETERVALUE\(([^)]+)\)\)',text)
    start,end=map(lambda x:float(x)*factor,raw.groups())
    center=point(text,150,'IFCCARTESIANPOINT');axis1,axis2=1000,500
    ellipse=lambda t:(center[0]+axis1*math.cos(t),center[1]+axis2*math.sin(t))
    a,b=ellipse(start),ellipse(end)
    ends=[]
    for point_id,direction_id,length in [(155,156,790.569415042095),(161,162,1000)]:
        origin=point(text,point_id,'IFCCARTESIANPOINT');direction=point(text,direction_id,'IFCDIRECTION');size=math.hypot(*direction)
        ends.append((origin,(origin[0]+length*direction[0]/size,origin[1]+length*direction[1]/size)))
    candidates=[]
    for first in ['forward','reverse']:
        for last in ['forward','reverse']:
            f=ends[0] if first=='forward' else ends[0][::-1];l=ends[1] if last=='forward' else ends[1][::-1]
            gaps=[math.dist(b,f[0]),math.dist(f[1],l[0]),math.dist(l[1],a)]
            candidates.append({'first':first,'last':last,'gapsMm':gaps,'maxGapMm':max(gaps),'withinContext':max(gaps)<=0.0001,'withinWorldChord':max(gaps)*.001<=.001})
    print(json.dumps({'file':path.name,'sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'radiansPerUnit':factor,'ellipseStartMm':a,'ellipseEndMm':b,'radialEndpointsMm':ends,'candidates':candidates}))
