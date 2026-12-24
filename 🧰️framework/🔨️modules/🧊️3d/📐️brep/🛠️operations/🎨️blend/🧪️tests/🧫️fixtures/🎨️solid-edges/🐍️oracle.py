"""🎨️ Oracle of the solid edge blends (fillet and chamfer): exact values for `🔣️.json`, standard library only.

A planar solid is rebuilt around its blended edges as polylines, checked to be a closed and consistently oriented
shell, and integrated by the divergence theorem at two chord counts, extrapolated to the smooth value. Circular rims
use the theorem of Pappus. The largest size follows from the linear motion of every corner of the blend.
OpenCASCADE checks the same table through `🔮️opencascade.mjs` beside this file.

`python3 -I 🐍️oracle.py` checks the table, `--write` rewrites it.
"""
import json
import math
import pathlib
import sys
from collections import defaultdict

EPS=1e-9; SHORTEST=1e-4
add=lambda a,b:[a[i]+b[i] for i in range(3)]
sub=lambda a,b:[a[i]-b[i] for i in range(3)]
mul=lambda a,s:[x*s for x in a]
dot=lambda a,b:sum(a[i]*b[i] for i in range(3))
cross=lambda a,b:[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]
norm=lambda a:math.sqrt(dot(a,a))
unit=lambda a:mul(a,1/norm(a))
dist=lambda a,b:norm(sub(a,b))
class Refused(Exception): pass

class Solid:
    """faces: (origin, outward normal, loops of (edge, forward)); outer loop counter-clockwise seen from outside, holes clockwise."""
    def __init__(s): s.V=[];s.E=[];s.F=[]
    def edge(s,a,b):
        for i,(x,y) in enumerate(s.E):
            if (x,y)==(a,b): return i,True
            if (x,y)==(b,a): return i,False
        s.E.append((a,b)); return len(s.E)-1,True
def polyhedron(points,faces):
    s=Solid(); s.V=[list(map(float,p)) for p in points]
    for loops in faces:
        n=[0,0,0]; o=s.V[loops[0][0]]
        for i in range(len(loops[0])):
            n=add(n,cross(sub(s.V[loops[0][i-1]],o),sub(s.V[loops[0][i]],o)))
        s.F.append((o,unit(n),[[s.edge(l[i],l[(i+1)%len(l)]) for i in range(len(l))] for l in loops]))
    return s
def prism(outline,height,holes=()):
    rings=[outline,*holes]; pts=[];idx=[]
    for r in rings:
        idx.append(list(range(len(pts),len(pts)+len(r)))); pts+=[[x,y,0.0] for x,y in r]
    m=len(pts); pts+=[[x,y,float(height)] for x,y,_ in pts]
    faces=[[ [i+m for i in r] for r in idx],[ r[::-1] for r in idx]]
    for r in idx:
        for a,b in zip(r,r[1:]+r[:1]): faces.append([[a,b,b+m,a+m]])
    return polyhedron(pts,faces)

def analyse(S,sel,kind,k1=1.0):
    ef=defaultdict(list); ve=defaultdict(set); vf=defaultdict(set)
    for f,(o,n,loops) in enumerate(S.F):
        for l in loops:
            for e,fw in l:
                ef[e].append((f,fw))
                for v in S.E[e]: ve[v].add(e); vf[v].add(f)
    sel=sorted(set(sel)); patches={}
    base=0.1*min(dist(S.V[S.E[e][0]],S.V[S.E[e][1]]) for e in sel)
    inc=defaultdict(list)
    for e in sel:
        for v in S.E[e]: inc[v].append(e)
        patches[e]=patch(S,e,ef[e],kind,base,k1)
    corners={v:corner(S,v,es,patches,ve[v],vf[v],ef,kind,base) for v,es in inc.items()}
    return dict(ef=ef,ve=ve,patches=patches,corners=corners,base=base,sel=sel,kind=kind,k1=k1)

