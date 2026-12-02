exec(open('actions-lib.py').read())
wait()
W=r"""window.__w={host:()=>document.querySelector('.semio-world-3d-host'),j(k){const e=this.host();const v=e&&e.dataset[k];return v?JSON.parse(v):null},sel(){return this.j('selectionJson')},prev(){return this.j('engagementPreviewJson')},cam(){return this.j('viewportCameraJson')},sun(){return this.j('sunJson')},inter(){return this.j('interactionJson')},util(){const s=this.sel();return s&&s.activeUtility},
rect(){const r=this.host().querySelector('canvas').getBoundingClientRect();return r},pt(fx,fy){const r=this.rect();return [Math.round(r.x+r.width*fx),Math.round(r.y+r.height*fy)]},
free(fx,fy){const r=this.rect();const ok=(x,y)=>{if(x<=r.x||x>=r.right||y<=r.y||y>=r.bottom)return false;const e=document.elementFromPoint(x,y);return !!(e&&e.closest('.semio-world-3d-host'))};const cx=r.x+r.width*fx,cy=r.y+r.height*fy;for(let d=0;d<=Math.max(r.width,r.height);d+=16)for(let k=0;k<16;k++){const a=k*Math.PI/8,x=Math.round(cx+d*Math.cos(a)),y=Math.round(cy+d*Math.sin(a));if(ok(x,y))return [x,y]}throw new Error('no free host point near '+fx+','+fy)},
mv(p,pause){return {type:'pointerMove',x:p[0],y:p[1],duration:pause||0}},
src(acts){return JSON.stringify([{type:'pointer',id:'mouse',parameters:{pointerType:'mouse'},actions:acts}])},
drag(a,b,n){const acts=[this.mv(a),{type:'pointerDown',button:0}];for(let i=1;i<=(n||12);i++)acts.push(this.mv([Math.round(a[0]+(b[0]-a[0])*i/(n||12)),Math.round(a[1]+(b[1]-a[1])*i/(n||12))],20));acts.push({type:'pointerUp',button:0});return this.src(acts)},
hover(a,b){return this.src([this.mv(a),this.mv(b,60),this.mv([b[0]+2,b[1]+1],60),this.mv(b,60)])},
btn(label){return [...document.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')||'').trim()===label)},
bpt(el){el.scrollIntoView({block:'center'});const r=el.getBoundingClientRect();return JSON.stringify([r.x+r.width/2,r.y+r.height/2])},
async settle(fn,ms,what){const t=Date.now();let v;while(Date.now()-t<ms){try{v=fn()}catch(e){v=null}if(v)return v;await new Promise(r=>setTimeout(r,250))}throw new Error('timeout '+what)},
stepEls(){return [...document.querySelectorAll('[data-slot=tree-row-content]')].filter(r=>[...r.querySelectorAll('button')].some(b=>{const t=(b.getAttribute('aria-label')||b.innerText||'').trim();return /^(enabled|disabled)$/i.test(t)||/enable/i.test(t)})).map(r=>r.querySelector('[data-slot=tree-label]')).filter(Boolean)},
steps(){return this.stepEls().map(e=>window.__h.nm(e).replace(/ pending$/,''))}};"""

LOAD="await h.actions();await h.stepsNow(s=>s.n===4,150000,'demo');"
CANVAS_C="(async()=>{const p=window.__w.pt(0.5,0.5);const e=document.elementFromPoint(p[0],p[1]);if(!e||!e.closest('.semio-world-3d-host'))throw new Error('workpiece point covered by '+(e?e.tagName+'#'+e.id+'.'+String(e.className).slice(0,60):'nothing'));return JSON.stringify(p)})()"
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
# utilities
for u,cap in (("Cut","cut"),):
    UB="(async()=>{const w=window.__w;const b=document.getElementById('%s');if(!b)throw new Error('no utility button %s');return w.bpt(b)})()"%(cap,u)
    step("U-%s-1 click the %s utility button"%(u,u),"await h.panel('Artifact');window.__n0=h.steps().n;window.__lab0=window.__w.steps();return h.json({n:window.__n0,rows:window.__lab0})",pointer=UB,settleMs=1500)
    step("U-%s-2 utility armed"%u,"const w=window.__w;await w.settle(()=>w.util()==='%s',60000,'armed %s');return w.util()"%(cap,cap))
    step("U-%s-3 click the workpiece"%u,"return 'apply'",pointer=CANVAS_C,settleMs=3000)
    step("U-%s-4 exactly one new step with the %s label"%(u,u),"const s=await h.stepsNow(s=>s.n===window.__n0+1,90000,'one new step');await h.wait(1500);h.ok(h.steps().n===window.__n0+1,'more than one step');const w=window.__w;await w.settle(()=>w.util()==='select',60000,'utility returns to select after apply');await h.panel('Artifact');const l=await w.settle(()=>{const x=w.steps();return x.length===window.__n0+1?x:null},20000,'rows');const rest=[...window.__lab0];const added=l.filter(x=>{const i=rest.indexOf(x);if(i>=0){rest.splice(i,1);return false}return true});h.ok(added.length===1&&added[0]==='%s','added rows '+h.json(added));return h.json({s,added,util:w.util()})"%u,timeoutMs=150000,capture=True,minCanvasPixels=200)
    step("U-%s-5 Escape back to select"%u,"return 'esc'",keys=["Escape"],settleMs=1500)
step("WU dump utility timeline and worker effect messages","return h.json({utl:window.__utl,msgs:window.__wmsg,notice:window.__notice,now:Date.now()})")
save("process-actions-wu.json")
