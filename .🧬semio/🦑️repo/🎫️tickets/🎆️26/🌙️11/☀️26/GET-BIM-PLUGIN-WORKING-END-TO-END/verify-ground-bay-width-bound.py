import json,ifcopenshell,math
from pathlib import Path
t=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/")
for c in json.loads((t/'ground-bay-history.vectors.json').read_text())['captures']:
 f=ifcopenshell.open(str(t/c['path']))
 r=next(s for s in f.by_type('IfcSpace') if s.ObjectType=='sp-g4')
 p=[v.Coordinates[:2] for v in r.Representation.Representations[0].Items[0].SweptArea.OuterCurve.Points][:-1]
 es=[math.dist(a,b) for a,b in zip(p,p[1:]+p[:1]) if min(a[0],b[0])>9.7]
 print(c['path'],'candidate bay edges',len(es),'max length',max(es),'max individual gross',max(es)*2.5,'all frames full-area bound',3*.9*1.6)
