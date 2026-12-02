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
  if(r.t-l.t>0.1)for(let f=1;f<density*2;f++)extra.add(+(l.t+(r.t-l.t)*f/(density*2)).toFixed(6));
 }
  if(density===2&&speed)for(let i=1;i<32;i++)extra.add(+(period*i/32).toFixed(6));
 if(!density)extra.clear();
 for(const time of extra){
  if(copy.keys.some(k=>Math.abs(k.t-time)<0.0001)||time===period)continue;
  const prev=[...clip.keys].reverse().find(k=>k.t<=time)??clip.keys[0];
  const pose=asset.poses.find(p=>p.id===prev.pose),sample=native(asset,clip,time).s;
  const rotation=sample.root.angleDeg-(pose.root?.angleDeg??0);
  const pivot=asset.rig.root;
  if(rotation)sample.offsets[pivot]={...sample.offsets[pivot],angleDeg:sample.offsets[pivot].angleDeg+rotation};
  const key={t:time,pose:prev.pose,ease:"smooth",bones:{}};
  for(const [id,offset] of Object.entries(sample.offsets)){
   const props=Object.fromEntries(Object.entries(offset).filter(([k,v])=>Math.abs(v-(pose.bones[id]?.[k]??0))>.00001).map(([k,v])=>[k,+v.toFixed(5)]));
   if(Object.keys(props).length)key.bones[id]=props;
  }
  if(!(Math.abs((pose.root?.x??0)-sample.root.x)>.0005&&clip.rootMotion!=="plant")&&(pose.ground==="auto"||Math.abs((pose.root?.y??0)-sample.root.y)<.005))copy.keys.push(key);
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
const cases=[
 ["goat","browse-rear"],["dairy-cow","lie-down"],["red-fox","trot-cycle"],["red-fox","mousing-pounce"],["herring-gull","landing"],["labrador-dog","sit-and-pant"],["roe-deer","alarm-freeze"],["red-squirrel","climb"]];
const rows=[];
for(const [slug,id] of cases){
 const source=join(dir,slug,"🔣️.json"),asset=JSON.parse(readFileSync(source,"utf8")).asset;
 const clip=asset.clips.find(c=>c.id===id);
 let best=measure(asset,clip),choice=clip;const before=best;
 const basis=structuredClone(clip),original=JSON.parse(readFileSync(join(out,"animal-base-"+slug+".txt"),"utf8"))[id];
 if(id==="browse-rear"){
  basis.keys=original;
  for(const key of basis.keys.filter(k=>[1.2,6.2].includes(k.t)))key.bones.pelvis.angleDeg=0;
 }
 if(id==="landing")basis.keys.find(k=>k.t===2).ease="out";
 if(id==="mousing-pounce"){
  basis.keys.find(k=>k.t===2.2).ease="out";
  basis.keys.find(k=>k.t===1.4).ease="in";
 }
 if(id==="lie-down"){
  basis.contacts=basis.contacts.map(s=>{
   if(s.anchor.startsWith("contact-hock"))return {...s,fromS:7.6};
   if(s.anchor==="contact-carpus-ff")return {...s,toS:6.5};
   if(/^contact-f[nf]$/.test(s.anchor)&&s.fromS===0)return {...s,toS:3.2};
   return s;
  });
 }
 for(const density of [0,1,2])for(const lim of [15,30,45]){
  const c=fit(asset,basis,lim,density),m=measure(asset,c);
  if(m.worst+m.height*.6<best.worst+best.height*.6 && m.worst<before.worst*1.03 && m.height<before.height+.007 && m.rms<=before.rms*1.05){best=m;choice=c;}
 }
 console.log(slug,id,before,best);
 if(choice!==clip)writeFileSync(join(out,`second-${slug}-${id}.json`),JSON.stringify({original:clip,clip:choice}));
 rows.push({slug,id,before,after:best,changed:choice!==clip});writeFileSync(join(out,"second-results.json"),JSON.stringify(rows,null,2));
}
