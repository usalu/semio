import os
import struct
from pathlib import Path
exec(Path("actions-lib.py").read_text(encoding="utf-8"))
J=lambda v: json.dumps(v)
G = Path(os.environ.get("PROCESS_BROWSER_FIXTURE_DIRECTORY", "🗑️generated"))
G.mkdir(parents=True, exist_ok=True)
ARCHIVE="@run/x-transfer-document.semio-archive"
BOXSTEP="@run/x-transfer-box.step"
BIG="🗑️generated/x-transfer-oversized.step"
GARBAGE="🗑️generated/x-transfer-garbage.step"
OPEN_GLB="🗑️generated/x-transfer-open.glb"
positions = struct.pack("<9f", 0, 0, 0, 1, 0, 0, 0, 1, 0)
gltf = json.dumps({
    "asset": {"version": "2.0"},
    "scene": 0,
    "scenes": [{"nodes": [0]}],
    "nodes": [{"mesh": 0}],
    "meshes": [{"primitives": [{"attributes": {"POSITION": 0}}]}],
    "accessors": [{"bufferView": 0, "componentType": 5126, "count": 3,
                   "type": "VEC3", "min": [0, 0, 0], "max": [1, 1, 0]}],
    "bufferViews": [{"buffer": 0, "byteLength": len(positions), "target": 34962}],
    "buffers": [{"byteLength": len(positions)}],
}, separators=(",", ":")).encode()
gltf += b" " * (-len(gltf) % 4)
with (G / Path(OPEN_GLB).name).open("wb") as target:
    target.write(struct.pack("<4sII", b"glTF", 2, 28 + len(gltf) + len(positions)))
    target.write(struct.pack("<I4s", len(gltf), b"JSON") + gltf)
    target.write(struct.pack("<I4s", len(positions), b"BIN\0") + positions)
LIMIT=24576
(G / Path(BIG).name).write_bytes(b"ISO-10303-21;\n"+b"X"*(LIMIT+1000))
(G / Path(GARBAGE).name).write_bytes(b"this is not a model file\n"*4)
LABEL="document.querySelector('[role=combobox][aria-label=Example]').innerText.trim()"
SETUP=("window.__doc=async()=>{const h=window.__h;await h.actions();const s=h.steps();await h.panel('Artifact');return {steps:s,rows:h.labels(),picker:"+LABEL+"}};"
"window.__dlNew=async(from,ext,ms)=>{const h=window.__h;let e;await h.until(()=>{e=window.__dl.slice(from).find(d=>d.name.toLowerCase().endsWith(ext)&&d.bytes&&d.bytes.length>0);return e},ms||90000,'download '+ext);return e};"
"window.__text=(e)=>new TextDecoder().decode(e.bytes);"
"window.__b64=(u)=>{let s='';for(let i=0;i<u.length;i+=8192)s+=String.fromCharCode.apply(null,u.subarray(i,i+8192));return btoa(s)};"
"window.__pickFile=async(accept,before)=>{const h=window.__h;await h.until(()=>window.__fileReq.length>before&&window.__fileReq[window.__fileReq.length-1].accept.includes(accept),30000,'file request '+accept);return true};")
SETTLE=lambda pred,what:"let d;const t0=Date.now();while(Date.now()-t0<150000){try{d=await window.__doc();if(!/Loading document/.test(document.body.innerText)&&(%s))break}catch(e){}await h.wait(1000)}h.ok(d&&(%s),'timeout waiting for %s: '+h.json(d));"%(pred,pred,what)
def fileinput(accept): return "[...document.querySelectorAll('#__file-input')].filter(i=>i.accept.includes(%s)).pop()"%J(accept)
def export_step(fmt,ext,check,name):
    step(name,"const n0=window.__dl.length;await h.form('Export Model…');await h.pick(%s);await h.exec();const e=await window.__dlNew(n0,%s);h.ok(e.name.toLowerCase().endsWith(%s)&&e.name.length>%d,'download name '+e.name);const len=e.bytes.length;h.ok(len>0&&len===e.size,'non-empty bytes '+len+' size '+e.size);%s;return h.json({name:e.name,bytes:len,notices:h.notices()})"%(J(fmt),J(ext),J(ext),len(ext),check),timeoutMs=120000)
