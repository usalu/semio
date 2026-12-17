import json,copy
import sys
LISTED=len(sys.argv)>2
R=sys.argv[1] if len(sys.argv)>1 else "/home/deck/semio/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/🧪️tests/🔣️.json"
long="x"*5000
p1={"id":"p1","partKind":"a","2d":{"x":1,"y":2,"shape":"circle","radius":3,"text":"t","iconKind":"i","hidden":True,"locked":False},"3d":{"origin":[1,2,3],"meshUrl":"m","orientation":[0,0,0,1],"scale":2,"label":"l"}}
base={"domain":"puzzle","label":"L","meta":{"description":"d"},"parts":[p1,{"id":"p2"}],"targetVolumes":[{"id":"v1","origin":[1,2,3],"orientation":[0,0,0,1],"scale":[1,1,1],"hidden":False,"locked":False}],
"kindCompatibility":[{"source":"a","target":"b","bidirectional":False,"important":True,"specificity":"grip"}],
"fasteners":[{"id":"f1","source":"p1:g","target":"p2:g","fastenerKind":"k","gap":1,"shift":0,"rise":0,"rotation":0,"turn":0,"tilt":0,"x":0,"y":0}]}
G={"id":"g","gripKind":"gk","2d":{"angle":0.5,"gripKind":"k2","radius":1.5},"3d":{"position":[1,2,3],"label":"gl"}}
K={"id":"k"}
if LISTED:
    p1["grips"]=[G,K]
    base["fasteners"]+=[{"id":"fz1","source":"a:x","target":"b:y","gap":1},{"id":"f3","source":"p2:z","target":"p1:g","gap":2},{"id":"fz3","source":"a:x","target":"b:y","gap":3},{"id":"f5","source":"p1:k","target":"p2:z","gap":4}]
cases=[];unfunded=[]
def case(id,m,post,inv,verdict="admitted",messages=0):
    cases.append({"id":id,"mutation":m,"verdict":verdict,"messages":messages,"post":post,"inverse":inv})
