exec(open('actions-lib.py').read())
wait()
W=r"""window.__w={host:()=>document.querySelector('.semio-world-3d-host'),j(k){const e=this.host();const v=e&&e.dataset[k];return v?JSON.parse(v):null},sel(){return this.j('selectionJson')},prev(){return this.j('engagementPreviewJson')},cam(){return this.j('viewportCameraJson')},sun(){return this.j('sunJson')},inter(){return this.j('interactionJson')},util(){const s=this.sel();return s&&s.activeUtility},
rect(){const r=this.host().querySelector('canvas').getBoundingClientRect();return r},pt(fx,fy){const r=this.rect();return [Math.round(r.x+r.width*fx),Math.round(r.y+r.height*fy)]},
free(fx,fy){const r=this.rect();const ok=(x,y)=>{if(x<=r.x||x>=r.right||y<=r.y||y>=r.bottom)return false;const e=document.elementFromPoint(x,y);return !!(e&&e.closest('.semio-world-3d-host'))};const cx=r.x+r.width*fx,cy=r.y+r.height*fy;for(let d=0;d<=Math.max(r.width,r.height);d+=16)for(let k=0;k<16;k++){const a=k*Math.PI/8,x=Math.round(cx+d*Math.cos(a)),y=Math.round(cy+d*Math.sin(a));if(ok(x,y))return [x,y]}throw new Error('no free host point near '+fx+','+fy)},
mv(p,pause){return {type:'pointerMove',x:p[0],y:p[1],duration:pause||0}},
src(acts){return JSON.stringify([{type:'pointer',id:'mouse',parameters:{pointerType:'mouse'},actions:acts}])},
drag(a,b,n,button=0){const acts=[this.mv(a),{type:'pointerDown',button}];for(let i=1;i<=(n||12);i++)acts.push(this.mv([Math.round(a[0]+(b[0]-a[0])*i/(n||12)),Math.round(a[1]+(b[1]-a[1])*i/(n||12))],20));acts.push({type:'pointerUp',button});return this.src(acts)},
hover(a,b){return this.src([this.mv(a),this.mv(b,60),this.mv([b[0]+2,b[1]+1],60),this.mv(b,60)])},
btn(label){return [...document.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')||'').trim()===label)},
bpt(el){el.scrollIntoView({block:'center'});const r=el.getBoundingClientRect();return JSON.stringify([r.x+r.width/2,r.y+r.height/2])},
async settle(fn,ms,what){const t=Date.now();let v;while(Date.now()-t<ms){try{v=fn()}catch(e){v=null}if(v)return v;await new Promise(r=>setTimeout(r,250))}throw new Error('timeout '+what)},
stepEls(){return [...document.querySelectorAll('[data-slot=tree-row-content]')].filter(r=>[...r.querySelectorAll('button')].some(b=>{const t=(b.getAttribute('aria-label')||b.innerText||'').trim();return /^(enabled|disabled)$/i.test(t)||/enable/i.test(t)})).map(r=>r.querySelector('[data-slot=tree-label]')).filter(Boolean)},
steps(){return this.stepEls().map(e=>window.__h.nm(e).replace(/ pending$/,''))}};"""

