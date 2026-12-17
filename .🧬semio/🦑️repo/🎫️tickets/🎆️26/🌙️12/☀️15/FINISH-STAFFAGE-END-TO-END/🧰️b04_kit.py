"""🧰️ Kit of batch b04: text surgery, rulers and the styled restatement.

Realistic drawings: every number is typed by hand in the per-asset sheet beside this file (`🧰️<slug>.py`); this kit only measures them
against the body (`look`) and puts the one `representations[k]` object into the asset file as text (`put_realistic`).

Styled drawings: each rendition already carries its own hand-set body of scale k (written by its style worker's sheet in the roll-out ticket).
`styled` restates exactly those parts as the drawing of scale k, in the way the same rendition draws its finer scales: part for part the same
2D kind its board writes for that solid kind (verified against every finer scale of the batch), paint order, ground stroke and field layout
from the finer drawing of the same part, pens of the style's 1:500 column, decisions as the body of that scale states them.
It invents no part and projects no body; it is not a realistic-to-style converter.

Usage in a sheet: see `🧰️expansion-valve.py`.   Offline check: python3 🧰️<slug>.py [--write]
"""
import json, math, os, re

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../../../../../.."))
CATALOG = os.path.join(ROOT, "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog")
DECODER = json.JSONDecoder()
STYLES = ("goofy", "aquarell", "manga", "futuristic", "retro")
RANGES = {50: (20, 75), 100: (75, 150), 200: (150, 350), 500: (350, 1000)}
VIEWS = ("elevation", "front", "plan")


def text(en, de):
    return {"en": en, "de": de}


def decisions(**entries):
    keys = ("silhouette", "retained", "merged", "omitted", "thinElements", "hatching", "styles", "overlays")
    assert set(entries) == set(keys), sorted(set(keys) ^ set(entries))
    return {key: text(*entries[key]) for key in keys}


def representation(k, pens, geometry, texts, hatches=None):
    return {"status": "authored", "denominator": k, "validRange": {"minDenominator": RANGES[k][0], "maxDenominator": RANGES[k][1]},
            "pens": pens, "hatches": hatches if hatches is not None else [], "geometry": geometry, "decisions": texts}


def asset_path(category, slug, style=None):
    return os.path.join(CATALOG, category, slug, *(("🎭️styles", style) if style else ()), "🔣️.json")


def read(path):
    with open(path, encoding="utf8") as file:
        return file.read()


# ---------------------------------------------------------------- text surgery

def pretty(obj, indent):
    pad = " " * indent
    flat = lambda value: json.dumps(value, ensure_ascii=False)
    lines = ["{"]
    items = list(obj.items())
    for at, (key, value) in enumerate(items):
        comma = "," if at < len(items) - 1 else ""
        if key == "geometry":
            lines.append(f'{pad}  "geometry": {{')
            views = list(value.items())
            for v, (view, shapes) in enumerate(views):
                lines.append(f'{pad}    "{view}": [')
                lines += [f"{pad}      {flat(shape)}{',' if s < len(shapes) - 1 else ''}" for s, shape in enumerate(shapes)]
                lines.append(f"{pad}    ]{',' if v < len(views) - 1 else ''}")
            lines.append(f"{pad}  }}{comma}")
        elif key == "decisions":
            lines.append(f'{pad}  "decisions": {{')
            entries = list(value.items())
            lines += [f'{pad}    "{name}": {flat(entry)}{"," if e < len(entries) - 1 else ""}' for e, (name, entry) in enumerate(entries)]
            lines.append(f"{pad}  }}{comma}")
        else:
            lines.append(f'{pad}  "{key}": {flat(value)}{comma}')
    lines.append(pad + "}")
    return "\n".join(lines)


def member_span(source, member, key):
    """(key start, value start, value end) of `"key": {…}` directly inside the top-level member `"member"` of the asset or rendition."""
    document = json.loads(source)
    root = document.get("asset") or document["rendition"]
    wanted = root[member].get(str(key))
    if wanted is None:
        return None
    found = []
    for match in re.finditer(r'"%s"\s*:\s*\{' % key, source):
        obj, end = DECODER.raw_decode(source, match.end() - 1)
        if obj == wanted and "geometry" in obj or (obj == wanted and "cause" in obj):
            found.append((match.start(), match.end() - 1, end))
    assert len(found) == 1, f"{len(found)} candidates for {member}[{key}]"
    return found[0]


def put_realistic(category, slug, k, rep):
    path = asset_path(category, slug)
    source = read(path)
    key_at, start, end = member_span(source, "representations", k)
    indent = key_at - (source.rfind("\n", 0, key_at) + 1)
    result = source[:start] + pretty(rep, indent) + source[end:]
    before, after = json.loads(source), json.loads(result)
    before["asset"]["representations"][str(k)] = rep
    assert before == after, "something else changed"
    if read(path) != source:
        raise RuntimeError("file changed while editing: " + slug)
    with open(path, "w", encoding="utf8") as file:
        file.write(result)
    return {view: len(shapes) for view, shapes in rep["geometry"].items()}


