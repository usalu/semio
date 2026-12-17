"""🩺 Generates `process-actions-faults.json`: the localized refusal texts the shell shows, asserted in English and then in German through the labeled Settings language control. Oversized model (`process3d.media.too-large`), garbage model (the `process3d.media.*` decode refusals) and a placement on a display-only GLB mesh (`process3d.stock.display-only`). Texts mirror the editor notice table `process3d_fault_notices()`; a German phase that still shows an English refusal fails. Run from the ticket folder: `python3 gen-actions-faults.py`."""
import json
import os
import re
import struct
from pathlib import Path
exec(Path("actions-lib.py").read_text(encoding="utf-8"))
J=lambda v: json.dumps(v)
G=Path(os.environ.get("PROCESS_BROWSER_FIXTURE_DIRECTORY","🗑️generated"))
G.mkdir(parents=True,exist_ok=True)
LIMIT=24576
BIG,GARBAGE,OPEN_GLB="🗑️generated/x-faults-oversized.step","🗑️generated/x-faults-garbage.step","🗑️generated/x-faults-open.glb"
(G/Path(BIG).name).write_bytes(b"ISO-10303-21;\n"+b"X"*(LIMIT+1000))
(G/Path(GARBAGE).name).write_bytes(b"this is not a model file\n"*4)
positions=struct.pack("<9f",0,0,0,1,0,0,0,1,0)
gltf=json.dumps({"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],"bufferViews":[{"buffer":0,"byteLength":len(positions),"target":34962}],"buffers":[{"byteLength":len(positions)}]},separators=(",",":")).encode()
gltf+=b" "*(-len(gltf)%4)
with (G/Path(OPEN_GLB).name).open("wb") as target:
    target.write(struct.pack("<4sII",b"glTF",2,28+len(gltf)+len(positions)))
    target.write(struct.pack("<I4s",len(gltf),b"JSON")+gltf)
    target.write(struct.pack("<I4s",len(positions),b"BIN\0")+positions)
LANGUAGE=next(s for s in json.loads(Path("process-actions-locale.json").read_text(encoding="utf-8")) if s["name"].startswith("L1 choose German"))
TEXT={
 "en":{"load":"Load Model…","place":"Place capability","row":"Generic Saw — Cut","tab":"Catalogue",
       "large":r"Select a model file up to \d+ bytes","garbage":r"could not be decoded|must declare one supported metric length unit|does not contain a closed solid|with one closed solid|Select a STEP, OBJ, STL, GLB, JSON, or TXT file","display":r"display-only mesh; load a closed solid to add process steps"},
 "de":{"load":"Modell laden…","place":"Fähigkeit platzieren","row":"Generischer Sägeautomat — Schneiden","tab":"Katalog",
       "large":r"Eine Modelldatei mit höchstens \d+ Bytes wählen","garbage":r"konnte nicht gelesen werden|metrische Längeneinheit angeben|keinen geschlossenen Körper|genau einem geschlossenen Körper|Eine STEP-, OBJ-, STL-, GLB-, JSON- oder TXT-Datei wählen","display":r"nur ein Anzeigenetz; für Prozessschritte ein geschlossenes Volumenmodell laden"},
}
LEAK={"en":None,"de":r"Select a model file|could not be decoded|display-only mesh"}
def fileinput(accept): return "[...document.querySelectorAll('#__file-input')].filter(i=>i.accept.includes(%s)).pop()"%J(accept)
def notice(tag,pattern,leak):
    return ("let n=[];const t0=Date.now();const re=new RegExp(%s);while(Date.now()-t0<60000){n=h.notices().filter(t=>re.test(t));if(n.length)break;await h.wait(500)}h.ok(n.length,'no localized refusal %s: '+h.json(h.notices()));"%(J(pattern),tag)
        +("const leak=new RegExp(%s);h.ok(!n.some(t=>leak.test(t)),'English refusal in the German phase '+h.json(n));"%J(leak) if leak else "")+"return h.json(n)")
def phase(loc,first):
    t=TEXT[loc];tag=loc.upper()
    for key,path,name in (("large",BIG,"an oversized model file"),("garbage",GARBAGE,"a garbage model file")):
        step("%s-%s-a Load Model request for %s"%(tag,key,name),"const b=window.__fileReq.length;await h.actions();await h.click(%s);await window.__pickFile('.stp',b);return 'requested'"%J(t["load"]),timeoutMs=60000)
        S[-1]["files"]={"selectorJs":fileinput(".stp"),"paths":[path]}
        step("%s-%s-b the %s refusal is shown in %s"%(tag,key,key,"English" if loc=="en" else "German"),notice(key,t[key],LEAK[loc]),timeoutMs=90000)
    if first:
        step("EN-display-a Load the open GLB triangle as a display-only mesh","const b=window.__fileReq.length;await h.actions();await h.click(%s);await window.__pickFile('.glb',b);return 'GLB requested'"%J(t["load"]),timeoutMs=60000)
        S[-1]["files"]={"selectorJs":fileinput(".glb"),"paths":[OPEN_GLB]}
        step("EN-display-b the GLB is the display-only stock","await h.until(()=>/0\\/0 Steps.*Display-only mesh/i.test(document.body.innerText),90000,'display-only GLB');return 'display-only'",timeoutMs=110000)
    step("%s-display-c open the Catalogue and arm Place capability on %s"%(tag,t["row"]),"await h.panel(%s);await h.until(()=>h.find(%s),30000,'catalogue rows');return 'catalogue'"%(J(t["tab"]),J(t["row"])))
    place="(async()=>{const h=window.__h;const row=h.find(%s).closest('[data-slot=tree-row-content]');const b=[...row.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')||b.innerText).trim()===%s);if(!b)throw new Error('no place button');b.scrollIntoView({block:'center'});const r=b.getBoundingClientRect();return JSON.stringify([r.x+r.width/2,r.y+r.height/2])})()"%(J(t["row"]),J(t["place"]))
    canvas="(async()=>{const c=document.querySelector('.semio-world-3d-host canvas')||document.querySelector('canvas');const r=c.getBoundingClientRect();return JSON.stringify([r.x+r.width/2,r.y+r.height/2])})()"
    step("%s-display-d click Place capability"%tag,"return 'place'",pointer=place,settleMs=1500)
    step("%s-display-e click the viewport to commit on the display-only mesh"%tag,"return 'commit'",pointer=canvas,settleMs=2500)
    step("%s-display-f the display-only refusal is shown in %s"%(tag,"English" if loc=="en" else "German"),notice("display-only",t["display"],LEAK[loc])+";",timeoutMs=90000)
wait()
phase("en",True)
S.append(dict(LANGUAGE,name="DE0 choose German using the labeled Settings language control"))
phase("de",False)
save("process-actions-faults.json")
