"""🚗 Cut front and rear wheel openings in the City Car's tapered bodyshell."""
import bisect
import json
import math
from retro_c_kit import CATALOG,dump

def cut_body(stations,segments,well):
    cuts=set(x for x,_,_,_ in stations)
    for axle in [-1.30,1.15]:
        cuts.update(axle+.37*math.cos(math.pi*i/segments) for i in range(segments+1))
        cuts.update([axle-.375,axle+.375])
    def section(x):
        xs=[v[0] for v in stations]
        j=max(0,min(len(xs)-2,bisect.bisect_right(xs,x)-1));t=(x-xs[j])/(xs[j+1]-xs[j])
        low,top,w=[a*(1-t)+b*t for a,b in zip(stations[j][1:],stations[j+1][1:])]
        floor=low+.012
        for axle in [-1.30,1.15]:
            dx=abs(x-axle)
            if dx<.370001:floor=max(floor,.30+math.sqrt(max(0,.37**2-dx**2)))
        inner=min(w*.64,well);h=top-floor
        yz=[(low,-inner),(low,inner),(floor,inner),(floor,.88*w),(floor+.14*h,.98*w),(floor+.42*h,w),(floor+.77*h,.975*w),(floor+.93*h,.88*w),(top,.65*w),(top,-.65*w),(floor+.93*h,-.88*w),(floor+.77*h,-.975*w),(floor+.42*h,-w),(floor+.14*h,-.98*w),(floor,-.88*w),(floor,-inner)]
        return [[round(x,6),round(y,6),round(z,6)] for y,z in yz]
    rings=[section(x) for x in sorted(cuts)];n=len(rings[0]);vertices=[v for r in rings for v in r];triangles=[]
    for j in range(len(rings)-1):
        for i in range(n):
            a=j*n+i;b=j*n+(i+1)%n;c=b+n;d=a+n;triangles.extend([[a,c,b],[a,d,c]])
    for offset,reverse in [(0,False),((len(rings)-1)*n,True)]:
        cap=len(vertices);vertices.append([vertices[offset][0],round((vertices[offset][1]+vertices[offset+8][1])*.5,6),0])
        for i in range(n):
            edge=[offset+i,offset+(i+1)%n];triangles.append([cap,*(reversed(edge) if reverse else edge)])
    return {"id":"hull","kind":"polyhedron","bone":"chassis","material":"paint","role":"body","tone":.5,"swatch":"burnt-orange","vertices":vertices,"triangles":triangles}

def write():
    file=CATALOG/"🚜️vehicles/city-car/🎭️styles/retro/🔣️.json";document=json.loads(file.read_text())
    designs={
        "50":([(-1.955,.40,.72,.62),(-1.93,.34,.80,.84),(-1.84,.25,.895,.90),(-1.6,.19,.90,.93),(-.4,.19,.925,.95),(.90,.19,.955,.93),(1.40,.19,.90,.885),(1.62,.21,.855,.84),(1.8,.24,.8,.72),(1.90,.30,.72,.56),(1.955,.38,.64,.34),(1.965,.44,.58,.15)],16,.64),
        "100":([(-1.95,.36,.78,.70),(-1.84,.25,.895,.90),(-1.60,.19,.90,.93),(-.4,.19,.925,.95),(.90,.19,.955,.93),(1.4,.19,.90,.885),(1.80,.24,.80,.72),(1.93,.36,.68,.43),(1.96,.44,.58,.18)],12,.63),
        "200":([(-1.95,.36,.78,.70),(-1.84,.25,.895,.90),(-1.60,.19,.90,.93),(-.4,.19,.925,.95),(.90,.19,.955,.93),(1.8,.24,.80,.72),(1.96,.42,.61,.27)],8,.62)}
    for scale,design in designs.items():
        v=document["rendition"]["volumes"][scale];body=v["body"];idx=next(i for i,s in enumerate(body) if s["id"]=="hull");body[idx]=cut_body(*design)
        for part in body:
            if part["id"] in ["wheel-well-f","wheel-well-r"]:part.update({"from":-.696,"to":.696})
        v["decisions"]["simplified"]={"en":"Curved openings are cut into the outer bodyshell at both axles. Dark wheel-well liners sit inboard of the tyres.","de":"An beiden Achsen sind runde Öffnungen in die Außenhaut ausgeschnitten. Dunkle Radhausschalen liegen hinter den Reifen."}
    file.write_text(dump(document)+"\n")
if __name__=="__main__":write()