wait()
step("X0 demo document loaded: Timber Beam, 4 steps, 0.1740 m3","await h.actions();"+SETUP+"await h.stepsNow(s=>s.n===4,150000,'demo steps');await h.panel('Artifact');await h.until(()=>h.find('Cut Lap Joint'),30000,'rows');const d=await window.__doc();h.ok(d.rows.includes('Timber Beam')&&Math.abs(d.steps.vol-0.174)<1e-3&&d.steps.n===4,'demo '+h.json(d));window.__demo=d;return h.json(d)",timeoutMs=170000,capture=True,minCanvasPixels=200)
export_step("STEP",".step","const t=window.__text(e);h.ok(t.includes('ISO-10303-21'),'STEP magic '+t.slice(0,40));h.ok(/MANIFOLD_SOLID_BREP|ADVANCED_FACE/.test(t),'STEP has solid geometry entities')","X1 Export Model STEP: ISO-10303-21 file with solid geometry")
export_step("OBJ",".obj","const t=window.__text(e);const L=t.split('\\n');const v=L.filter(l=>l.startsWith('v ')).length,f=L.filter(l=>l.startsWith('f ')).length;h.ok(v>=4&&f>=4,'OBJ vertices '+v+' faces '+f)","X2 Export Model OBJ: vertex and face lines")
export_step("STL",".stl","const dv=new DataView(e.bytes.buffer,e.bytes.byteOffset,e.bytes.byteLength);const tri=dv.getUint32(80,true);h.ok(tri>0&&len===84+50*tri,'binary STL size '+len+' vs 84+50*'+tri)","X3 Export Model STL: 80-byte header, triangle count matches 84+50n")
export_step("GLB",".glb","const dv=new DataView(e.bytes.buffer,e.bytes.byteOffset,e.bytes.byteLength);h.ok(String.fromCharCode(...e.bytes.slice(0,4))==='glTF','GLB magic');h.ok(dv.getUint32(4,true)===2,'glTF version');h.ok(dv.getUint32(8,true)===len,'GLB declared length '+dv.getUint32(8,true)+' vs '+len)","X4 Export Model GLB: glTF container with consistent length")
step("X5 Export Document produces a non-empty archive","h.ok(h.steps().n===4,'before '+h.json(h.steps()));const n0=window.__dl.length;await h.actions();await h.click('Export Document');const e=await window.__dlNew(n0,'.semio-archive');h.ok(e.bytes.length>1000&&e.size===e.bytes.length,'archive bytes '+e.bytes.length);window.__archive={bytes:e.bytes.length,name:e.name};await h.until(()=>h.notices().some(t=>/Exported/.test(t)),20000,'export notice');return h.json({name:e.name,bytes:e.bytes.length,steps:h.steps(),notices:h.notices()})",timeoutMs=120000)
S.append({"name":"X6 save the exported archive to disk","js":"(async()=>{const h=window.__h;const e=window.__dl.slice().reverse().find(d=>d.name.endsWith('.semio-archive')&&d.bytes);h.ok(e,'archive download');return 'saved '+e.bytes.length})()","save":{"js":"(async()=>{const e=window.__dl.slice().reverse().find(d=>d.name.endsWith('.semio-archive')&&d.bytes);return window.__b64(e.bytes)})()","path":ARCHIVE},"settleMs":300})
step("X7 Set Stock Box (1 m3) as the small model source","await h.form('Set Stock…');await h.pick('Box');await h.exec();await h.stepsNow(s=>s.n===0&&Math.abs(s.vol-1.0)<0.03,120000,'box stock');return h.json(h.steps())",timeoutMs=170000)
step("X8 Export Model STEP of the box fits the model-file limit","const n0=window.__dl.length;await h.form('Export Model…');await h.pick('STEP');await h.exec();const e=await window.__dlNew(n0,'.step');h.ok(window.__text(e).includes('ISO-10303-21'),'STEP magic');h.ok(e.bytes.length<=%d,'box STEP %%d bytes exceeds the %d limit'.replace('%%d',e.bytes.length));return h.json({bytes:e.bytes.length})"%(LIMIT,LIMIT),timeoutMs=120000)
S.append({"name":"X9 save the box STEP to disk","js":"(async()=>'s')()","save":{"js":"(async()=>{const e=window.__dl.slice().reverse().find(d=>d.name.endsWith('.step')&&d.bytes);return window.__b64(e.bytes)})()","path":BOXSTEP},"settleMs":300})
step("X10 change the document: Set Stock Cylinder","await h.form('Set Stock…');await h.pick('Cylinder');await h.exec();const s=await h.stepsNow(s=>s.n===0&&Math.abs(s.vol-0.2827)/0.2827<0.03,120000,'cylinder stock');await h.panel('Artifact');await h.wait(800);const d=await window.__doc();h.ok(!d.rows.includes('Timber Beam'),'timber gone '+h.json(d));window.__changed=d;return h.json(d)",timeoutMs=170000)
step("X11 Import Document opens the document file request","const b=window.__fileReq.length;await h.actions();await h.click('Import Document…');await window.__pickFile('semio-archive',b);return h.json(window.__fileReq.slice(b))",timeoutMs=60000)
S[-1]["files"]={"selectorJs":fileinput("semio-archive"),"paths":[ARCHIVE]}
step("X12 Import Document restored the exported document: Timber Beam, 4 steps, 0.1740 m3",SETTLE("d.steps&&d.steps.n===4&&Math.abs(d.steps.vol-0.174)<1e-3&&d.rows.includes('Timber Beam')&&d.rows.includes('Cut Lap Joint')","restored demo")+"h.ok(d.steps.n===4&&Math.abs(d.steps.vol-0.174)<1e-3&&d.rows.includes('Timber Beam'),'restored '+h.json(d));h.ok(h.json(d.rows)===h.json(window.__demo.rows),'rows differ '+h.json(d.rows)+' vs '+h.json(window.__demo.rows));return h.json({d,notices:h.notices()})",timeoutMs=170000,capture=True,minCanvasPixels=200)
step("X13 Set Stock Cylinder before Load Model","await h.form('Set Stock…');await h.pick('Cylinder');await h.exec();await h.stepsNow(s=>s.n===0&&Math.abs(s.vol-0.2827)/0.2827<0.03,120000,'cylinder stock');return h.json(h.steps())",timeoutMs=170000)
step("X14 Load Model opens a picker for all supported formats","const b=window.__fileReq.length;await h.actions();await h.click('Load Model…');await window.__pickFile('.stp',b);const req=window.__fileReq.at(-1);const accepted=String(req.accept).split(',').map(x=>x.trim());for(const ext of ['.stp','.step','.obj','.stl','.glb','.json','.txt'])h.ok(accepted.includes(ext),'missing '+ext+' in '+h.json(accepted));return h.json(window.__fileReq.slice(b))",timeoutMs=60000)
S[-1]["files"]={"selectorJs":fileinput(".stp"),"paths":[BOXSTEP]}
step("X15 Load Model replaced the stock with the imported box solid (1 m3)",SETTLE("d.steps&&Math.abs(d.steps.vol-1.0)<0.03","imported box volume")+"h.ok(Math.abs(d.steps.vol-1.0)<0.03&&!d.rows.includes('Timber Beam'),'imported '+h.json(d));window.__loaded=d;return h.json({d,notices:h.notices()})",timeoutMs=170000,capture=True,minCanvasPixels=200)
step("X16 Set Stock Sphere to get a distinct document before failures","await h.form('Set Stock…');await h.pick('Sphere');await h.exec();await h.stepsNow(s=>s.n===0&&Math.abs(s.vol-0.5236)/0.5236<0.03,120000,'sphere stock');const d=await window.__doc();window.__before=d;return h.json(d)",timeoutMs=170000)
for tag,path,name in [("oversized",BIG,"an oversized file (>%d bytes)"%LIMIT),("garbage",GARBAGE,"a garbage file")]:
    step("F%s-a Load Model request for %s"%(tag,name),"const b=window.__fileReq.length;await h.actions();await h.click('Load Model…');await window.__pickFile('.stp',b);window.__errBefore=window.__fileReq.length;return 'requested'",timeoutMs=60000)
    S[-1]["files"]={"selectorJs":fileinput(".stp"),"paths":[path]}
    step("F%s-b %s is refused with a visible notice and the document stays unchanged"%(tag,name),"let n=[];const t0=Date.now();while(Date.now()-t0<60000){n=h.notices().filter(t=>/cannot be imported|nicht importieren|exceeds the size limit|Gr\\u00f6\\u00dfenbegrenzung/.test(t));if(n.length)break;await h.wait(500)}h.ok(n.length,'no import-refusal notice: '+h.json(h.notices())+' body '+document.body.innerText.slice(-300));await h.wait(1500);const d=await window.__doc();h.ok(h.json(d)===h.json(window.__before),'document changed '+h.json(d)+' vs '+h.json(window.__before));return h.json({n,d})",timeoutMs=120000)
