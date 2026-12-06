#!/usr/bin/env python3
"""📋️ Generate the mounted Process Viewer copy and Editor paste scenario."""
import json
from pathlib import Path

exec(Path("actions-lib.py").read_text())
labels = ["Crosscut To Length", "Cut Lap Joint", "Drill Dowel Hole", "Insert Dowel"]
expected = json.dumps(labels)
wait()
step("VC0 record Process timeline and arm browser clipboard observation", """
const labels=%s;
await h.actions();
await h.panel('Artifact');
await h.stepsRows(labels,60000);
const before=await h.stepsNow(s=>s.k===4&&s.n===4&&Number.isFinite(s.vol)&&Math.abs(s.vol-0.174)<0.001,150000,'initial demo');
window.__copyDemo={labels,volume:before.vol};
window.__viewerCopied=[];
Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async text=>{window.__viewerCopied.push(text)}}});
return h.json(before);
""" % expected, timeoutMs=240000)
step("VC1 mount the Viewer", "await h.panel('Artifact');h.find('Viewer').click();return 'viewer'", until="String(!document.querySelector('[role=combobox][aria-label=Example]')&&document.querySelectorAll('canvas').length>0)", timeoutMs=120000, capture=True, minCanvasPixels=200)
step("VC2 activate Copy in the Viewer", "await h.click('Copy');return 'copy'", timeoutMs=90000)
step("VC3 browser clipboard receives exactly the ordered Process steps", """
const text=await h.until(()=>window.__viewerCopied.at(-1),60000,'clipboard not written');
const copied=JSON.parse(text);
const labels=Array.isArray(copied)?copied.map(step=>step.label):[];
h.ok(h.json(labels)===h.json(%s),'ordered Process steps '+h.json(labels));
h.ok(copied.every(step=>typeof step.id==='string'&&step.id&&step.measure&&typeof step.measure==='object')&&new Set(copied.map(step=>step.id)).size===copied.length,'distinct step IDs and measures');
return h.json({labels,ids:copied.map(step=>step.id),utf8Bytes:new TextEncoder().encode(text).byteLength});
""" % expected, timeoutMs=75000)
step("VC4 return to the Editor with the original document unchanged", """
await h.panel('Artifact');h.find('Editor').click();
await h.until(()=>document.querySelector('[role=combobox][aria-label=Example]'),90000,'Editor role');
await h.actions();
const demo=window.__copyDemo;
const state=await h.stepsNow(s=>s.k===4&&s.n===4&&Number.isFinite(s.vol)&&Math.abs(s.vol-demo.volume)<1e-6,60000,'copy leaves the document intact');
return h.json(state);
""", timeoutMs=170000)
for remaining, label in reversed(list(enumerate(labels))):
    step(f"VC5.{remaining} remove original {label}", """
await h.actions();
await h.panel('Artifact');
const row=await h.until(()=>h.rowStart(%s),60000,'step row');
await h.ctxmenu(row,'Remove');
const state=await h.stepsNow(s=>s.n===%d&&Number.isFinite(s.vol),120000,'finite intermediate preview after removing step');
await h.until(()=>!h.rowLabels().includes(%s),30000,'row removed');
return h.json(state);
""" % (json.dumps(label), remaining, json.dumps(label)), timeoutMs=230000)
step("VC6 paste restores ordered steps and original preview", """
const demo=window.__copyDemo;
await h.form('Paste…');await h.exec();
const restored=await h.stepsNow(s=>s.k===4&&s.n===4&&Number.isFinite(s.vol)&&Math.abs(s.vol-demo.volume)<1e-6,150000,'restored preview');
await h.panel('Artifact');
await h.stepsRows(demo.labels,60000);
const rows=h.rowLabels().filter(label=>demo.labels.includes(label));
h.ok(h.json(rows)===h.json(demo.labels),'restored row order '+h.json(rows));
return h.json({restored,rows});
""", timeoutMs=270000, capture=True, minCanvasPixels=200)
examples = (
    ("Drilled Plate", [(f"drill-{i}", f"Drill Corner {i}") for i in range(1, 5)]),
    (
        "Concrete Forest",
        [("wall-saw-cut", "Wall Saw Slab Cut"), ("beam-relief-cut", "Diamond Saw Beam Relief"),
         ("column-wire-cut", "Wire Saw Column Cut"), ("core-sample", "Core Sample"),
         ("anchor-hole", "Anchor Hole"), ("anchor-set", "Set Anchor"),
         ("surface-grind", "Grind Surface Patch")],
    ),
)
for name, timeline in examples:
    ids, labels = zip(*timeline)
    step(f"VC7 {name} has a rendered timeline before switching to Viewer", """
const example=%s;
await h.form('Set Active Example…');await h.pick(example);await h.exec();
const picker=()=>document.querySelector('[role=combobox][aria-label=Example]')?.innerText.trim();
await h.until(()=>picker()===example&&!/Loading document/.test(document.body.innerText),150000,'active '+example);
await h.panel('Artifact');await h.stepsRows(%s,60000);
const state=await h.stepsNow(s=>s.k===%d&&s.n===%d&&Number.isFinite(s.vol)&&s.vol>=0,60000,'finite preview for '+example);
return h.json(state);
""" % (json.dumps(name), json.dumps(labels), len(ids), len(ids)), timeoutMs=340000)
    step(f"VC7 {name} invokes Copy from the mounted Viewer", """
window.__viewerCopied.length=0;
h.find('Viewer').click();
await h.until(()=>!document.querySelector('[role=combobox][aria-label=Example]')&&document.querySelectorAll('canvas').length,100000,'Viewer mounted');
await h.click('Copy');return 'copy';
""", timeoutMs=160000, capture=True, minCanvasPixels=200)
    step(f"VC8 {name} clipboard matches the ordered steps", """
const text=await h.until(()=>window.__viewerCopied.at(-1),60000,'clipboard not written');
const copied=JSON.parse(text);
const ids=Array.isArray(copied)?copied.map(step=>step.id):[];
h.ok(h.json(ids)===h.json(%s),'exact example IDs '+h.json(ids));
const labels=copied.map(step=>step.label);
h.ok(h.json(labels)===h.json(%s),'ordered Process steps '+h.json(labels));
h.ok(copied.every(step=>step.measure&&typeof step.measure==='object'),'copied step measures');
return h.json({ids,labels,utf8Bytes:new TextEncoder().encode(text).byteLength});
""" % (json.dumps(ids), json.dumps(labels)), timeoutMs=75000)
    step(f"VC9 {name} remains intact on returning to Editor", """
await h.panel('Artifact');h.find('Editor').click();
await h.until(()=>document.querySelector('[role=combobox][aria-label=Example]'),150000,'Editor returned');
await h.actions();await h.panel('Artifact');await h.stepsRows(%s,60000);
const state=await h.stepsNow(s=>s.n===%d&&Number.isFinite(s.vol)&&s.vol>=0,60000,'unchanged example timeline');
return h.json(state);
""" % (json.dumps(labels), len(ids)), timeoutMs=300000)
save("process-actions-viewer-copy.json")
