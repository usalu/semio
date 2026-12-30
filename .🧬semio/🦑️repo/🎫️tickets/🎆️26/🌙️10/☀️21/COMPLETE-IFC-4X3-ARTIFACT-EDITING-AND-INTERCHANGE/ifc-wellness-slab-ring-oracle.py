"""📐 Independently sample and check the original slab's retained composite-curve boundary."""
import math,re
from pathlib import Path
source=next(Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures').rglob('🏥️wellness-center-sama-street-level.ifc')).read_text()
entities={int(n):(typ.upper(),value) for n,typ,value in re.findall(r'#(\d+)\s*=\s*(IFC\w+)\((.*?)\);',source,re.I|re.S)}
refs=lambda s:[int(x) for x in re.findall(r'#(\d+)',s)]
def point(n):
    typ,value=entities[n];assert typ in ('IFCCARTESIANPOINT','IFCDIRECTION');return tuple(map(float,re.search(r'\(([^()]*)\)',value).group(1).split(',')))
segments=refs(entities[613][1]);ring=[];joins=[];arcs=[];errors=[]
for seg in segments:
    typ,value=entities[seg];assert typ=='IFCCOMPOSITECURVESEGMENT';sense=re.search(r',\.(T|F)\.,',value).group(1);parent=refs(value)[0];kind,data=entities[parent]
    error=0
    if kind=='IFCPOLYLINE':
        points=[point(n) for n in refs(data)];points=points if sense=='T' else points[::-1]
    else:
        assert kind=='IFCTRIMMEDCURVE' and sense=='F' and ',.T.,.PARAMETER.' in data
        degrees=float(re.search(r'IFCPARAMETERVALUE\(([^)]+)\)',data).group(1));circle=refs(data)[0];kind,data=entities[circle];assert kind=='IFCCIRCLE';place=refs(data)[0];radius=float(data.rsplit(',',1)[1]);origin,direction=refs(entities[place][1]);cx,cy=point(origin);dx,dy=point(direction);norm=math.hypot(dx,dy);dx/=norm;dy/=norm;delta=math.radians(degrees-360);n=math.ceil(abs(delta)/(math.pi/36));error=radius*(1-math.cos(abs(delta)/(2*n)));points=[(cx+radius*(dx*math.cos(delta*i/n)-dy*math.sin(delta*i/n)),cy+radius*(dy*math.cos(delta*i/n)+dx*math.sin(delta*i/n))) for i in range(n+1)];arcs.append({'segment':seg,'circle':circle,'degrees':degrees,'chords':n})
    if ring:joins.append(math.dist(ring[-1],points[0]));ring.extend(points[1:])
    else:ring.extend(points)
    errors.extend([error]*(len(points)-1))
joins.append(math.dist(ring[-1],ring[0]));ring[-1]=ring[0]
def orient(a,b,c):return (b[0]-a[0])*(c[1]-a[1])-(b[1]-a[1])*(c[0]-a[0])
crossings=[];margin=math.inf;nearest=None
def distance(p,a,b):
    x,y=b[0]-a[0],b[1]-a[1];t=max(0,min(1,((p[0]-a[0])*x+(p[1]-a[1])*y)/(x*x+y*y)));return math.hypot(p[0]-a[0]-t*x,p[1]-a[1]-t*y)
for i,(a,b) in enumerate(zip(ring,ring[1:])):
    for j in range(i+2,len(ring)-1):
        if i==0 and j==len(ring)-2:continue
        c,d=ring[j:j+2]
        if orient(a,b,c)*orient(a,b,d)<0 and orient(c,d,a)*orient(c,d,b)<0:crossings.append((i,j))
        value=min(distance(a,c,d),distance(b,c,d),distance(c,a,b),distance(d,a,b))-errors[i]-errors[j]-2*max(joins)
        if value<margin:margin,nearest=value,(i,j)
area=abs(sum(a[0]*b[1]-a[1]*b[0] for a,b in zip(ring,ring[1:])))/2
print({'segments':len(segments),'arcs':arcs,'sampleEdges':len(ring)-1,'maxJoinMillimetres':max(joins),'strictCrossings':crossings,'minimumNonadjacentChordClearanceAfterSagittaMillimetres':margin,'nearestPair':nearest,'areaSquareMetres':area*1e-6,'volumeCubicMetres':area*150*1e-9})
