#!/usr/bin/env python3
"""🧲 Generate the dropStep browser scenario: reorder Artifact timeline rows with trusted pointer drags (drop below, then drop above)."""
import json
import runpy
from pathlib import Path

ticket = Path(__file__).resolve().parent
m = runpy.run_path(str(ticket / "gen-actions-machines.py"))
S, step, J = m["S"], m["step"], m["J"]
ORDER = ["Crosscut To Length", "Cut Lap Joint", "Drill Dowel Hole", "Insert Dowel"]
HELPERS = r"""window.__d={
mv(p,pause){return {type:'pointerMove',x:p[0],y:p[1],duration:pause||0}},
src(acts){return JSON.stringify([{type:'pointer',id:'mouse',parameters:{pointerType:'mouse'},actions:acts}])},
drag(a,b,n){const acts=[this.mv(a),{type:'pointerDown',button:0}];for(let i=1;i<=(n||12);i++)acts.push(this.mv([Math.round(a[0]+(b[0]-a[0])*i/(n||12)),Math.round(a[1]+(b[1]-a[1])*i/(n||12))],20));acts.push({type:'pointerUp',button:0});return this.src(acts)},
stepEls(){return [...document.querySelectorAll('[data-slot=tree-row-content]')].filter(r=>[...r.querySelectorAll('button')].some(b=>{const t=(b.getAttribute('aria-label')||b.innerText||'').trim();return /^(enabled|disabled)$/i.test(t)||/enable/i.test(t)})).map(r=>r.querySelector('[data-slot=tree-label]')).filter(Boolean)},
steps(){return this.stepEls().map(e=>window.__h.nm(e).replace(/ pending$/,''))},
async settle(fn,ms,what){const t=Date.now();let v;while(Date.now()-t<ms){try{v=fn()}catch(e){v=null}if(v)return v;await new Promise(r=>setTimeout(r,250))}throw new Error('timeout '+what)},
prepare(from,to,edge){const labels=this.stepEls(),row=labels[from].closest('[role=treeitem]'),target=labels[to].closest('[role=treeitem]');const handle=row&&row.querySelector('[data-slot=drag-handle]');const h=window.__h;h.ok(handle&&target,'step reorder grip or target missing');handle.scrollIntoView({block:'center'});const a=handle.getBoundingClientRect(),b=target.getBoundingClientRect();const start=[Math.round(a.x+a.width/2),Math.round(a.y+a.height/2)];const end=[Math.round(b.x+b.width/2),edge==='after'?Math.floor(b.bottom-2):Math.ceil(b.top+2)];h.ok(handle.contains(document.elementFromPoint(...start)),'step reorder grip is covered');h.ok(document.elementFromPoint(...end)?.closest('[role=treeitem]')===target,'step reorder target is covered');const events=new Set(),listeners=new AbortController();for(const type of ['dragstart','dragover','drop','dragend'])document.addEventListener(type,event=>{if(event.isTrusted)events.add(type)},{capture:true,signal:listeners.signal});window.__timelineDrag={order:this.steps(),handle,target,start,end,events,listeners,transport:'native'};window.__dd=this.drag(start,end,18);return window.__timelineDrag.order},
async fallback(){const h=window.__h,drag=window.__timelineDrag;drag.listeners.abort();if(drag.events.has('drop'))return 'native';h.ok(drag.events.has('dragstart')&&drag.events.has('dragover')&&!drag.events.has('dragend'),'pointer drag did not match the Firefox BiDi limitation');const transfer=new DataTransfer();const send=(kind,at,element)=>element.dispatchEvent(new DragEvent(kind,{bubbles:true,cancelable:true,clientX:at[0],clientY:at[1],dataTransfer:transfer}));send('dragstart',drag.start,drag.handle);h.ok(transfer.types.includes('application/x-semio-tree-row-reorder'),'row did not publish its reorder payload');h.ok(!send('dragover',drag.end,drag.target),'target did not accept the reorder hover');h.ok(!send('drop',drag.end,drag.target),'target did not accept the reorder drop');send('dragend',drag.end,drag.handle);drag.transport='dom-events';return drag.transport}};"""
S.clear()
m["wait"]()
step("DS0 demo loaded with the four timeline steps", "await h.actions();const before=await h.stepsNow(s=>s.k===4&&s.n===4&&Number.isFinite(s.vol)&&Math.abs(s.vol-0.174)<0.001,150000,'demo');" + HELPERS + "await h.panel('Artifact');const d=window.__d;await d.settle(()=>d.steps().length>=4,30000,'rows');h.ok(h.json(d.steps())===%s,'initial order '+h.json(d.steps()));window.__before=before;return h.json({before,order:d.steps()})" % J(json.dumps(ORDER, separators=(",", ":"))), timeoutMs=170000, capture=True, minCanvasPixels=200)
step("DS1 locate the grip of the first row and the lower edge of the third row", "return h.json(window.__d.prepare(0,2,'after'))")
step("DS2 drag the first step row below the third with pointer input", "return 'drag'", input="(async()=>window.__dd)()", settleMs=3000)
step("DS2f deliver HTML drag events when Firefox BiDi omits drop and dragend", "return await window.__d.fallback()", settleMs=500)
step("DS3 dropStep moved the first row below the third and left the document unchanged", """
const d=window.__d,drag=window.__timelineDrag;const [first,second,third,...rest]=drag.order;const expected=[second,third,first,...rest];
const order=await d.settle(()=>{const rows=d.steps();return h.json(rows)===h.json(expected)?rows:null},30000,'exact reordered timeline '+h.json(expected));
const s=await h.stepsNow(s=>s.n===window.__before.n&&Number.isFinite(s.vol)&&Math.abs(s.vol-window.__before.vol)<1e-4,60000,'same document');
window.__afterFirst=order;return h.json({before:drag.order,after:order,transport:drag.transport,s});""", timeoutMs=120000)
step("DS4 locate the grip of the third row and the upper edge of the first row", "return h.json(window.__d.prepare(2,0,'before'))")
step("DS5 drag the third step row above the first with pointer input", "return 'drag'", input="(async()=>window.__dd)()", settleMs=3000)
step("DS5f deliver HTML drag events when Firefox BiDi omits drop and dragend", "return await window.__d.fallback()", settleMs=500)
step("DS6 dropStep moved the third row above the first and restored the original order", """
const d=window.__d,drag=window.__timelineDrag;const [first,second,third,...rest]=drag.order;const expected=[third,first,second,...rest];
const order=await d.settle(()=>{const rows=d.steps();return h.json(rows)===h.json(expected)?rows:null},30000,'exact reordered timeline '+h.json(expected));
h.ok(h.json(order)===%s,'original order restored '+h.json(order));
const s=await h.stepsNow(s=>s.n===window.__before.n&&Number.isFinite(s.vol)&&Math.abs(s.vol-window.__before.vol)<1e-4,60000,'same document');
return h.json({before:drag.order,after:order,transport:drag.transport,s});""" % J(json.dumps(ORDER, separators=(",", ":"))), timeoutMs=120000, capture=True, minCanvasPixels=200)
m["save"]("process-actions-drop-step.json")
