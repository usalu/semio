#!/usr/bin/env python3
"""🚧 Generate the intelligent-constraints browser scenario: Circular Saw Plunge Groove on a 800 x 800 x 100 mm stock.

Rules of that capability (wood extension catalog): error `edgeDistance` placement >= 0.5 x slotLength (100 mm), warning `edgeDistanceRecommended`
placement >= 0.75 x slotLength (150 mm); stock height >= 2 x slotDepth (error) and >= 3 x slotDepth (warning). Stock-local edge distance of a
placement at (x, y) is min(400 - |x|, 400 - |y|) mm, so |x| > 300 mm is blocked, 250 < |x| <= 300 mm warns and |x| <= 250 mm is ok.
"""
import runpy
from pathlib import Path

ticket = Path(__file__).resolve().parent
m = runpy.run_path(str(ticket / "gen-actions-machines.py"))
S, step, J = m["S"], m["step"], m["J"]
load, en = m["load"], m["en"]
capability = next(c for machine in load("wood")[1] if en(machine["label"]) == "Circular Saw" for c in machine["capabilities"] if en(c["label"]) == "Plunge Groove")
DURATION = m["duration_text"](m["duration_seconds"](capability))
TOOL = m["tool_summary"](capability)
STOCK = (0.8, 0.8, 0.1)
MACHINE, CAP = "Circular Saw", "Plunge Groove"
BLOCKED = r"^Placement blocked: The position is too close to the stock edge and would break out\. \(needs ≥ 100mm, have -?\d+mm\)$"
WARNED = r"^Placement allowed with warning: The position is closer to the edge than recommended\. \(needs ≥ 150mm, have -?\d+mm\)$"
HELPERS = r"""window.__k={host:()=>document.querySelector('.semio-world-3d-host'),
rect(){return this.host().querySelector('canvas').getBoundingClientRect()},
free(fx,fy){const r=this.rect();const ok=(x,y)=>{if(x<=r.x||x>=r.right||y<=r.y||y>=r.bottom)return false;const e=document.elementFromPoint(x,y);return !!(e&&e.closest('.semio-world-3d-host'))};const cx=r.x+r.width*fx,cy=r.y+r.height*fy;for(let d=0;d<=Math.max(r.width,r.height);d+=16)for(let k=0;k<16;k++){const a=k*Math.PI/8,x=Math.round(cx+d*Math.cos(a)),y=Math.round(cy+d*Math.sin(a));if(ok(x,y))return [x,y]}throw new Error('no free host point near '+fx+','+fy)},
mv(p,pause){return {type:'pointerMove',x:p[0],y:p[1],duration:pause||0}},
src(acts){return JSON.stringify([{type:'pointer',id:'mouse',parameters:{pointerType:'mouse'},actions:acts}])},
sweep(from,to,n,pause){const a=this.free(from,0.5);const acts=[this.mv(a)];for(let i=1;i<=n;i++)acts.push(this.mv(this.free(from+(to-from)*i/n,0.5),pause));return this.src(acts)},
sample(){const e=this.host();const raw=e&&e.getAttribute('data-engagement-preview-json');let state=null,pos=null;if(raw){const items=JSON.parse(raw);if(items.length){state=items[0].state;const pts=items.flatMap(i=>[i.from,i.to]);pos=[0,1,2].map(a=>pts.reduce((s,p)=>s+p[a],0)/pts.length)}}const t=(document.body.innerText.match(/Placement (?:blocked|allowed with warning): [^\n]*/)||[null])[0];return {state,pos,status:t,ptr:window.__k.ptr}},
edge(pos){return Math.min(0.4-Math.abs(pos[0]),0.4-Math.abs(pos[1]))},
expect(pos){const e=this.edge(pos);return e<0.1?'blocked':e<0.15?'warning':'ok'},
log:[],ptr:null};
window.addEventListener('pointermove',e=>{if(e.isTrusted)window.__k.ptr=[Math.round(e.clientX),Math.round(e.clientY)]},true);
new MutationObserver(()=>{const s=window.__k.sample();const last=window.__k.log[window.__k.log.length-1];if(!last||JSON.stringify([last.state,last.status,last.pos])!==JSON.stringify([s.state,s.status,s.pos])){if(window.__k.log.length<2000)window.__k.log.push(s)}}).observe(document.body,{subtree:true,childList:true,characterData:true,attributes:true,attributeFilter:['data-engagement-preview-json']});"""