def refused(id,m):case(id,m,{},[],"refused",1)
def noop(id,m,inv):case(id,m,{},[],"admitted",1)
def mut(name,**f):return {"mutation":name,**f}
# document
case("domain-changes",mut("changeDomain",newDomain="other"),{"doc":{"domain":"other"}},[mut("changeDomain",newDomain="puzzle")])
case("domain-long-text",mut("changeDomain",newDomain=long),{"doc":{"domain":long}},[mut("changeDomain",newDomain="puzzle")])
noop("domain-same",mut("changeDomain",newDomain="puzzle"),mut("changeDomain",newDomain="puzzle"))
case("description-changes",mut("changeDescription",newDescription="e"),{"doc":{"description":"e"}},[mut("changeDescription",newDescription="d")])
noop("description-same",mut("changeDescription",newDescription="d"),mut("changeDescription",newDescription="d"))
case("rename-changes",mut("renamePuzzle5d",newLabel="M"),{"doc":{"label":"M"}},[mut("renamePuzzle5d",newLabel="L")])
case("rename-clears",mut("renamePuzzle5d"),{"doc":{"label":None}},[mut("renamePuzzle5d",newLabel="L")])
noop("rename-same",mut("renamePuzzle5d",newLabel="L"),mut("renamePuzzle5d",newLabel="L"))
# flat rows
case("part-kind-changes",mut("changePartKind",id="p1",newPartKind="b"),{"parts":{"p1":{"partKind":"b"}}},[mut("changePartKind",id="p1",newPartKind="a")])
case("part-kind-clears",mut("changePartKind",id="p1"),{"parts":{"p1":{}}},[mut("changePartKind",id="p1",newPartKind="a")])
case("part-kind-long-text",mut("changePartKind",id="p2",newPartKind=long),{"parts":{"p2":{"partKind":long}}},[mut("changePartKind",id="p2")])
noop("part-kind-same",mut("changePartKind",id="p1",newPartKind="a"),mut("changePartKind",id="p1",newPartKind="a"))
refused("part-kind-missing-row",mut("changePartKind",id="nope",newPartKind="b"))
case("part-anchor-changes",mut("changePartAnchor",id="p1",newAnchor="derived"),{"parts":{"p1":{"anchor":"derived"}}},[mut("changePartAnchor",id="p1",newAnchor="fixed")])
noop("part-anchor-same",mut("changePartAnchor",id="p1",newAnchor="fixed"),mut("changePartAnchor",id="p1",newAnchor="fixed"))
case("volume-moves",mut("moveTargetVolume",id="v1",newOrigin=[4,5,6]),{"targetVolumes":{"v1":{"origin":[4,5,6]}}},[mut("moveTargetVolume",id="v1",newOrigin=[1,2,3])])
noop("volume-move-same",mut("moveTargetVolume",id="v1",newOrigin=[1,2,3]),mut("moveTargetVolume",id="v1",newOrigin=[1,2,3]))
refused("volume-missing-row",mut("moveTargetVolume",id="nope",newOrigin=[4,5,6]))
case("volume-rotates",mut("rotateTargetVolume",id="v1",newOrientation=[1,0,0,0]),{"targetVolumes":{"v1":{"orientation":[1,0,0,0]}}},[mut("rotateTargetVolume",id="v1",newOrientation=[0,0,0,1])])
case("volume-rotation-clears",mut("rotateTargetVolume",id="v1"),{"targetVolumes":{"v1":{}}},[mut("rotateTargetVolume",id="v1",newOrientation=[0,0,0,1])])
case("volume-scales",mut("scaleTargetVolume",id="v1",newScale=3),{"targetVolumes":{"v1":{"scale":3}}},[mut("scaleTargetVolume",id="v1",newScale=[1,1,1])])
case("volume-hides",mut("changeTargetVolumeHidden",id="v1",newHidden=True),{"targetVolumes":{"v1":{"hidden":True}}},[mut("changeTargetVolumeHidden",id="v1",newHidden=False)])
noop("volume-hidden-same",mut("changeTargetVolumeHidden",id="v1",newHidden=False),mut("changeTargetVolumeHidden",id="v1",newHidden=False))
case("volume-locks",mut("changeTargetVolumeLocked",id="v1",newLocked=True),{"targetVolumes":{"v1":{"locked":True}}},[mut("changeTargetVolumeLocked",id="v1",newLocked=False)])
case("fastener-kind-changes",mut("changeFastenerKind",id="f1",newFastenerKind="j"),{"fasteners":{"f1":{"fastenerKind":"j"}}},[mut("changeFastenerKind",id="f1",newFastenerKind="k")])
case("fastener-kind-clears",mut("changeFastenerKind",id="f1"),{"fasteners":{"f1":{}}},[mut("changeFastenerKind",id="f1",newFastenerKind="k")])
refused("fastener-missing-row",mut("changeFastenerKind",id="nope",newFastenerKind="j"))
g=dict(newGap=1,newShift=0,newRise=0,newRotation=0,newTurn=0,newTilt=0,newX=0,newY=0)
case("fastener-geometry-changes",mut("replaceFastenerGeometry",id="f1",**{**g,"newGap":2,"newY":7}),{"fasteners":{"f1":{"gap":2,"y":7}}},[mut("replaceFastenerGeometry",id="f1",**g)])
noop("fastener-geometry-same",mut("replaceFastenerGeometry",id="f1",**g),mut("replaceFastenerGeometry",id="f1",**g))
# nested part 2d
case("part2d-moves",mut("movePart2d",id="p1",newX=9,newY=2),{"parts":{"p1":{"2d":{"x":9,"y":2}}}},[mut("movePart2d",id="p1",newX=1,newY=2)])
noop("part2d-move-same",mut("movePart2d",id="p1",newX=1,newY=2),mut("movePart2d",id="p1",newX=1,newY=2))
refused("part2d-missing-row",mut("movePart2d",id="nope",newX=9,newY=2))
case("part2d-geometry-changes",mut("replacePart2dGeometry",id="p1",newShape="box",newRadius=4,newWidth=5,newHeight=6),{"parts":{"p1":{"2d":{"shape":"box","radius":4,"width":5,"height":6}}}},[mut("replacePart2dGeometry",id="p1",newShape="circle",newRadius=3)])
case("part2d-geometry-clears-shape",mut("replacePart2dGeometry",id="p1",newRadius=3),{"parts":{"p1":{"2d":{"radius":3}}}},[mut("replacePart2dGeometry",id="p1",newShape="circle",newRadius=3)])
case("part2d-text-changes",mut("editPart2dText",id="p1",newText="u"),{"parts":{"p1":{"2d":{"text":"u"}}}},[mut("editPart2dText",id="p1",newText="t")])
case("part2d-text-long",mut("editPart2dText",id="p2",newText=long),{"parts":{"p2":{"2d":{"text":long}}}},[mut("editPart2dText",id="p2")])
case("part2d-text-clears",mut("editPart2dText",id="p1"),{"parts":{"p1":{"2d":{}}}},[mut("editPart2dText",id="p1",newText="t")])
noop("part2d-text-same",mut("editPart2dText",id="p1",newText="t"),mut("editPart2dText",id="p1",newText="t"))
case("part2d-icon-changes",mut("changePart2dIcon",id="p1",newIconKind="j"),{"parts":{"p1":{"2d":{"iconKind":"j"}}}},[mut("changePart2dIcon",id="p1",newIconKind="i")])
case("part2d-hidden-changes",mut("changePart2dHidden",id="p1",newHidden=False),{"parts":{"p1":{"2d":{"hidden":False}}}},[mut("changePart2dHidden",id="p1",newHidden=True)])
case("part2d-hidden-clears",mut("changePart2dHidden",id="p1"),{"parts":{"p1":{}}},[mut("changePart2dHidden",id="p1",newHidden=True)])
case("part2d-locked-changes",mut("changePart2dLocked",id="p1",newLocked=True),{"parts":{"p1":{"2d":{"locked":True}}}},[mut("changePart2dLocked",id="p1",newLocked=False)])
# nested part 3d
case("part3d-moves",mut("movePart3d",id="p1",newOrigin=[7,8,9]),{"parts":{"p1":{"3d":{"origin":[7,8,9]}}}},[mut("movePart3d",id="p1",newOrigin=[1,2,3])])
noop("part3d-move-same",mut("movePart3d",id="p1",newOrigin=[1,2,3]),mut("movePart3d",id="p1",newOrigin=[1,2,3]))
case("part3d-rotates",mut("rotatePart3d",id="p1",newOrientation=[1,0,0,0]),{"parts":{"p1":{"3d":{"orientation":[1,0,0,0]}}}},[mut("rotatePart3d",id="p1",newOrientation=[0,0,0,1])])
case("part3d-scales",mut("scalePart3d",id="p1",newScale=[2,2,2]),{"parts":{"p1":{"3d":{"scale":[2,2,2]}}}},[mut("scalePart3d",id="p1",newScale=2)])
case("part3d-mesh-changes",mut("changePart3dMesh",id="p1",newMeshUrl="n"),{"parts":{"p1":{"3d":{"meshUrl":"n"}}}},[mut("changePart3dMesh",id="p1",newMeshUrl="m")])
case("part3d-mesh-clears",mut("changePart3dMesh",id="p1"),{"parts":{"p1":{"3d":{}}}},[mut("changePart3dMesh",id="p1",newMeshUrl="m")])
case("part3d-label-changes",mut("editPart3dLabel",id="p1",newLabel="k"),{"parts":{"p1":{"3d":{"label":"k"}}}},[mut("editPart3dLabel",id="p1",newLabel="l")])
noop("part3d-label-same",mut("editPart3dLabel",id="p1",newLabel="l"),mut("editPart3dLabel",id="p1",newLabel="l"))

