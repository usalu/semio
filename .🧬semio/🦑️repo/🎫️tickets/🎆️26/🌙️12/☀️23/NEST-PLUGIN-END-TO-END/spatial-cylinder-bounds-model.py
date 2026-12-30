"""Independent binary64 model of the proposed box/cylinder interval budget."""
import heapq
import json
import math
import pathlib
import time


def step(value, up):
    return math.nextafter(value, math.inf if up else -math.inf)


def add(a, b):
    if a == (0.0, 0.0): return b
    if b == (0.0, 0.0): return a
    return step(a[0] + b[0], False), step(a[1] + b[1], True)


def sub(a, b):
    if a[0] == a[1] == b[0] == b[1]: return 0.0, 0.0
    return add(a, (-b[1], -b[0]))


def mul(a, b):
    if a == (0.0, 0.0) or b == (0.0, 0.0): return 0.0, 0.0
    if a == (1.0, 1.0): return b
    if b == (1.0, 1.0): return a
    if a == (-1.0, -1.0): return -b[1], -b[0]
    if b == (-1.0, -1.0): return -a[1], -a[0]
    values = [x*y for x in a for y in b]
    return step(min(values), False), step(max(values), True)


def point(x): return x, x


def matrix(q):
    x,y,z,w=q
    n=math.sqrt(x*x+y*y+z*z+w*w)
    w,x,y,z=(v/n for v in (w,x,y,z))
    m=[[1-2*(y*y+z*z), 2*(x*y-w*z), 2*(x*z+w*y)], [2*(x*y+w*z), 1-2*(x*x+z*z), 2*(y*z-w*x)], [2*(x*z-w*y), 2*(y*z+w*x), 1-2*(x*x+y*y)]]
    return [[next((v for v in (-1.0,0.0,1.0) if abs(c-v)<1e-12),c) for c in row] for row in m]


def bounds(case, budget):
    size=case["size"]; trans=case["translation"]; r=case["radius"]; h=case["height"]; m=matrix(case["rotation"])
    p=lambda i,j: point(m[i][j])
    a=sub(mul(p(1,1),p(2,2)),mul(p(1,2),p(2,1)))
    b=sub(mul(p(1,0),p(2,2)),mul(p(1,2),p(2,0)))
    c=sub(mul(p(1,0),p(2,1)),mul(p(1,1),p(2,0)))
    root=add(sub(mul(p(0,0),a),mul(p(0,1),b)),mul(p(0,2),c))
    if root[1]<0: root=(-root[1],-root[0])
    for value in size: root=mul(root,point(value))
    root=(max(0.0,root[0]),root[1]); queue=[(0,0,(0,0,0),(0,0,0))]; sequence=0; visited=0; lower=0.0; upper=0.0
    while queue:
        _,_,index,depth=heapq.heappop(queue); total=sum(depth); volume=mul(root,point(2.0**(-total)))
        if visited>=budget:
            upper=add(point(upper),point(volume[1]))[1]; continue
        visited+=1; local=[mul(point(size[i]),(index[i]*2.0**(-depth[i]),(index[i]+1)*2.0**(-depth[i]))) for i in range(3)]
        axes=[]
        for i in range(3):
            v=point(trans[i])
            for k in range(3): v=add(v,mul(point(m[i][k]),local[k]))
            axes.append(v)
        zi=axes[2][0]>=0.0 and axes[2][1]<=h; zo=axes[2][1]<0.0 or axes[2][0]>h
        near=point(0.0); far=point(0.0); r2=mul(point(r),point(r))
        for axis in axes[:2]:
            lo,hi=sub(axis,point(r)); nearval=lo if lo>0 else -hi if hi<0 else 0.0; farval=max(abs(lo),abs(hi))
            near=add(near,mul(point(nearval),point(nearval))); far=add(far,mul(point(farval),point(farval)))
        ri=far[1]<=r2[0]; ro=near[0]>r2[1]
        if zo or ro: continue
        if zi and ri:
            lower=max(0.0,add(point(lower),point(max(0.0,volume[0])))[0]); upper=add(point(upper),point(volume[1]))[1]; continue
        scores=[size[i]*2.0**(-depth[i])*((0.0 if ri else abs(m[0][i])+abs(m[1][i]))+(0.0 if zi else abs(m[2][i]))) if depth[i]<30 else 0.0 for i in range(3)]
        axis=max(range(3),key=lambda i:scores[i])
        if scores[axis]==0:
            upper=add(point(upper),point(volume[1]))[1]; continue
        for side in (0,1):
            newindex=list(index); newdepth=list(depth); newdepth[axis]+=1; newindex[axis]=index[axis]*2+side; sequence+=1
            heapq.heappush(queue,(total+1,-sequence,tuple(newindex),tuple(newdepth)))
    cap=mul(mul(mul(point(step(22.0/7.0,True)),point(r)),point(r)),point(h))
    return lower,min(upper,root[1],cap[1]),visited


