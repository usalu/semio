/** 🐾 Measure all contact spans in the three load transfers against independent three.js transforms. */
import {dir,join,readFileSync,Matrix4,Vector3} from "./animal-rig";
import {evaluateDrawing} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
export const cases=[["dairy-cow","lie-down"],["red-fox","mousing-pounce"],["labrador-dog","sit-and-pant"]];
export function probe(a,c){
 const cache=new Map<number,ReturnType<typeof evaluateDrawing>>();
 return c.contacts.map(s=>{
  const anchor=a.anchors.find(x=>x.id===s.anchor);let start,max=0,height=0,when=0,min=Infinity;
  const count=Math.ceil((s.toS-s.fromS)*48);
  for(let i=0;i<=count;i++){
   const time=+(s.fromS+(s.toS-s.fromS)*i/count).toFixed(7);
   const t=i===count?time-1e-8:time;
   if(!cache.has(t))cache.set(t,evaluateDrawing(a,{kind:"clip",clip:c.id,timeS:t}));
   const q=cache.get(t),{o,u,v,w}=q.bones[anchor.bone].frame;
   const m=new Matrix4().set(...["x","y","z"].flatMap(k=>[u[k],v[k],w[k],o[k]]),0,0,0,1);
   const p=new Vector3(anchor.x,anchor.y,anchor.z??0).applyMatrix4(m),v0=q.anchors[anchor.id];
   if(p.distanceTo(new Vector3(v0.at.x,v0.at.y,v0.z))>1e-9)throw Error("3D transform mismatch");
   start??=p;const d=1000*Math.hypot(p.x-start.x,p.z-start.z);
   if(d>max){max=d;when=t;} height=Math.max(height,1000*p.y);min=Math.min(min,1000*p.y);
  }
  return {id:s.anchor,from:s.fromS,max:+max.toFixed(2),when:+when.toFixed(3),height:+height.toFixed(2),min:+min.toFixed(2)};
 });
}
if(import.meta.main)for(const [slug,id] of cases){
 const a=JSON.parse(readFileSync(join(dir,slug,"🔣️.json"),"utf8")).asset;
 if(process.argv.includes("--candidate")){if(slug==='dairy-cow')for(const v of a.anchors.filter(x=>x.id.startsWith('contact-hock-'))){v.x=-.048;v.y=-.0802;}const c=JSON.parse(readFileSync(join(import.meta.dir,"🗑️generated",slug+"-plant.json"),"utf8"));a.clips[a.clips.findIndex(k=>k.id===id)]=c;}
 const result=probe(a,a.clips.find(k=>k.id===id)),bound=JSON.parse(readFileSync(join(import.meta.dir,"animal-transfer-limits.json"),"utf8"))[slug];console.log(slug,JSON.stringify(result));if(result.some(s=>s.max>bound.maxSlipMm||s.height>bound.maxHeightMm||s.min<-.5))throw Error("Planted contact outside tolerance: "+slug);
}