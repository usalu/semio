exec(open('actions-lib.py').read())
wait()
J=lambda v: json.dumps(v)
ROLE="(async()=>{const b=[...document.querySelectorAll('button,[role=tab]')].find(b=>(b.getAttribute('aria-label')||b.innerText).trim().startsWith(%s));if(!b)throw new Error('no role button');b.click();return 'r'})()"
GONE="(async()=>String(!document.querySelector('[role=combobox][aria-label=Example]')&&document.querySelectorAll('canvas').length>=1))()"
BACK="(async()=>String(!!document.querySelector('[role=combobox][aria-label=Example]')&&document.querySelectorAll('canvas').length>=1&&!/Loading document/.test(document.body.innerText)))()"
EDITOR_ONLY=['Add Step…','Set Stock…','Set Active Example…','Remove Selected Step','Export Model…','Load Model…','Cut','Paste…','Clear Selection','Select All','Set Selection Mode…','Set Granularity…','Undo','Redo','Commit Checkpoint','Create Alternative','Checkout Checkpoint']
SNAP="window.__snap=async()=>{const h=window.__h;await h.actions();const s=h.steps();await h.panel('Artifact');await h.until(()=>h.find('Cut Lap Joint'),30000,'rows');return {steps:s,rows:h.labels()}};"
ACTIONLIST="window.__acts=()=>window.__h.labels();"
step("V0 editor document recorded: Timber Beam, 4 steps, 0.174 m3, Artifact rows","await h.actions();await h.stepsNow(s=>s.n===4,150000,'demo steps');"+SNAP+ACTIONLIST+"const d=await window.__snap();h.ok(d.steps.k===4&&d.steps.n===4&&Math.abs(d.steps.vol-0.174)<1e-3,'steps '+h.json(d.steps));h.ok(d.rows.includes('Timber Beam')&&d.rows.includes('Cut Lap Joint')&&d.rows.includes('Drill Dowel Hole'),'rows '+h.json(d.rows));window.__before=d;window.__dl.length=0;return h.json(d)",timeoutMs=170000,capture=True,minCanvasPixels=200)
step("V1 editor action list offers the editor actions","await h.actions();const missing=await h.missing(%s);h.ok(!missing.length,'editor actions missing '+h.json(missing));return h.json(h.labels())"%J(EDITOR_ONLY))
step("V2 click the Viewer role button","await h.panel('Artifact');window.__h.find('Viewer').click();return 'v'",settleMs=2000,until=GONE,timeoutMs=120000)
step("V3 viewer shows a drawn canvas without the example picker","h.ok(!document.querySelector('[role=combobox][aria-label=Example]'),'picker still present');h.ok(document.querySelectorAll('canvas').length>=1,'no canvas');await h.wait(2000);return 'v'",capture=True,minCanvasPixels=200)
step("V4 viewer Artifact open-with lists the Process viewer as the active entry","const o=await h.openWith();const k=Object.keys(o);const v=k.find(x=>/VIEWER/.test(x)),e=k.find(x=>/EDITOR/.test(x));h.ok(v&&e,'open-with sections '+h.json(o));h.ok(o[v].includes('Process ✓'),'viewer entry not active '+h.json(o));h.ok(!o[e].includes('Process ✓'),'editor entry marked active '+h.json(o));return h.json(o)")
step("V5 viewer actions declare exactly the viewer actions","await h.actions();const acts=await h.actionSet();const names=['Copy','Export Document','Import Document…'];for(const n of names)h.ok(acts.includes(n),'viewer action '+n+' in '+h.json(acts));const present=%s.filter(x=>acts.includes(x));h.ok(!present.length,'editor-only actions leak into viewer: '+h.json(present));h.ok(h.json(acts.slice().sort())===h.json(names.slice().sort()),'viewer action list is not exactly the viewer set: '+h.json(acts));return h.json(acts)"%J(EDITOR_ONLY),capture=True,minCanvasPixels=200)
step("V6 viewer is read-only: Delete and Backspace keys do not edit the document","const c=document.querySelector('canvas');c.dispatchEvent(new MouseEvent('click',{bubbles:true}));for(const t of [c,document.activeElement||document.body,document.body]){for(const [key,code] of [['Delete','Delete'],['Backspace','Backspace']])t.dispatchEvent(new KeyboardEvent('keydown',{key,code,bubbles:true,cancelable:true}))}await h.wait(2500);h.ok(!document.querySelector('[role=combobox][aria-label=Example]'),'viewer role lost after key presses');return 'ok'")
step("V7 switch back to Editor","window.__h.find('Editor').click();return 'e'",settleMs=2000,until=BACK,timeoutMs=170000)
step("V8 editor document is unchanged: same steps, volume and Artifact rows (Delete in viewer removed nothing)","await h.actions();await h.stepsNow(s=>s.n===4,60000,'steps');const d=await window.__snap();const b=window.__before;h.ok(d.steps.k===b.steps.k&&d.steps.n===b.steps.n&&Math.abs(d.steps.vol-b.steps.vol)<1e-6,'steps changed '+h.json([b.steps,d.steps]));h.ok(h.json(d.rows)===h.json(b.rows),'rows changed '+h.json([b.rows,d.rows]));return h.json(d)",timeoutMs=100000,capture=True,minCanvasPixels=200)
step("V9 editor action list returns","await h.actions();const missing=await h.missing(%s);h.ok(!missing.length,'editor actions missing after return '+h.json(missing));const acts=await h.actionSet();for(const n of ['Copy','Export Document','Import Document…'])h.ok(acts.includes(n),'action '+n+' in '+h.json(acts));return 'ok'"%J(EDITOR_ONLY))
step("V10 viewer again for Copy and Export","await h.panel('Artifact');window.__h.find('Viewer').click();return 'v'",settleMs=2000,until=GONE,timeoutMs=120000)
step("V11 viewer Copy runs without error","const a=h.find('Actions');if(!h.find('Copy')&&a)a.click();await h.until(()=>h.find('Copy'),20000,'copy');await h.click('Copy');await h.wait(2500);const bad=h.notices().filter(n=>/could not be delivered|failed|error/i.test(n));h.ok(!bad.length,'copy raised notices '+h.json(bad));return h.json(h.notices())")
step("V12 viewer Export Document downloads the document with bytes","const n=window.__dl.length;await h.click('Export Document');await h.until(()=>window.__dl.length>n&&window.__dl[n].bytes&&window.__dl[n].bytes.length>0,30000,'export download with bytes');const e=window.__dl[n];h.ok(e.size>0&&e.bytes.length===e.size,'download size '+e.size+' bytes '+e.bytes.length);return h.json({name:e.name,size:e.size,type:e.type,head:e.head})")
step("V13 viewer still works and editor returns after Copy and Export","window.__h.find('Editor').click();return 'e'",settleMs=2000,until=BACK,timeoutMs=170000)
step("V14 editor document is still unchanged after the viewer Copy and Export","await h.actions();await h.stepsNow(s=>s.n===4,60000,'steps');const d=await window.__snap();const b=window.__before;h.ok(h.json(d.steps)===h.json(b.steps)&&h.json(d.rows)===h.json(b.rows),'document changed '+h.json([b,d]));return h.json(d.steps)",timeoutMs=100000,capture=True,minCanvasPixels=200)
ARCHIVE = "@run/viewer.semio-archive"
S.insert(-2, {
    "name": "V12b save the archive exported by the Viewer",
    "js": "(async()=>{const entries=window.__dl.filter(e=>e.name.endsWith('.semio-archive')&&e.bytes?.length);if(!entries.length)throw new Error('No exported archive to save');return String(entries.at(-1).size)})()",
    "save": {
        "path": ARCHIVE,
        "js": "(async()=>{const e=window.__dl.findLast(d=>d.name.endsWith('.semio-archive')&&d.bytes?.length);if(!e)throw new Error('Viewer did not export an archive');let bytes='';for(let i=0;i<e.bytes.length;i+=8192)bytes+=String.fromCharCode(...e.bytes.subarray(i,i+8192));return btoa(bytes)})()",
    },
})
step("V15 Editor changes the workpiece before Viewer Import Document",
     "await h.form('Set Stock…');await h.pick('Cylinder');await h.exec();const s=await h.stepsNow(s=>s.n===0&&Math.abs(s.vol-0.2827)<0.009,120000,'cylinder stock');return h.json(s)",
     timeoutMs=150000)
