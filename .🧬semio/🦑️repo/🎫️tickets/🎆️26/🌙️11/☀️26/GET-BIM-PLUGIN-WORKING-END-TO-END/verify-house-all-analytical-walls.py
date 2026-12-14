import json, math
from pathlib import Path
import ifcopenshell
root=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
model=json.loads((root/"🖼️assets/🏡️house/📸️snapshot.json").read_text())
ifc=ifcopenshell.open(str(root/"🧪️tests/🧫️fixtures/🏢️ifc4/🏡️example-house/🏡️example-house.ifc"))
products={x.Name:x for x in ifc.by_type("IfcStructuralSurfaceMember")}
counts={"line":0,"arc":0,"roof":0}
for key,wall in model["walls"].items():
    if wall.get("base_slab"): raise AssertionError(key)
    axis=wall["axis"];kind=next(iter(axis));a,b=axis[kind]["start"],axis[kind]["end"]
    storey=model["storeys"][wall["storey"]];building=model["buildings"][storey["building"]];site=model["sites"][building["site"]]
    peers=[s for s in model["storeys"].values() if s["building"]==storey["building"]];level=storey["level"]
    elevation=sum(s["height"] for s in peers if 0<=s["level"]<level) if level>=0 else -sum(s["height"] for s in peers if level<=s["level"]<0)
    base=elevation+wall["base_offset"]
    if "StoreyTop" in wall["top"]:
        top=elevation+storey["height"]+wall["top"]["StoreyTop"]["offset"]
    else:
        assert "Roof" in wall["top"] and kind=="Line"
        roof=model["roofs"][wall["top"]["Roof"]["roof"]]; gable=roof["shape"]["Gable"];assert gable["ridge_direction"]==0
        ys=[v["point"]["y"] for v in roof["footprint"]];ridge=(max(ys)+min(ys))/2
        low,high=sorted((a["y"],b["y"]));distance=0 if low<=ridge<=high else min(abs(low-ridge),abs(high-ridge))
        rise=((max(ys)-min(ys))/2+roof["overhang"]-distance)*math.tan(gable["pitch"])
        top=elevation+storey["height"]+roof["base_offset"]+rise+wall["top"]["Roof"]["offset"]
        counts["roof"]+=1
    layers=model["wall_types"][wall["wall_type"]]["layers"]; thickness=sum(l["thickness"] for l in layers);assert wall["location"]=="Center"
    offset=thickness/2;dx,dy=b["x"]-a["x"],b["y"]-a["y"];chord=math.hypot(dx,dy);nx,ny=-dy/chord,dx/chord
    if kind=="Line":
        path=[(a["x"]+nx*offset,a["y"]+ny*offset),(b["x"]+nx*offset,b["y"]+ny*offset)];counts["line"]+=1
    else:
        bulge=axis[kind]["bulge"];sweep=4*math.atan(bulge);center_distance=chord*(1-bulge*bulge)/(4*bulge)
        center=((a["x"]+b["x"])/2+nx*center_distance,(a["y"]+b["y"])/2+ny*center_distance)
        radius=math.hypot(a["x"]-center[0],a["y"]-center[1])-math.copysign(offset,bulge)
        angle=math.atan2(a["y"]-center[1],a["x"]-center[0]);path=[(center[0]+radius*math.cos(angle+sweep*i/64),center[1]+radius*math.sin(angle+sweep*i/64)) for i in range(65)];counts["arc"]+=1
    rotation=building["rotation"];sin,cos=math.sin(rotation),math.cos(rotation);datum=site["elevation"]+building["elevation"]
    def world(p,z):return (building["origin"]["x"]+cos*p[0]-sin*p[1],building["origin"]["y"]+sin*p[0]+cos*p[1],z+datum)
    points=[world(p,base) for p in path]+[world(p,top) for p in reversed(path)]
    product=products[key];shape=product.Representation.Representations[0];actual=shape.Items[0].Points
    assert product.ObjectType=="wall" and product.PredefinedType=="SHELL" and len(actual)==len(points),key
    for p,q in zip(actual,points):
        assert all(math.isclose(x,y,abs_tol=1e-8) for x,y in zip(p.Coordinates,q)),(key,p.Coordinates,q)
print("IfcOpenShell verified analytical walls:",counts)