# step 1: insertions
case("part-creates",mut("createPart",part={"id":"p3","partKind":"k"}),{"parts":{"p3":{"partKind":"k"}}},[mut("deletePart",id="p3")])
case("part-creates-at-index",mut("createPart",part={"id":"p4","2d":{"x":5}},index=0),{"parts":{"p4":{"2d":{"x":5}}}},[mut("deletePart",id="p4")])
case("part-creates-long-text",mut("createPart",part={"id":"p5","partKind":long}),{"parts":{"p5":{"partKind":long}}},[mut("deletePart",id="p5")])
refused("part-create-duplicate",mut("createPart",part={"id":"p1"}))
case("volume-creates",mut("createTargetVolume",targetVolume={"id":"v2","origin":[1,1,1]}),{"targetVolumes":{"v2":{"origin":[1,1,1]}}},[mut("deleteTargetVolume",id="v2")])
refused("volume-create-duplicate",mut("createTargetVolume",targetVolume={"id":"v1"}))
cg=dict(gap=0,shift=0,rise=0,rotation=0,turn=0,tilt=0,x=0,y=0)
case("grips-connect",mut("connectGrips",id="f2",source="p1:g",target="p2:h",fastenerKind="j",**cg),{"fasteners":{"f2":{"source":"p1:g","target":"p2:h","fastenerKind":"j"}}},[mut("disconnectGrips",id="f2")])
case("grips-connect-without-kind",mut("connectGrips",id="f9",source=long,target="p2:h",**cg),{"fasteners":{"f9":{"source":long}}},[mut("disconnectGrips",id="f9")])
noop("grips-connect-existing",mut("connectGrips",id="f1",source="p1:g",target="p2:g",**cg),mut("disconnectGrips",id="f1"))
case("compat-connect",mut("connectKindCompatibility",source="c",target="d",bidirectional=True,important=False,specificity="grip"),{"kindCompatibility":{"c|d":{"bidirectional":True}}},[mut("disconnectKindCompatibility",source="c",target="d")])
noop("compat-connect-existing",mut("connectKindCompatibility",source="a",target="b",bidirectional=True,important=False,specificity="grip"),mut("disconnectKindCompatibility",source="a",target="b"))
v1={"id":"v1","origin":[1,2,3],"orientation":[0,0,0,1],"scale":[1,1,1]}
case("volume-deletes",mut("deleteTargetVolume",id="v1"),{"targetVolumes":{"v1":None}},[mut("createTargetVolume",targetVolume=v1,index=0)])
refused("volume-delete-missing",mut("deleteTargetVolume",id="nope"))
f1={"id":"f1","source":"p1:g","target":"p2:g","fastenerKind":"k","gap":1,"shift":0,"rise":0,"rotation":0,"turn":0,"tilt":0,"x":0,"y":0}
case("grips-disconnect",mut("disconnectGrips",id="f1"),{"fasteners":{"f1":None}},[mut("connectGrips",index=0,**{k:v for k,v in f1.items()})])
refused("grips-disconnect-missing",mut("disconnectGrips",id="nope"))
case("compat-disconnect",mut("disconnectKindCompatibility",source="a",target="b"),{"kindCompatibility":{"a|b":None}},[mut("connectKindCompatibility",source="a",target="b",bidirectional=False,important=True,specificity="grip",index=0)])
refused("compat-disconnect-missing",mut("disconnectKindCompatibility",source="x",target="y"))
sel=["p1"]
for n,m in [("deletePart",mut("deletePart",id="p1")),
 ("addPartGrip",mut("addPartGrip",partId="p1",grip={"id":"g"})),("removePartGrip",mut("removePartGrip",partId="p1",gripId="g")),("replacePartGrip",mut("replacePartGrip",partId="p1",gripId="g",newGrip={"id":"g"})),
 ("replaceKindCatalogs",mut("replaceKindCatalogs")),("spliceSceneRows",mut("spliceSceneRows",table="parts",start=0,deleteCount=0)),("spliceSceneRowBatch",mut("spliceSceneRowBatch",edits=[])),
 ("dragSelection2d",mut("dragSelection2d",targets=sel,dx=1,dy=1)),("dragSelection3d",mut("dragSelection3d",targets=sel,offset=[1,1,1])),("rotateSelection3d",mut("rotateSelection3d",targets=sel,axis=[0,0,1],angle=1)),("scaleSelection3d",mut("scaleSelection3d",targets=sel,factors=[2,2,2]))]:
    unfunded.append({"id":n,"mutation":m})