def patch(S,e,uses,kind,r,k1):
    (f0,fw0),(f1,fw1)=uses
    m=[S.F[f0][1],S.F[f1][1]]
    a,b=S.E[e]; along=unit(sub(S.V[b],S.V[a]) if fw0 else sub(S.V[a],S.V[b]))
    ax=cross(m[0],m[1]); 
    if norm(ax)<1e-3: raise Refused('faces-flat')
    ax=unit(ax); s=1 if dot(ax,along)>0 else -1
    p=S.V[a]
    d=[cross(m[0],along),cross(m[1],mul(along,-1))]
    if kind=='fillet':
        c=sub(p,mul(add(m[0],m[1]),s*r/(1+dot(m[0],m[1]))))
        t=[add(c,mul(m[i],s*r)) for i in(0,1)]
        x=mul(m[0],s); y=cross(ax,x); th=math.atan2(s*dot(m[1],y),s*dot(m[1],x))
        P=dict(c=c,x=x,y=y,theta=th)
    else:
        t=[add(p,mul(d[0],r)),add(p,mul(d[1],r*k1))]; P={}
    P.update(f=[f0,f1],m=m,s=s,axis=ax,t=t,d=d,r=r,edge=e,p=p)
    return P

def line_line(a,da,b,db):
    n=cross(da,db); nn=dot(n,n)
    if nn<1e-18: return None
    w=sub(b,a); p=add(a,mul(da,dot(cross(w,db),n)/nn)); q=add(b,mul(db,dot(cross(w,da),n)/nn))
    return p if dist(p,q)<1e-7 else None
def line_plane(a,d,o,n): return add(a,mul(d,dot(sub(o,a),n)/dot(d,n)))

def corner(S,v,es,P,star,faces,ef,kind,r):
    if len(star)!=3 or len(faces)!=3: raise Refused('corner-crowded')
    C=dict(v=v,points={},es=es)
    if len(es)==1:
        p=P[es[0]]; cap=next(f for f in faces if f not in p['f']); C['cap']=cap
        for i in(0,1): C['points'][p['f'][i]]=line_plane(p['t'][i],p['axis'],S.F[cap][0],S.F[cap][1])
        C['plane']=(S.F[cap][0],S.F[cap][1])
    else:
        if len({P[e]['s'] for e in es})>1: raise Refused('corner-mixed')
        for f in faces:
            own=[(P[e],P[e]['f'].index(f)) for e in es if f in P[e]['f']]
            lines=[(p['t'][i],p['axis']) for p,i in own]
            if len(own)==1:
                k=next(e for e in star if e not in es); a,b=S.E[k]; lines.append((S.V[a],unit(sub(S.V[b],S.V[a]))))
            q=line_line(*lines[0],*lines[1])
            if q is None: raise Refused('corner-skewed')
            C['points'][f]=q
            if len(own)==2: top=f
        if len(es)==2:
            a,b=[C['points'][f] for f in faces if f!=top]
            if dist(a,b)>1e-9: raise Refused('corner-unequal')
            if kind=='fillet':
                c=sub(C['points'][top],mul(S.F[top][1],P[es[0]]['s']*r)); C['plane']=(c,unit(cross(sub(C['points'][top],c),sub(a,c))))
        else:
            if kind=='fillet':
                n=[S.F[f][1] for f in faces]
                if not any(abs(dot(n[i],n[i-1]))<EPS and abs(dot(n[i],n[i-2]))<EPS for i in range(3)): raise Refused('corner-skewed')
            elif any(abs(dot(sub(C['points'][P[e]['f'][0]],C['points'][P[e]['f'][1]]),P[e]['axis']))>1e-7 for e in es): raise Refused('corner-skewed')
            C['sphere']=True
    return C

def rates(S,A):
    """per (edge, face or None): ends as (base, rate) pairs"""
    out=[]; r=A['base']
    rate=lambda v,f: mul(sub(A['corners'][v]['points'][f],S.V[v]),1/r)
    for e,(a,b) in enumerate(S.E):
        if e in A['patches']:
            for f in A['patches'][e]['f']: out.append((e,f,S.V[a],rate(a,f),S.V[b],rate(b,f)))
        else:
            fs=[f for f,_ in A['ef'][e]]
            def rt(v):
                c=A['corners'].get(v)
                if not c: return [0,0,0]
                f=next(f for f in fs if f in c['points']); return rate(v,f)
            out.append((e,None,S.V[a],rt(a),S.V[b],rt(b)))
    return out

def swallow(P,kind,k1,q):
    """size at which the blend of patch P reaches point q (cross-section gauge)"""
    w=sub(q,P['p']); u0,u1=P['d']
    c=dot(u0,u1); a,b=dot(w,u0),dot(w,u1); det=1-c*c; al,be=(a-c*b)/det,(b-c*a)/det
    if kind!='fillet': return al+be/k1
    c0=mul(add(P['m'][0],P['m'][1]),-P['s']/(1+dot(P['m'][0],P['m'][1])))
    qq=al*al+be*be+2*al*be*c; qc=dot(w,c0); A=dot(c0,c0)-1
    return (qc+math.sqrt(max(qc*qc-A*qq,0)))/A

