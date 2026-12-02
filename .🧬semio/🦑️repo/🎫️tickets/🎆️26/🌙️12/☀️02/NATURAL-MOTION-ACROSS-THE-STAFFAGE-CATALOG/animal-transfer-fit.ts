/** 🦊 Fit planted pads, hooves and flexed joints simultaneously to their world-space support targets. */
import {dir,out,join,readFileSync,writeFileSync,native,position,solveChain,limb,clamp} from "./animal-rig";
import {Quaternion,Vector3} from "three";
import {cases} from "./animal-transfer-probe";
const round=(x:number)=>+x.toFixed(5);
function linear(matrix:number[][],rhs:number[]){
 for(let i=0;i<rhs.length;i++){
  const d=matrix[i][i]; for(let j=i;j<rhs.length;j++)matrix[i][j]/=d;rhs[i]/=d;
  for(let k=0;k<rhs.length;k++)if(k!==i){const f=matrix[k][i];for(let j=i;j<rhs.length;j++)matrix[k][j]-=f*matrix[i][j];rhs[k]-=f*rhs[i];}
 }
 return rhs;
}
for(const [slug,id] of cases){
 if(process.argv[2]&&slug!==process.argv[2])continue;
 const a=JSON.parse(readFileSync(join(dir,slug,"🔣️.json"),"utf8")).asset;
 if(slug==="dairy-cow")for(const a0 of a.anchors.filter(s=>s.id.startsWith("contact-hock-"))){a0.x=-.048;a0.y=-.0802;}
 const c=a.clips.find(x=>x.id===id),cc=structuredClone(c);
 const bones=Object.fromEntries(a.rig.bones.map(b=>[b.id,b])),poses=Object.fromEntries(a.poses.map(p=>[p.id,p]));
 const envelope=new Map<string,number[][]>();
 for(const shape of a.representations["50"].geometry.elevation){
  if(!/-(?:hn|hf|fn|ff)$/.test(shape.bone)||shape.role!=="body")continue;
  const points=envelope.get(shape.bone)??[];
  if(shape.kind==="poly")for(const [x,y] of shape.points)points.push([x,y,0]);
  if(shape.kind==="loft")for(const sec of shape.sections)for(let k=0;k<12;k++){
   const theta=k*Math.PI/6,exp=2/(sec.exponent??2),u=Math.cos(theta),v=Math.sin(theta);
   const p=new Vector3(Math.sign(u)*Math.abs(u)**exp*sec.rx,Math.sign(v)*Math.abs(v)**exp*sec.ry,0).applyQuaternion(new Quaternion(...sec.rotation)).add(new Vector3(...sec.at));
   points.push(p.toArray());
  }
  if(points.length)envelope.set(shape.bone,points);
 }
 if(slug==="dairy-cow")for(const s of cc.contacts){
  if(s.anchor==="contact-fn"&&s.fromS===0)s.toS=2.2;
  if(s.anchor==="contact-ff"&&s.fromS===0)s.toS=2.9;
  if(s.anchor==="contact-carpus-fn")s.fromS=2.9;
 }
 const spans=cc.contacts.map(s=>{
  const anchor=a.anchors.find(x=>x.id===s.anchor);
  const target=native(a,c,s.fromS).point(anchor);
  if(slug==="dairy-cow" && /h[nf]$/.test(anchor.id))target.copy(native(a,c,8.5).point(anchor));
  if(slug==="dairy-cow" && /carpus/.test(anchor.id))target.copy(native(a,c,Math.min(s.toS-.01,8)).point(anchor));
  if(slug==="labrador-dog")target.copy(native(a,c,2.4).point(anchor));
  
  if(slug==="labrador-dog"&&/contact-f[nf]$/.test(anchor.id))target.x+=Number(process.env.FORE_X??-.012);
  if(slug==="dairy-cow"&&s.anchor.startsWith("contact-hock-"))target.x-=s.anchor.endsWith("hn")?.033:.022;
  if(slug==="dairy-cow"&&/^contact-h[nf]$/.test(s.anchor))target.x-=.025;
  if(slug==="dairy-cow"&&s.anchor==="contact-ff"&&s.fromS>0)target.x-=.12;
  target.y=0;return {...s,anchor,target};
 });
 const extra=slug==="dairy-cow"?[.4,1.9,2.2,2.25,2.4,2.7,2.8,2.85,2.9,2.95,3,3.05,3.1,3.15,3.3,3.45,3.95,4.3,5,5.4,7.2,7.25,7.3,7.34,7.42,7.45,7.5,7.55,7.68,7.74,8,8.45,8.7,8.8]:slug==="labrador-dog"?[.2,.4,.6,.85,.96,1.08,1.2,1.32,1.42,1.58,1.72,2,2.8]:[.075,.15,.225,.3375,.375,.4125,.45,.4875,.525,.5625,.7,.9,1.1,1.2,1.3,1.45,1.5,1.55,1.6];
 for(const t of extra){
  const l=c.keys.findLast(k=>k.t<t),r=c.keys.find(k=>k.t>t);
  const s=native(a,c,t).s;
  const pose=slug==="labrador-dog"&&t<1.5?poses[s.root.angleDeg+s.offsets.pelvis.angleDeg>30?"sitting-waiting":"standing-alert"]:poses[(t-l.t<r.t-t||slug==="red-fox"?l:r).pose],key={t,pose:pose.id,ease:"smooth",bones:{}};
  s.offsets[a.rig.root].angleDeg+=s.root.angleDeg-(pose.root?.angleDeg??0);
  for(const [id,o] of Object.entries(s.offsets)){
   const patch=Object.fromEntries(Object.entries(o).filter(([attr,x])=>Math.abs(x-(pose.bones[id]?.[attr]??0))>.00001).map(([k,x])=>[k,round(x)]));
   if(Object.keys(patch).length)key.bones[id]=patch;
  }
  cc.keys.push(key);
 }
 cc.keys.sort((l,r)=>l.t-r.t);
 if(slug==="labrador-dog")for(const k of cc.keys.filter(k=>k.t<1.5))k.ease="linear";
 if(slug==="dairy-cow")for(const e of cc.events){if(e.target==="contact-fn")e.t=2.2;if(e.target==="contact-carpus-fn")e.t=2.9;if(e.target==="contact-carpus-ff"&&e.kind==="contact-off")e.t=6.5;if(e.target==="contact-hock-hn")e.t=7.6;}cc.events.sort((l,r)=>l.t-r.t);
 const previous={};
 for(const key of cc.keys){
  const t=key.t,orig=native(a,c,t),q=native(a,cc,t),offsets=q.s.offsets,root={...q.s.root};
  const active=spans.filter(s=>t>=s.fromS-1e-8&&t<=s.toS+1e-8);
  if(!active.length)continue;
  const body=active.find(s=>/sternum|rump/.test(s.anchor.id));
  
  if(slug==="labrador-dog"&&t>1){
   const u=clamp((t-1)/.5,0,1);offsets["tail-1"].angleDeg=clamp(offsets["tail-1"].angleDeg-14*u,-75,70);
   key.bones??={};key.bones["tail-1"]={...key.bones["tail-1"],angleDeg:round(offsets["tail-1"].angleDeg)};
  }
  if(slug==="labrador-dog"&&body){
   offsets.pelvis.angleDeg=native(a,c,2.4).s.offsets.pelvis.angleDeg;
   key.bones??={};key.bones.pelvis={...key.bones.pelvis,angleDeg:round(offsets.pelvis.angleDeg)};
  }
  if(slug==="dairy-cow"&&t>1&&t<5){
   offsets.lumbar.angleDeg-=6*Math.min(1,(t-1)/1.2,(5-t)/1.5);
   key.bones??={};key.bones.lumbar={...key.bones.lumbar,angleDeg:round(offsets.lumbar.angleDeg)};
  }
  if(slug==="labrador-dog"){
   offsets.lumbar.angleDeg+=Number(process.env.SPINE??-6)*Math.min(1,t/.75);
   key.bones??={};key.bones.lumbar={...key.bones.lumbar,angleDeg:round(offsets.lumbar.angleDeg)};
  }
  root.y=orig.s.root.y;
  if(slug==="red-fox"&&t<.6)root.y-=.014*Math.sin(Math.PI*t/.6);
  if(body)root.y-=position(solveChain(a.rig,offsets,root)[body.anchor.bone].frame,body.anchor).y;
  if(slug==="red-fox"&&t===1.6)root.y=poses[key.pose].root.y;
  for(const suffix of ["hn","hf","fn","ff"]){
   const sites=active.filter(s=>s.anchor.id.endsWith("-"+suffix));
   const terminal=spans.find(s=>s.anchor.id==="contact-"+suffix).anchor;
   if(!sites.length&&slug!=="red-fox"&&slug!=="dairy-cow")continue;
   if(!sites.length&&slug==="dairy-cow"&&suffix.startsWith("f")){
    const from=suffix==="fn"?2.2:2.9,to=suffix==="fn"?2.9:3.2;
    if(t>from&&t<=to){
     const u=(t-from)/(to-from),target=spans.find(s=>s.anchor.id===terminal.id&&s.fromS===0).target.clone();
     target.x+=(.91-target.x)*u;target.y=.09*u+.065*Math.sin(Math.PI*u);
     sites.push({anchor:terminal,target});
    }
    if(suffix==="ff"&&t>6.5&&t<8.6){
     const u=(t-6.5)/2.1,h=u*u*(3-2*u),target=spans.find(s=>s.anchor.id===terminal.id&&s.fromS>0).target.clone();
     target.x=.92+(target.x-.92)*h;target.y=.16*(1-h)+.15*Math.sin(Math.PI*u);
     sites.push({anchor:terminal,target});
    }
   }
   if(slug==="dairy-cow"&&suffix.startsWith("f")){
    const from=suffix==="fn"?2.2:2.9,to=suffix==="fn"?2.9:3.2;
    if(t>from&&t<to){
     const carpus=spans.find(s=>s.anchor.id==="contact-carpus-"+suffix),u=(t-from)/(to-from),target=native(a,c,from).point(carpus.anchor).lerp(carpus.target,u);
     sites.push({anchor:carpus.anchor,target});
    }
   }
   if(slug==="dairy-cow"&&suffix.startsWith("h")&&t>=6.5&&t<7.6){
    const hock=spans.find(s=>s.anchor.id==="contact-hock-"+suffix),u=(t-6.5)/1.1,target=native(a,c,6.5).point(hock.anchor).lerp(hock.target,u*u*(3-2*u));
    sites.push({anchor:hock.anchor,target});
   }
   const ids=limb(terminal,bones);
   const colliders=ids.filter(id=>envelope.has(id));
   const params=ids.map(id=>({id,k:"angleDeg",min:bones[id].joint.minDeg,max:bones[id].joint.maxDeg}));
   for(const id of ids.filter(id=>/^(thigh|humerus|metatarsus|cannon)-/.test(id)))params.push({id,k:"abductionDeg",min:-24,max:24});
   const residual=()=>{const f=solveChain(a.rig,offsets,root);return [...sites.flatMap(s=>position(f[s.anchor.bone].frame,s.anchor).sub(s.target).multiplyScalar(s.fromS===undefined?.25:1).toArray()),...colliders.map(id=>{const {o,u,v,w}=f[id].frame;let low=0;for(const p of envelope.get(id))low=Math.min(low,o[1]+u[1]*p[0]+v[1]*p[1]+w[1]*p[2]+.001);return low*(slug==='dairy-cow'?1:1.6)})]};
   const authored=params.map(p=>offsets[p.id][p.k]);
   const prior=previous[suffix]??authored;
   let bestValues=authored,bestLoss=Infinity;
   for(const seed of slug==="dairy-cow"?[prior,authored]:[authored]){
   for(const [i,p] of params.entries())offsets[p.id][p.k]=seed[i];
   for(let iter=0;iter<45;iter++){
    const v=residual(),loss=v.reduce((n,x)=>n+x*x,0);if(loss<1e-9)break;
    const prev=params.map(p=>offsets[p.id][p.k]);
    const J=params.map(({id,k,min,max},i)=>{
     const h=prev[i]+.01>max?-.01:.01;offsets[id][k]=prev[i]+h;const w=residual();offsets[id][k]=prev[i];return w.map((x,j)=>(x-v[j])/h);
    });
    let enabled=params.map(()=>true);
    const dot=(a,b)=>a.reduce((n,x,i)=>n+x*b[i],0);
    let step;
    for(let k=0;k<=params.length;k++){
     const M=J.map((r,i)=>J.map((s,j)=>(enabled[i]&&enabled[j]?dot(r,s):0)+(i===j?2e-7:0)));
     step=linear(M,J.map((r,i)=>enabled[i]?-dot(r,v):0));
     const hit=params.map((p,i)=>enabled[i]&&(prev[i]<=p.min+.00001&&step[i]<0||prev[i]>=p.max-.00001&&step[i]>0));
     if(!hit.some(Boolean))break;enabled=enabled.map((e,i)=>e&&!hit[i]);
    }
    let accepted=false;
    for(const scale of [1,.5,.25,.125,.0625]){
     for(const [i,p] of params.entries())offsets[p.id][p.k]=clamp(prev[i]+clamp(step[i],-8,8)*scale,p.min,p.max);
     if(residual().reduce((n,x)=>n+x*x,0)<loss){accepted=true;break;}
    }
    if(!accepted){for(const [i,p] of params.entries())offsets[p.id][p.k]=prev[i];break;}
   }
   const values=params.map(p=>offsets[p.id][p.k]);
   const loss=residual().reduce((n,x)=>n+x*x,0)+values.reduce((n,x,i)=>n+2e-8*(x-prior[i])**2,0);
   if(loss<bestLoss){bestLoss=loss;bestValues=values;}
   }
   previous[suffix]=bestValues;
   for(const [i,p] of params.entries())offsets[p.id][p.k]=bestValues[i];
   for(const p of params){const v=round(offsets[p.id][p.k]);if(Math.abs(v-(poses[key.pose].bones[p.id]?.[p.k]??0))>.0001||key.bones?.[p.id]?.[p.k]!==undefined){key.bones??={};key.bones[p.id]={...key.bones[p.id],[p.k]:v};}}
  }
 }
 if(slug==="dairy-cow")for(let pass=0;pass<2;pass++){
  const source=structuredClone(cc);
  const midpoints=pass===0?[2.02,2.1,2.15,2.175,2.84,2.875,2.925,3.075,3.125,3.175,3.225,6.35,6.38,7.27,7.32,7.395,7.47,7.525,7.575,7.625,7.71,7.77]:[];
  for(const time of midpoints){
   const l=source.keys.findLast(k=>k.t<time),r=source.keys.find(k=>k.t>time),pose=poses[(time-l.t<r.t-time?l:r).pose],sample=native(a,source,time).s;
   const bones={};sample.offsets.pelvis.angleDeg+=sample.root.angleDeg-(pose.root?.angleDeg??0);
   for(const [id,o] of Object.entries(sample.offsets)){
    const patch=Object.fromEntries(Object.entries(o).filter(([attr,x])=>Math.abs(x-(pose.bones[id]?.[attr]??0))>.00001).map(([k,x])=>[k,round(x)]));if(Object.keys(patch).length)bones[id]=patch;
   }
   cc.keys.push({t:time,pose:pose.id,ease:"smooth",bones});
  }
  cc.keys.sort((l,r)=>l.t-r.t);
  for(const key of cc.keys){
   const t=key.t,q=native(a,cc,t),offsets=q.s.offsets,root={...q.s.root};
   const active=spans.filter(s=>t>=s.fromS-1e-8&&t<=s.toS+1e-8);
   const body=active.find(s=>s.anchor.id==="contact-sternum");
   if(body)root.y-=q.point(body.anchor).y;
   else root.y-=Math.min(.012,Math.max(...active.map(s=>q.point(s.anchor).y))/2);
   for(const suffix of ["hn","hf","fn","ff"]){
    const sites=active.filter(s=>s.anchor.id.endsWith("-"+suffix));
    if(!sites.length)continue;
    const ids=limb(spans.find(s=>s.anchor.id==="contact-"+suffix).anchor,bones);
    const params=ids.map(id=>({id,k:"angleDeg",min:bones[id].joint.minDeg,max:bones[id].joint.maxDeg}));
    for(const id of ids.filter(id=>/^(thigh|humerus)-/.test(id)))params.push({id,k:"abductionDeg",min:-24,max:24});
    const residual=()=>{const f=solveChain(a.rig,offsets,root);return sites.flatMap(s=>position(f[s.anchor.bone].frame,s.anchor).sub(s.target).toArray());};
    for(let i=0;i<32;i++){
     const v=residual(),n=params.length,prev=params.map(p=>offsets[p.id][p.k]),dot=(v,w)=>v.reduce((n,x,i)=>n+x*w[i],0),loss=dot(v,v);if(loss<1e-9)break;
     const J=params.map(({id,k,min,max},i)=>{const h=prev[i]+.01>max?-.01:.01;offsets[id][k]=prev[i]+h;const w=residual();offsets[id][k]=prev[i];return w.map((x,j)=>(x-v[j])/h)});
     let enabled=params.map(()=>true),step;
     for(let k=0;k<=n;k++){step=linear(J.map((r,i)=>J.map((s,j)=>(enabled[i]&&enabled[j]?dot(r,s):0)+(i===j?1e-6:0))),J.map((r,i)=>enabled[i]?-dot(r,v):0));const hit=params.map((p,i)=>enabled[i]&&(prev[i]<=p.min+.00001&&step[i]<0||prev[i]>=p.max-.00001&&step[i]>0));if(!hit.some(Boolean))break;enabled=enabled.map((e,i)=>e&&!hit[i]);}
     for(const [j,p] of params.entries())offsets[p.id][p.k]=clamp(prev[j]+clamp(step[j],-3,3),p.min,p.max);
     const w=residual();if(dot(w,w)>=loss){for(const [j,p] of params.entries())offsets[p.id][p.k]=prev[j];break;}
    }
    for(const p of params){const value=round(offsets[p.id][p.k]);if(Math.abs(value-(poses[key.pose].bones[p.id]?.[p.k]??0))>.0001||key.bones?.[p.id]?.[p.k]!==undefined){key.bones??={};key.bones[p.id]={...key.bones[p.id],[p.k]:value};}}
   }
  }
 }
 writeFileSync(join(out,slug+"-plant.json"),JSON.stringify(cc));
}