LOAD="await h.actions();await h.stepsNow(s=>s.n===4&&Number.isFinite(s.vol)&&s.vol>=0&&Math.abs(s.vol-0.174)<0.001,150000,'demo');"
CANVAS_C="(async()=>{const p=window.__w.pt(0.5,0.5);const e=document.elementFromPoint(p[0],p[1]);if(!e||!e.closest('.semio-world-3d-host'))throw new Error('workpiece point covered by '+(e?e.tagName+'#'+e.id+'.'+String(e.className).slice(0,60):'nothing'));return JSON.stringify(p)})()"
PLACEB="(async()=>window.__pc)()"
ARM="const row=h.find('Generic Saw — Cut').closest('[data-slot=tree-row-content]');const b=[...row.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')||b.innerText).trim()==='Place capability');if(!b)throw new Error('no Place capability button');window.__pc=window.__w.bpt(b);"
step("W0 demo loaded; world host publishes camera, sun, selection",LOAD+W+"const w=window.__w;await w.settle(()=>w.host()&&w.cam()&&w.sun(),60000,'world host data');await h.panel('Artifact');await h.until(()=>h.find('Cut Lap Joint'),30000,'rows');window.__d0={s:h.steps(),cam:w.cam(),sun:w.sun(),util:w.util(),rows:w.steps()};h.ok(w.util()==='select','initial utility '+w.util());h.ok(w.steps().length===4,'rows '+h.json(w.steps()));return h.json(window.__d0)",timeoutMs=300000,capture=True,minCanvasPixels=200)
step("W0b unfold window options and utility bar","const u=document.getElementById('framework.window.processWorkpiece.utilityBar.unfold');if(u&&!document.getElementById('cut'))u.click();const m=document.getElementById('framework.window.processWorkpiece.measures.unfold');if(m)m.click();await h.until(()=>document.getElementById('cut')&&/SUN/.test(document.getElementById('framework.window.processWorkpiece.measures').innerText),20000,'bars');await h.panel('Catalogue');await h.until(()=>h.find('Generic Saw — Cut'),30000,'catalogue row');return 'open'")
# placement
step("P0 locate Place capability on Generic Saw — Cut","window.__p0=h.steps();"+ARM+"return h.json(window.__p0)")
step("P1 click Place capability (real pointer)","return 'x'",pointer=PLACEB,settleMs=1500)
step("P2 armed, document untouched","const w=window.__w;await w.settle(()=>w.util()==='placeCapability',60000,'armed');const s=h.steps();h.ok(Number.isFinite(s?.vol)&&s.n===window.__p0.n&&Math.abs(s.vol-window.__p0.vol)<1e-6,'arming changed the document');h.ok(!w.prev(),'preview before hover');window.__hv=w.hover(w.pt(0.9,0.1),w.pt(0.5,0.55));return 'armed'")
step("P3 hover the workpiece (worldPointerMove)","return 'x'",input="(async()=>window.__hv)()",settleMs=2000)
step("P4 engagement preview appears with role cut","const w=window.__w;const p=await w.settle(()=>w.prev(),30000,'engagement preview');h.ok(Array.isArray(p)&&p.length>0,'preview empty');h.ok(p.every(x=>x.role==='cut'),'roles '+h.json(p.map(x=>x.role)));return h.json({items:p.length})")
step("P5 click the workpiece to commit","return 'commit'",pointer=CANVAS_C,settleMs=3000)
step("P6 exactly one Cut step, utility back to select, preview gone","const s=await h.stepsNow(s=>s.n===window.__p0.n+1&&Number.isFinite(s.vol)&&s.vol>=0,90000,'one placed step');const w=window.__w;await w.settle(()=>w.util()==='select',60000,'select, util stays '+w.util());await h.wait(1500);const latest=h.steps();h.ok(Number.isFinite(latest?.vol)&&latest.vol>=0&&latest.n===window.__p0.n+1,'expected one step with a successful preview '+h.json(latest));await h.panel('Artifact');await h.until(()=>w.steps().filter(x=>x==='Cut').length===1,20000,'one Cut row');h.ok(!w.prev(),'preview remains');return h.json({s,rows:w.steps()})",timeoutMs=200000,capture=True,minCanvasPixels=200)
# cancel
step("C0 re-arm placeCapability","await h.panel('Catalogue');await h.until(()=>h.find('Generic Saw — Cut'),30000,'catalogue row');window.__c0=h.steps();"+ARM+"return h.json(window.__c0)")
step("C1 click Place capability","return 'x'",pointer=PLACEB,settleMs=1500)
step("C2 armed, hover shows preview","const w=window.__w;await w.settle(()=>w.util()==='placeCapability',60000,'armed');window.__hv=w.hover(w.pt(0.9,0.1),w.pt(0.5,0.55));return 'armed'")
step("C2b hover","return 'x'",input="(async()=>window.__hv)()",settleMs=2000)
step("C3 preview present before Escape","const w=window.__w;await w.settle(()=>w.prev(),30000,'preview');return 'p'")
step("C4 Escape aborts the engagement (cancelTypedOperation)","return 'esc'",keys=["Escape"],settleMs=2500)
step("C5 utility back to select, document unchanged, preview gone","const w=window.__w;await w.settle(()=>w.util()==='select',60000,'select after Escape');await h.wait(1000);const s=h.steps();h.ok(Number.isFinite(s.vol)&&s.vol>=0&&Number.isFinite(window.__c0.vol)&&s.n===window.__c0.n&&Math.abs(s.vol-window.__c0.vol)<1e-6,'document changed '+h.json(s));h.ok(!w.prev(),'preview still present');return h.json({s,util:w.util()})")
# engagement command line: typed value + submit
step("E0 record cursor","window.__e0=h.steps();h.ok(Number.isFinite(window.__e0.vol)&&window.__e0.k===window.__e0.n,'cursor not at end '+h.json(window.__e0));return h.json(window.__e0)")
step("E0b open the window search (focus the command line)","return 'x'",pointer="(async()=>{const b=document.getElementById('framework.window.processWorkpiece.search.toggle');return window.__w.bpt(b)})()",settleMs=1500)
step("E1 type `back` and Enter (engagementInput then engagementSubmit)","return 'type'",keys=["b","a","c","k"],settleMs=1500)
step("E1d diagnose the search line before Enter","const i=document.querySelector('[data-slot=search] input')||document.activeElement;return h.json({tag:document.activeElement.tagName,id:document.activeElement.id,value:i&&i.value,ph:i&&i.getAttribute('aria-label'),popup:[...document.querySelectorAll('[role=option],[data-slot=search-possible]')].map(e=>e.innerText.trim()).slice(0,6),notices:h.notices()})")
step("E1e Enter submits","return 'enter'",keys=["Enter"],settleMs=3000)
step("E2 cursor moved one step back","const s=await h.stepsNow(s=>s.k===window.__e0.k-1&&s.n===window.__e0.n&&Number.isFinite(s.vol)&&s.vol>=0,60000,'cursor back');return h.json(s)",timeoutMs=90000)
step("E3 type `all` and Enter returns the cursor to the end","return 'type'",keys=["a","l","l","Enter"],settleMs=3000)
step("E4 cursor at end again","const s=await h.stepsNow(s=>s.k===window.__e0.n&&s.n===window.__e0.n&&Number.isFinite(s.vol)&&s.vol>=0&&Math.abs(s.vol-window.__e0.vol)<1e-6,60000,'cursor all');return h.json(s)",timeoutMs=90000)
step("E5 type `drill` and Enter arms the drill utility","return 'type'",keys=["d","r","i","l","l","Enter"],settleMs=3000)
step("E6 utility is drill, then Escape returns to select","const w=window.__w;await w.settle(()=>w.util()==='drill',60000,'drill armed by typing');return w.util()")
step("E7 Escape","return 'esc'",keys=["Escape"],settleMs=2000)
step("E8 select again, document unchanged","const w=window.__w;await w.settle(()=>w.util()==='select',60000,'select');const s=h.steps();h.ok(Number.isFinite(s?.vol)&&s.n===window.__e0.n&&Math.abs(s.vol-window.__e0.vol)<1e-6,'document changed');return w.util()")
# utilities
for u,cap in (("Cut","cut"),("Drill","drill"),("Attach","attach")):
    UB="(async()=>{const w=window.__w;const b=document.getElementById('%s');if(!b)throw new Error('no utility button %s');return w.bpt(b)})()"%(cap,u)
    step("U-%s-1 click the %s utility button"%(u,u),"await h.panel('Artifact');window.__n0=h.steps().n;window.__lab0=window.__w.steps();return h.json({n:window.__n0,rows:window.__lab0})",pointer=UB,settleMs=1500)
    step("U-%s-2 utility armed"%u,"const w=window.__w;await w.settle(()=>w.util()==='%s',60000,'armed %s');return w.util()"%(cap,cap))
    step("U-%s-3 click the workpiece"%u,"return 'apply'",pointer=CANVAS_C,settleMs=3000)
    step("U-%s-4 exactly one new step with the %s label"%(u,u),"const s=await h.stepsNow(s=>s.n===window.__n0+1&&Number.isFinite(s.vol)&&s.vol>=0,90000,'one new step');await h.wait(1500);const latest=h.steps();h.ok(Number.isFinite(latest?.vol)&&latest.vol>=0&&latest.n===window.__n0+1,'expected one step with a successful preview '+h.json(latest));const w=window.__w;await w.settle(()=>w.util()==='select',60000,'utility returns to select after apply');await h.panel('Artifact');const l=await w.settle(()=>{const x=w.steps();return x.length===window.__n0+1?x:null},20000,'rows');const rest=[...window.__lab0];const added=l.filter(x=>{const i=rest.indexOf(x);if(i>=0){rest.splice(i,1);return false}return true});h.ok(added.length===1&&added[0]==='%s','added rows '+h.json(added));return h.json({s,added,util:w.util()})"%u,timeoutMs=200000,capture=True,minCanvasPixels=200)
    step("U-%s-5 Escape back to select"%u,"return 'esc'",keys=["Escape"],settleMs=1500)
