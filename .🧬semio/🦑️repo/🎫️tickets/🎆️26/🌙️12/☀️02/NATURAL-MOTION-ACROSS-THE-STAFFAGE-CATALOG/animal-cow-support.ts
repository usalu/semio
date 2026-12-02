/** 🐄 Fit the cow's overlapping carpal, hock and hoof supports at each load-transfer key. */
import {dir,out,clamp,position,native,limb,measure,readFileSync,writeFileSync,join,solveChain,Vector3} from "./animal-rig";
const a=JSON.parse(readFileSync(join(dir,"dairy-cow","🔣️.json"),"utf8")).asset;
const c=a.clips.find(c=>c.id==="lie-down"),bones=Object.fromEntries(a.rig.bones.map(b=>[b.id,b]));
const targets=c.contacts.map(span=>{
 const anchor=a.anchors.find(x=>x.id===span.anchor),center=new Vector3();
 for(let i=0;i<15;i++)center.addScaledVector(native(a,c,span.fromS+(i+.5)*(span.toS-span.fromS)/15).point(anchor),1/15);
 center.y=0;return {...span,anchor,center};
});
function solve(A,b){
 for(let k=0;k<b.length;k++){
  const pivot=A[k][k];for(let j=k;j<b.length;j++)A[k][j]/=pivot;b[k]/=pivot;
  for(let i=0;i<b.length;i++)if(i!==k){const f=A[i][k];for(let j=k;j<b.length;j++)A[i][j]-=f*A[k][j];b[i]-=f*b[k];}
 }
 return b;
}
const before=measure(a,c);let best=before,chosen=c;
for(const limit of [12,25,40]){
 const cc=structuredClone(c);
 for(const key of cc.keys){
  const q=native(a,c,key.t),offsets=structuredClone(q.s.offsets);
  for(const suffix of ["hn","hf","fn","ff"]){
   const active=targets.filter(t=>t.anchor.id.endsWith("-"+suffix)&&key.t>=t.fromS-1e-8&&key.t<=t.toS+1e-8);
   if(!active.length)continue;
   const ids=[...new Set(active.flatMap(t=>limb(t.anchor,bones)))];
   for(let iter=0;iter<18;iter++){
    const f=solveChain(a.rig,offsets,q.s.root),n=ids.length,A=Array.from({length:n},(_,i)=>Array.from({length:n},(_,j)=>i===j?.000003:0)),b=Array(n).fill(0);
    for(const t of active){
     const p=position(f[t.anchor.bone].frame,t.anchor),anc=limb(t.anchor,bones);
     const delta=t.center.clone().sub(p);
     const J=ids.map(id=>{
      if(!anc.includes(id))return new Vector3();
      const {o,w}=f[id].frame;
      return new Vector3(...w).cross(p.clone().sub(new Vector3(...o))).multiplyScalar(Math.PI/180);
     });
     for(let i=0;i<n;i++){b[i]+=J[i].dot(delta);for(let j=0;j<n;j++)A[i][j]+=J[i].dot(J[j]);}
    }
    const step=solve(A,b);
    for(const [i,id] of ids.entries()){
     const j=bones[id].joint,v=q.s.offsets[id].angleDeg;
     offsets[id].angleDeg=clamp(offsets[id].angleDeg+clamp(step[i],-4,4),Math.max(v-limit,j.minDeg),Math.min(v+limit,j.maxDeg));
    }
   }
   for(const id of ids)if(Math.abs(offsets[id].angleDeg-q.s.offsets[id].angleDeg)>.02){
    key.bones??={};key.bones[id]={...key.bones[id],angleDeg:+offsets[id].angleDeg.toFixed(5)};
   }
  }
 }
 const m=measure(a,cc);console.log(limit,m);
 if(m.worst<best.worst&&m.rms<best.rms&&m.height<before.height+.005){best=m;chosen=cc;}
}
console.log("baseline",before,"selected",best);
writeFileSync(join(out,"cow-support.json"),JSON.stringify({original:c,clip:chosen,before,best}));
