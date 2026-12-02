import {dir,out,clamp,position,native,limb,measure,readFileSync,writeFileSync,readdirSync,join,sampleClip,solveChain,Vector3} from "./animal-rig";
function fit(asset,clip,limit,density){
 const copy=structuredClone(clip), bones=Object.fromEntries(asset.rig.bones.map(b=>[b.id,b]));
 const speed=clip.rootMotion==="plant"?(clip.advanceM??0)/clip.durationS:0;
 const spans=clip.contacts.map(s=>({...s})),period=clip.durationS;
 if(clip.loop)for(const head of [...spans].filter(s=>s.fromS===0&&s.toS<period)){
  const tail=spans.find(s=>s.anchor===head.anchor&&s.toS===period);
  if(tail){head.fromS=tail.fromS-period;spans.splice(spans.indexOf(tail),1);}
 }
 const extra=new Set<number>();
 for(const span of clip.contacts){
  for(const time of [span.fromS,span.toS])if(time>0&&time<period){
   extra.add(+time.toFixed(6));
  }
 }
 if(density&&!speed)for(let i=1;i<clip.keys.length;i++){
  const l=clip.keys[i-1],r=clip.keys[i];
  if(l.pose!==r.pose&&r.t-l.t>0.08)extra.add(+(0.5*(l.t+r.t)).toFixed(6));
 }
  if(density===2&&speed)for(let i=1;i<32;i++)extra.add(+(period*i/32).toFixed(6));
 if(!density || new Set(clip.keys.map(k=>JSON.stringify(asset.poses.find(p=>p.id===k.pose).root??{}))).size>1)extra.clear();
 for(const time of extra){
  if(copy.keys.some(k=>Math.abs(k.t-time)<0.0001)||time===period)continue;
  const prev=[...clip.keys].reverse().find(k=>k.t<=time)??clip.keys[0];
  const pose=asset.poses.find(p=>p.id===prev.pose),sample=native(asset,clip,time).s;
  const key={t:time,pose:prev.pose,ease:"smooth",bones:{}};
  for(const [id,offset] of Object.entries(sample.offsets)){
   const props=Object.fromEntries(Object.entries(offset).filter(([k,v])=>Math.abs(v-(pose.bones[id]?.[k]??0))>.00001).map(([k,v])=>[k,+v.toFixed(5)]));
   if(Object.keys(props).length)key.bones[id]=props;
  }
  copy.keys.push(key);
 }
 copy.keys.sort((l,r)=>l.t-r.t);
 for(const span of spans){
  const a=asset.anchors.find(a=>a.id===span.anchor),ids=limb(a,bones);
  if(!ids.length||!/^(contact|foot|ground|bark)-/.test(a.id))continue;
  const target=new Vector3();
  for(let n=0;n<9;n++){
   const t=span.fromS+(span.toS-span.fromS)*(n+.5)/9,{s,point}=native(asset,clip,t),p=point(a);
   if(speed)p.x+=speed*t-s.root.x;
   target.addScaledVector(p,1/9);
  }
  if(!a.id.startsWith("bark-"))target.y=0;
  for(const key of copy.keys){
   const times=clip.loop?[key.t,key.t-period,key.t+period]:[key.t];
   const t=times.find(t=>t>=span.fromS-1e-7&&t<=span.toS+1e-7);if(t===undefined)continue;
   const {s}=native(asset,clip,key.t),offsets=structuredClone(s.offsets);
   const root={...s.root,x:speed?speed*t:s.root.x};
   const orig=Object.fromEntries(ids.map(id=>[id,offsets[id].angleDeg]));
   const shoulder=ids.find(id=>/^(thigh|humerus|arm|fore|hind)-/.test(id))??ids.at(-1);
   const spread=offsets[shoulder].abductionDeg;
   for(let iteration=0;iteration<12;iteration++){
    let frames=solveChain(asset.rig,offsets,root),p=position(frames[a.bone].frame,a);
    const previous=offsets[shoulder].abductionDeg;
    offsets[shoulder].abductionDeg+=0.1;
    const shifted=position(solveChain(asset.rig,offsets,root)[a.bone].frame,a);
    const sensitivity=(shifted.z-p.z)/0.1;
    offsets[shoulder].abductionDeg=clamp(previous+(Math.abs(sensitivity)>.00001?clamp((target.z-p.z)/sensitivity,-3,3):0),spread-8,spread+8);
    frames=solveChain(asset.rig,offsets,root);p=position(frames[a.bone].frame,a);
    const ex=target.x-p.x,ey=target.y-p.y;
    if(Math.hypot(ex,ey)<0.00015)break;
    const J=ids.map(id=>{
     const {o,w}=frames[id].frame,dx=p.x-o[0],dy=p.y-o[1],dz=p.z-o[2];
     return [(w[1]*dz-w[2]*dy)*Math.PI/180,(w[2]*dx-w[0]*dz)*Math.PI/180];
    });
    let xx=1e-6,yy=1e-6,xy=0;
    for(const [x,y] of J){xx+=x*x;yy+=y*y;xy+=x*y;}
    const det=xx*yy-xy*xy,ux=(yy*ex-xy*ey)/det,uy=(xx*ey-xy*ex)/det;
    for(const [i,id] of ids.entries()){
     const j=bones[id].joint,d=clamp(J[i][0]*ux+J[i][1]*uy,-5,5);
     offsets[id].angleDeg=clamp(offsets[id].angleDeg+d,Math.max(j.minDeg??-180,orig[id]-limit),Math.min(j.maxDeg??180,orig[id]+limit));
    }
   }
   if(Math.abs(offsets[shoulder].abductionDeg-spread)>.015){
    key.bones??={};key.bones[shoulder]={...key.bones[shoulder],abductionDeg:+offsets[shoulder].abductionDeg.toFixed(4)};
   }
   for(const id of ids)if(Math.abs(offsets[id].angleDeg-orig[id])>.015){
    key.bones??={};key.bones[id]={...key.bones[id],angleDeg:+offsets[id].angleDeg.toFixed(4)};
   }
  }
 }
 return copy;
}
const results=[];
for(const slug of readdirSync(dir).sort()){
 const file=join(dir,slug,"🔣️.json"),source=readFileSync(file,"utf8"),doc=JSON.parse(source);
 const asset=doc.asset,changes=[];
 for(const clip of asset.clips){
  const before=measure(asset,clip);let best=before,chosen=clip;
  if(before.worst>.003){
   for(const density of [0,1,2])for(const limit of [12,25]){
    const candidate=fit(asset,clip,limit,density),metric=measure(asset,candidate);
    if(metric.worst<best.worst*.98 && metric.rms<best.rms && metric.height<=before.height+0.006){
     best=metric;chosen=candidate;
    }
   }
  }
  results.push({slug,clip:clip.id,before,after:best,changed:chosen!==clip});
  if(chosen!==clip)changes.push([clip.id,chosen.keys]);
 }
 writeFileSync(join(out,"animal-base-"+slug+".txt"),JSON.stringify(Object.fromEntries(asset.clips.map(c=>[c.id,c.keys]))));
 let text=source;
 for(const [id,keys] of changes){
  const begin=text.indexOf('"clips": ['),pos=text.indexOf('"id": "'+id+'"',begin);
  const start=text.indexOf('"keys": [',pos)+8;let end=start,depth=0;
  do{if(text[end]==="[")depth++;if(text[end]==="]")depth--;end++;}while(depth>0);
  text=text.slice(0,start)+JSON.stringify(keys,null,2).replaceAll("\n","\n        ")+text.slice(end);
 }
 if(changes.length){JSON.parse(text);writeFileSync(join(out,"animal-"+slug+".json"),text);}
 console.log(slug,changes.map(c=>c[0]).join(","));
 writeFileSync(join(out,"animal-results.json"),JSON.stringify(results,null,2));
}