step("X0 log pointer events (diagnostic)","window.__pe=[];for(const t of ['pointerdown','pointermove','pointerup','click','wheel','dragstart','dragover','drop'])document.addEventListener(t,e=>{if(window.__pe.length<400)window.__pe.push([t,Math.round(e.clientX),Math.round(e.clientY),e.target.tagName+'#'+(e.target.id||'')+(e.target.closest&&e.target.closest('.semio-world-3d-host')?'@host':'')])},true);return 'on'")
def dump(name): step(name+" pointer events seen (diagnostic)","const pe=window.__pe.splice(0);const w=window.__w;return h.json({n:pe.length,first:pe.slice(0,3),last:pe.slice(-3),down:pe.filter(x=>x[0]==='pointerdown').slice(0,2),sel:w.sel(),inter:w.inter(),cam:w.cam()&&w.cam().position})")
# face drag
GRANULARITY="await h.actions();await h.form('Set Granularity…');const ins=[...h.formScope().querySelectorAll('input[type=text],input:not([type])')];h.ok(ins.length===2,'geometry granularity form has two fields');h.setInput(ins[0],'geometry');h.setInput(ins[1],%s);await h.exec();"
step("F0 face granularity reaches the workpiece",GRANULARITY % "'face'"+"const w=window.__w;await w.settle(()=>w.sel()?.targets?.face,30000,'scene face pick enabled');window.__f0=h.steps();return h.json({s:window.__f0,mode:w.sel().selectionMode})")
step("F1 click the workpiece face to select it","return 'pick'",pointer=CANVAS_C,settleMs=2500)
dump("F1d")
step("F2 a face is selected","const w=window.__w;const s=await w.settle(()=>{const x=w.sel();return x&&x.componentIds&&x.componentIds.length?x:null},30000,'face selected');return h.json({mode:s.selectionMode,ids:s.componentIds})")
step("F3 drag the selected face (real pointer)","const w=window.__w;window.__fd=w.drag(w.pt(0.5,0.5),w.pt(0.5,0.38),16);return 'drag'")
step("F3b perform face drag","return 'x'",input="(async()=>window.__fd)()",settleMs=3000)
step("F4 worldFaceDragEnd added exactly one push/pull step","const s=await h.stepsNow(s=>s.n===window.__f0.n+1&&Number.isFinite(s.vol)&&s.vol>=0,60000,'face drag step');await h.wait(1500);const latest=h.steps();h.ok(Number.isFinite(latest?.vol)&&latest.vol>=0&&latest.n===window.__f0.n+1,'expected one face drag step with a successful preview '+h.json(latest));return h.json({s,rows:window.__w.steps()})",timeoutMs=90000,capture=True,minCanvasPixels=200)
step("F5 restore granularity object",GRANULARITY % "'object'"+"const w=window.__w;await w.settle(()=>{const s=w.sel();return s&&!s.targets?.face},30000,'scene face pick disabled');return 'ok'")
# hover channel
WORKPIECE_HOVER_POINT=r"""
function workpieceHoverPoint(world) {
  const instance=world.j('instancesJson')?.find(item=>item.id==='beam');
  const mesh=world.j('meshesJson')?.find(item=>item.id===instance?.meshId)?.data;
  const camera=world.cam(), rect=world.rect();
  if(!mesh?.indices?.length||!camera?.fov||!rect.height)return null;
  const subtract=(a,b)=>a.map((value,i)=>value-b[i]);
  const dot=(a,b)=>a.reduce((sum,value,i)=>sum+value*b[i],0);
  const cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
  const unit=a=>a.map(value=>value/Math.hypot(...a));
  const forward=unit(subtract(camera.target,camera.position));
  const right=unit(cross(forward,camera.up)), up=cross(right,forward);
  const focal=rect.height/(2*Math.tan(camera.fov*Math.PI/360));
  const position=instance.position??[0,0,0], scale=instance.scale??[1,1,1];
  const rotation=instance.rotation??[0,0,0,1], axis=rotation.slice(0,3);
  const project=index=>{
    const vertex=mesh.positions.slice(index*3,index*3+3).map((value,i)=>value*scale[i]);
    const turn=cross(axis,vertex), twist=cross(axis,turn);
    const p=subtract(vertex.map((value,i)=>value+2*(rotation[3]*turn[i]+twist[i])+position[i]),camera.position);
    const depth=dot(p,forward);
    return depth>0?[rect.x+rect.width/2+dot(p,right)*focal/depth,rect.y+rect.height/2-dot(p,up)*focal/depth]:null;
  };
  let best=null, bestArea=1;
  for(let offset=0;offset<mesh.indices.length;offset+=3){
    const [a,b,c]=mesh.indices.slice(offset,offset+3).map(project);
    if(!a||!b||!c)continue;
    const area=(b[1]-a[1])*(c[0]-a[0])-(b[0]-a[0])*(c[1]-a[1]);
    if(area<=bestArea)continue;
    const point=[Math.round((a[0]+b[0]+c[0])/3),Math.round((a[1]+b[1]+c[1])/3)];
    if(!document.elementFromPoint(...point)?.closest('.semio-world-3d-host'))continue;
    best=point;
    bestArea=area;
  }
  return best;
}
"""
step("H0 clear selection and prepare hover",WORKPIECE_HOVER_POINT+"""
await h.actions();await h.click('Clear Selection');
const w=window.__w;
const selection=await w.settle(()=>{const s=w.sel();return s&&!s.hoverTarget&&!s.hoveredComponent?s:null},20000,'empty hover baseline');
window.__hoverPoint=await w.settle(()=>workpieceHoverPoint(w),20000,'exposed workpiece triangle');
window.__hv=w.hover(w.free(0.9,0.1),window.__hoverPoint);
return h.json({selection,point:window.__hoverPoint});
""")
step("H1 real pointer move over the workpiece","return 'x'",input="(async()=>window.__hv)()",settleMs=2000)
dump("H1d")
step("H2 hover channel publishes a hover target","const w=window.__w;const s=await w.settle(()=>{const x=w.sel();return x?.hoverTarget?.domain==='object'&&x.hoverTarget.id==='beam'?x:null},20000,'beam hover target');return h.json({hoverTarget:s.hoverTarget,hoveredComponent:s.hoveredComponent})")
step("H3 move off the workpiece clears the hover","const w=window.__w;window.__hv=w.hover(window.__hoverPoint,w.free(0.97,0.03));return 'x'")
step("H3b move away","return 'x'",input="(async()=>window.__hv)()",settleMs=2000)
step("H4 hover cleared","const w=window.__w;const s=await w.settle(()=>{const x=w.sel();return x&&!x.hoverTarget&&!x.hoveredComponent?x:null},20000,'hover cleared');return 'cleared'")
# sun
SUNBTN="(async()=>{const e=document.getElementById('process-workpiece/process3d-measure-sun-enabled');if(!e)throw new Error('no sun toggle');return window.__w.bpt(e)})()"
step("S0 record sun","window.__sun0=window.__w.sun();return h.json(window.__sun0)")
step("S1 click the sun Enabled checkbox","return 'x'",pointer=SUNBTN,settleMs=1500)
step("S2 toggleSun flips the published sun state","const w=window.__w;const s=await w.settle(()=>{const x=w.sun();return x&&x.enabled!==window.__sun0.enabled?x:null},20000,'sun state flip');return h.json({before:window.__sun0.enabled,after:s.enabled})")
step("S3 click again","return 'x'",pointer=SUNBTN,settleMs=1500)
step("S4 sun restored","const w=window.__w;const s=await w.settle(()=>{const x=w.sun();return x&&x.enabled===window.__sun0.enabled?x:null},20000,'sun restore');return h.json(s)")