def limit(S,A):
    best=math.inf; R=rates(S,A)
    for e,f,a,wa,b,wb in R:
        d=sub(b,a); L=norm(d); k=dot(sub(wb,wa),mul(d,1/L))
        if k<-1e-12: best=min(best,(L-SHORTEST)/-k)
    for e,P in A['patches'].items():
        va,vb=S.E[e]; ends=[]
        for v,o in((va,vb),(vb,va)):
            C=A['corners'][v]; n=S.F[C['cap']][1] if 'cap' in C else P['axis']
            sg=1 if dot(sub(S.V[o],S.V[v]),n)>0 else -1; ends.append((S.V[v],mul(n,sg)))
        u0,u1=P['d']; c=dot(u0,u1); det=1-c*c
        g=[lambda q:(dot(sub(q,P['p']),u0)-c*dot(sub(q,P['p']),u1))/det, lambda q:(dot(sub(q,P['p']),u1)-c*dot(sub(q,P['p']),u0))/det]+[(lambda q,o=o,n=n:dot(sub(q,o),n)) for o,n in ends]
        for i,(x,y) in enumerate(S.E):
            if i in A['patches'] or x in A['corners'] or y in A['corners']: continue
            lo,hi=0.0,1.0; a,b=S.V[x],S.V[y]
            for h in g:
                ha,hb=h(a)+EPS,h(b)+EPS
                if ha<0 and hb<0: lo=2;break
                if ha<0: lo=max(lo,ha/(ha-hb))
                elif hb<0: hi=min(hi,ha/(ha-hb))
            if lo>hi: continue
            for t in(lo,hi): best=min(best,swallow(P,A['kind'],A['k1'],add(a,mul(sub(b,a),t)))-SHORTEST)
    for f,(o,n,loops) in enumerate(S.F):
        x=unit(sub(S.V[S.E[loops[0][0][0]][1]],S.V[S.E[loops[0][0][0]][0]])); y=cross(n,x); two=lambda v:(dot(v,x),dot(v,y))
        es={e for l in loops for e,_ in l}
        rows=[r for r in R if r[0] in es and r[1] in(None,f)]
        for i,p in enumerate(rows):
            for q in rows[i+1:]:
                if (p[1] is None and q[1] is None) or set(S.E[p[0]])&set(S.E[q[0]]): continue
                for (A_,B_) in((p,q),(q,p)):
                    for pt,w in((A_[2],A_[3]),(A_[4],A_[5])): best=min(best,hit(two(sub(pt,o)),two(w),two(sub(B_[2],o)),two(B_[3]),two(sub(B_[4],o)),two(B_[5]))-SHORTEST)
    return best
def hit(p,w,a,wa,b,wb):
    x2=lambda u,v:u[0]*v[1]-u[1]*v[0]; s=lambda u,v:(u[0]-v[0],u[1]-v[1])
    d,dw,e,ew=s(b,a),s(wb,wa),s(p,a),s(w,wa)
    A,B,C=x2(dw,ew),x2(d,ew)+x2(dw,e),x2(d,e); out=math.inf
    if abs(A)<1e-12: roots=[-C/B] if abs(B)>1e-12 else []
    else:
        q=B*B-4*A*C; roots=[(-B+z*math.sqrt(q))/(2*A) for z in(1,-1)] if q>=0 else []
    for r in roots:
        if r<=EPS: continue
        dd=(d[0]+r*dw[0],d[1]+r*dw[1]); ee=(e[0]+r*ew[0],e[1]+r*ew[1]); L=dd[0]**2+dd[1]**2
        t=(dd[0]*ee[0]+dd[1]*ee[1])/L if L>0 else 0
        if -EPS<=t<=1+EPS: out=min(out,r)
    return out

