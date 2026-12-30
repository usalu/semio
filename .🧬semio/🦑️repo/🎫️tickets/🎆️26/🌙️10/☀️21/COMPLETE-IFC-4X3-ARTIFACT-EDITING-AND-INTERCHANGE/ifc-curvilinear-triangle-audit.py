"""📐 Independently inspect the three official curvilinear-triangle arcs."""
import hashlib
import json
import math
from pathlib import Path
import re
import sys
from decimal import Decimal, localcontext

TAU = 2 * math.pi

def fields(source, identity, entity):
    match = re.search(rf"#{identity}=\s*{entity}\(([^;]+)\);", source)
    if not match:
        raise ValueError(f"missing {entity} #{identity}")
    return match.group(1)

def point(source, identity):
    values = fields(source, identity, 'IFCCARTESIANPOINT')
    return tuple(map(float, re.fullmatch(r'\(([^,]+),([^,]+)\)', values).groups()))

def direction(source, identity):
    values = fields(source, identity, 'IFCDIRECTION')
    x,y=map(float, re.fullmatch(r'\(([^,]+),([^,]+)\)', values).groups())
    size=math.hypot(x,y)
    return x/size,y/size

def arc(source, circle, trim, center, axis, factor):
    raw = fields(source, circle, 'IFCCIRCLE')
    radius = float(raw.split(',')[-1])
    text = fields(source, trim, 'IFCTRIMMEDCURVE')
    values = re.findall(r'IFCPARAMETERVALUE\(([^)]+)\)', text)
    if len(values) != 2 or not text.endswith(',.T.,.PARAMETER.'):
        raise ValueError('unsupported trim')
    start, end = [float(value) * factor for value in values]
    base = math.atan2(axis[1], axis[0])
    a, b = base + start, base + end
    span = (b-a) % TAU
    p = lambda t: (center[0]+radius*math.cos(t), center[1]+radius*math.sin(t))
    return {'circle':circle,'trim':trim,'center':center,'radius':radius,'a':a,'span':span,'start':p(a),'end':p(a+span)}

def intersections(a,b):
    x,y=a['center']; u,v=b['center']; dx,dy=u-x,v-y
    distance=math.hypot(dx,dy); r,s=a['radius'],b['radius']
    along=(r*r-s*s+distance*distance)/(2*distance)
    height=math.sqrt(max(0,r*r-along*along))
    foot=(x+along*dx/distance,y+along*dy/distance)
    return [(foot[0]+sign*height*(-dy/distance),foot[1]+sign*height*(dx/distance)) for sign in [-1,1]]

def membership(a,p):
    angle=math.atan2(p[1]-a['center'][1],p[0]-a['center'][0])
    position=(angle-a['a'])%TAU
    return {'positionRadians':position,'inside':position<=a['span'],'startDistance':math.dist(p,a['start']),'endDistance':math.dist(p,a['end'])}

def integrate(a):
    x,y=a['center'];r=a['radius'];start=a['a'];end=start+a['span']
    return (r*x*(math.sin(end)-math.sin(start))-r*y*(math.cos(end)-math.cos(start))+r*r*a['span'])/2

def bridge_crossings(start,end,arcs):
    with localcontext() as ctx:
        ctx.prec=60
        d=lambda value:Decimal.from_float(value)
        x,y=map(d,start);dx,dy=d(end[0])-x,d(end[1])-y
        out=[]
        for index,a in enumerate(arcs):
            cx,cy=map(d,a['center']);r=d(a['radius'])
            xx,yy=x-cx,y-cy
            qa=dx*dx+dy*dy;qb=2*(xx*dx+yy*dy);qc=xx*xx+yy*yy-r*r
            disc=qb*qb-4*qa*qc
            if disc<0: continue
            for root in [(-qb-disc.sqrt())/(2*qa),(-qb+disc.sqrt())/(2*qa)]:
                if 0<root<1:
                    t=float(root);p=(start[0]+t*(end[0]-start[0]),start[1]+t*(end[1]-start[1]));m=membership(a,p)
                    if m['inside']:out.append({'arc':index,'t':t,'point':p,'membership':m})
        return out

def sampled(arcs,steps):
    points=[]
    for arc in arcs:
        for i in range(steps):
            t=arc['a']+arc['span']*i/steps
            points.append((arc['center'][0]+arc['radius']*math.cos(t),arc['center'][1]+arc['radius']*math.sin(t)))
    cross=lambda a,b,c:(b[0]-a[0])*(c[1]-b[1])-(b[1]-a[1])*(c[0]-b[0])
    turns=[cross(points[i-1],p,points[(i+1)%len(points)]) for i,p in enumerate(points)]
    area=sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(points,points[1:]+points[:1]))/2
    return {'stepsPerArc':steps,'minTurn':min(turns),'maxTurn':max(turns),'strictConvex':all(t>0 for t in turns),'signedAreaM2':area*1e-6}

for path in map(Path,sys.argv[1:]):
    text=path.read_text(); factor=float(re.search(r'IFCPLANEANGLEMEASURE\(([^)]+)\)',fields(text,26,'IFCMEASUREWITHUNIT')).group(1)) if 'PLANEANGLEUNIT.,\'DEGREE\'' in text else 1
    arcs=[arc(text,103,104,point(text,100),direction(text,102),factor),arc(text,109,110,point(text,106),direction(text,108),factor),arc(text,115,116,point(text,112),direction(text,114),factor)]
    gaps=[math.dist(a['end'],b['start']) for a,b in zip(arcs,arcs[1:]+arcs[:1])]
    crossings=[]
    for i,j in [(0,1),(1,2),(2,0)]:
        for p in intersections(arcs[i],arcs[j]):
            crossings.append({'arcs':[i,j],'point':p,'a':membership(arcs[i],p),'b':membership(arcs[j],p)})
    bridge=sum(a['end'][0]*b['start'][1]-b['start'][0]*a['end'][1] for a,b in zip(arcs,arcs[1:]+arcs[:1]))/2
    area=(sum(map(integrate,arcs))+bridge)*1e-6
    bridges=[bridge_crossings(a['end'],b['start'],arcs) for a,b in zip(arcs,arcs[1:]+arcs[:1])]
    print(json.dumps({'file':path.name,'sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'radiansPerUnit':factor,'contextPrecisionMm':0.0001,'arcs':arcs,'gapMm':gaps,'circleIntersections':crossings,'bridgeIntersections':bridges,'signedAreaM2':area,'extrusionVolumeM3':area*2,'samples':[sampled(arcs,n) for n in [8,16,32,64,128]]}))
