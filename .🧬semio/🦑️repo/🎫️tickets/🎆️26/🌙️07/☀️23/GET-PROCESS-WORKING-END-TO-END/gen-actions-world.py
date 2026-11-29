exec(open('actions-lib.py').read())
wait()
W=r"""window.__w={host:()=>document.querySelector('.semio-world-3d-host'),j(k){const e=this.host();const v=e&&e.dataset[k];return v?JSON.parse(v):null},sel(){return this.j('selectionJson')},prev(){return this.j('engagementPreviewJson')},cam(){return this.j('viewportCameraJson')},sun(){return this.j('sunJson')},inter(){return this.j('interactionJson')},util(){const s=this.sel();return s&&s.activeUtility},
rect(){const r=this.host().querySelector('canvas').getBoundingClientRect();return r},pt(fx,fy){const r=this.rect();return [Math.round(r.x+r.width*fx),Math.round(r.y+r.height*fy)]},
mv(p,pause){return {type:'pointerMove',x:p[0],y:p[1],duration:pause||0}},
src(acts){return JSON.stringify([{type:'pointer',id:'mouse',parameters:{pointerType:'mouse'},actions:acts}])},
drag(a,b,n){const acts=[this.mv(a),{type:'pointerDown',button:0}];for(let i=1;i<=(n||12);i++)acts.push(this.mv([Math.round(a[0]+(b[0]-a[0])*i/(n||12)),Math.round(a[1]+(b[1]-a[1])*i/(n||12))],20));acts.push({type:'pointerUp',button:0});return this.src(acts)},
hover(a,b){return this.src([this.mv(a),this.mv(b,60),this.mv([b[0]+2,b[1]+1],60),this.mv(b,60)])},
btn(label){return [...document.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')||'').trim()===label)},
bpt(el){el.scrollIntoView({block:'center'});const r=el.getBoundingClientRect();return JSON.stringify([r.x+r.width/2,r.y+r.height/2])},
async settle(fn,ms,what){const t=Date.now();let v;while(Date.now()-t<ms){try{v=fn()}catch(e){v=null}if(v)return v;await new Promise(r=>setTimeout(r,250))}throw new Error('timeout '+what)},
stepEls(){return [...document.querySelectorAll('[data-slot=tree-row-content]')].filter(r=>[...r.querySelectorAll('button')].some(b=>/^(enabled|disabled)$/i.test(b.getAttribute('aria-label')||'')||/enable/i.test(b.getAttribute('aria-label')||''))).map(r=>r.querySelector('[data-slot=tree-label]')).filter(Boolean)},
steps(){return this.stepEls().map(e=>e.innerText.trim().split('\n')[0].trim().replace(/ pending$/,''))}};"""