if LISTED:
    exact=lambda c:c.update(exactMessages=True)
    H={"id":"h","gripKind":"x"}
    N={"id":"g","gripKind":"gk2","2d":{"angle":0.75,"gripKind":"k3","radius":2.5},"3d":{"position":[4,5,6],"label":"gl2"}}
    N1=dict(G,gripKind="gk3")
    N0={"id":"g","2d":G["2d"],"3d":G["3d"]}
    NL=dict(G,gripKind=long)
    def ex(id,m,post,inv,verdict="admitted",messages=0):
        case(id,m,post,inv,verdict,messages);exact(cases[-1])
    ex("grip-adds",mut("addPartGrip",partId="p1",grip=H),{"parts":{"p1":{"grips":[G,K,H]}}},[mut("removePartGrip",partId="p1",gripId="h")])
    ex("grip-adds-at-index",mut("addPartGrip",partId="p1",grip=H,index=0),{"parts":{"p1":{"grips":[H,G,K]}}},[mut("removePartGrip",partId="p1",gripId="h")])
    ex("grip-adds-long-text",mut("addPartGrip",partId="p1",grip=dict(H,gripKind=long)),{"parts":{"p1":{"grips":[G,K,dict(H,gripKind=long)]}}},[mut("removePartGrip",partId="p1",gripId="h")])
    ex("grip-add-exists",mut("addPartGrip",partId="p1",grip=G),{},[],"admitted",1)
    ex("grip-add-missing-part",mut("addPartGrip",partId="nope",grip=H),{},[],"refused",1)
    ex("grip-replaces",mut("replacePartGrip",partId="p1",gripId="g",newGrip=N),{"parts":{"p1":{"grips":[N,K]}}},[mut("replacePartGrip",partId="p1",gripId="g",newGrip=G)])
    ex("grip-replace-kind-only",mut("replacePartGrip",partId="p1",gripId="g",newGrip=N1),{"parts":{"p1":{"grips":[N1,K]}}},[mut("replacePartGrip",partId="p1",gripId="g",newGrip=G)])
    ex("grip-replace-clears-kind",mut("replacePartGrip",partId="p1",gripId="g",newGrip=N0),{"parts":{"p1":{"grips":[N0,K]}}},[mut("replacePartGrip",partId="p1",gripId="g",newGrip=G)])
    ex("grip-replace-long-text",mut("replacePartGrip",partId="p1",gripId="g",newGrip=NL),{"parts":{"p1":{"grips":[NL,K]}}},[mut("replacePartGrip",partId="p1",gripId="g",newGrip=G)])
    ex("grip-replace-same",mut("replacePartGrip",partId="p1",gripId="g",newGrip=G),{},[],"admitted",1)
    ex("grip-replace-id-mismatch",mut("replacePartGrip",partId="p1",gripId="g",newGrip=dict(G,id="z")),{},[],"refused",1)
    ex("grip-replace-missing-grip",mut("replacePartGrip",partId="p1",gripId="nope",newGrip=dict(G,id="nope")),{},[],"refused",1)
    ex("grip-replace-missing-part",mut("replacePartGrip",partId="nope",gripId="g",newGrip=G),{},[],"refused",1)
    FZ={x["id"]:x for x in base["fasteners"]}
    CGD=dict(gap=0,shift=0,rise=0,rotation=0,turn=0,tilt=0,x=0,y=0)
    def cg(i,at):return mut("connectGrips",index=at,**dict(CGD,**FZ[i]))
    ex("grip-removes-and-severs",mut("removePartGrip",partId="p1",gripId="g"),{"parts":{"p1":{"grips":[K]}},"fasteners":{"f1":None,"f3":None,"fz1":{},"fz3":{},"f5":{}}},[cg("f3",2),cg("f1",0),mut("addPartGrip",partId="p1",grip=G,index=0)])
    ex("grip-removes-and-severs-last",mut("removePartGrip",partId="p1",gripId="k"),{"parts":{"p1":{"grips":[G]}},"fasteners":{"f5":None,"f1":{},"f3":{}}},[cg("f5",4),mut("addPartGrip",partId="p1",grip=K,index=1)])
    ex("grip-remove-missing-grip",mut("removePartGrip",partId="p1",gripId="nope"),{},[],"refused",1)
    ex("grip-remove-missing-part",mut("removePartGrip",partId="nope",gripId="g"),{},[],"refused",1)
    ex("part-deletes-and-severs",mut("deletePart",id="p1"),{"parts":{"p1":None},"fasteners":{"f1":None,"f3":None,"f5":None,"fz1":{},"fz3":{}}},[cg("f5",4),cg("f3",2),cg("f1",0),mut("createPart",part=p1,index=0)])
    ex("part-deletes-without-fastener",mut("deletePart",id="p2"),{"parts":{"p2":None}},[mut("createPart",part={"id":"p2"},index=1)])
    ex("part-delete-missing",mut("deletePart",id="nope"),{},[],"refused",1)
    ex("catalogs-unchanged",mut("replaceKindCatalogs"),{},[],"admitted",1)
    def sp(table,start,delete,**rows):return {"table":table,"start":start,"deleteCount":delete,**rows}
    def S(table,start,delete,**rows):return mut("spliceSceneRows",**sp(table,start,delete,**rows))
    def B(*edits):return mut("spliceSceneRowBatch",edits=list(edits))
    def doc(c):c["docOnly"]=True
    P2={"id":"p2"}
    CAB=base["kindCompatibility"][0]
    ex("splice-inserts-part",S("parts",1,0,parts=[{"id":"p3"}]),{"parts":{"p3":{}}},[S("parts",1,1)])
    ex("splice-inserts-part-long",S("parts",2,0,parts=[{"id":"p3","partKind":long}]),{"parts":{"p3":{"partKind":long}}},[S("parts",2,1)])
    ex("splice-replaces-part",S("parts",1,1,parts=[{"id":"p4","partKind":"k"}]),{"parts":{"p2":None,"p4":{"partKind":"k"}}},[S("parts",1,1,parts=[P2])])
    ex("splice-replaces-part-keeping-grips",S("parts",0,1,parts=[dict(p1,partKind="b")]),{"parts":{"p1":{"partKind":"b"}}},[S("parts",0,1,parts=[p1])])
    ex("splice-removes-part-without-grips",S("parts",1,1),{"parts":{"p2":None}},[S("parts",1,0,parts=[P2])])
    ex("splice-removes-part-with-grips-refused",S("parts",0,1),{},[],"refused",1)
    ex("splice-empty",S("parts",1,0),{},[],"admitted",0)
    ex("splice-replaces-fasteners",S("fasteners",1,2,fasteners=[{"id":"fn1","source":"a:x","target":"b:y"}]),{"fasteners":{"fz1":None,"f3":None,"fn1":{}}},[S("fasteners",1,1,fasteners=[FZ["fz1"],FZ["f3"]])])
    ex("splice-replaces-compat",S("kindCompatibility",0,1,kindCompatibility=[{"source":"c","target":"d"}]),{"kindCompatibility":{"a|b":None,"c|d":{}}},[S("kindCompatibility",0,1,kindCompatibility=[CAB])])
    ex("splice-payload-mismatch",S("parts",0,0,fasteners=[{"id":"fx","source":"a:x","target":"b:y"}]),{},[],"refused",1)
    ex("splice-unknown-table",S("grips",0,0),{},[],"refused",1)
    ex("splice-extent",S("parts",0,65),{},[],"refused",1)
    ex("splice-overflow",S("parts",18446744073709551615,1),{},[],"refused",1)
    ex("splice-outside",S("parts",3,0),{},[],"refused",1)
    ex("splice-duplicate-key",S("parts",0,0,parts=[P2]),{},[],"refused",1)
    ex("splice-duplicate-inserted",S("parts",2,0,parts=[{"id":"p3"},{"id":"p3"}]),{},[],"refused",1)
    ex("splice-duplicate-compat",S("kindCompatibility",1,0,kindCompatibility=[CAB]),{},[],"refused",1)
    ex("batch-two-inserts",B(sp("parts",2,0,parts=[{"id":"p3"}]),sp("parts",3,0,parts=[{"id":"p4"}])),{"parts":{"p3":{},"p4":{}}},[B(sp("parts",3,1),sp("parts",2,1))]);doc(cases[-1])
    ex("batch-insert-then-remove",B(sp("parts",2,0,parts=[{"id":"p3","partKind":"z"}]),sp("parts",2,1)),{"parts":{"p3":None}},[B(sp("parts",2,0,parts=[{"id":"p3","partKind":"z"}]),sp("parts",2,1))]);doc(cases[-1])
    ex("batch-overlapping-replace",B(sp("parts",1,1,parts=[{"id":"x1"},{"id":"x2"},{"id":"x3"}]),sp("parts",2,1,parts=[{"id":"y"}])),{"parts":{"p2":None,"x1":{},"x2":None,"x3":{},"y":{}}},[B(sp("parts",2,1,parts=[{"id":"x2"}]),sp("parts",1,3,parts=[P2]))]);doc(cases[-1])
    ex("batch-across-tables",B(sp("parts",1,1,parts=[{"id":"p5"}]),sp("fasteners",4,1),sp("kindCompatibility",1,0,kindCompatibility=[{"source":"c","target":"d"}])),{"parts":{"p2":None,"p5":{}},"fasteners":{"f5":None},"kindCompatibility":{"c|d":{}}},[B(sp("kindCompatibility",1,1),sp("fasteners",4,0,fasteners=[FZ["f5"]]),sp("parts",1,1,parts=[P2]))]);doc(cases[-1])
    ex("batch-disconnect-then-remove",B(sp("fasteners",0,5),sp("parts",0,1)),{"parts":{"p1":None},"fasteners":{"f1":None,"f3":None,"f5":None,"fz1":None,"fz3":None}},[B(sp("parts",0,0,parts=[p1]),sp("fasteners",0,0,fasteners=[FZ[i] for i in ("f1","fz1","f3","fz3","f5")]))]);doc(cases[-1])
    ex("batch-no-change",B(sp("parts",1,0)),{},[B(sp("parts",1,0))]);doc(cases[-1])
    ex("batch-32-inserts",B(*[sp("parts",2+i,0,parts=[{"id":"n%d"%i}]) for i in range(32)]),{"parts":{"n0":{},"n31":{}}},[B(*[sp("parts",2+i,1) for i in reversed(range(32))])]);doc(cases[-1])
    ex("batch-33-edits",B(*[sp("parts",2+i,0,parts=[{"id":"n%d"%i}]) for i in range(33)]),{},[],"refused",1)
    ex("batch-empty",B(),{},[],"refused",1)
    ex("batch-duplicate-across-edits",B(sp("parts",2,0,parts=[{"id":"p3"}]),sp("parts",3,0,parts=[{"id":"p3"}])),{},[],"refused",1)
    ex("batch-disconnect-refused",B(sp("parts",0,1)),{},[],"refused",1)
    ex("batch-outside-after-first",B(sp("parts",2,0,parts=[{"id":"p3"}]),sp("parts",4,0)),{},[],"refused",1)
    ex("batch-extent",B(sp("parts",0,65)),{},[],"refused",1)
    unfunded[:]=[u for u in unfunded if u["id"] not in ("deletePart","addPartGrip","removePartGrip","replacePartGrip","replaceKindCatalogs","spliceSceneRows","spliceSceneRowBatch")]
json.dump({"base":base,"cases":cases,"catalogue":unfunded},open(R,"w",encoding="utf-8"),ensure_ascii=False,indent=1)
print(len(cases),len(unfunded))
