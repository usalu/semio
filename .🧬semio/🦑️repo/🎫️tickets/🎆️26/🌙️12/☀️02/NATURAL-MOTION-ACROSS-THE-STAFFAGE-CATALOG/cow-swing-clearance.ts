/** 🐄 Clear the muzzle during kneeling and guide the released forehoof through its folding arc. */
import {dir,join,readFileSync,writeFileSync,native,position,solveChain,clamp} from "./animal-rig";
import {evaluateDrawing} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import {validateAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
const source=join(dir,"dairy-cow","🔣️.json"),raw=readFileSync(source,"utf8"),doc=JSON.parse(raw),a=doc.asset,c=a.clips.find(k=>k.id==="lie-down");
const bones=Object.fromEntries(a.rig.bones.map(b=>[b.id,b])),sites=["contact-ff","contact-carpus-ff"].map(id=>a.anchors.find(x=>x.id===id));
const start=native(a,c,2.9),end=native(a,c,3.2),startPos=sites.map(s=>start.point(s)),endPos=sites.map(s=>end.point(s));
for(const key of c.keys){
 if(!process.argv.includes('--swing-only')&&key.t>=2&&key.t<=6.5){
  const u=clamp((key.t-2)/.9,0,1)*clamp((6.5-key.t)/1.1,0,1),n=native(a,c,key.t);
  key.bones.neck={...key.bones.neck,angleDeg:+(n.s.offsets.neck.angleDeg+13*u).toFixed(5)};
 }
 if(key.t<=2.9||key.t>=3.2)continue;
 const u=(key.t-2.9)/.3,w=u*u*(3-2*u),q=native(a,c,key.t),offsets=q.s.offsets;
 const p=sites.map((s,i)=>startPos[i].clone().lerp(endPos[i],w));p[0].y+=.215*Math.sin(Math.PI*u);p[1].y+=.095*Math.sin(Math.PI*u);
 const params=["scapula-ff","humerus-ff","forearm-ff","cannon-ff","pastern-ff","hoof-ff"];
 for(const id of params)offsets[id].angleDeg=(1-w)*start.s.offsets[id].angleDeg+w*end.s.offsets[id].angleDeg;
 const residual=()=>{const f=solveChain(a.rig,offsets,q.s.root);return sites.flatMap((s,i)=>{const v=position(f[s.bone].frame,s).sub(p[i]);return [v.x,v.y]})};
 const dot=(a,b)=>a.reduce((n,x,i)=>n+x*b[i],0);
 for(let rep=0;rep<60;rep++){
  const v=residual(),prev=params.map(id=>offsets[id].angleDeg),loss=dot(v,v),J=params.map((id,i)=>{const h=prev[i]+.01>bones[id].joint.maxDeg?-.01:.01;offsets[id].angleDeg+=h;const w=residual();offsets[id].angleDeg=prev[i];return w.map((x,j)=>(x-v[j])/h)});
  const n=params.length,m=J.map((r,i)=>[...J.map((s,j)=>dot(r,s)+(i===j?2e-6:0)),-dot(r,v)]);
  for(let i=0;i<n;i++){const d=m[i][i];for(let j=i;j<=n;j++)m[i][j]/=d;for(let k=0;k<n;k++)if(k!==i){const f=m[k][i];for(let j=i;j<=n;j++)m[k][j]-=f*m[i][j]}}
  let ok=false;for(const scale of [1,.5,.25,.125]){for(const [i,id] of params.entries()){const lim=bones[id].joint;offsets[id].angleDeg=clamp(prev[i]+scale*clamp(m[i][n],-6,6),lim.minDeg,lim.maxDeg);}const v=residual();if(dot(v,v)<loss){ok=true;break;}}
  if(!ok){for(const [i,id] of params.entries())offsets[id].angleDeg=prev[i];break;}
 }
 for(const id of params)key.bones[id]={...key.bones[id],angleDeg:+offsets[id].angleDeg.toFixed(5)};
}
const errors=validateAsset(a);if(errors.length)throw Error(JSON.stringify(errors));
if(raw!==readFileSync(source,"utf8"))throw Error("Cow changed during contact refinement");
writeFileSync(source,JSON.stringify(doc,null,2)+(raw.endsWith("\n")?"\n":""));