def put_styled(category, slug, style, k, rep):
    path = asset_path(category, slug, style)
    source = read(path)
    document = json.loads(source)
    reps = document["rendition"]["representations"]
    if str(k) in reps:
        key_at, start, end = member_span(source, "representations", k)
        indent = key_at - (source.rfind("\n", 0, key_at) + 1)
        result = source[:start] + pretty(rep, indent) + source[end:]
    else:
        finer = max((int(x) for x in reps if int(x) < k))
        key_at, start, end = member_span(source, "representations", finer)
        indent = key_at - (source.rfind("\n", 0, key_at) + 1)
        assert all(int(x) < k for x in reps), "a coarser drawing exists"
        result = source[:end] + ",\n" + " " * indent + f'"{k}": ' + pretty(rep, indent) + source[end:]
    after = json.loads(result)
    reps[str(k)] = rep
    assert document == after, "something else changed"
    assert list(after["rendition"]["representations"]) == sorted(after["rendition"]["representations"], key=int)
    if read(path) != source:
        raise RuntimeError("file changed while editing: " + slug + " " + style)
    with open(path, "w", encoding="utf8") as file:
        file.write(result)
    return {view: len(shapes) for view, shapes in rep["geometry"].items()}

# ---------------------------------------------------------------- rig and solids (rulers)

def mmul(A,B): return [[sum(A[i][k]*B[k][j] for k in range(3)) for j in range(3)] for i in range(3)]
def mvec(A,v): return [sum(A[i][k]*v[k] for k in range(3)) for i in range(3)]
def Rw(a): c,s=math.cos(a),math.sin(a); return [[c,-s,0],[s,c,0],[0,0,1]]
def Rv(a): c,s=math.cos(a),math.sin(a); return [[c,0,-s],[0,1,0],[s,0,c]]   # u -> u cos + w sin
def Ru(a): c,s=math.cos(a),math.sin(a); return [[1,0,0],[0,c,s],[0,-s,c]]   # v -> v cos - w sin ; w -> w cos + v sin
def local(b):
    r=math.radians
    return mmul(mmul(Rw(r(b.get('angleDeg') or 0)),Rv(r(b.get('abductionDeg') or 0))),Ru(r(b.get('twistDeg') or 0)))
def frames(asset):
    bones={b['id']:b for b in asset['rig']['bones']}; out={}
    def f(i):
        if i in out: return out[i]
        b=bones[i]; p=[b.get('x') or 0,b.get('y') or 0,b.get('z') or 0]
        if b['parent'] is None: out[i]=(p,local(b))
        else:
            po,pR=f(b['parent']); o=mvec(pR,p); out[i]=([po[k]+o[k] for k in range(3)],mmul(pR,local(b)))
        return out[i]
    for i in bones: f(i)
    return out
def to_world(fr,p): o,Rm=fr; q=mvec(Rm,p); return [o[k]+q[k] for k in range(3)]
def to_local(fr,p):
    o,Rm=fr; d=[p[k]-o[k] for k in range(3)]
    return [sum(Rm[k][j]*d[k] for k in range(3)) for j in range(3)]