step("V16 switch the changed document to Viewer",
     "await h.panel('Artifact');h.find('Viewer').click();return 'v'",
     settleMs=2000,until=GONE,timeoutMs=120000)
step("V17 Viewer Import Document submits its exported archive",
     "const b=window.__fileReq.length;const labels=()=>JSON.parse(document.querySelector('.semio-world-3d-host')?.dataset.instancesJson||'[]').map(x=>x.label);await h.until(()=>labels().includes('Stock'),60000,'viewer shows changed cylinder');await h.actions();await h.click('Import Document…');await h.until(()=>window.__fileReq.slice(b).some(r=>r.accept.includes('semio-archive')),30000,'viewer archive picker');return h.json(window.__fileReq.slice(b))",
     timeoutMs=150000)
S[-1]["files"] = {
    "selectorJs": "[...document.querySelectorAll('#__file-input')].filter(i=>i.accept.includes('semio-archive')).pop()",
    "paths": [ARCHIVE],
}
step("V18 Viewer accepts the imported document and stays mounted",
     "const labels=()=>JSON.parse(document.querySelector('.semio-world-3d-host')?.dataset.instancesJson||'[]').map(x=>x.label);await h.until(()=>labels().includes('Timber Beam')&&!labels().includes('Stock'),150000,'viewer rendered the restored timber');h.ok(!document.querySelector('[role=combobox][aria-label=Example]')&&document.querySelectorAll('canvas').length>0,'viewer lost its workpiece');return h.json(h.notices())",
     timeoutMs=170000,capture=True,minCanvasPixels=200)
step("V19 switch to Editor after Viewer import",
     "await h.panel('Artifact');h.find('Editor').click();return 'e'",
     settleMs=2000,until=BACK,timeoutMs=170000)
step("V20 Editor sees the exact restored workpiece, timeline and rows",
     "await h.actions();await h.stepsNow(s=>s.n===window.__before.steps.n&&Math.abs(s.vol-window.__before.steps.vol)<1e-6,60000,'viewer restored demo');const d=await window.__snap();const b=window.__before;h.ok(h.json(d.steps)===h.json(b.steps)&&h.json(d.rows)===h.json(b.rows),'viewer import failed to restore '+h.json([b,d]));return h.json(d)",
     timeoutMs=100000,capture=True,minCanvasPixels=200)
save("process-actions-viewer.json")
