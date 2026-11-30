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
step("VD diag","await h.actions();const o={};o.cmd=h.tabBtn('Command')&&h.tabBtn('Command').getAttribute('aria-pressed');o.groups=h.groupTabs().map(g=>g.getAttribute('aria-label'));for(const g of h.groupTabs()){g.click();await h.wait(1200);o[g.getAttribute('aria-label')]=[...document.querySelectorAll('[data-slot=tree-item-row]')].map(r=>r.id.slice(0,50)+'='+h.nm(r.querySelector('[data-slot=tree-label]'))).filter(x=>!/^(panel|tree)/.test(x))}return h.json(o)",timeoutMs=120000)

step("VE view-with","await h.actions();await h.reveal('View with…');h.find('View with…').click();await h.wait(2500);const r=[...document.querySelectorAll('[data-slot=tree-section-row]')].map(x=>x.innerText.trim().replace(/\\n/g,'/'));return h.json({sections:r,text:document.body.innerText.replace(/\\n/g,'|').slice(0,1500)})",timeoutMs=120000,capture=True)
step("VF actionSet","const a=await h.actionSet();return h.json(a)",timeoutMs=120000)
save("process-actions-vdiag.json")