def build(S,A,r,N):
    k=r/A['base']; pt=lambda v,f:add(S.V[v],mul(sub(A['corners'][v]['points'][f],S.V[v]),k))
    def ends(e,v):
        """end curve of patch e at v from faces[0] to faces[1]"""
        P=A['patches'][e];C=A['corners'][v];p0,p1=pt(v,P['f'][0]),pt(v,P['f'][1])
        if A['kind']!='fillet': return [p0,p1]
        c=add(S.V[P0(S,e)],mul(sub(P['c'],P['p']),k))
        if 'plane' in C:
            o,n=C['plane']; o=add(S.V[v],mul(sub(o,S.V[v]),k)) if 'cap' not in C else o
        else: o,n=p0,P['axis']
        out=[]
        for i in range(N+1):
            u=P['theta']*i/N; q=add(c,add(mul(P['x'],r*math.cos(u)),mul(P['y'],r*math.sin(u))))
            out.append(line_plane(q,P['axis'],o,n))
        assert dist(out[0],p0)<1e-8 and dist(out[-1],p1)<1e-8,(dist(out[0],p0),dist(out[-1],p1))
        return out
    tri=[]; vol=0; area=0
    def poly(loops,n):
        nonlocal vol,area
        a=[0,0,0]
        for l in loops:
            for i in range(len(l)): a=add(a,mul(cross(l[i-1],l[i]),.5))
        A_=dot(a,n); assert A_>0,('area',A_); area+=A_; vol+=A_*dot(loops[0][0],n)/3
    uses=defaultdict(list); key=lambda p:tuple(round(x,7)+0.0 for x in p)
    def use(l):
        for i in range(len(l)):
            a,b=key(l[i-1]),key(l[i])
            if a!=b: uses[tuple(sorted((a,b)))].append(a<b)
    for f,(o,n,loops) in enumerate(S.F):
        new=[]
        for l in loops:
            ring=[]
            for j,(e,fw) in enumerate(l):
                a,b=S.E[e] if fw else S.E[e][::-1]
                C=A['corners'].get(b)
                if not C: ring.append(S.V[b]);continue
                if C.get('cap')==f:
                    ce=C['es'][0]; curve=ends(ce,b); F0=[g for g,_ in A['ef'][e]]
                    if A['patches'][ce]['f'][0] not in F0: curve=curve[::-1]
                    ring+=curve
                else: ring.append(pt(b,f))
            new.append(ring); use(ring)
        poly(new,n)
    for e,P in A['patches'].items():
        a,b=S.E[e]; flip=dot(sub(S.V[b],S.V[a]),P['axis'])<0
        if flip:a,b=b,a
        lo,hi=ends(e,a),ends(e,b); s=P['s']
        quads=[]
        for i in range(len(lo)-1): quads.append([lo[i],hi[i],hi[i+1],lo[i+1]])
        ring = lo + hi[::-1]
        use(ring if s>0 else ring[::-1])
        for q in quads:
            for t in([q[0],q[2],q[1]],[q[0],q[3],q[2]]):
                t=t if s<0 else t[::-1]; t=t[::-1]
                w=cross(sub(t[1],t[0]),sub(t[2],t[0])); area+=norm(w)/2; vol+=dot(t[0],w)/6
                if A['kind']=='fillet':assert dot(w,add(P['m'][0],P['m'][1]))>=-1e-12
                elif norm(w)>1e-12:assert dot(w,add(P['m'][0],P['m'][1]))>0
    for v,C in A['corners'].items():
        if 'sphere' not in C: continue
        fs=list(C['points']); arcs=[]
        for e in C['es']:
            c=ends(e,v); P=A['patches'][e]; arcs.append((P['f'][0],P['f'][1],c))
        s=A['patches'][C['es'][0]]['s']; n=[S.F[f][1] for f in fs]
        order=fs if dot(cross(n[0],n[1]),n[2])>0 else fs[::-1]
        ring=[]
        for i in range(3):
            f,g=order[i],order[(i+1)%3]
            for a,b,c in arcs:
                if (a,b)==(f,g): ring+=c[:-1]
                elif (b,a)==(f,g): ring+=c[::-1][:-1]
        use(ring)
        if A['kind']!='fillet':
            p=[pt(v,f) for f in order]; w=cross(sub(p[1],p[0]),sub(p[2],p[0])); w=w if dot(w,add(add(n[0],n[1]),n[2]))>0 else mul(w,-1); area+=norm(w)/2; vol+=dot(p[0],w)/6
        else:
            a,b,c_=n; om=2*math.atan2(abs(dot(a,cross(b,c_))),1+dot(a,b)+dot(b,c_)+dot(c_,a)); area+=om*r*r
            cen=sub(pt(v,fs[0]),mul(n[0],s*r))
            I=[0,0,0]
            for i in range(3):
                p,q=n[i],n[(i+1)%3]; x=cross(p,q); I=add(I,mul(unit(x),math.acos(max(-1,min(1,dot(p,q))))/2))
            if dot(I,add(add(a,b),c_))<0:I=mul(I,-1)
            vol+=(s*r*om*r*r+dot(cen,I)*r*r)/3
    bad=[k for k,u in uses.items() if len(u)!=2 or u[0]==u[1]]
    return vol,area,len(bad),len(uses)
