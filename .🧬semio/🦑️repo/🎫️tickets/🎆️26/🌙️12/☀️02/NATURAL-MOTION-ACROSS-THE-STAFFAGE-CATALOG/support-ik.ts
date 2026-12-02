/** 🦿 Fit bounded angles in a native rig against world-space contact vectors. */
import {clamp} from "./animal-rig";
export function fit(bones,offsets,params,residual){
 const bounds=params.map(([id,k])=>k==="angleDeg"?[bones[id].joint.minDeg??-180,bones[id].joint.maxDeg??180]:k==="twistDeg"?[bones[id].joint.twistMinDeg??-180,bones[id].joint.twistMaxDeg??180]:[-180,180]);
 const dot=(a,b)=>a.reduce((n,x,i)=>n+x*b[i],0),n=params.length;
 for(let rep=0;rep<60;rep++){
  const v=residual(),prev=params.map(([id,k])=>offsets[id][k]),loss=dot(v,v);if(loss<1e-10)break;
  const J=params.map(([id,k],i)=>{const h=prev[i]+.01>bounds[i][1]?-.01:.01;offsets[id][k]=prev[i]+h;const w=residual();offsets[id][k]=prev[i];return w.map((x,j)=>(x-v[j])/h)});
  let active=params.map(()=>true),d;
  for(let mode=0;mode<=n;mode++){const m=J.map((r,i)=>[...J.map((s,j)=>(active[i]&&active[j]?dot(r,s):0)+(i===j?1e-7:0)),active[i]?-dot(r,v):0]);
   for(let i=0;i<n;i++){const p=m[i][i];for(let j=i;j<=n;j++)m[i][j]/=p;for(let k=0;k<n;k++)if(k!==i){const ratio=m[k][i];for(let j=i;j<=n;j++)m[k][j]-=ratio*m[i][j];}}
   d=m.map(row=>row[n]);const hit=d.map((x,i)=>active[i]&&(prev[i]<=bounds[i][0]+1e-6&&x<0||prev[i]>=bounds[i][1]-1e-6&&x>0));if(!hit.some(Boolean))break;active=active.map((on,i)=>on&&!hit[i]);
  }
  let ok=false;for(const scale of [1,.5,.25,.125,.0625]){
   for(const [i,[id,k]] of params.entries())offsets[id][k]=clamp(prev[i]+scale*d[i]*Math.min(1,8/Math.max(...d.map(Math.abs))),...bounds[i]);
   const w=residual();if(dot(w,w)<loss){ok=true;break;}
  }
  if(!ok){for(const [i,[id,k]] of params.entries())offsets[id][k]=prev[i];break;}
 }
}
export function overrides(offsets,pose){
 const value={};
 for(const [id,o] of Object.entries(offsets)){
  const fields=Object.fromEntries(Object.entries(o).filter(([attr,x])=>Math.abs(x-(pose.bones[id]?.[attr]??0))>.00001).map(([k,x])=>[k,+x.toFixed(5)]));
  if(Object.keys(fields).length)value[id]=fields;
 }
 return value;
}