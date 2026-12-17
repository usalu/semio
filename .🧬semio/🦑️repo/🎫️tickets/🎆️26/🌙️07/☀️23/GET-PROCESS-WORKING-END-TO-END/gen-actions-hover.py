#!/usr/bin/env python3
"""⏱️ Generate the M4 browser scenario `hover`: hovering an armed Generic Saw Cut across the workpiece stays interactive (native twin: `🧪️tests/⏱️placement-latency`).

Bounds are wall-clock and deliberately loose (shared CI machines): the ghost settles within SETTLE_MS of the last pointer move, no frame gap exceeds FRAME_MS, no long task exceeds LONG_MS and the document is untouched.
"""
import runpy
from pathlib import Path

ticket = Path(__file__).resolve().parent
m = runpy.run_path(str(ticket / "gen-actions-machines.py"))
S, step, J = m["S"], m["step"], m["J"]
MOVES, SETTLE_MS, FRAME_MS, LONG_MS = 40, 2500, 1500, 1500
HELPERS = r"""window.__l={moves:[],ghost:[],gap:0,long:0,stop:false,host:()=>document.querySelector('.semio-world-3d-host'),
rect(){return this.host().querySelector('canvas').getBoundingClientRect()},
free(fx,fy){const r=this.rect();const ok=(x,y)=>{if(x<=r.x||x>=r.right||y<=r.y||y>=r.bottom)return false;const e=document.elementFromPoint(x,y);return !!(e&&e.closest('.semio-world-3d-host'))};const cx=r.x+r.width*fx,cy=r.y+r.height*fy;for(let d=0;d<=Math.max(r.width,r.height);d+=16)for(let k=0;k<16;k++){const a=k*Math.PI/8,x=Math.round(cx+d*Math.cos(a)),y=Math.round(cy+d*Math.sin(a));if(ok(x,y))return [x,y]}throw new Error('no free host point')},
src(n){const acts=[];const a=this.free(0.35,0.5);acts.push({type:'pointerMove',x:a[0],y:a[1],duration:0});for(let i=1;i<=n;i++){const p=this.free(0.35+0.3*i/n,0.5);acts.push({type:'pointerMove',x:p[0],y:p[1],duration:0})}return JSON.stringify([{type:'pointer',id:'mouse',parameters:{pointerType:'mouse'},actions:acts}])}};
window.addEventListener('pointermove',e=>{if(e.isTrusted)window.__l.moves.push(performance.now())},true);
new MutationObserver(()=>window.__l.ghost.push(performance.now())).observe(window.__l.host(),{attributes:true,attributeFilter:['data-engagement-preview-json']});
try{new PerformanceObserver(l=>{for(const e of l.getEntries())window.__l.long=Math.max(window.__l.long,e.duration)}).observe({entryTypes:['longtask']})}catch(e){}
(function frame(prev){requestAnimationFrame(t=>{if(prev&&window.__l.moves.length)window.__l.gap=Math.max(window.__l.gap,t-prev);if(!window.__l.stop)frame(t)})})(0);"""
S.clear()
m["preamble"]("await h.stepsNow(s=>s.n===4,150000,'demo steps');return h.json(await window.__m.doc())")
step("H1 arm Generic Saw — Cut and install the latency probes", "window.__b=await window.__m.snap();await window.__m.arm('Generic Saw','Cut','none');" + HELPERS + "h.ok(window.__m.util()==='placeCapability','not armed '+window.__m.util());return h.json(window.__b)", timeoutMs=90000)
step("H2 prepare a %d-move hover sweep across the workpiece" % MOVES, "window.__l.sweep=window.__l.src(%d);window.__l.moves.length=0;window.__l.ghost.length=0;window.__l.gap=0;window.__l.long=0;return 'ready'" % MOVES)
step("H2b hover without pauses", "return 'x'", input="(async()=>window.__l.sweep)()", settleMs=500)
step("H3 the preview keeps up: ghost settles, frames and tasks stay short", """
const l=window.__l;await h.until(()=>l.moves.length>=%(moves)d*0.75,30000,'pointer moves seen '+l.moves.length);
await h.until(()=>l.ghost.length>0&&performance.now()-l.ghost[l.ghost.length-1]>600,30000,'ghost quiet');
const lastMove=l.moves[l.moves.length-1],lastGhost=l.ghost[l.ghost.length-1];const settle=Math.max(0,lastGhost-lastMove);
const o={moves:l.moves.length,ghostUpdates:l.ghost.length,settleMs:Math.round(settle),maxFrameGapMs:Math.round(l.gap),maxLongTaskMs:Math.round(l.long)};
h.ok(o.ghostUpdates>0,'no ghost update '+h.json(o));h.ok(settle<=%(settle)d,'ghost lagged the pointer '+h.json(o));h.ok(l.gap<=%(frame)d,'frame gap '+h.json(o));h.ok(l.long<=%(long)d,'long task '+h.json(o));
return h.json(o);""" % {"moves": MOVES, "settle": SETTLE_MS, "frame": FRAME_MS, "long": LONG_MS}, timeoutMs=90000)
step("H4 hovering committed nothing", "window.__l.stop=true;const s=h.steps();h.ok(s.n===window.__b.n&&Math.abs(s.vol-window.__b.vol)<=1e-9*Math.max(1,window.__b.vol),'hovering changed the document '+h.json([window.__b,s]));return h.json(s)")
step("H5 release the armed placement", "return String(window.__m.util())", keys=["Escape"], settleMs=1000)
step("H5b the select utility is active again", "await h.until(()=>window.__m.util()==='select',20000,'utility '+window.__m.util());return 'select'")
m["save"]("process-actions-hover.json")
