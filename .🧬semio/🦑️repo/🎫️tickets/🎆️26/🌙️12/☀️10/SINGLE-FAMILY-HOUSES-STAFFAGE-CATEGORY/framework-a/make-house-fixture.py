import json,sys
S="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage"
T=lambda en,de:{"en":en,"de":de}
rect=lambda i:{"kind":"rect","id":i,"bone":"pelvis","role":"body","z":0,"filled":True,"tone":0.5,"x":0,"y":0,"w":1,"h":1}
def drawing(i,kind,vp,facing,title,section=None,storey=None):
    d={"id":i,"kind":kind,"title":title,"viewpoint":vp,"facing":facing,"geometry":[rect(i+"-wall")]}
    if section: d["section"]=section
    if storey: d["storey"]=storey
    return d
def sec(plane,label): return {"plane":plane,"label":T(label,label)}
def full(): 
    return [
      drawing("ground-floor-plan","floor-plan","plan","forward",T("Ground floor plan","Grundriss Erdgeschoss"),sec(1.1,"Ground floor"),"ground-floor"),
      drawing("upper-floor-plan","floor-plan","plan","forward",T("Upper floor plan","Grundriss Obergeschoss"),sec(1.65,"Upper floor"),"upper-floor"),
      drawing("roof-plan","roof-plan","plan","forward",T("Roof plan","Dachaufsicht")),
      drawing("section-aa","section","elevation","forward",T("Longitudinal section","Längsschnitt"),sec(0.0,"A-A")),
      drawing("section-bb","section","front","forward",T("Cross section","Querschnitt"),sec(0.0,"B-B")),
      drawing("elevation-forward","elevation","elevation","forward",T("Side elevation right","Ansicht rechts")),
      drawing("elevation-reverse","elevation","elevation","reverse",T("Side elevation left","Ansicht links")),
      drawing("front-forward","elevation","front","forward",T("Front elevation","Vorderansicht")),
      drawing("front-reverse","elevation","front","reverse",T("Rear elevation","Rückansicht")),
    ]
def site():
    return [drawing("site-plan","site-plan","plan","forward",T("Site plan","Lageplan")),
      drawing("elevation-forward","elevation","elevation","forward",T("Side elevation right","Ansicht rechts")),
      drawing("elevation-reverse","elevation","elevation","reverse",T("Side elevation left","Ansicht links")),
      drawing("front-forward","elevation","front","forward",T("Front elevation","Vorderansicht")),
      drawing("front-reverse","elevation","front","reverse",T("Rear elevation","Rückansicht"))]
building={"site":{"terrain":"slope","access":"street","slopePercent":8,"terrainSolids":["terrain-slab"]},
 "storeys":[{"id":"ground-floor","title":T("Ground floor","Erdgeschoss"),"floorLevelM":0.1,"heightM":0.5,"belowGrade":False},{"id":"upper-floor","title":T("Upper floor","Obergeschoss"),"floorLevelM":0.65,"heightM":0.5,"belowGrade":False}],
 "cantilevers":[{"id":"east-cantilever","storey":"upper-floor","spanM":8.5,"structure":"bridge-wall","roof":"plain"}],
 "pipes":[{"id":"red-pipe","role":"column-and-railing","colour":T("signal red","Signalrot"),"ral":"RAL 3020","outerDiameterM":0.168}],
 "features":["pool"],"grossFloorAreaM2":210}
ground=lambda:{"id":"terrain-slab","kind":"box","bone":"pelvis","material":"skin","role":"ground","tone":0.5,"size":[4,0.2,4]}
roof=lambda:{"id":"roof-slab","kind":"box","bone":"pelvis","material":"skin","role":"body","tone":0.5,"size":[3,0.3,3]}
template=[{"op":"replace","path":"/category","value":"houses"},{"op":"add","path":"/tags/-","value":{"id":"house","title":T("house","Haus")}},{"op":"add","path":"/building","value":building}]
for s in ("50","100","200","500"):
    template+= [{"op":"add","path":f"/volumes/{s}/body/-","value":ground()},{"op":"add","path":f"/volumes/{s}/body/-","value":roof()},{"op":"add","path":f"/representations/{s}/drawings","value":site() if s=="500" else full()}]