LOAD="await h.actions();await h.stepsNow(s=>s.n===4,150000,'demo');"
CANVAS_C="(async()=>JSON.stringify(window.__w.pt(0.5,0.5)))()"
PLACEB="(async()=>window.__pc)()"
ARM="const row=h.find('Generic Saw — Cut').closest('[data-slot=tree-row-content]');const b=[...row.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')||b.innerText).trim()==='Place capability');if(!b)throw new Error('no Place capability button');window.__pc=window.__w.bpt(b);"
step("W0 demo loaded; world host publishes camera, sun, selection",LOAD+W+"const w=window.__w;await w.settle(()=>w.host()&&w.cam()&&w.sun(),60000,'world host data');await h.panel('Artifact');await h.until(()=>h.find('Cut Lap Joint'),30000,'rows');window.__d0={s:h.steps(),cam:w.cam(),sun:w.sun(),util:w.util(),rows:w.steps()};h.ok(w.util()==='select','initial utility '+w.util());h.ok(w.steps().length===4,'rows '+h.json(w.steps()));return h.json(window.__d0)",timeoutMs=300000,capture=True,minCanvasPixels=200)
step("W0b unfold window options and utility bar","const u=document.getElementById('framework.window.processWorkpiece.utilityBar.unfold');if(u&&!document.getElementById('cut'))u.click();const m=document.getElementById('framework.window.processWorkpiece.measures.unfold');if(m)m.click();await h.until(()=>document.getElementById('cut')&&/SUN/.test(document.getElementById('framework.window.processWorkpiece.measures').innerText),20000,'bars');await h.panel('Catalogue');await h.until(()=>h.find('Generic Saw — Cut'),30000,'catalogue row');return 'open'")
# placement
step("P0 locate Place capability on Generic Saw — Cut","window.__p0=h.steps();"+ARM+"return h.json(window.__p0)")
step("P1 click Place capability (real pointer)","return 'x'",pointer=PLACEB,settleMs=1500)
step("P2 armed, document untouched","const w=window.__w;await w.settle(()=>w.util()==='placeCapability',60000,'armed');h.ok(h.steps().n===window.__p0.n,'arming changed the document');h.ok(!w.prev(),'preview before hover');window.__hv=w.hover(w.pt(0.9,0.1),w.pt(0.5,0.55));return 'armed'")
step("P3 hover the workpiece (worldPointerMove)","return 'x'",input="(async()=>window.__hv)()",settleMs=2000)
step("P4 engagement preview appears with role cut","const w=window.__w;const p=await w.settle(()=>w.prev(),30000,'engagement preview');h.ok(Array.isArray(p)&&p.length>0,'preview empty');h.ok(p.every(x=>x.role==='cut'),'roles '+h.json(p.map(x=>x.role)));return h.json({items:p.length})")
step("P5 click the workpiece to commit","return 'commit'",pointer=CANVAS_C,settleMs=3000)
step("P6 exactly one Cut step, utility back to select, preview gone","const s=await h.stepsNow(s=>s.n===window.__p0.n+1,90000,'one placed step');const w=window.__w;await w.settle(()=>w.util()==='select',60000,'select, util stays '+w.util());await h.wait(1500);h.ok(h.steps().n===window.__p0.n+1,'more than one step');await h.panel('Artifact');await h.until(()=>w.steps().filter(x=>x==='Cut').length===1,20000,'one Cut row');h.ok(!w.prev(),'preview remains');return h.json({s,rows:w.steps()})",timeoutMs=150000,capture=True,minCanvasPixels=200)
# cancel
step("C0 re-arm placeCapability","await h.panel('Catalogue');await h.until(()=>h.find('Generic Saw — Cut'),30000,'catalogue row');window.__c0=h.steps();"+ARM+"return h.json(window.__c0)")
step("C1 click Place capability","return 'x'",pointer=PLACEB,settleMs=1500)
step("C2 armed, hover shows preview","const w=window.__w;await w.settle(()=>w.util()==='placeCapability',60000,'armed');window.__hv=w.hover(w.pt(0.9,0.1),w.pt(0.5,0.55));return 'armed'")
step("C2b hover","return 'x'",input="(async()=>window.__hv)()",settleMs=2000)
step("C3 preview present before Escape","const w=window.__w;await w.settle(()=>w.prev(),30000,'preview');return 'p'")
step("C4 Escape aborts the engagement (cancelTypedOperation)","return 'esc'",keys=["Escape"],settleMs=2500)
step("C5 utility back to select, document unchanged, preview gone","const w=window.__w;await w.settle(()=>w.util()==='select',60000,'select after Escape');await h.wait(1000);const s=h.steps();h.ok(s.n===window.__c0.n&&Math.abs(s.vol-window.__c0.vol)<1e-6,'document changed '+h.json(s));h.ok(!w.prev(),'preview still present');return h.json({s,util:w.util()})")
# engagement command line: typed value + submit
step("E0 record cursor","window.__e0=h.steps();h.ok(window.__e0.k===window.__e0.n,'cursor not at end '+h.json(window.__e0));return h.json(window.__e0)")
step("E0b open the window search (focus the command line)","return 'x'",pointer="(async()=>{const b=document.getElementById('framework.window.processWorkpiece.search.toggle');return window.__w.bpt(b)})()",settleMs=1500)
step("E1 type `back` and Enter (engagementInput then engagementSubmit)","return 'type'",keys=["b","a","c","k"],settleMs=1500)
step("E1d diagnose the search line before Enter","const i=document.querySelector('[data-slot=search] input')||document.activeElement;return h.json({tag:document.activeElement.tagName,id:document.activeElement.id,value:i&&i.value,ph:i&&i.getAttribute('aria-label'),popup:[...document.querySelectorAll('[role=option],[data-slot=search-possible]')].map(e=>e.innerText.trim()).slice(0,6),notices:h.notices()})")
step("E1e Enter submits","return 'enter'",keys=["Enter"],settleMs=3000)
step("E2 cursor moved one step back","const s=await h.stepsNow(s=>s.k===window.__e0.k-1&&s.n===window.__e0.n,60000,'cursor back');return h.json(s)",timeoutMs=90000)
step("E3 type `all` and Enter returns the cursor to the end","return 'type'",keys=["a","l","l","Enter"],settleMs=3000)
step("E4 cursor at end again","const s=await h.stepsNow(s=>s.k===window.__e0.n&&s.n===window.__e0.n,60000,'cursor all');return h.json(s)",timeoutMs=90000)
step("E5 type `drill` and Enter arms the drill utility","return 'type'",keys=["d","r","i","l","l","Enter"],settleMs=3000)
step("E6 utility is drill, then Escape returns to select","const w=window.__w;await w.settle(()=>w.util()==='drill',60000,'drill armed by typing');return w.util()")
step("E7 Escape","return 'esc'",keys=["Escape"],settleMs=2000)
step("E8 select again, document unchanged","const w=window.__w;await w.settle(()=>w.util()==='select',60000,'select');h.ok(h.steps().n===window.__e0.n,'document changed');return w.util()")
# utilities
for u,cap in (("Cut","cut"),("Drill","drill"),("Attach","attach")):
    UB="(async()=>{const w=window.__w;const b=document.getElementById('%s');if(!b)throw new Error('no utility button %s');return w.bpt(b)})()"%(cap,u)
    step("U-%s-1 click the %s utility button"%(u,u),"await h.panel('Artifact');window.__n0=h.steps().n;window.__lab0=window.__w.steps();return h.json({n:window.__n0,rows:window.__lab0})",pointer=UB,settleMs=1500)
    step("U-%s-2 utility armed"%u,"const w=window.__w;await w.settle(()=>w.util()==='%s',60000,'armed %s');return w.util()"%(cap,cap))
    step("U-%s-3 click the workpiece"%u,"return 'apply'",pointer=CANVAS_C,settleMs=3000)
    step("U-%s-4 exactly one new step with the %s label"%(u,u),"const s=await h.stepsNow(s=>s.n===window.__n0+1,90000,'one new step');await h.wait(1500);h.ok(h.steps().n===window.__n0+1,'more than one step');const w=window.__w;await w.settle(()=>w.util()==='select',60000,'utility returns to select after apply');await h.panel('Artifact');const l=await w.settle(()=>{const x=w.steps();return x.length===window.__n0+1?x:null},20000,'rows');const added=l.filter(x=>!window.__lab0.includes(x));h.ok(added.length===1&&added[0]==='%s','added rows '+h.json(added));return h.json({s,added,util:w.util()})"%u,timeoutMs=150000,capture=True,minCanvasPixels=200)
    step("U-%s-5 Escape back to select"%u,"return 'esc'",keys=["Escape"],settleMs=1500)
