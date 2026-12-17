#!/usr/bin/env python3
"""Writes the 5D original-emission fixture: one admitted case per edit type of the retained corpus, seeded by a shared setup of real edits. Usage: a5d14-emission-fixture.py <corpus json> <out json>"""
import json,sys
c=json.load(open(sys.argv[1])); base=c["base"]
ex={}
for x in c["cases"]+c["catalogue"]:
    t=x["mutation"]["mutation"]
    if t not in ex or (x.get("verdict")=="admitted" and ex[t].get("verdict")!="admitted"): ex[t]=x
assert len(ex)==41
tools={"createPart":"addNode","deletePart":"deleteSelection","changePart2dHidden":"setSelectionHidden","changePart2dLocked":"setSelectionLocked","changeTargetVolumeHidden":"setTargetVolumeHidden","changeTargetVolumeLocked":"setTargetVolumeLocked","changePartKind":"patchPart","changePartAnchor":"patchPart","changePart2dIcon":"patchPart","changePart3dMesh":"patchPart","editPart2dText":"patchPart","editPart3dLabel":"patchPart","replacePart2dGeometry":"patchPart","addPartGrip":"patchGrip","replacePartGrip":"patchGrip","removePartGrip":"patchGrip","movePart2d":"worldRelocate","movePart3d":"worldRelocate","moveTargetVolume":"relocateTargetVolume","rotatePart3d":"rotateSelection","rotateTargetVolume":"rotateSelection","scalePart3d":"scaleSelection","scaleTargetVolume":"scaleSelection","dragSelection2d":"translateSelection","dragSelection3d":"translateSelection","rotateSelection3d":"rotateSelection","scaleSelection3d":"scaleSelection","connectGrips":"createFastener","disconnectGrips":"deleteFastener","changeFastenerKind":"patchFastener","replaceFastenerGeometry":"editFastener","createTargetVolume":"addTargetVolume","deleteTargetVolume":"deleteTargetVolume","changeDomain":"importSnapshot","renamePuzzle5d":"importSnapshot","changeDescription":"importSnapshot","replaceKindCatalogs":"importSnapshot","connectKindCompatibility":"importSnapshot","disconnectKindCompatibility":"importSnapshot","spliceSceneRows":"applyBoardEvents","spliceSceneRowBatch":"applyBoardEvents"}
assert set(tools)==set(ex),set(ex)^set(tools)
part1=base["parts"][0]; vol=base["targetVolumes"][0]; compat=base["kindCompatibility"][0]; f1=base["fasteners"][0]
setup=[{"mutation":"createPart","part":part1},{"mutation":"createPart","part":{"id":"p2"}},{"mutation":"createTargetVolume","targetVolume":vol},
 dict(compat,mutation="connectKindCompatibility"),
 {"mutation":"connectGrips","id":f1["id"],"source":f1["source"],"target":f1["target"],"fastenerKind":f1["fastenerKind"],"gap":f1["gap"],"shift":0,"rise":0,"rotation":0,"turn":0,"tilt":0,"x":0,"y":0}]
cases=[{"id":t,"outcome":"admitted","mutation":ex[t]["mutation"]} for t in sorted(ex)]
json.dump({"tools":tools,"setup":setup,"cases":cases},open(sys.argv[2],"w"),indent=1,ensure_ascii=False); open(sys.argv[2],"a").write("\n")
print(len(cases))
