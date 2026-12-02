/** 📐 Check the drawn edge envelope of each default pose and clip at the four authored scales. */
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { readFileSync } from "node:fs";
import { join } from "node:path";
const ticket=join(import.meta.dirname,"..");
const chunk=JSON.parse(readFileSync(join(ticket,"🗂️queue.json"),"utf8")).chunks.find(c=>c.id===process.argv[2]);
const read=(file:string)=>JSON.parse(readFileSync(file,"utf8"));
function bounds(shapes:any[]) {
 const pts=shapes.filter(p=>p.shape.role!=="ground").flatMap(p=>p.rings.flat());
 return [Math.min(...pts.map(v=>v.x)),Math.min(...pts.map(v=>v.y)),Math.max(...pts.map(v=>v.x)),Math.max(...pts.map(v=>v.y))];
}
for(const path of chunk.assets) {
 const base=join("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog",path), asset=read(join(base,"🔣️.json")).asset;
 const styled=structuredClone(asset);
 styled.representations=read(join(base,"🎭️styles/futuristic/🔣️.json")).rendition.representations;
 for(const denominator of [50,100,200,500]) for(const q of [{kind:"pose",pose:asset.presentation.defaultPose},{kind:"clip",clip:asset.presentation.defaultClip,timeS:0.35}]) {
 const states=[asset,styled].map(a=>evaluate(a,q,{kind:"scale",scale:{denominator}}));
 for(const view of ["elevation","front","plan"]) {
 const [real,actual]=states.map(s=>bounds(s.shapes[view]));
 const d=Math.max(...actual.map((n,i)=>Math.abs(n-real[i])/(real[2+i%2]-real[i%2])));
 if(d>.06)console.log(path,denominator,q.kind,view,(d*100).toFixed(1),real,actual);
 }
 }
}