for field in ("azimuth", "elevation", "intensity"):
    key = json.dumps(field)
    control = """const id='process-workpiece/process3d-measure-sun-'+%s;const root=document.getElementById(id);const thumb=root?.matches('[role=slider]')?root:root?.querySelector('[role=slider]');h.ok(root&&thumb,'slider '+id);""" % key
    step("Sun "+field+" accepts a real keyboard increment",
         control+"const w=window.__w;const s=w.sun();h.ok(Number.isFinite(s["+key+"]),'invalid initial sun value '+h.json(s));window.__sunBeforeSlider=s;thumb.focus();h.ok(document.activeElement===thumb,'slider focus failed '+id);return h.json(s)",
         keys=[""])
    step("Sun "+field+" publishes the changed value",
         control+"const w=window.__w;const before=window.__sunBeforeSlider;const field="+key+";const value=await w.settle(()=>{const s=w.sun();const shown=document.getElementById(id)?.dataset.publishedValue;return Number.isFinite(s?.[field])&&s[field]>before[field]&&shown!==undefined&&Number(shown)===s[field]?s:null},30000,'published '+field);for(const other of ['azimuth','elevation','intensity','enabled'])if(other!==field)h.ok(value[other]===before[other],'changed unrelated sun field '+other);thumb.focus();return h.json(value)",
         keys=[""])
    step("Sun "+field+" publishes restoration",
         "const w=window.__w;const before=window.__sunBeforeSlider;const field="+key+";const value=await w.settle(()=>{const s=w.sun();return s?.[field]===before[field]?s:null},30000,'restored '+field);return h.json(value)")