def target_bounds(case, budget):
    size=case["size"]; trans=case["translation"]; r=case["radius"]; h=case["height"]; m=matrix(case["rotation"])
    columns=[[point(m[i][j]) for i in range(3)] for j in range(3)]
    def cross(a,b): return [sub(mul(a[1],b[2]),mul(a[2],b[1])),sub(mul(a[2],b[0]),mul(a[0],b[2])),sub(mul(a[0],b[1]),mul(a[1],b[0]))]
    def dot(a,b):
        acc=point(0.0)
        for x,y in zip(a,b): acc=add(acc,mul(x,y))
        return acc
    normals=[cross(columns[1],columns[2]),cross(columns[2],columns[0]),cross(columns[0],columns[1])]
    det=dot(columns[0],normals[0])
    if det[0] <= 0.0: return None
    maxes=[mul(det,point(v)) for v in size]
    width=add(point(r),point(r)); root=mul(mul(width,width),point(h)); widths=[width,width,point(h)]; queue=[(0,0,(0,0,0),(0,0,0))]; sequence=visited=0; lower=upper=0.0; r2=mul(point(r),point(r))
    while queue:
        _,_,index,depth=heapq.heappop(queue); total=sum(depth); volume=mul(root,point(2.0**(-total)))
        if visited>=budget: upper=add(point(upper),point(volume[1]))[1]; continue
        visited+=1; axes=[mul(widths[i],(index[i]*2.0**(-depth[i]),(index[i]+1)*2.0**(-depth[i]))) for i in range(3)]
        near=point(0.0); far=point(0.0)
        for axis in axes[:2]:
            lo,hi=sub(axis,point(r)); n=lo if lo>0 else -hi if hi<0 else 0.0; f=max(abs(lo),abs(hi)); near=add(near,mul(point(n),point(n))); far=add(far,mul(point(f),point(f)))
        ri=far[1]<=r2[0]; ro=near[0]>r2[1]
        if ro: continue
        relative=[sub(axes[i],point(trans[i])) for i in range(3)]; values=[dot(n,relative) for n in normals]
        bi=all(v[0]>=0.0 and v[1]<=maxes[i][0] for i,v in enumerate(values)); bo=any(v[1]<0.0 or v[0]>maxes[i][1] for i,v in enumerate(values))
        if bo: continue
        if ri and bi:
            lower=max(0.0,add(point(lower),point(max(0.0,volume[0])))[0]); upper=add(point(upper),point(volume[1]))[1]; continue
        scores=[]
        for i in range(3):
            radial=1.0 if not ri and i<2 else 0.0
            box=sum(max(abs(n[i][0]),abs(n[i][1])) for n in normals) if not bi else 0.0
            scores.append(widths[i][1]*2.0**(-depth[i])*(radial+box) if depth[i]<30 else 0.0)
        axis=max(range(3),key=lambda i:scores[i])
        if scores[axis]==0: upper=add(point(upper),point(volume[1]))[1]; continue
        for side in (0,1):
            newindex=list(index); newdepth=list(depth); newdepth[axis]+=1; newindex[axis]=index[axis]*2+side; sequence+=1
            heapq.heappush(queue,(total+1,-sequence,tuple(newindex),tuple(newdepth)))
    return lower,min(upper,root[1]),visited


if __name__ == "__main__":
    root=next(pathlib.Path("✏️s").glob("*plugins/*nest/*engine/*spatial/*subset-sum"))
    fixture=json.loads((root/"🛢️cylinder-bounds.json").read_text())
    for case in fixture["cases"]:
        started=time.perf_counter(); result=bounds(case,256); ms=(time.perf_counter()-started)*1000
        lo,hi,n=result; assert lo <= case["reference"]+case["tolerance"] and hi >= case["reference"]-case["tolerance"]
        print(case["name"], result, "width", hi-lo, "python_ms", round(ms,3))