def P0(S,e): return S.E[e][0]
def find(S,q):
    return min(range(len(S.E)),key=lambda e:dist(mul(add(S.V[S.E[e][0]],S.V[S.E[e][1]]),.5),q))


def circular(solid, kind, sign, turn, size):
    """⭕️ Volume and area of a solid whose rim of radius R is blended; `sign` is 1 on an outward edge, `turn` 1 where the blend moves toward the axis."""
    radius = solid["radius"]
    if solid["kind"] == "cylinder":
        volume, area = math.pi * radius ** 2 * solid["height"], 2 * math.pi * radius * (radius + solid["height"])
    else:
        a, b, c = solid["size"]
        depth = solid["depth"]
        volume = a * b * c + (1 if solid["kind"] == "boss" else -1) * math.pi * radius ** 2 * depth
        area = 2 * (a * b + b * c + c * a) + 2 * math.pi * radius * depth - (2 * math.pi * radius ** 2 if solid["kind"] == "bore" and depth == c else 0)
    if kind == "fillet":
        section, centroid = size ** 2 * (1 - math.pi / 4), size * (10 - 3 * math.pi) / (12 - 3 * math.pi)
        patch = 2 * math.pi * (radius - turn * size + turn * 2 * size / math.pi) * math.pi * size / 2
    else:
        section, centroid = size ** 2 / 2, size / 3
        patch = 2 * math.pi * (radius - turn * size / 2) * size * math.sqrt(2)
    volume -= sign * 2 * math.pi * (radius - turn * centroid) * section
    area += patch - 2 * math.pi * radius * size - math.pi * abs(radius ** 2 - (radius - turn * size) ** 2)
    return volume, area


def solid_of(row):
    return prism(row["outline"], row["height"], row.get("holes", [])) if row["kind"] == "prism" else polyhedron(row["points"], row["faces"])


def expected(case):
    solid, kind = case["solid"], case["blend"]
    if "rim" in case:
        sign, turn, largest = case["rim"]
        volume, area = circular(solid, kind, sign, turn, case["size"])
        return {"limit": largest, "volume": volume, "area": area}
    model = solid_of(solid)
    try:
        plan = analyse(model, [find(model, point) for point in case["edges"]], kind)
    except Refused as refusal:
        return {"refused": str(refusal)}
    largest = limit(model, plan)
    if case["size"] > largest:
        return {"refused": "radius-too-large", "limit": largest}
    coarse, fine = build(model, plan, case["size"], 64), build(model, plan, case["size"], 128)
    if fine[2]:
        raise AssertionError(f"{case['name']}: {fine[2]} edges do not close the shell")
    faces = len(model.F) + len(plan["patches"]) + sum("sphere" in corner for corner in plan["corners"].values())
    return {"limit": largest, "volume": (4 * fine[0] - coarse[0]) / 3, "area": (4 * fine[1] - coarse[1]) / 3, "faces": faces}


BLOCK = {"kind": "prism", "outline": [[0, 0], [4, 0], [4, 3], [0, 3]], "height": 2}
ANGLE = {"kind": "prism", "outline": [[0, 0], [4, 0], [4, 2], [2, 2], [2, 4], [0, 4]], "height": 1}
ROOT = math.sqrt(3)
SLANT = {"kind": "prism", "outline": [[0, 0], [4, 0], [5, ROOT], [1, ROOT]], "height": 2}
FRAME = {"kind": "prism", "outline": [[0, 0], [4, 0], [4, 3], [0, 3]], "height": 2, "holes": [[[1, 1], [1, 2], [3, 2], [3, 1]]]}
NOTCH = {"kind": "polyhedron", "size": [4, 4, 4], "without": {"origin": [2, 2, 2], "size": [2, 2, 2]}, "points": [[0, 0, 0], [4, 0, 0], [4, 4, 0], [0, 4, 0], [0, 0, 4], [4, 0, 4], [4, 2, 4], [2, 2, 4], [2, 4, 4], [0, 4, 4], [4, 2, 2], [4, 4, 2], [2, 4, 2], [2, 2, 2]],
         "faces": [[[0, 3, 2, 1]], [[0, 1, 5, 4]], [[1, 2, 11, 10, 6, 5]], [[2, 3, 9, 8, 12, 11]], [[3, 0, 4, 9]], [[4, 5, 6, 7, 8, 9]], [[13, 10, 11, 12]], [[7, 6, 10, 13]], [[8, 7, 13, 12]]]}