# face drag
step("F0 granularity face, record","await h.actions();await h.form('Set Granularity…');const ins=[...document.querySelectorAll('input[type=text],input:not([type])')].filter(i=>i.id!=='process3d-cursor');h.setInput(ins[0],'geometry');h.setInput(ins[1],'face');await h.wait(400);await h.exec();await h.wait(1500);window.__f0=h.steps();return h.json({s:window.__f0,notices:h.notices()})")
step("F1 click the workpiece face to select it","return 'pick'",pointer=CANVAS_C,settleMs=2500)
step("F2 a face is selected","const w=window.__w;const s=await w.settle(()=>{const x=w.sel();return x&&x.componentIds&&x.componentIds.length?x:null},30000,'face selected');return h.json({mode:s.selectionMode,ids:s.componentIds})")
step("F3 drag the selected face (real pointer)","const w=window.__w;window.__fd=w.drag(w.pt(0.5,0.5),w.pt(0.5,0.38),16);return 'drag'")
step("F3b perform face drag","return 'x'",input="(async()=>window.__fd)()",settleMs=3000)
step("F4 worldFaceDragEnd added exactly one push/pull step","const s=await h.stepsNow(s=>s.n===window.__f0.n+1,60000,'face drag step');await h.wait(1500);h.ok(h.steps().n===window.__f0.n+1,'more than one');return h.json({s,rows:window.__w.steps()})",timeoutMs=90000,capture=True,minCanvasPixels=200)
step("F5 restore granularity object","await h.actions();await h.form('Set Granularity…');const ins=[...document.querySelectorAll('input[type=text],input:not([type])')].filter(i=>i.id!=='process3d-cursor');h.setInput(ins[0],'geometry');h.setInput(ins[1],'object');await h.wait(400);await h.exec();await h.wait(1500);return 'ok'")
# hover channel
step("H0 clear selection and prepare hover","await h.actions();await h.click('Clear Selection');await h.wait(1500);const w=window.__w;window.__sel0=JSON.stringify(w.sel());window.__hv=w.hover(w.pt(0.9,0.1),w.pt(0.5,0.5));return window.__sel0")
step("H1 real pointer move over the workpiece","return 'x'",input="(async()=>window.__hv)()",settleMs=2000)
step("H2 hover channel publishes a hover target","const w=window.__w;const s=await w.settle(()=>{const x=w.sel();return x&&(x.hoverTarget||x.hoveredComponent)?x:null},20000,'hover target');return h.json({hoverTarget:s.hoverTarget,hoveredComponent:s.hoveredComponent})")
step("H3 move off the workpiece clears the hover","const w=window.__w;window.__hv=w.hover(w.pt(0.5,0.5),w.pt(0.97,0.03));return 'x'")
step("H3b move away","return 'x'",input="(async()=>window.__hv)()",settleMs=2000)
step("H4 hover cleared","const w=window.__w;const s=await w.settle(()=>{const x=w.sel();return x&&!x.hoverTarget&&!x.hoveredComponent?x:null},20000,'hover cleared');return 'cleared'")
# sun
SUNBTN="(async()=>{const e=document.getElementById('process-workpiece/process3d-measure-sun-enabled');if(!e)throw new Error('no sun toggle');return window.__w.bpt(e)})()"
step("S0 record sun","window.__sun0=window.__w.sun();return h.json(window.__sun0)")
step("S1 click the sun Enabled checkbox","return 'x'",pointer=SUNBTN,settleMs=1500)
step("S2 toggleSun flips the published sun state","const w=window.__w;const s=await w.settle(()=>{const x=w.sun();return x&&x.enabled!==window.__sun0.enabled?x:null},20000,'sun state flip');return h.json({before:window.__sun0.enabled,after:s.enabled})")
step("S3 click again","return 'x'",pointer=SUNBTN,settleMs=1500)
step("S4 sun restored","const w=window.__w;const s=await w.settle(()=>{const x=w.sun();return x&&x.enabled===window.__sun0.enabled?x:null},20000,'sun restore');return h.json(s)")
# camera
step("K0 camera before","window.__cam0=window.__w.cam();return h.json(window.__cam0)")
step("K1 prepare orbit drag","const w=window.__w;window.__drag=w.drag(w.pt(0.08,0.9),w.pt(0.30,0.8),14);return 'drag'")
step("K1b perform orbit drag","return 'x'",input="(async()=>window.__drag)()",settleMs=1500)
step("K2 the viewport camera moved","const w=window.__w;const c=await w.settle(()=>{const x=w.cam();return x&&JSON.stringify(x.position)!==JSON.stringify(window.__cam0.position)?x:null},20000,'camera moved');return h.json({before:window.__cam0.position,after:c.position})")
step("K3 prepare wheel zoom","const w=window.__w;window.__cam1=w.cam();const p=w.pt(0.5,0.5);window.__wheel=JSON.stringify([{type:'wheel',id:'wh',actions:[{type:'scroll',x:p[0],y:p[1],deltaX:0,deltaY:-300,duration:50}]}]);return 'wheel'")
step("K3b perform wheel","return 'x'",input="(async()=>window.__wheel)()",settleMs=1500)
step("K4 wheel changed the camera distance","const w=window.__w;const c=await w.settle(()=>{const x=w.cam();return x&&JSON.stringify(x.position)!==JSON.stringify(window.__cam1.position)?x:null},20000,'wheel zoom');const d=p=>Math.hypot(...p.map((v,i)=>v-window.__cam1.target[i]));h.ok(d(c.position)<d(window.__cam1.position),'wheel up did not move closer');return h.json({before:window.__cam1.position,after:c.position})")
# dropStep: reorder rows in the Artifact timeline by dragging
step("D0 open Artifact, record order","await h.panel('Artifact');const w=window.__w;await h.until(()=>w.steps().length>=4,20000,'rows');window.__ord0=w.steps();const els=w.stepEls();const a=els[0].getBoundingClientRect(),b=els[2].getBoundingClientRect();els[0].scrollIntoView({block:'center'});const a2=els[0].getBoundingClientRect(),b2=els[2].getBoundingClientRect();window.__dd=w.drag([Math.round(a2.x+20),Math.round(a2.y+a2.height/2)],[Math.round(b2.x+20),Math.round(b2.y+b2.height*0.8)],18);return h.json(window.__ord0)")
step("D1 drag the first step row below the third (real pointer)","return 'x'",input="(async()=>window.__dd)()",settleMs=3000)
step("D2 dropStep reordered the timeline, step count unchanged","const w=window.__w;const l=await w.settle(()=>{const x=w.steps();return h.json(x)!==h.json(window.__ord0)?x:null},30000,'order change');h.ok(l.length===window.__ord0.length,'count changed');h.ok(l[0]!==window.__ord0[0],'first row unchanged');return h.json({before:window.__ord0,after:l})")
save("process-actions-world.json")