def V(name,patch,codes,schema=True): return {"name":name,"patch":patch,"schemaValid":schema,"expectCodes":codes}
R=lambda p,v:{"op":"replace","path":p,"value":v}
vectors=[
 V("a complete house is valid",[],[]),
 V("four storeys above grade",[{"op":"add","path":"/building/storeys/-","value":{"id":"third-floor","title":T("Third floor","Drittes Obergeschoss"),"floorLevelM":1.2,"heightM":0.5,"belowGrade":False}},{"op":"add","path":"/building/storeys/-","value":{"id":"fourth-floor","title":T("Fourth floor","Viertes Obergeschoss"),"floorLevelM":1.8,"heightM":0.5,"belowGrade":False}}],["house-storeys","house-drawings"]),
 V("two cellars",[{"op":"add","path":"/building/storeys/0","value":{"id":"cellar-2","title":T("Cellar 2","Keller 2"),"floorLevelM":-5.6,"heightM":2.6,"belowGrade":True}},{"op":"add","path":"/building/storeys/1","value":{"id":"cellar","title":T("Cellar","Keller"),"floorLevelM":-2.8,"heightM":2.6,"belowGrade":True}}],["house-storeys","house-drawings"]),
 V("storeys overlap",[R("/building/storeys/id=ground-floor/heightM",0.9)],["house-storeys"]),
 V("storeys out of order",[R("/building/storeys/id=upper-floor/floorLevelM",-0.2)],["house-storeys"]),
 V("cantilever span beyond ten metres",[R("/building/cantilevers/0/spanM",10.5)],["house-cantilever-span"]),
 V("cantilever span zero",[R("/building/cantilevers/0/spanM",0)],["house-cantilever-span"]),
 V("cantilever on an unknown storey",[R("/building/cantilevers/0/storey","attic")],["house-storey-unknown"]),
 V("the span of ten metres is allowed",[R("/building/cantilevers/0/spanM",10)],[]),
 V("a pitched roof extrude",[{"op":"replace","path":"/volumes/100/body/id=roof-slab","value":{"id":"roof-slab","kind":"extrude","bone":"pelvis","material":"skin","role":"body","tone":0.5,"profile":[[0,0],[4,0],[4,0.5],[0,1.2]],"plane":"xy","from":-2,"to":2}}],["house-roof-flat"]),
 V("a flat roof extrude with a parapet",[{"op":"replace","path":"/volumes/100/body/id=roof-slab","value":{"id":"roof-slab","kind":"extrude","bone":"pelvis","material":"skin","role":"body","tone":0.5,"profile":[[0,0],[4,0],[4,0.4],[3.8,0.4],[3.8,0.3],[0.2,0.3],[0.2,0.4],[0,0.4]],"plane":"xy","from":-2,"to":2}}],[]),
 V("a tilted roof box",[{"op":"add","path":"/volumes/50/body/id=roof-slab/transform","value":{"rotation":[0.0872,0,0,0.9962]}}],["house-roof-flat"]),
 V("a roof within two percent",[{"op":"add","path":"/volumes/50/body/id=roof-slab/transform","value":{"rotation":[0.0087,0,0,0.99996]}}],[]),
 V("a domed roof",[{"op":"replace","path":"/volumes/200/body/id=roof-slab","value":{"id":"roof-slab","kind":"ellipsoid","bone":"pelvis","material":"skin","role":"body","tone":0.5,"radii":[2,0.5,2]}}],["house-roof-flat"]),
 V("a court without the feature",[{"op":"add","path":"/building/court","value":{"sport":"basketball","lengthM":15,"widthM":8,"fenceHeightM":4}}],["house-court"]),
 V("the feature without a court",[R("/building/features",["pool","rooftop-court"])],["house-court"]),
 V("a court with fence pipe",[R("/building/features",["pool","rooftop-court"]),{"op":"add","path":"/building/court","value":{"sport":"padel","lengthM":20,"widthM":10,"fenceHeightM":4}},{"op":"add","path":"/building/pipes/-","value":{"id":"yellow-fence","role":"court-fence","colour":T("sulphur yellow","Schwefelgelb"),"outerDiameterM":0.06}}],[]),
 V("a court without a fence pipe",[R("/building/features",["pool","rooftop-court"]),{"op":"add","path":"/building/court","value":{"sport":"padel","lengthM":20,"widthM":10,"fenceHeightM":4}}],["house-court"]),
 V("an unknown feature",[R("/building/features",["pool","sauna"])],["house-feature-unknown"],False),
 V("an unknown sport",[R("/building/features",["pool","rooftop-court"]),{"op":"add","path":"/building/court","value":{"sport":"curling","lengthM":20,"widthM":10,"fenceHeightM":4}},{"op":"add","path":"/building/pipes/-","value":{"id":"yellow-fence","role":"court-fence","colour":T("sulphur yellow","Schwefelgelb"),"outerDiameterM":0.06}}],[],False),
 V("an unknown terrain solid",[R("/building/site/terrainSolids",["terrain-slab","lawn-nowhere"])],["house-terrain-solid-unknown"]),
 V("the building is missing",[{"op":"remove","path":"/building"}],["house-building-required"]),
 V("the tag house is missing",[{"op":"remove","path":"/tags/id=house"}],["house-tag-missing"]),
 V("a building outside the houses",[R("/category","components")],["building-forbidden"]),
 V("no floor plan of the upper floor at 1:100",[{"op":"remove","path":"/representations/100/drawings/id=upper-floor-plan"}],["house-drawings"]),
 V("no site plan at 1:500",[{"op":"remove","path":"/representations/500/drawings/id=site-plan"}],["house-drawings"]),
 V("no cross section at 1:50",[{"op":"remove","path":"/representations/50/drawings/id=section-bb"}],["house-drawings"]),
 V("no reverse front elevation at 1:200",[{"op":"remove","path":"/representations/200/drawings/id=front-reverse"}],["house-drawings"]),
 V("no drawings at all",[{"op":"remove","path":"/representations/50/drawings"}],["house-drawings"]),
 V("a section plane outside the body",[R("/representations/50/drawings/id=section-aa/section/plane",5)],["drawing-section-plane-outside"]),
 V("a floor plan cut above the body",[R("/representations/50/drawings/id=ground-floor-plan/section/plane",9)],["drawing-section-plane-outside"]),
 V("a drawing of an unknown storey",[R("/representations/100/drawings/id=ground-floor-plan/storey","cellar")],["drawing-storey-unknown","house-drawings"]),
 V("a reverse plan",[R("/representations/100/drawings/id=roof-plan/facing","reverse")],["drawing-facing-invalid"]),
 V("an unknown drawing kind",[R("/representations/100/drawings/id=roof-plan/kind","detail")],["house-drawings"],False),
 V("a cut shape",[{"op":"add","path":"/representations/50/drawings/id=section-aa/geometry/0/cut","value":True}],[]),
]
doc={"description":"Vectors of the house building block and the architectural drawing set. `base` is the sample figure, `template` turns it into a complete house (category, tag, building, a ground and a roof solid per scale, the drawing set per scale), each vector patches the result; `expectCodes` are the house codes of the owned validator, `schemaValid` the verdict of ajv and python-jsonschema.","base":"../👤️sample-figure/🔣️.json","template":template,"vectors":vectors}
import os
os.makedirs(S+"/🧫️fixtures/🏠️house-building",exist_ok=True)
json.dump(doc,open(S+"/🧫️fixtures/🏠️house-building/🔣️.json","w"),indent=1,ensure_ascii=False)
