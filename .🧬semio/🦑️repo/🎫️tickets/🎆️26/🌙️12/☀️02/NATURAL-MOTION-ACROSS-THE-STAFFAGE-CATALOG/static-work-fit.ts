/** 👣 Fit the horizontal soles to their original support plane while preserving authored hand and prop actions. */
import {readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {native,position,solveChain,clamp,out} from "./animal-rig";
import {humans,jobs,screen} from "./static-work-support";
import {validateAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
const limits=JSON.parse(readFileSync(join(import.meta.dir,"static-work-vectors.json"),"utf8"));
const round=x=>+x.toFixed(5);
function solve(m){
 const n=m.length;
 for(let i=0;i<n;i++){const d=m[i][i];for(let j=i;j<=n;j++)m[i][j]/=d;for(let k=0;k<n;k++)if(k!==i){const ratio=m[k][i];for(let j=i;j<=n;j++)m[k][j]-=ratio*m[i][j];}}
 return m.map(r=>r[n]);
}
for(const [slug,clips] of Object.entries(jobs)){
 if(!limits[slug]||process.argv[2]&&process.argv[2]!==slug&&process.argv[2]!=='--apply')continue;
 const file=join(humans,slug,"🔣️.json"),raw=readFileSync(file,"utf8"),doc=JSON.parse(raw),a=doc.asset,bones=Object.fromEntries(a.rig.bones.map(b=>[b.id,b])),poses=Object.fromEntries(a.poses.map(p=>[p.id,p]));
 for(const cid of clips){
  const c=a.clips.find(k=>k.id===cid),cc=structuredClone(c);
  if(slug==="person-with-umbrella")cc.rootMotion="plant";
  else if(slug==="person-in-winter-coat"){
   const base=native(a,c,0).s.offsets;
   const source=[...cc.keys];cc.keys=[];
   for(const time of [0,.05,.4,.65,.7,1.2,1.25,1.6,1.85,1.9,2.4]){
    const anchor=source.find(k=>k.t===time)??source.findLast(k=>k.t<=time);
    const key={...anchor,t:time,ease:[.05,1.25].includes(time)?'out':'in',bones:{...anchor.bones}};
    if(!source.some(k=>k.t===time))key.pose="hands-in-pockets";
    for(const side of ["l","r"]){
     if(side==="r"&&time===.4||side==="l"&&time===1.6)continue;
     for(const part of ["thigh","shank","foot","toe"]){const id=part+"-"+side;if(!base[id])continue;key.bones[id]={...base[id]};}
    }
    cc.keys.push(key);
   }
  }else if(slug==="worker-carrying-box"){
   const lift=a.clips.find(k=>k.id==="squat-lift");
   const times=new Set([...c.keys.map(k=>k.t),...lift.keys.filter(k=>k.t>=.7&&k.t<=2.6).map(k=>round((2.6-k.t)*2.2/1.9))]);
   cc.keys=[...times].sort((a,b)=>a-b).map(t=>{
    const ref=c.keys.findLast(k=>k.t<=t),pose=poses[ref.pose],s=native(a,lift,t>=2.2?.7:(2.6-t*1.9/2.2)).s,bones={};
    for(const [id,o] of Object.entries(s.offsets)){const props=Object.fromEntries(Object.entries(o).filter(([attr,x])=>Math.abs(x-(pose.bones[id]?.[attr]??0))>.00001).map(([k,x])=>[k,round(x)]));if(Object.keys(props).length)bones[id]=props;}
    return {t,pose:ref.pose,ease:"smooth",bones};
   });
  }else if(["standing-adult","tour-guide","waiter-with-tray"].includes(slug)){
   const flat=native(a,c,0).s.offsets;
   for(const k of cc.keys){
    const orig=native(a,c,k.t).s.offsets;
    const knee=slug==="tour-guide"?clamp(Math.abs(orig.torso.twistDeg)*.18,0,3):slug==="waiter-with-tray"?clamp(Math.abs(orig.torso.angleDeg-flat.torso.angleDeg)*.2,0,1.5):Math.abs(orig.torso.angleDeg-flat.torso.angleDeg)*.45;
    for(const side of ["l","r"])for(const [part,gain] of [["thigh",1],["shank",-2],["foot",1]]){
     const id=part+"-"+side;k.bones??={};k.bones[id]={...k.bones[id],angleDeg:round(flat[id].angleDeg+knee*gain)};
    }
   }
  }else {
   const feet=[...new Set(c.contacts.filter(s=>/^(heel|contact|ball)-[lr]$/.test(s.anchor)).map(s=>s.anchor))].map(id=>a.anchors.find(x=>x.id===id));
   const initial=native(a,c,0),targets=Object.fromEntries(feet.map(f=>{const p=initial.point(f);p.y=0;return [f.id,p]}));
   const step=["walking-toddler","worker-with-jackhammer"].includes(slug)?.08:slug==="standing-adult"?.075:slug==="worker-carrying-box"?.1:.22;
   for(let i=1;i<c.keys.length;i++){
    const l=c.keys[i-1],r=c.keys[i],count=Math.ceil((r.t-l.t)/step);
    for(let n=1;n<count;n++){
     const tm=round(l.t+(r.t-l.t)*n/count),s=native(a,c,tm).s,pose=poses[l.pose],over={};
     for(const [id,o] of Object.entries(s.offsets)){
      const props=Object.fromEntries(Object.entries(o).filter(([attr,x])=>Math.abs(x-(pose.bones[id]?.[attr]??0))>.00001).map(([k,x])=>[k,round(x)]));if(Object.keys(props).length)over[id]=props;
     }
     cc.keys.push({t:tm,pose:pose.id,ease:"smooth",bones:over});
    }
   }
   cc.keys.sort((l,r)=>l.t-r.t);
   for(const key of cc.keys){
    const t=key.t,q=native(a,c,t),root={...q.s.root},offsets=q.s.offsets;
    if(slug==="worker-with-jackhammer")root.y-=.065;
    if(slug==="worker-carrying-box"&&t<2.2)root.y-=.008*Math.sin(Math.PI*t/2.2);
    if(["standing-adult","tour-guide","waiter-with-tray"].includes(slug))root.y-=.009;
    for(const side of ["l","r"]){
     const sites=feet.filter(f=>f.id.endsWith("-"+side));
     const params=["thigh","shank","foot"].map(n=>({id:n+"-"+side,k:"angleDeg"}));params.push({id:"thigh-"+side,k:"abductionDeg"},{id:"foot-"+side,k:"abductionDeg"});if(slug==='walking-toddler')params.push({id:'thigh-'+side,k:'twistDeg'},{id:'shank-'+side,k:'abductionDeg'},{id:'foot-'+side,k:'twistDeg'});
     for(let rep=0;rep<34;rep++){
      const residual=()=>{const f=solveChain(a.rig,offsets,root);return sites.flatMap(s=>position(f[s.bone].frame,s).sub(targets[s.id]).toArray())},v=residual(),prev=params.map(p=>offsets[p.id][p.k]),dot=(v,w)=>v.reduce((n,x,i)=>n+x*w[i],0),loss=dot(v,v);
      if(loss<1e-10)break;
      const bounds=params.map(({id,k})=>k==="angleDeg"?[bones[id].joint.minDeg,bones[id].joint.maxDeg]:[-25,25]);
      const J=params.map(({id,k},i)=>{const h=prev[i]+.01>bounds[i][1]?-.01:.01;offsets[id][k]+=h;const w=residual();offsets[id][k]=prev[i];return w.map((x,j)=>(x-v[j])/h)});
      let enabled=params.map(()=>true),d;
      for(let k=0;k<=params.length;k++){
       d=solve(J.map((r,i)=>[...J.map((s,j)=>(enabled[i]&&enabled[j]?dot(r,s):0)+(i===j?1e-7:0)),enabled[i]?-dot(r,v):0]));
       const bad=d.map((x,i)=>enabled[i]&&(prev[i]<=bounds[i][0]+1e-7&&x<0||prev[i]>=bounds[i][1]-1e-7&&x>0));if(!bad.some(Boolean))break;enabled=enabled.map((e,i)=>e&&!bad[i]);
      }
      let ok=false;for(const scale of [1,.5,.25,.125]){for(const [i,p] of params.entries())offsets[p.id][p.k]=clamp(prev[i]+scale*clamp(d[i],-6,6),...bounds[i]);const v=residual();if(dot(v,v)<loss){ok=true;break;}}
      if(!ok){for(const [i,p] of params.entries())offsets[p.id][p.k]=prev[i];break;}
     }
     for(const p of params){const v=round(offsets[p.id][p.k]);if(Math.abs(v-(poses[key.pose].bones[p.id]?.[p.k]??0))>.0001||key.bones?.[p.id]?.[p.k]!==undefined){key.bones??={};key.bones[p.id]={...key.bones[p.id],[p.k]:v};}}
    }
   }
  }
  a.clips[a.clips.indexOf(c)]=cc;console.log(slug,cid,screen(a,cc));
 }
 const errors=validateAsset(a);console.log(slug,"semantic",errors.map(e=>[e.code,e.data?.bone,e.data?.shapes]));writeFileSync(join(out,slug+'-working.json'),JSON.stringify(a.clips.filter(c=>clips.includes(c.id))));
 const failures=clips.flatMap(id=>screen(a,a.clips.find(c=>c.id===id)).filter(([s,d,h])=>/^(heel|ball|contact)-[lr]$/.test(s)&&(d>limits[slug][id].slipMm||h>limits[slug][id].heightMm)));
 if(errors.length||failures.length)continue;
 if(process.argv.includes("--apply")){if(raw!==readFileSync(file,"utf8"))throw Error("Changed "+slug);writeFileSync(file,JSON.stringify(doc,null,2)+(raw.endsWith("\n")?"\n":""));}
}