S.clear()
m["preamble"]("await h.stepsNow(s=>s.n===4,150000,'demo steps');return h.json(await window.__m.doc())")
m["load_stock"]("K1", "step", *STOCK)
step("K2 install %s through its Workshop row" % MACHINE, "const r=await window.__m.install(%s,%s);const inst=window.__m.installed();h.ok(inst.includes(%s),'installed list '+h.json(inst));return h.json([r,inst.length])" % (J(MACHINE), J(m["SECOF"][MACHINE]), J(MACHINE)), timeoutMs=90000)
step("K3 Catalogue row %s — %s is placeable and shows tool size and duration" % (MACHINE, CAP), """
await h.panel('Catalogue');await window.__m.openRoot();await h.until(()=>h.labels().some(l=>l.includes(' — ')),30000,'catalogue');await window.__m.expandCat(%s);
const lab=%s;const el=await h.until(()=>[...document.querySelectorAll('[data-slot=tree-label]')].find(e=>h.nm(e)===lab),30000,'unmarked row '+lab);
const row=el.closest('[data-slot=tree-row-content]');h.ok([...row.querySelectorAll('button')].some(b=>(b.getAttribute('aria-label')||b.innerText).trim()==='Place capability'),'Place capability offered');
const t=document.body.innerText.replace(/\\s+/g,' ');
for(const w of [%s,%s])h.ok(t.includes(w),'row text '+w+' in '+t.slice(0,900));
return lab;""" % (J(m["SECOF"][MACHINE]), J(MACHINE + " — " + CAP), J("Tool: " + TOOL), J("Duration " + DURATION)), timeoutMs=60000)
step("K4 Inspection of the machine lists the %s rule checklist with the placement rules pending" % CAP, """
await h.panel('Workshop');await h.until(()=>h.find(%s),30000,'row');h.find(%s).click();await h.wait(1200);await h.panel('Inspection');
const b=await h.until(()=>h.find(%s),20000,'capability section');b.click();
const want=['Rules: OK','Tool: '+%s,'Duration: '+%s,
'✓ OK: The remaining thickness below the tool is too small. (needs ≥ 40mm, have 100mm)',
'✓ OK: The remaining thickness below the tool is too small. (needs ≥ 60mm, have 100mm)',
'… Checked at placement: The position is too close to the stock edge and would break out.',
'… Checked at placement: The position is closer to the edge than recommended.'];
await h.until(()=>{const t=document.body.innerText.replace(/\\s+/g,' ');return want.every(w=>t.includes(w))},30000,'checklist '+h.json(want));
return 'ok';""" % (J(MACHINE), J(MACHINE), J(CAP.upper()), J(TOOL), J(DURATION)), timeoutMs=60000)
step("K5 arm %s — %s and observe the placement ghost" % (MACHINE, CAP), "window.__b=await window.__m.snap();await window.__m.arm(%s,%s,%s);"%(J(MACHINE),J(CAP),J(m["SECOF"][MACHINE]))+HELPERS+"return h.json(window.__b)", timeoutMs=90000)
step("K6 prepare the forward hover sweep across the stock", "window.__k.fwd=window.__k.sweep(0.5,0.9,80,120);return 'ready'")
step("K6b hover from the centre outwards", "return 'x'", input="(async()=>window.__k.fwd)()", settleMs=1500)
step("K7 prepare the backward hover sweep", "window.__k.bwd=window.__k.sweep(0.9,0.5,79,120);return 'ready'")
step("K7b hover from the edge back to the centre", "return 'x'", input="(async()=>window.__k.bwd)()", settleMs=1500)
step("K7-1 bisect the pointer towards an edge distance between 105 and 145 mm", "\nconst k=window.__k;const w=window.__w||(window.__w={lo:0.5,hi:0.6,f:null,done:false,last:null});\nif(w.f!==null&&!w.done){let v=null;for(let t=0;t<20;t++){await h.wait(250);v=k.sample();if(v.state&&v.pos&&JSON.stringify(v.pos)!==w.last)break}\nconst e=k.edge(v.pos)*1000;w.last=JSON.stringify(v.pos);if(v.state==='warning'&&v.status&&e>=105&&e<=145)w.done=true;else if(e>=125)w.lo=w.f;else w.hi=w.f}\nif(!w.done)w.f=(w.lo+w.hi)/2;\nw.fn=k.src([k.mv(k.free(w.f,0.5)),k.mv(k.free(w.f,0.5),300)]);return h.json({f:w.f,lo:w.lo,hi:w.hi,done:w.done})", input="(async()=>window.__w.fn)()", settleMs=1500, timeoutMs=60000)
step("K7-2 bisect the pointer towards an edge distance between 105 and 145 mm", "\nconst k=window.__k;const w=window.__w||(window.__w={lo:0.5,hi:0.6,f:null,done:false,last:null});\nif(w.f!==null&&!w.done){let v=null;for(let t=0;t<20;t++){await h.wait(250);v=k.sample();if(v.state&&v.pos&&JSON.stringify(v.pos)!==w.last)break}\nconst e=k.edge(v.pos)*1000;w.last=JSON.stringify(v.pos);if(v.state==='warning'&&v.status&&e>=105&&e<=145)w.done=true;else if(e>=125)w.lo=w.f;else w.hi=w.f}\nif(!w.done)w.f=(w.lo+w.hi)/2;\nw.fn=k.src([k.mv(k.free(w.f,0.5)),k.mv(k.free(w.f,0.5),300)]);return h.json({f:w.f,lo:w.lo,hi:w.hi,done:w.done})", input="(async()=>window.__w.fn)()", settleMs=1500, timeoutMs=60000)
step("K7-3 bisect the pointer towards an edge distance between 105 and 145 mm", "\nconst k=window.__k;const w=window.__w||(window.__w={lo:0.5,hi:0.6,f:null,done:false,last:null});\nif(w.f!==null&&!w.done){let v=null;for(let t=0;t<20;t++){await h.wait(250);v=k.sample();if(v.state&&v.pos&&JSON.stringify(v.pos)!==w.last)break}\nconst e=k.edge(v.pos)*1000;w.last=JSON.stringify(v.pos);if(v.state==='warning'&&v.status&&e>=105&&e<=145)w.done=true;else if(e>=125)w.lo=w.f;else w.hi=w.f}\nif(!w.done)w.f=(w.lo+w.hi)/2;\nw.fn=k.src([k.mv(k.free(w.f,0.5)),k.mv(k.free(w.f,0.5),300)]);return h.json({f:w.f,lo:w.lo,hi:w.hi,done:w.done})", input="(async()=>window.__w.fn)()", settleMs=1500, timeoutMs=60000)
step("K7-4 bisect the pointer towards an edge distance between 105 and 145 mm", "\nconst k=window.__k;const w=window.__w||(window.__w={lo:0.5,hi:0.6,f:null,done:false,last:null});\nif(w.f!==null&&!w.done){let v=null;for(let t=0;t<20;t++){await h.wait(250);v=k.sample();if(v.state&&v.pos&&JSON.stringify(v.pos)!==w.last)break}\nconst e=k.edge(v.pos)*1000;w.last=JSON.stringify(v.pos);if(v.state==='warning'&&v.status&&e>=105&&e<=145)w.done=true;else if(e>=125)w.lo=w.f;else w.hi=w.f}\nif(!w.done)w.f=(w.lo+w.hi)/2;\nw.fn=k.src([k.mv(k.free(w.f,0.5)),k.mv(k.free(w.f,0.5),300)]);return h.json({f:w.f,lo:w.lo,hi:w.hi,done:w.done})", input="(async()=>window.__w.fn)()", settleMs=1500, timeoutMs=60000)
step("K7-5 bisect the pointer towards an edge distance between 105 and 145 mm", "\nconst k=window.__k;const w=window.__w||(window.__w={lo:0.5,hi:0.6,f:null,done:false,last:null});\nif(w.f!==null&&!w.done){let v=null;for(let t=0;t<20;t++){await h.wait(250);v=k.sample();if(v.state&&v.pos&&JSON.stringify(v.pos)!==w.last)break}\nconst e=k.edge(v.pos)*1000;w.last=JSON.stringify(v.pos);if(v.state==='warning'&&v.status&&e>=105&&e<=145)w.done=true;else if(e>=125)w.lo=w.f;else w.hi=w.f}\nif(!w.done)w.f=(w.lo+w.hi)/2;\nw.fn=k.src([k.mv(k.free(w.f,0.5)),k.mv(k.free(w.f,0.5),300)]);return h.json({f:w.f,lo:w.lo,hi:w.hi,done:w.done})", input="(async()=>window.__w.fn)()", settleMs=1500, timeoutMs=60000)
step("K7-6 bisect the pointer towards an edge distance between 105 and 145 mm", "\nconst k=window.__k;const w=window.__w||(window.__w={lo:0.5,hi:0.6,f:null,done:false,last:null});\nif(w.f!==null&&!w.done){let v=null;for(let t=0;t<20;t++){await h.wait(250);v=k.sample();if(v.state&&v.pos&&JSON.stringify(v.pos)!==w.last)break}\nconst e=k.edge(v.pos)*1000;w.last=JSON.stringify(v.pos);if(v.state==='warning'&&v.status&&e>=105&&e<=145)w.done=true;else if(e>=125)w.lo=w.f;else w.hi=w.f}\nif(!w.done)w.f=(w.lo+w.hi)/2;\nw.fn=k.src([k.mv(k.free(w.f,0.5)),k.mv(k.free(w.f,0.5),300)]);return h.json({f:w.f,lo:w.lo,hi:w.hi,done:w.done})", input="(async()=>window.__w.fn)()", settleMs=1500, timeoutMs=60000)
step("K7-7 bisect the pointer towards an edge distance between 105 and 145 mm", "\nconst k=window.__k;const w=window.__w||(window.__w={lo:0.5,hi:0.6,f:null,done:false,last:null});\nif(w.f!==null&&!w.done){let v=null;for(let t=0;t<20;t++){await h.wait(250);v=k.sample();if(v.state&&v.pos&&JSON.stringify(v.pos)!==w.last)break}\nconst e=k.edge(v.pos)*1000;w.last=JSON.stringify(v.pos);if(v.state==='warning'&&v.status&&e>=105&&e<=145)w.done=true;else if(e>=125)w.lo=w.f;else w.hi=w.f}\nif(!w.done)w.f=(w.lo+w.hi)/2;\nw.fn=k.src([k.mv(k.free(w.f,0.5)),k.mv(k.free(w.f,0.5),300)]);return h.json({f:w.f,lo:w.lo,hi:w.hi,done:w.done})", input="(async()=>window.__w.fn)()", settleMs=1500, timeoutMs=60000)
step("K7-8 bisect the pointer towards an edge distance between 105 and 145 mm", "\nconst k=window.__k;const w=window.__w||(window.__w={lo:0.5,hi:0.6,f:null,done:false,last:null});\nif(w.f!==null&&!w.done){let v=null;for(let t=0;t<20;t++){await h.wait(250);v=k.sample();if(v.state&&v.pos&&JSON.stringify(v.pos)!==w.last)break}\nconst e=k.edge(v.pos)*1000;w.last=JSON.stringify(v.pos);if(v.state==='warning'&&v.status&&e>=105&&e<=145)w.done=true;else if(e>=125)w.lo=w.f;else w.hi=w.f}\nif(!w.done)w.f=(w.lo+w.hi)/2;\nw.fn=k.src([k.mv(k.free(w.f,0.5)),k.mv(k.free(w.f,0.5),300)]);return h.json({f:w.f,lo:w.lo,hi:w.hi,done:w.done})", input="(async()=>window.__w.fn)()", settleMs=1500, timeoutMs=60000)
step("K7-9 bisect the pointer towards an edge distance between 105 and 145 mm", "\nconst k=window.__k;const w=window.__w||(window.__w={lo:0.5,hi:0.6,f:null,done:false,last:null});\nif(w.f!==null&&!w.done){let v=null;for(let t=0;t<20;t++){await h.wait(250);v=k.sample();if(v.state&&v.pos&&JSON.stringify(v.pos)!==w.last)break}\nconst e=k.edge(v.pos)*1000;w.last=JSON.stringify(v.pos);if(v.state==='warning'&&v.status&&e>=105&&e<=145)w.done=true;else if(e>=125)w.lo=w.f;else w.hi=w.f}\nif(!w.done)w.f=(w.lo+w.hi)/2;\nw.fn=k.src([k.mv(k.free(w.f,0.5)),k.mv(k.free(w.f,0.5),300)]);return h.json({f:w.f,lo:w.lo,hi:w.hi,done:w.done})", input="(async()=>window.__w.fn)()", settleMs=1500, timeoutMs=60000)
step("K7e the ghost showed the warning state with its status line", "const k=window.__k;await h.until(()=>k.log.some(x=>x.state==='warning'&&x.status),30000,'warning ghost '+h.json(k.log.map(x=>x.state)));return h.json(window.__w)", timeoutMs=60000)
step("K8 ghost states follow the rules and the status line names the failed rule", """
const k=window.__k,seen=k.log.filter(x=>x.state&&x.pos);
h.ok(seen.length>=3,'preview samples '+seen.length);
const near=(e,t)=>Math.abs(e*1000-t)<3;
for(const x of seen){const e=k.edge(x.pos);if(near(e,100)||near(e,150))continue;h.ok(x.state===k.expect(x.pos),'state '+x.state+' at '+h.json(x.pos.map(v=>Math.round(v*1000)))+' expected '+k.expect(x.pos))}
const states=new Set(seen.map(x=>x.state));for(const s of ['ok','warning','blocked'])h.ok(states.has(s),'state '+s+' never observed; saw '+h.json([...states]));
const blocked=new RegExp(%s),warned=new RegExp(%s);
const texts=[...new Set(k.log.map(x=>x.status).filter(Boolean))];
h.ok(texts.length>0&&texts.every(t=>blocked.test(t)||warned.test(t)),'unexpected status texts '+h.json(texts));
h.ok(texts.some(t=>blocked.test(t)),'no blocked status text '+h.json(texts));h.ok(texts.some(t=>warned.test(t)),'no warning status text '+h.json(texts));
const s=h.steps();h.ok(s.n===window.__b.n&&Math.abs(s.vol-window.__b.vol)<=1e-9*Math.max(1,window.__b.vol),'hovering changed the document '+h.json(s));
return h.json({samples:seen.length,states:[...states],texts});""" % (J(BLOCKED), J(WARNED)), timeoutMs=60000)
step("K9 click a blocked position: nothing is committed", """
const k=window.__k;const bl=k.log.filter(x=>x.state==='blocked'&&x.ptr);h.ok(bl.length,'no blocked sample with a pointer');
window.__blockedAt=bl[Math.floor(bl.length/2)].ptr;return h.json(window.__blockedAt);""")
step("K9b click at the blocked position", "return 'x'", pointer="(async()=>JSON.stringify(window.__blockedAt))()", settleMs=2500)
step("K9c the blocked click did not add a step and the placement utility is released", """
await h.until(()=>window.__m.util()==='select',20000,'utility released '+window.__m.util());await h.wait(1500);
const s=h.steps();h.ok(s.n===window.__b.n&&Math.abs(s.vol-window.__b.vol)<=1e-9*Math.max(1,window.__b.vol),'blocked click changed the document '+h.json([window.__b,s]));return h.json(s);""", timeoutMs=60000)
step("K10 re-arm the capability", "await window.__m.arm(%s,%s,%s);window.__k.ok=window.__k.src([window.__k.mv(window.__k.free(0.9,0.9)),window.__k.mv(window.__k.free(0.5,0.5),80),window.__k.mv(window.__k.free(0.55,0.5),400),window.__k.mv(window.__k.free(0.5,0.5),400),window.__k.mv(window.__k.free(0.45,0.5),400),window.__k.mv(window.__k.free(0.5,0.5),400)]);window.__k.log.length=0;return 'armed'" % (J(MACHINE), J(CAP), J(m["SECOF"][MACHINE])), timeoutMs=90000)
step("K10b hover the stock centre", "return 'x'", input="(async()=>window.__k.ok)()", settleMs=2000)
step("K11 the centre placement is ok: ghost state ok and no status line", """
const k=window.__k;const s=await h.until(()=>{const x=k.sample();return x.state&&x.state==='ok'?x:null},120000,'preview at the centre');
h.ok(s.state==='ok','state at the centre '+h.json(s));h.ok(k.expect(s.pos)==='ok','centre position '+h.json(s.pos));
h.ok(!/Placement (blocked|allowed with warning)/.test(document.body.innerText),'status line at an ok placement');return h.json(s);""", timeoutMs=150000)
step("K11b click the centre to commit", "return 'x'", pointer="(async()=>JSON.stringify(window.__k.free(0.5,0.5)))()", settleMs=3500)
step("K12 exactly one groove step is added and the volume does not grow", """
const b=window.__b;const a=await h.stepsNow(s=>s.n===b.n+1&&Number.isFinite(s.vol)&&s.vol<=b.vol,90000,'one placed step with a successful preview');
await h.until(()=>window.__m.util()==='select',20000,'utility back to select');return h.json({before:b,after:a});""", timeoutMs=120000, capture=True, minCanvasPixels=100)
step("K13 Inspection of the new step shows the OK verdict, tool size, duration and passed placement rules", """
await h.panel('Artifact');const row=await h.until(()=>h.rowStart(%s),30000,'step row');row.click();await h.wait(1500);await h.panel('Inspection');
await h.until(()=>/Capability/.test(document.body.innerText),20000,'inspection fields');
const t=document.body.innerText.replace(/\\s+/g,' ');
for(const re of [/Machine:? Circular Saw/,/Capability:? Plunge Groove/,/Rules:? OK/,%s,%s,/✓ OK: The position is too close to the stock edge and would break out\\. \\(needs ≥ 100mm, have \\d+mm\\)/,/✓ OK: The position is closer to the edge than recommended\\. \\(needs ≥ 150mm, have \\d+mm\\)/])h.ok(re.test(t),'inspection '+re+' :: '+t.slice(0,900));
return 'ok';""" % (J(CAP), "/Tool:? " + TOOL.replace(".", "\\.") + "/", "/Duration:? " + DURATION + "/"), timeoutMs=60000)
m["save"]("process-actions-constraints.json")