PYRAMID = {"kind": "polyhedron", "points": [[0, 0, 0], [2, 0, 0], [2, 2, 0], [0, 2, 0], [1, 1, 2]], "faces": [[[0, 3, 2, 1]], [[0, 1, 4]], [[1, 2, 4]], [[2, 3, 4]], [[3, 0, 4]]]}
WEDGE = {"kind": "polyhedron", "points": [[0, 0, 0], [4, 0, 0], [0, 3, 0], [0, 0, 2]], "faces": [[[0, 2, 1]], [[0, 1, 3]], [[1, 2, 3]], [[2, 0, 3]]]}
UPRIGHT = [[0, 0, 1], [4, 0, 1], [4, 3, 1], [0, 3, 1]]
TOP = [[2, 0, 2], [4, 1.5, 2], [2, 3, 2], [0, 1.5, 2]]
BOTTOM = [[x, y, 0] for x, y, _ in TOP]
ANGLE_TOP = [[2, 0, 1], [4, 1, 1], [3, 2, 1], [2, 3, 1], [1, 4, 1], [0, 2, 1]]
PLANAR = [
    ("one edge", BLOCK, TOP[:1], 0.5),
    ("four upright edges", BLOCK, UPRIGHT, 0.5),
    ("four top edges meet in mitres", BLOCK, TOP, 0.5),
    ("two top edges meet in a mitre", BLOCK, TOP[:2], 0.5),
    ("three edges of one corner", BLOCK, [TOP[0], TOP[3], UPRIGHT[0]], 0.5),
    ("all twelve edges", BLOCK, UPRIGHT + TOP + BOTTOM, 0.5),
    ("too large for the narrow top", BLOCK, TOP, 1.6),
    ("inward edge", ANGLE, [[2, 2, 0.5]], 0.5),
    ("one top edge ending at an inward corner", ANGLE, [[3, 2, 1]], 0.3),
    ("two top edges at an inward corner", ANGLE, [[3, 2, 1], [2, 3, 1]], 0.3),
    ("whole top of an angle", ANGLE, ANGLE_TOP, 0.3),
    ("sharp upright edge", SLANT, [[0, 0, 1]], 0.3),
    ("one top edge between slanted walls", SLANT, [[2, 0, 2]], 0.3),
    ("three edges of a slanted corner", SLANT, [[2, 0, 2], [0.5, ROOT / 2, 2], [0, 0, 1]], 0.3),
    ("outer edge beside an opening", FRAME, TOP[:1], 0.5),
    ("edge of an opening", FRAME, [[2, 1, 2]], 0.4),
    ("upright edge inside an opening", FRAME, [[1, 1, 1]], 0.4),
    ("one inward edge of a notch", NOTCH, [[3, 2, 2]], 0.4),
    ("two inward edges of a notch", NOTCH, [[3, 2, 2], [2, 3, 2]], 0.4),
    ("three inward edges of a notch", NOTCH, [[3, 2, 2], [2, 3, 2], [2, 2, 3]], 0.4),
    ("inward and outward edge at one corner", NOTCH, [[2, 2, 3], [3, 2, 4]], 0.3),
    ("four edges meet at the tip", PYRAMID, [[0.5, 0.5, 1]], 0.1),
    ("two edges at different angles", WEDGE, [[2, 0, 0], [2, 1.5, 0]], 0.1),
]
CYLINDER = {"kind": "cylinder", "radius": 1, "height": 2}
BORE = {"kind": "bore", "size": [4, 4, 2], "radius": 1, "depth": 2}
BLIND = {"kind": "bore", "size": [4, 4, 2], "radius": 1, "depth": 1.5}
BOSS = {"kind": "boss", "size": [4, 4, 1], "radius": 1, "depth": 1.5}
ROUND = [
    ("rim of a cylinder", CYLINDER, [[0, 1, 2]], [1, 1, 1 - SHORTEST], 4),
    ("rim of a bore", BORE, [[2, 3, 2]], [1, -1, 1 - SHORTEST], 8),
    ("floor of a blind bore", BLIND, [[2, 3, 0.5]], [-1, 1, 1 - SHORTEST], 9),
    ("foot of a boss", BOSS, [[2, 3, 1]], [-1, -1, 1 - SHORTEST], 9),
]
MIXED = {"kind": "bore", "size": [4, 4, 2], "radius": 1, "depth": 2}
MIXED_TOP = [[2, 0, 2], [4, 2, 2], [2, 4, 2], [0, 2, 2]]
CLOSED = {
    "fillet: one edge": (24 - 4 * 0.25 * (1 - math.pi / 4), 51.034292),
    "fillet: four upright edges": (24 - 8 * 0.25 * (1 - math.pi / 4), 49.853982),
    "fillet: four top edges meet in mitres": (23.296829, 48.853982),
    "fillet: all twelve edges": (22.235988, 43.991149),
    "fillet: inward edge": (12 + 0.25 * (1 - math.pi / 4), 39.892699),
    "chamfer: one edge": (23.5, 48 + 4 * (math.sqrt(0.5) - 1) + 4 - 0.25),
    "chamfer: four upright edges": (23, 52 + 8 * (math.sqrt(0.5) - 1) - 1),
}