step("X17 Load the open GLB triangle through the file picker",
     "const b=window.__fileReq.length;await h.actions();await h.click('Load Model…');await window.__pickFile('.glb',b);return 'GLB requested'",
     timeoutMs=60000)
S[-1]["files"]={"selectorJs":fileinput(".glb"),"paths":[OPEN_GLB]}
step("X18 The GLB renders as display-only geometry without a solid volume",
     "await h.actions();const status=await h.until(()=>[...document.querySelectorAll('span,div')].find(e=>e.childElementCount===0&&/0\\/0 Steps.*Display-only mesh/i.test(e.textContent||'')),90000,'display-only GLB');const world=document.querySelector('.semio-world-3d-host');const instances=JSON.parse(world?.dataset.instancesJson||'[]');const d=await window.__doc();h.ok(instances.length===1&&instances[0].meshId==='processed'&&d.rows.includes('Imported GLB'),'GLB scene '+h.json({instances,rows:d.rows}));h.ok(!/Preview failed/i.test(status.textContent),'GLB preview failed');return h.json({status:status.textContent,instances})",
     timeoutMs=110000,capture=True,minCanvasPixels=200)
step("Z the app stays usable after the refused imports: Set Stock Box still works","await h.form('Set Stock…');await h.pick('Box');await h.exec();const s=await h.stepsNow(s=>s.n===0&&Math.abs(s.vol-1.0)<0.03,120000,'box stock');return h.json(s)",timeoutMs=170000,capture=True,minCanvasPixels=200)
save("process-actions-transfer.json")
