"""Styled sheet: the 2D shapes a style's own part list casts (as its kit wrote them at the finer scales)."""
import json,math
def qmul(a,b):
    ax,ay,az,aw=a; bx,by,bz,bw=b
    return [aw*bx+ax*bw+ay*bz-az*by, aw*by-ax*bz+ay*bw+az*bx, aw*bz+ax*by-ay*bx+az*bw, aw*bw-ax*bx-ay*by-az*bz]
def qrot(q,v):
    x,y,z,w=q; vx,vy,vz=v
    tx=2*(y*vz-z*vy); ty=2*(z*vx-x*vz); tz=2*(x*vy-y*vx)
    return [vx+w*tx+(y*tz-z*ty), vy+w*ty+(z*tx-x*tz), vz+w*tz+(x*ty-y*tx)]
def R(v,n): return round(v,n)+0.0
def tr(solid):
    t=solid.get('transform') or {}
    return t.get('translation',[0,0,0]), t.get('rotation'), t
def loft_shape(s,nd):
    T,Q,t=tr(s)
    secs=[]
    for c in s['sections']:
        at=c['at']
        if Q: at=qrot(Q,at)
        d={"at":[R(at[i]+T[i],nd) for i in range(3)],"rx":R(c['rx'],nd),"ry":R(c['ry'],nd)}
        if 'exponent' in c: d['exponent']=c['exponent']
        if 'rotation' in c or Q:
            r=c.get('rotation')
            if Q: r=qmul(Q,r) if r else Q
            if r: d['rotation']=[R(x,6) for x in r]
        secs.append(d)
    return {"kind":"loft","sections":secs}
def capsule_shape(s,nd):
    T,Q,t=tr(s)
    p0,p1=s['p0'],s['p1']
    if Q: p0,p1=qrot(Q,p0),qrot(Q,p1)
    p0=[p0[i]+T[i] for i in range(3)]; p1=[p1[i]+T[i] for i in range(3)]
    d=[p1[i]-p0[i] for i in range(3)]; L=math.sqrt(sum(x*x for x in d)) or 1; d=[x/L for x in d]
    r0,r1=s['r0'],s['r1']
    out=[]
    for k,f in ((0.866,0.5),(0.5,0.866),(0,1)):
        out.append({"at":[R(p0[i]-d[i]*r0*k,nd) for i in range(3)],"rx":R(r0*f,nd),"ry":R(r0*f,nd)})
    for k,f in ((0,1),(0.5,0.866),(0.866,0.5)):
        out.append({"at":[R(p1[i]+d[i]*r1*k,nd) for i in range(3)],"rx":R(r1*f,nd),"ry":R(r1*f,nd)})
    return {"kind":"loft","sections":out}
QX=[math.sqrt(.5),0,0,math.sqrt(.5)]
def ellipsoid_shape(s,nd,neg=True):
    T,Q,t=tr(s)
    rx,ry,rz=s['radii']
    q=QX if not Q else qmul(Q,QX)
    if neg: q=[-x for x in q]
    out=[]
    for tt in (-0.98,-0.87,-0.67,-0.36,0,0.36,0.67,0.87,0.98):
        at=[0,ry*tt,0]
        if Q: at=qrot(Q,at)
        f=math.sqrt(1-tt*tt)
        out.append({"at":[R(at[i]+T[i],nd) for i in range(3)],"rx":R(rx*f,nd),"ry":R(rz*f,nd),"rotation":[R(x,6) for x in q]})
    return {"kind":"loft","sections":out}
QR=[0.5,0.5,0.5,-0.5]
def ellipsoid_retro(s,nd,n=8):
    T,Q,t=tr(s)
    rx,ry,rz=s['radii']
    q=QR if not Q else qmul(Q,QR)
    out=[]
    for k in range(n):
        a=math.radians(-82+k*164/(n-1)); tt=math.sin(a); f=math.cos(a)
        at=[0,ry*tt,0]
        if Q: at=qrot(Q,at)
        out.append({"at":[R(at[i]+T[i],nd) for i in range(3)],"rx":R(rz*f,nd),"ry":R(rx*f,nd),"rotation":[R(x,6) for x in q]})
    return {"kind":"loft","sections":out}
def extrude_shape(s,nd):
    T,Q,t=tr(s)
    if Q: raise SystemExit('extrude rotation '+s['id'])
    if 'holes' in s or 'repeat' in s: raise SystemExit('extrude holes/repeat '+s['id'])
    pl=s['plane']; pts=[list(p) for p in s['profile']]
    ax={'xy':(0,1,2),'yz':(1,2,0),'zx':(2,0,1)}[pl]
    pts=[[R(p[0]+T[ax[0]],nd),R(p[1]+T[ax[1]],nd)] for p in pts]
    s=dict(s); s['from']=R(s['from']+T[ax[2]],nd); s['to']=R(s['to']+T[ax[2]],nd)
    if 'taperTo' in s:
        if pl!='yz': raise SystemExit('taper plane '+s['id'])
        r=max(max(abs(p[0]),abs(p[1])) for p in pts); k=s['taperTo'][0]
        return {"kind":"poly","points":[[s['from'],0.0],[s['from'],R(r*k,3)],[s['to'],r],[s['to'],0.0]],"closed":True,"solid":{"kind":"revolved","axisBone":s['bone'],"axis":"u","axisX":0.0,"axisZ":0.0,"mirror":True}}
    if pl=='xy': sw='w'
    elif pl=='yz': sw='u'
    elif pl=='zx': sw='v'; pts=[[p[1],p[0]] for p in pts]
    else: raise SystemExit('plane '+pl)
    return {"kind":"poly","points":pts,"closed":True,"solid":{"kind":"extruded","sweep":sw,"z0":s['from'],"z1":s['to']}}
def revolve_shape(s,nd):
    ax=s['axis']; o=s.get('origin',[0,0,0])
    pts=[list(p) for p in s['profile']]
    if pts[0]==pts[-1]: pts=pts[:-1]
    if [abs(a) for a in ax]!=[1,0,0] or any(o) or s.get('transform'): raise SystemExit('revolve axis '+s['id'])
    return {"kind":"poly","points":pts,"closed":True,"solid":{"kind":"revolved","axisBone":s['bone'],"axis":"uvw"[[abs(a)>0.5 for a in ax].index(True)],"axisX":0,"mirror":True},"_axis":ax,"_origin":o}
CONV={"loft":loft_shape,"capsule":capsule_shape,"ellipsoid":ellipsoid_shape,"extrude":extrude_shape,"revolve":revolve_shape}
KNOWN={"slender","taperTo","id","kind","bone","material","role","tone","swatch","sections","capStart","capEnd","transform","p0","p1","r0","r1","radii","plane","profile","from","to","axis","origin","weights"}
def geometry(solid,nd=6,style=None):
    if style=='retro' and solid['kind']=='ellipsoid': return ellipsoid_retro(solid,nd)
    return CONV[solid['kind']](solid,nd)
def flat(o):
    if isinstance(o,(int,float)) and not isinstance(o,bool): return [float(o)]
    if isinstance(o,list): return [x for e in o for x in flat(e)]
    if isinstance(o,dict): return [x for k in sorted(o) if not k.startswith('_') for x in flat(o[k])]
    return []
