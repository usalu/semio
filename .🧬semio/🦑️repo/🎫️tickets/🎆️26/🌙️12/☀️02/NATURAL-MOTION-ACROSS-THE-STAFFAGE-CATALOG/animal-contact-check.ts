/** 🐕 Check authored animal contact vectors against the native public evaluation and three.js. */
import {readFileSync,readdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {Matrix4,Vector3} from "three";
import {evaluateDrawing} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import {validateAsset} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts";
const dir="🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🐕️animals";
const read=file=>JSON.parse(readFileSync(file,"utf8"));
const fixtures=read(join(import.meta.dir,"animal-contact-vectors.json"));
const summary=[];
for(const slug of readdirSync(dir).sort()){
 if(process.argv.length>2&&!process.argv.slice(2).includes(slug))continue;
 const a=read(join(dir,slug,"🔣️.json")).asset;
 const issues=validateAsset(a);
 if(issues.length)console.error(slug,JSON.stringify(issues).slice(0,2000));
 for(const f of fixtures.filter(f=>f.asset===slug)){
  const c=a.clips.find(c=>c.id===f.clip);
  let worst=0;
  for(const span of c.contacts){
   const anchor=a.anchors.find(x=>x.id===span.anchor);
   const count=Math.ceil((span.toS-span.fromS)*c.fps);let first;
   for(let i=0;i<=count;i++){
    const t=Math.min(span.toS-1e-8,span.fromS+(span.toS-span.fromS)*i/count);
    const q=evaluateDrawing(a,{kind:"clip",clip:c.id,timeS:t});
    const {o,u,v,w}=q.bones[anchor.bone].frame;
    const m=new Matrix4().set(...["x","y","z"].flatMap(k=>[u[k],v[k],w[k],o[k]]),0,0,0,1);
    const p=new Vector3(anchor.x,anchor.y,anchor.z??0).applyMatrix4(m);
    const native=q.anchors[anchor.id];
    if(p.distanceTo(new Vector3(native.at.x,native.at.y,native.z))>1e-8)throw Error("World anchor mismatch");
    first??=p;worst=Math.max(worst,Math.hypot(p.x-first.x,p.z-first.z));
   }
  }
  if(worst>f.maxStanceSlipM)throw Error(`${slug}/${c.id} ${worst} > ${f.maxStanceSlipM}`);
  console.log(slug,c.id,worst.toFixed(5));
 }
 summary.push({slug,issues});
 if(issues.length)process.exitCode=1;
}
writeFileSync(join(import.meta.dir,"🗑️generated","animal-validation.json"),JSON.stringify(process.argv.length>2?[...read(join(import.meta.dir,"🗑️generated","animal-validation.json")).filter(x=>!summary.some(s=>s.slug===x.slug)),...summary]:summary,null,2));