# camera
step("K0 camera before","window.__cam0=window.__w.cam();return h.json(window.__cam0)")
step("K1 prepare a middle-button orbit drag","const w=window.__w;window.__drag=w.drag(w.free(0.45,0.7),w.free(0.65,0.6),14,1);return 'drag'")
step("K1b perform orbit drag","return 'x'",input="(async()=>window.__drag)()",settleMs=1500)
dump("K1d")
step("K2 the viewport camera moved","const w=window.__w;const c=await w.settle(()=>{const x=w.cam();return x&&JSON.stringify(x.position)!==JSON.stringify(window.__cam0.position)?x:null},20000,'camera moved');return h.json({before:window.__cam0.position,after:c.position})")
step("K3 prepare wheel zoom","const w=window.__w;window.__cam1=w.cam();const p=w.pt(0.5,0.5);window.__wheel=JSON.stringify([{type:'wheel',id:'wh',actions:[{type:'scroll',x:p[0],y:p[1],deltaX:0,deltaY:-300,duration:50}]}]);return 'wheel'")
step("K3b perform wheel","return 'x'",input="(async()=>window.__wheel)()",settleMs=1500)
step("K4 wheel changed the camera distance","const w=window.__w;const c=await w.settle(()=>{const x=w.cam();return x&&JSON.stringify(x.position)!==JSON.stringify(window.__cam1.position)?x:null},20000,'wheel zoom');const d=p=>Math.hypot(...p.map((v,i)=>v-window.__cam1.target[i]));h.ok(d(c.position)<d(window.__cam1.position),'wheel up did not move closer');return h.json({before:window.__cam1.position,after:c.position})")
# dropStep: reorder rows in the Artifact timeline by dragging
step("D0 locate the source grip and the lower edge of the third row", """
await h.panel('Artifact');
const w=window.__w;
await h.until(()=>w.steps().length>=4,20000,'rows');
const order=w.steps(), labels=w.stepEls(), row=labels[0].closest('[role=treeitem]'), target=labels[2].closest('[role=treeitem]');
const handle=row?.querySelector('[data-slot=drag-handle]');
h.ok(handle&&target,'step reorder grip or target missing');
handle.scrollIntoView({block:'center'});
const a=handle.getBoundingClientRect(), b=target.getBoundingClientRect();
const start=[Math.round(a.x+a.width/2),Math.round(a.y+a.height/2)];
const end=[Math.round(b.x+b.width/2),Math.floor(b.bottom-2)];
h.ok(handle.contains(document.elementFromPoint(...start)),'step reorder grip is covered');
h.ok(document.elementFromPoint(...end)?.closest('[role=treeitem]')===target,'step reorder target is covered');
const events=new Set(), listeners=new AbortController();
for(const type of ['dragstart','dragover','drop','dragend']){
  document.addEventListener(type,event=>{if(event.isTrusted)events.add(type)},{capture:true,signal:listeners.signal});
}
window.__timelineDrag={order,handle,target,start,end,events,listeners,transport:'native'};
window.__dd=w.drag(start,end,18);
return h.json(order);
""")
step("D1 drag the first step row below the third with pointer input","return 'drag'",input="(async()=>window.__dd)()",settleMs=3000)
step("D1f deliver HTML drag events when Firefox BiDi omits drop and dragend", """
const drag=window.__timelineDrag;
drag.listeners.abort();
if(drag.events.has('drop'))return 'native';
h.ok(drag.events.has('dragstart')&&drag.events.has('dragover')&&!drag.events.has('dragend'),'pointer drag did not match the Firefox BiDi limitation');
const transfer=new DataTransfer();
const send=(kind,at,element)=>element.dispatchEvent(new DragEvent(kind,{bubbles:true,cancelable:true,clientX:at[0],clientY:at[1],dataTransfer:transfer}));
send('dragstart',drag.start,drag.handle);
h.ok(transfer.types.includes('application/x-semio-tree-row-reorder'),'row did not publish its reorder payload');
h.ok(!send('dragover',drag.end,drag.target),'target did not accept the reorder hover');
h.ok(!send('drop',drag.end,drag.target),'target did not accept the reorder drop');
send('dragend',drag.end,drag.handle);
drag.transport='dom-events';
return drag.transport;
""",settleMs=500)
step("D2 dropStep moved the first timeline row below the third", """
const w=window.__w, drag=window.__timelineDrag;
const [first,second,third,...rest]=drag.order;
const expected=[second,third,first,...rest];
const order=await w.settle(()=>{const rows=w.steps();return h.json(rows)===h.json(expected)?rows:null},30000,'exact reordered timeline');
return h.json({before:drag.order,after:order,transport:drag.transport});
""")
save("process-actions-world.json")