def rows():
    out = []
    for blend in ("fillet", "chamfer"):
        for name, solid, edges, size in PLANAR:
            case = {"name": f"{blend}: {name}", "solid": solid, "blend": blend, "edges": edges, "size": size}
            out.append({**case, "expect": expected(case)})
        for name, solid, edges, rim, faces in ROUND:
            case = {"name": f"{blend}: {name}", "solid": solid, "blend": blend, "edges": edges, "size": 0.2}
            out.append({**case, "expect": {**expected({**case, "rim": rim}), "faces": faces}})
        rim = expected({"solid": MIXED, "blend": blend, "size": 0.2, "rim": [1, -1, 1]})
        block = {"kind": "prism", "outline": [[0, 0], [4, 0], [4, 4], [0, 4]], "height": 2}
        top = expected({"name": "top", "solid": block, "blend": blend, "edges": MIXED_TOP, "size": 0.2})
        figures = {"limit": 0.5 - SHORTEST, "volume": rim["volume"] + top["volume"] - 32, "area": rim["area"] + top["area"] - 64, "faces": 12}
        out.append({"name": f"{blend}: rim of a bore together with the top around it", "solid": MIXED, "blend": blend, "edges": [[2, 3, 2], *MIXED_TOP], "size": 0.2, "expect": figures})
    return out


def near(a, b):
    number = lambda v: isinstance(v, (int, float)) and not isinstance(v, bool)
    if number(a) and number(b):
        return abs(a - b) <= 1e-9 * max(1, abs(a))
    if isinstance(a, dict) and isinstance(b, dict):
        return a.keys() == b.keys() and all(near(a[key], b[key]) for key in a)
    if isinstance(a, list) and isinstance(b, list):
        return len(a) == len(b) and all(map(near, a, b))
    return a == b


def main():
    table = {"schema": "semio.brep.solid-edge-blends/v1", "note": "Written by 🐍️oracle.py. `edges` holds one point on each blended edge. A bore is sunk from the top of the block `size` at its plan centre, a boss of height `depth` stands there.", "cases": rows()}
    for case in table["cases"]:
        for figure, closed in zip(("volume", "area"), CLOSED.get(case["name"], ())):
            if abs(case["expect"][figure] - closed) > 1e-6:
                raise AssertionError(f"{case['name']}: {figure} {case['expect'][figure]} is not the closed form {closed}")
    path = pathlib.Path(__file__).with_name("🔣️.json")
    head = json.dumps({key: value for key, value in table.items() if key != "cases"}, ensure_ascii=False)
    text = head[:-1] + ', "cases": [\n' + ",\n".join(json.dumps(case, ensure_ascii=False) for case in table["cases"]) + "\n]}\n"
    if "--write" in sys.argv:
        path.write_text(text, encoding="utf8")
    if not near(json.loads(path.read_text(encoding="utf8")), json.loads(text)):
        print("the table differs from the oracle: run --write")
        return 1
    print(f"{len(table['cases'])} blends agree, {len(CLOSED)} of them with closed forms")
    return 0


if __name__ == "__main__":
    sys.exit(main())
