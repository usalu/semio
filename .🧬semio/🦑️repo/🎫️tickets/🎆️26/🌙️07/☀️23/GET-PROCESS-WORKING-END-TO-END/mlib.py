import struct,json,os
def box_tris(w,d,h):
    x,y,z=w/2,d/2,h/2
    v=[(-x,-y,-z),(x,-y,-z),(x,y,-z),(-x,y,-z),(-x,-y,z),(x,-y,z),(x,y,z),(-x,y,z)]
    f=[(0,2,1),(0,3,2),(4,5,6),(4,6,7),(0,1,5),(0,5,4),(1,2,6),(1,6,5),(2,3,7),(2,7,6),(3,0,4),(3,4,7)]
    return v,f
def obj(w,d,h):
    v,f=box_tris(w,d,h)
    return ("# box %g %g %g\n"%(w,d,h)+"".join("v %.6f %.6f %.6f\n"%p for p in v)+"".join("f %d %d %d\n"%(a+1,b+1,c+1) for a,b,c in f)).encode()
def stl(w,d,h):
    v,f=box_tris(w,d,h)
    out=b"semio machines stl".ljust(80,b" ")+struct.pack("<I",len(f))
    for a,b,c in f:
        p,q,r=v[a],v[b],v[c]
        u=[q[i]-p[i] for i in range(3)];w2=[r[i]-p[i] for i in range(3)]
        n=[u[1]*w2[2]-u[2]*w2[1],u[2]*w2[0]-u[0]*w2[2],u[0]*w2[1]-u[1]*w2[0]]
        l=sum(t*t for t in n)**.5 or 1;n=[t/l for t in n]
        out+=struct.pack("<12fH",*n,*p,*q,*r,0)
    return out
HUB="/Users/ueli/Documents/semio/🌎️hub/🧩️compositions/🏭️process/🧩️component/🔣️.json"
def demo_dsl():
    d=json.load(open(HUB));return d["manifest"]["examples"][0]["artifactJson"]
import re
BOXSTEP="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/23/x"
def step_box(w,d,h):
    src=open("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/box-unit.step").read()
    sc=(w,d,h)
    def pt(m):
        c=[float(x) for x in m.group(2).split(",")]
        return "%s(%s)"%(m.group(1),", ".join("%.15E"%(c[i]*sc[i]) for i in range(3)))
    out=re.sub(r"(CARTESIAN_POINT\(''), \((.*?)\)\)",lambda m:m.group(1)+", ("+", ".join("%.15E"%(float(x)*sc[i]) for i,x in enumerate(m.group(2).split(",")))+"))",src)
    dirs={}
    for m in re.finditer(r"#(\d+) = DIRECTION\(''\, \((.*?)\)\);",out): dirs[m.group(1)]=[float(x) for x in m.group(2).split(",")]
    def vec(m):
        dv=dirs[m.group(2)];mag=sum(abs(dv[i]*sc[i]) for i in range(3))
        return "%s%s, %.15E);"%(m.group(1),"#"+m.group(2),mag)
    out=re.sub(r"(#\d+ = VECTOR\(''\, )#(\d+), [^)]*\);",lambda m:"%s#%s, %.15E);"%(m.group(1),m.group(2),sum(abs(dirs[m.group(2)][i]*sc[i]) for i in range(3))),out)
    return out.encode()