def solid_points(s,m=24):
    k=s['kind']; pts=[]
    if k=='box':
        a,b,c=[x/2 for x in s['size']]; pts=[[i*a,j*b,l*c] for i in(-1,1) for j in(-1,1) for l in(-1,1)]
    elif k=='ellipsoid':
        a,b,c=s['radii']
        for i in range(m):
            for j in range(m//2+1):
                t,p=2*math.pi*i/m,math.pi*j/(m//2); pts.append([a*math.cos(p),b*math.sin(p)*math.cos(t),c*math.sin(p)*math.sin(t)])
    elif k=='capsule':
        ls=s.get('lateralScale',1)
        for p,r in((s['p0'],s['r0']),(s['p1'],s['r1'])):
            for i in range(m):
                for j in range(m//2+1):
                    t,ph=2*math.pi*i/m,math.pi*j/(m//2); pts.append([p[0]+r*math.cos(ph),p[1]+r*math.sin(ph)*math.cos(t),p[2]+r*math.sin(ph)*math.sin(t)*ls])
    elif k=='revolve':
        ax=s['axis']; o=s.get('origin',[0,0,0]); ls=s.get('lateralScale',1)
        L=math.sqrt(sum(c*c for c in ax)); ax=[c/L for c in ax]
        a=[0,0,1] if abs(ax[2])<0.9 else [1,0,0]
        if abs(ax[2])>0.9: e1=[1,0,0]
        else:
            e1=[1,0,0] if abs(ax[0])<0.5 else [0,1,0]
        # e1 perpendicular to axis, e2 = lateral-ish
        d=sum(e1[i]*ax[i] for i in range(3)); e1=[e1[i]-d*ax[i] for i in range(3)]; l=math.sqrt(sum(c*c for c in e1)); e1=[c/l for c in e1]
        e2=[ax[1]*e1[2]-ax[2]*e1[1],ax[2]*e1[0]-ax[0]*e1[2],ax[0]*e1[1]-ax[1]*e1[0]]
        sw=s.get('sweepRad',2*math.pi)
        for (h,r) in s['profile']:
            for i in range(m+1):
                t=sw*i/m; c,si=math.cos(t)*r,math.sin(t)*r
                q=[o[j]+ax[j]*h+e1[j]*c+e2[j]*si for j in range(3)]
                if ls!=1: q[2]=o[2]+(q[2]-o[2])*ls
                pts.append(q)
    elif k=='extrude':
        pl=s.get('plane','xy'); tp=s.get('taperTo',[1,1]); prof=s['profile']
        cx=sum(p[0] for p in prof)/len(prof); cy=sum(p[1] for p in prof)/len(prof)
        for z,t in((s['from'],tp[0]),(s['to'],tp[1])):
            for p in prof:
                a,b=cx+(p[0]-cx)*t,cy+(p[1]-cy)*t
                pts.append([a,b,z] if pl=='xy' else [z,a,b] if pl=='yz' else [b,z,a])
    elif k=='loft': pts=loft_points(s['sections'],m)
    elif k=='polyhedron':
        v=s.get('vertices') or s.get('points'); pts=[list(p) for p in v]
    else: raise ValueError(k)
    t=s.get('transform') or {}
    sc=t.get('scale',[1,1,1]); sc=[sc]*3 if isinstance(sc,(int,float)) else sc
    q=t.get('rotation'); tr=t.get('translation',[0,0,0]); out=[]
    for p in pts:
        p=[p[i]*sc[i] for i in range(3)]
        if q: p=qrot(q,p)
        out.append([p[i]+tr[i] for i in range(3)])
    rep=s.get('repeat')
    if rep:
        base=out; out=[]
        for kk in range(rep['count']):
            for p in base:
                q2=list(p)
                if rep.get('rotationRad'):
                    axr=rep.get('rotationAxis',[0,0,1]); org=rep.get('origin',[0,0,0]); ang=rep['rotationRad']*kk
                    h=math.sin(ang/2); qq=[axr[0]*h,axr[1]*h,axr[2]*h,math.cos(ang/2)]
                    d=[q2[i]-org[i] for i in range(3)]; d=qrot(qq,d); q2=[d[i]+org[i] for i in range(3)]
                tt=rep.get('translation',[0,0,0]); out.append([q2[i]+tt[i]*kk for i in range(3)])
    return out

# ---------------------------------------------------------------- restating a styled solid as the shape its board draws

def qmul(a,b):
    ax,ay,az,aw=a; bx,by,bz,bw=b
    return [aw*bx+ax*bw+ay*bz-az*by, aw*by-ax*bz+ay*bw+az*bx, aw*bz+ax*by-ay*bx+az*bw, aw*bw-ax*bx-ay*by-az*bz]
def qrot(q,v):
    x,y,z,w=q; vx,vy,vz=v
    tx,ty,tz=2*(y*vz-z*vy),2*(z*vx-x*vz),2*(x*vy-y*vx)
    return [vx+w*tx+(y*tz-z*ty), vy+w*ty+(z*tx-x*tz), vz+w*tz+(x*ty-y*tx)]
def rnd(x,n): 
    r=round(x,n); return 0.0 if r==0 else r
def R(v,n): return [rnd(x,n) for x in v]
def xform(s):
    t=s.get('transform') or {}
    sc=t.get('scale',[1,1,1]); sc=[sc]*3 if isinstance(sc,(int,float)) else sc
    q=t.get('rotation'); tr=t.get('translation',[0,0,0])
    def pt(p):
        p=[p[i]*sc[i] for i in range(3)]
        if q: p=qrot(q,p)
        return [p[i]+tr[i] for i in range(3)]
    return pt,q,sc
LIMB=[0.5,0.5,0.5,0.5]
def loft_of_loft(s,n=5):
    pt,q,sc=xform(s); out=[]
    uni=abs(sc[0]-sc[1])<1e-9 and abs(sc[1]-sc[2])<1e-9
    for sec in s['sections']:
        o={'at':R(pt(sec['at']),n),'rx':rnd(sec['rx']*(sc[0] if uni else 1),n),'ry':rnd(sec['ry']*(sc[0] if uni else 1),n)}
        if not uni: raise ValueError('nonuniform scale loft '+s['id'])
        if 'exponent' in sec: o['exponent']=sec['exponent']
        if 'rotation' in sec:
            o['rotation']=R(qmul(q,sec['rotation']) if q else sec['rotation'],6 if q else 9)
        elif q:
            if abs(sec['rx']-sec['ry'])>1e-9: raise ValueError('norot noncircular rotated loft '+s['id'])
        out.append(o)
    return out
def perp_frame(d):
    """quaternion whose z axis is d (unit), x,y any perpendicular pair"""
    d=[x/math.sqrt(sum(y*y for y in d)) for x in d]
    a=[0,0,1] if abs(d[2])<0.9 else [1,0,0]
    x=[a[1]*d[2]-a[2]*d[1],a[2]*d[0]-a[0]*d[2],a[0]*d[1]-a[1]*d[0]]; l=math.sqrt(sum(c*c for c in x)); x=[c/l for c in x]
    y=[d[1]*x[2]-d[2]*x[1],d[2]*x[0]-d[0]*x[2],d[0]*x[1]-d[1]*x[0]]
    return mat2q([x,y,d])
def mat2q(cols):
    (m00,m10,m20),(m01,m11,m21),(m02,m12,m22)=cols
    t=m00+m11+m22
    if t>0:
        s=math.sqrt(t+1)*2; q=[(m21-m12)/s,(m02-m20)/s,(m10-m01)/s,0.25*s]
    elif m00>m11 and m00>m22:
        s=math.sqrt(1+m00-m11-m22)*2; q=[0.25*s,(m01+m10)/s,(m02+m20)/s,(m21-m12)/s]
    elif m11>m22:
        s=math.sqrt(1+m11-m00-m22)*2; q=[(m01+m10)/s,0.25*s,(m12+m21)/s,(m02-m20)/s]
    else:
        s=math.sqrt(1+m22-m00-m11)*2; q=[(m02+m20)/s,(m12+m21)/s,0.25*s,(m10-m01)/s]
    return q
CAP=[(0.85,0.527),(0.5,0.866)]
def loft_of_capsule(s,n=5):
    pt,q,sc=xform(s)
    p0,p1=pt(s['p0']),pt(s['p1']); r0,r1=s['r0']*sc[0],s['r1']*sc[0]; ls=s.get('lateralScale',1)
    d=[p1[i]-p0[i] for i in range(3)]; L=math.sqrt(sum(c*c for c in d)); d=[c/L for c in d]
    secs=[]
    def add(p,r):
        o={'at':R(p,n),'rx':rnd(max(r,2e-4),n),'ry':rnd(max(r,2e-4)*ls,n)}
        secs.append(o)
    if r0>0:
        for f,g in CAP: add([p0[i]-d[i]*r0*f for i in range(3)],r0*g)
    add(p0,r0); add(p1,r1)
    if r1>0:
        for f,g in reversed(CAP): add([p1[i]+d[i]*r1*f for i in range(3)],r1*g)
    if ls!=1:
        # ry must lie along bone w: section x = v-ish. Only for capsules along u.
        for o in secs: o['rotation']=LIMB
        if abs(abs(d[0])-1)>1e-6: raise ValueError('lateralScale capsule not along u '+s['id'])
    return secs
LEV=[-0.98,-0.9,-0.75,-0.5,-0.25,0,0.25,0.5,0.75,0.9,0.98]
def loft_of_ellipsoid(s,n=5):
    pt,q,sc=xform(s); a,b,c=[s['radii'][i]*sc[i] for i in range(3)]
    # stack along local x (radius a); section x = local y (b), section y = local z (c): LIMB in local frame
    rot=qmul(q,LIMB) if q else LIMB
    out=[]
    for t in LEV:
        k=math.sqrt(1-t*t)
        out.append({'at':R(pt_local(q,s,[a*t,0,0]),n),'rx':rnd(b*k,n),'ry':rnd(c*k,n),'rotation':R(rot,6)})
    return out
def pt_local(q,s,p):
    tr=(s.get('transform') or {}).get('translation',[0,0,0])
    if q: p=qrot(q,p)
    return [p[i]+tr[i] for i in range(3)]
def loft_of_revolve(s,n=5):
    ax=s['axis']; o=s.get('origin',[0,0,0]); ls=s.get('lateralScale',1)
    if 'transform' in s or 'sweepRad' in s: raise ValueError('revolve transform '+s['id'])
    prof=[p for p in s['profile']]
    secs=[]; last=None
    for a,r in prof:
        if r<=0: continue
        if last is not None and abs(a-last)<1e-9: a=last+2e-5*(1 if True else -1)
        if last is not None and a<last: raise ValueError('revolve profile not monotonic '+s['id'])
        last=a
        sec={'at':R([o[i]+ax[i]*a for i in range(3)],n),'rx':rnd(r,n),'ry':rnd(r*ls,n)}
        sec['rotation']=LIMB if ax==[1,0,0] or ax==[1.0,0.0,0.0] else R(perp_frame(ax),6)
        secs.append(sec)
    return secs

def sec_frame(secs,i):
    s=secs[i]
    if 'rotation' in s:
        q=s['rotation']; return qrot(q,[1,0,0]),qrot(q,[0,1,0])
    a=secs[max(i-1,0)]['at']; b=secs[min(i+1,len(secs)-1)]['at']
    d=[b[k]-a[k] for k in range(3)]; L=math.sqrt(sum(c*c for c in d)) or 1; d=[c/L for c in d]
    u=[1,0,0]; dot=d[0]
    x=[u[k]-dot*d[k] for k in range(3)]; lx=math.sqrt(sum(c*c for c in x))
    x=[0,0,1] if lx<1e-9 else [c/lx for c in x]
    y=[d[1]*x[2]-d[2]*x[1],d[2]*x[0]-d[0]*x[2],d[0]*x[1]-d[1]*x[0]]
    return x,y
def loft_points(secs,m=24):
    pts=[]
    for i,s in enumerate(secs):
        x,y=sec_frame(secs,i); n=s.get('exponent',2)
        for j in range(m):
            t=2*math.pi*j/m; c,si=math.cos(t),math.sin(t)
            cx=math.copysign(abs(c)**(2/n),c)*s['rx']; cy=math.copysign(abs(si)**(2/n),si)*s['ry']
            pts.append([s['at'][k]+x[k]*cx+y[k]*cy for k in range(3)])
    return pts
def bbox(pts):
    return [min(p[k] for p in pts) for k in range(3)]+[max(p[k] for p in pts) for k in range(3)]

def circle(r,m=20,n=4): return [[rnd(r*math.cos(2*math.pi*j/m),n),rnd(r*math.sin(2*math.pi*j/m),n)] for j in range(m)]
def path_d(rings):
    return ' '.join('M'+' L'.join(f'{x} {y}' for x,y in r)+' Z' for r in rings)

def shape_of(s, style, restz=0.0, n=5, tiers=None):
    """geometry part of the shape for one styled solid (or a futuristic tier group)."""
    k=s['kind']
    if k=='loft':
        g={'kind':'loft','sections':loft_of_loft(s,n)}
        if s.get('weights'): g['weights']=s['weights']
        return g
    if k=='capsule': return {'kind':'loft','sections':loft_of_capsule(s,n)}
    if k=='ellipsoid': return {'kind':'loft','sections':loft_of_ellipsoid(s,n)}
    if k=='box':
        a,b,c=[x/2 for x in s['size']]
        if 'transform' in s: raise ValueError('box transform '+s['id'])
        return {'kind':'poly','points':[[-a,-b],[a,-b],[a,b],[-a,b]],'closed':True,'solid':{'kind':'extruded','sweep':'w','z0':rnd(-c+restz,n),'z1':rnd(c+restz,n)}}
    if k=='extrude':
        if 'transform' in s or s.get('holes'): raise ValueError('extrude transform/holes '+s['id'])
        pl=s['plane']; prof=s['profile']
        if pl=='xy':
            if 'taperTo' in s: raise ValueError('xy taper '+s['id'])
            g={'kind':'poly','points':[R(p,n) for p in prof],'closed':True,'solid':{'kind':'extruded','sweep':'w','z0':rnd(s['from']+restz,n),'z1':rnd(s['to']+restz,n)}}
        elif pl=='zx':
            if 'taperTo' in s: raise ValueError('zx taper '+s['id'])
            g={'kind':'poly','points':[R([p[1],p[0]],n) for p in prof],'closed':True,'solid':{'kind':'extruded','sweep':'v','z0':rnd(s['from'],n),'z1':rnd(s['to'],n)}}
        else:
            group=tiers or [s]
            rv=max(abs(p[0]) for p in prof); rw=max(abs(p[1]) for p in prof)
            cv=(max(p[0] for p in prof)+min(p[0] for p in prof))/2; cw=(max(p[1] for p in prof)+min(p[1] for p in prof))/2
            if abs(cv)>1e-6 or abs(cw)>1e-6: raise ValueError('yz off-axis '+s['id'])
            pts=[]
            for t in group:
                rr=max(abs(p[0]) for p in t['profile']); tp=t.get('taperTo',[1,1])
                pts.append([t['from'],rr*tp[0]]); pts.append([t['to'],rr*tp[1]])
            out=[[pts[0][0],0.0]]
            for p in pts:
                if abs(out[-1][0]-p[0])<1e-9 and abs(out[-1][1]-p[1])<1e-9: continue
                out.append(p)
            out.append([pts[-1][0],0.0])
            sol={'kind':'revolved','axisBone':s['bone'],'axis':'u','axisX':0.0,'axisZ':0.0,'mirror':True}
            if abs(rw/rv-1)>1e-3: sol['lateralScale']=rnd(rw/rv,2)
            g={'kind':'poly','points':[R(p,3) for p in out],'closed':True,'solid':sol}
        if s.get('weights'): g['solid']['weights']=s['weights']
        return g
    if k=='revolve':
        ax=[float(a) for a in s['axis']]; o=s.get('origin',[0,0,0])
        prof=s['profile']
        if ax==[0,0,1] and not any(o[:2]) and 'transform' not in s:
            zs=[p[0] for p in prof]; rs=[p[1] for p in prof]
            sol={'kind':'extruded','sweep':'w','z0':rnd(min(zs)+o[2]+restz,n),'z1':rnd(max(zs)+o[2]+restz,n)}
            if prof[0]==prof[-1] and min(rs)>0:
                return {'kind':'path','d':path_d([circle(max(rs)),circle(min(rs))[::-1]]),'solid':sol}
            return {'kind':'poly','points':circle(max(rs)),'closed':True,'solid':sol}
        if ax==[1,0,0] and not any(o) and 'transform' not in s:
            pts=[[p[0],p[1]] for p in prof]
            if pts[0][1]>0: pts=[[pts[0][0],0.0]]+pts
            if pts[-1][1]>0: pts=pts+[[pts[-1][0],0.0]]
            sol={'kind':'revolved','axisBone':s['bone'],'axis':'u','axisX':0.0,'axisZ':0.0,'mirror':True}
            if s.get('lateralScale',1)!=1: sol['lateralScale']=s['lateralScale']
            return {'kind':'poly','points':[R(p,n) for p in pts],'closed':True,'solid':sol}
        return {'kind':'loft','sections':loft_of_revolve(s,n)}
    raise ValueError('kind '+k)
def tier_groups(body):
    """futuristic: solids X, X-1, X-2 … of plane yz are tiers of one shape X."""
    byid={s['id']:s for s in body}; groups={}; skip=set()
    for s in body:
        m=re.match(r'^(.*)-(\d+)$',s['id'])
        if m and m.group(1) in byid and s['kind']=='extrude' and s.get('plane')=='yz' and byid[m.group(1)].get('plane')=='yz':
            groups.setdefault(m.group(1),[byid[m.group(1)]]).append(s); skip.add(s['id'])
    return groups,skip


# ---------------------------------------------------------------- the styled drawing of scale k

GEOMETRY_KEYS = ("sections", "points", "closed", "d", "solid", "weights", "x", "y", "w", "h", "cx", "cy", "rx", "ry")
FUTURISTIC_PEN = {50: 0.13, 100: 0.11, 200: 0.09, 500: 0.08}


def world_box(parts, fr):
    P = [to_world(fr[s["bone"]], p) for s in parts for p in solid_points(s)]
    return [min(p[i] for p in P) for i in range(3)] + [max(p[i] for p in P) for i in range(3)]


def styled_drawing(asset, rendition, style, k, finer_k, retro_pen=None, new_z=None):
    """The drawing of scale k of one rendition: its body of scale k, part for part, in the hand of its drawing of scale finer_k."""
    fr = frames(asset)
    body = rendition["volumes"][str(k)]["body"]
    finer = rendition["representations"][str(finer_k)]["geometry"]
    groups, skip = tier_groups(body) if style == "futuristic" else ({}, set())
    digits = 4 if style in ("aquarell", "goofy") else 5
    outline = rendition["volumes"][str(k)].get("outlineMm")
    geometry = {}
    for at, view in enumerate(VIEWS):
        template = {s["id"]: s for s in finer[view]}
        order = {s["id"]: (s["z"], n) for n, s in enumerate(finer[view])}
        shapes = []
        for s in body:
            if s["id"] in skip:
                continue
            g = shape_of(s, style, fr[s["bone"]][0][2], digits, groups.get(s["id"]))
            t = template.get(s["id"]) or next(x for x in finer[view] if x["role"] != "ground")
            box = world_box(groups.get(s["id"], [s]), fr)
            if style == "manga":
                z = rnd((box[5], box[3], box[4])[at], 3)
            elif style == "futuristic":
                z = rnd(30 + 10 * (-box[2], box[3], box[4])[at], 4)
            elif s["id"] in template:
                z = template[s["id"]]["z"]
            else:
                z = (new_z or {})[s["id"]]
            out, placed = {}, False
            for key, value in t.items():
                if key == "kind":
                    out["kind"] = g["kind"]
                elif key in GEOMETRY_KEYS:
                    if not placed:
                        out.update({a: b for a, b in g.items() if a != "kind"})
                        placed = True
                elif key in ("hatch", "region", "regions"):
                    continue
                else:
                    out[key] = value
            out.update(g)
            out.update({"id": s["id"], "bone": s["bone"], "role": s.get("role", "body"), "z": z, "filled": True, "tone": s["tone"], "swatch": s["swatch"]})
            if style == "goofy":
                if outline is not None:
                    out["penMm"] = rnd(0.4 * outline, 4)
                else:
                    out.pop("penMm", None)
            elif style == "futuristic":
                out["penMm"] = FUTURISTIC_PEN[k]
            elif style == "retro":
                out["penMm"] = retro_pen
            shapes.append((order.get(s["id"], (z, 1e9)), out))
        if style in ("goofy", "aquarell", "retro"):
            shapes.sort(key=lambda pair: pair[0][1])
        if style == "goofy" and all(float(s["z"]).is_integer() for s in finer[view]):
            for n, (_, shape) in enumerate(shapes):
                shape["z"] = n + 1
        ground = [dict(s) for s in finer[view] if s["role"] == "ground"]
        first = bool(ground) and finer[view][0]["role"] == "ground"
        geometry[view] = (ground if first else []) + [shape for _, shape in shapes] + ([] if first else ground)
    return {"status": "authored", "denominator": k, "validRange": {"minDenominator": RANGES[k][0], "maxDenominator": RANGES[k][1]},
            "geometry": geometry, "decisions": rendition["volumes"][str(k)]["decisions"]}


def styled(category, slug, k, retro_pen, write=False, styles=STYLES, new_z=None):
    asset = json.loads(read(asset_path(category, slug)))["asset"]
    lines = []
    for style in styles:
        rendition = json.loads(read(asset_path(category, slug, style)))["rendition"]
        finer_k = max(int(x) for x in rendition["representations"] if int(x) < k)
        rep = styled_drawing(asset, rendition, style, k, finer_k, retro_pen, new_z)
        counts = {view: len(shapes) for view, shapes in rep["geometry"].items()}
        if write:
            put_styled(category, slug, style, k, rep)
        lines.append(f"{slug} {style} 1:{k}: {'written' if write else 'drafted'} {counts['elevation']}/{counts['front']}/{counts['plan']} shapes from {len(rendition['volumes'][str(k)]['body'])} solids")
    return lines


# ---------------------------------------------------------------- offline look at a realistic drawing (the official checks stay the truth)

def pieces(s):
    kind = s["kind"]
    if kind == "revolve":
        p = s["profile"]
        return [dict(s, profile=[p[i], p[i + 1]]) for i in range(len(p) - 1)]
    if kind == "loft":
        q = s["sections"]
        return [dict(s, sections=[q[i], q[i + 1]]) for i in range(len(q) - 1)]
    if kind == "polyhedron":
        v = s["vertices"]
        return [dict(s, vertices=[v[a], v[b], v[c]]) for a, b, c in s["triangles"]]
    if kind == "extrude":
        from shapely.geometry import Polygon
        from shapely.ops import triangulate
        poly = Polygon(s["profile"]).buffer(0)
        if abs(poly.convex_hull.area - poly.area) < 1e-9:
            return [s]
        return [dict(s, profile=[list(c) for c in t.exterior.coords[:3]]) for t in triangulate(poly) if poly.contains(t.representative_point())]
    return [s]


def body_silhouettes(asset, k):
    from shapely.geometry import MultiPoint
    from shapely.ops import unary_union
    fr = frames(asset)
    hulls = {v: [] for v in VIEWS}
    for s in asset["volumes"][str(k)]["body"]:
        if s.get("texture"):
            continue
        count = (s.get("repeat") or {}).get("count", 1)
        for piece in pieces(s):
            pts = [to_world(fr[s["bone"]], p) for p in solid_points(piece, 16)]
            size = len(pts) // count
            for c in range(count):
                chunk = pts[c * size:(c + 1) * size]
                side = MultiPoint([(p[0], p[1]) for p in chunk]).convex_hull
                if s["kind"] == "revolve" and [abs(v) for v in s["axis"]] == [0, 0, 1] and min(r for _, r in piece["profile"]) > 0:
                    # a ring seen along its axis keeps its hole
                    from shapely.geometry import Point
                    shift = (s.get("transform") or {}).get("translation", [0, 0, 0])
                    o = to_world(fr[s["bone"]], [a + b for a, b in zip(s.get("origin", [0, 0, 0]), shift)])
                    side = side.difference(Point(o[0], o[1]).buffer(min(r for _, r in piece["profile"]), 32))
                hulls["elevation"].append(side)
                hulls["front"].append(MultiPoint([(p[2], p[1]) for p in chunk]).convex_hull)
                hulls["plan"].append(MultiPoint([(p[0], p[2]) for p in chunk]).convex_hull)
    return {v: unary_union([h.buffer(1e-5) for h in hulls[v]]) for v in VIEWS}


def shape_area(shape, view, fr, stroke=0.004):
    from shapely.geometry import Polygon, LineString, Point
    from shapely import affinity
    kind = shape["kind"]
    at = {"elevation": (0, 1), "front": (2, 1), "plan": (0, 2)}[view]
    if kind == "member":
        # a tube between two points of its bone frame, seen from each side at its true diameter
        from shapely.geometry import MultiPoint
        f, t, r = shape["from"], shape["to"], shape["section"]["d"] / 2
        solid = {"kind": "capsule", "p0": [f["x"], f["y"], f["z"]], "p1": [t["x"], t["y"], t["z"]], "r0": r, "r1": r}
        world = [to_world(fr[shape["bone"]], p) for p in solid_points(solid, 12)]
        return MultiPoint([(p[at[0]], p[at[1]]) for p in world]).convex_hull
    if kind == "path":
        from shapely.geometry import MultiPoint, Polygon
        rings = [[tuple(float(v) for v in pair.split()) for pair in ring.strip().rstrip("Z").strip().split(" L")] for ring in shape["d"].split("M")[1:]]
        hint = shape["solid"]
        rest = fr[shape["bone"]][0][2]
        def seen(ring):
            world = [to_world(fr[shape["bone"]], [x, y, z - rest]) for x, y in ring for z in (hint["z0"], hint["z1"])]
            return MultiPoint([(p[at[0]], p[at[1]]) for p in world]).convex_hull
        if view == "elevation":
            return seen(rings[0]).difference(seen(rings[1])) if len(rings) > 1 else seen(rings[0])
        return seen(rings[0])
    if kind == "rect":
        pts = [(shape["x"], shape["y"]), (shape["x"] + shape["w"], shape["y"]), (shape["x"] + shape["w"], shape["y"] + shape["h"]), (shape["x"], shape["y"] + shape["h"])]
    elif kind == "ellipse":
        pts = [(shape["cx"] + shape["rx"] * math.cos(2 * math.pi * i / 48), shape["cy"] + shape["ry"] * math.sin(2 * math.pi * i / 48)) for i in range(48)]
    elif kind == "poly":
        pts = [tuple(p) for p in shape["points"]]
    else:
        raise ValueError(kind)
    hint = shape.get("solid")
    if hint:
        # a shape with a solid hint is stated once in its bone frame and seen from each side as that solid
        from shapely.geometry import MultiPoint
        from shapely.ops import unary_union
        assert hint["kind"] == "extruded", hint
        rest = fr[shape["bone"]][0][2]
        if hint["sweep"] == "w":
            solid = {"kind": "extrude", "plane": "xy", "profile": [list(p) for p in pts], "from": hint["z0"] - rest, "to": hint["z1"] - rest}
        else:
            assert hint["sweep"] == "v", hint
            solid = {"kind": "extrude", "plane": "zx", "profile": [[p[1], p[0]] for p in pts], "from": hint["z0"], "to": hint["z1"]}
        hulls = []
        for piece in pieces(solid):
            world = [to_world(fr[shape["bone"]], p) for p in solid_points(piece)]
            hulls.append(MultiPoint([(p[at[0]], p[at[1]]) for p in world]).convex_hull.buffer(1e-6))
        return unary_union(hulls)
    if view == "elevation":
        pts = [to_world(fr[shape["bone"]], [p[0], p[1], 0])[:2] for p in pts]
    if kind == "poly" and not shape.get("closed", True):
        return LineString(pts).buffer(shape.get("widthM", stroke) / 2, cap_style=2)
    return Polygon(pts).buffer(0)


def look(asset, k, rep, png=None):
    """Extent, IoU and worst outline distance of the drawing against the body, per view; an optional overlay PNG."""
    from shapely.ops import unary_union
    fr = frames(asset)
    body = body_silhouettes(asset, k)
    feature = 0.00015 * k
    lines = []
    drawn = {}
    for view in VIEWS:
        d = unary_union([shape_area(s, view, fr) for s in rep["geometry"][view]])
        drawn[view] = d
        b = body[view]
        iou = d.intersection(b).area / d.union(b).area
        haus = d.boundary.hausdorff_distance(b.boundary)
        db, bb = d.bounds, b.bounds
        small = []
        for s in rep["geometry"][view]:
            if s.get("filled") and s.get("closed", True):
                x0, y0, x1, y1 = shape_area(s, view, fr).bounds
                pen = s.get("penMm", rep["pens"].get(s["role"]) or 0)
                paper = min(x1 - x0, y1 - y0) / k * 1000 + pen
                if paper < 0.2:
                    small.append(f"{s['id']} {paper:.3f} mm")
        lines.append(f"  {view}: {len(rep['geometry'][view])} shapes, IoU {iou:.3f}, Hausdorff {haus / feature:.2f} features, bbox off {max(abs(x - y) for x, y in zip(db, bb)) / feature:.2f} features, "
                     f"drawn {db[2] - db[0]:.3f} x {db[3] - db[1]:.3f} m" + (", BELOW 0.2 mm: " + "; ".join(small) if small else ""))
    if png:
        import numpy, shapely, struct, zlib
        cell, pad = 360, 16
        sheet = numpy.full((cell, 3 * cell, 3), 255, numpy.uint8)
        for n, view in enumerate(VIEWS):
            x0, y0, x1, y1 = body[view].union(drawn[view]).bounds
            step = max(x1 - x0, y1 - y0) / (cell - 2 * pad)
            xs = x0 + (numpy.arange(cell) - pad + 0.5) * step
            ys = y1 - (numpy.arange(cell) - pad + 0.5) * step
            X, Y = numpy.meshgrid(xs, ys)
            inside = lambda geom: shapely.contains_xy(geom, X, Y)
            part = sheet[:, n * cell:(n + 1) * cell]
            b, d = inside(body[view]), inside(drawn[view])
            part[b & ~d] = (255, 90, 255)      # body the drawing misses
            part[d & ~b] = (60, 200, 255)      # drawing outside the body
            for s in sorted(rep["geometry"][view], key=lambda s: s["z"]):
                g = shape_area(s, view, fr)
                tone = int(70 + 150 * s["tone"])
                part[inside(g) & b] = (tone, tone, tone)
                part[inside(g.boundary.buffer(step * 0.6))] = (0, 0, 0)
        raw = b"".join(b"\x00" + row.tobytes() for row in sheet)
        chunk = lambda tag, data: struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        with open(png, "wb") as file:
            file.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 3 * cell, cell, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b""))
    return lines


def dimensions_check(asset, rep):
    """Extent of the drawing against `dimensions` (the asset validator allows 2 % or 15 mm)."""
    fr = frames(asset)
    from shapely.ops import unary_union
    d = asset["dimensions"]
    e = unary_union([shape_area(s, "elevation", fr) for s in rep["geometry"]["elevation"]]).bounds
    f = unary_union([shape_area(s, "front", fr) for s in rep["geometry"]["front"]]).bounds
    p = unary_union([shape_area(s, "plan", fr) for s in rep["geometry"]["plan"]]).bounds
    return (f"  dimensions h {d['heightM']} w {d['widthM']} d {d['depthM']}: elevation {e[2] - e[0]:.3f} x {e[3] - e[1]:.3f}, front {f[2] - f[0]:.3f} x {f[3] - f[1]:.3f}, "
            f"plan {p[2] - p[0]:.3f} x {p[3] - p[1]:.3f}; ground at y {e[1]:.3f}/{f[1]:.3f}")


def run(category, slug, drawings, retro_pen, argv, new_z=None):
    """drawings: {k: representation}. Without --write: offline look only. With --write: asset first, then the five renditions."""
    write = "--write" in argv
    png = argv[argv.index("--png") + 1] if "--png" in argv else None
    for k, rep in drawings.items():
        asset = json.loads(read(asset_path(category, slug)))["asset"]
        print(f"{slug} 1:{k} realistic")
        for line in look(asset, k, rep, png and os.path.join(png, f"{slug}-{k}.png")):
            print(line)
        print(dimensions_check(asset, rep))
        if write:
            print("  written", put_realistic(category, slug, k, rep))
        if "--no-styles" not in argv:
            for line in styled(category, slug, k, retro_pen, write, new_z=new_z):
                print("  " + line)
