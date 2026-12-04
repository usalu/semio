#!/usr/bin/env python3
"""📤 Generate edited OBJ and STL export/reimport browser acceptance."""
from pathlib import Path
import json
import runpy

ticket = Path(__file__).resolve().parent
m = runpy.run_path(str(ticket / "gen-actions-machines.py"))
oracle = (ticket / "edited-mesh-oracle.js").read_text().strip()
m["S"].clear()
m["preamble"]("await h.stepsNow(s=>s.n===4,150000,'demo steps');return h.json(await window.__m.doc())")
m["load_empty"]("E0")
m["step"]("E1 record unedited stock volume", "window.__unedited=await window.__m.snap();h.ok(window.__unedited.n===0&&Number.isFinite(window.__unedited.vol)&&Math.abs(window.__unedited.vol-1)<0.001,'stock '+h.json(window.__unedited));return h.json(window.__unedited)")
m["apply"]("E2", "Generic Saw", "Cut", "cut")
m["step"]("E3 record actual edited geometry volume", "window.__edited=await window.__m.snap();h.ok(window.__edited.n===1&&Number.isFinite(window.__edited.vol)&&window.__edited.vol<window.__unedited.vol*(1-1e-5),'edited '+h.json(window.__edited));return h.json(window.__edited)")
for fmt in ("obj", "stl", "glb", "step"):
    ext = "." + fmt
    check = ("const t=new TextDecoder().decode(e.bytes);h.ok(t.includes('ISO-10303-21')&&/MANIFOLD_SOLID_BREP|ADVANCED_FACE/.test(t),'STEP solid entities');const geometry={bytes:e.bytes.length};" if fmt == "step" else "const check="+oracle+";const geometry=check(e.bytes,"+json.dumps(fmt)+",window.__edited.vol,window.__unedited.vol,"+("true" if fmt == "glb" else "false")+");")
    body = """
const n=window.__dl.length;
await h.form('Export Model…');await h.pick(%s);await h.exec();
const e=await h.until(()=>window.__dl.slice(n).find(d=>d.name.toLowerCase().endsWith(%s)&&d.bytes&&d.bytes.length),90000,'exported %s');
h.ok(e.bytes.length===e.size,'download length');
%s
window.__exportSizes??={};window.__exportSizes[%s]=e.bytes.length;
window.__editedExport=e;return h.json({name:e.name,geometry});
""" % (json.dumps(fmt.upper()), json.dumps(ext), fmt, check, json.dumps(fmt))
    m["step"]("E-%s export edited geometry" % fmt, body, timeoutMs=120000)
    m["step"]("E-%s save validated download" % fmt, "h.ok(window.__editedExport&&window.__editedExport.bytes.length,'missing export');return 'saved'", save={"path": "@run/edited."+fmt, "js": "(async()=>{const u=window.__editedExport.bytes;let s='';for(let i=0;i<u.length;i+=8192)s+=String.fromCharCode.apply(null,u.subarray(i,i+8192));return btoa(s)})()"})
for fmt in ("obj", "stl", "glb", "step"):
    m["step"]("E-%s replace edited document with cylinder" % fmt, "await h.until(()=>!h.notices().some(t=>/exceeds the size limit|Größenbegrenzung/.test(t)),60000,'previous size notice cleared');await h.form('Set Stock…');await h.pick('Cylinder');await h.exec();const s=await h.stepsNow(s=>s.n===0&&Number.isFinite(s.vol)&&Math.abs(s.vol-0.2827)<0.01,120000,'cylinder');h.ok(Math.abs(s.vol-window.__edited.vol)>0.01,'cylinder indistinguishable from edited stock');window.__beforeLoad=await window.__m.doc();return h.json(s)", timeoutMs=190000)
    m["request_steps"]("E-%s Load Model request for edited export" % fmt, "Load Model…", ".stp", ["@run/edited."+fmt])
    tolerance = "0.0002" if fmt == "step" else "Math.max(0.0002,(window.__unedited.vol-window.__edited.vol)*0.15)"
    predicate = "d.steps&&d.steps.n===0&&Number.isFinite(d.steps.vol)&&Math.abs(d.steps.vol-window.__edited.vol)<=%s&&d.steps.vol<window.__unedited.vol-(window.__unedited.vol-window.__edited.vol)*0.5&&d.rows.includes('Imported %s')" % (tolerance, fmt.upper())
    refusal = "if(window.__exportSizes[%s]>24576){const n=await h.until(()=>{const n=h.notices().filter(t=>/exceeds the size limit|Größenbegrenzung/.test(t));return n.length?n:null},60000,'size refusal');const d=await window.__m.doc();h.ok(h.json(d)===h.json(window.__beforeLoad),'oversize import changed document');return h.json({refused:n,bytes:window.__exportSizes[%s],d});}" % (json.dumps(fmt),json.dumps(fmt)) if fmt in ("glb", "step") else ""
    m["step"]("E-%s reloaded edited geometry" % fmt, refusal + m["settle"](predicate, "reloaded edited " + fmt) + "return h.json({loaded:d.steps,edited:window.__edited,before:window.__unedited})", timeoutMs=430000, capture=True, minCanvasPixels=100)
m["save"]("process-actions-edited-roundtrip.json")
