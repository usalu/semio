/** 🕺 Compare all posed figure drawings and name their controlling edges. */
import {readFileSync} from "node:fs";
import {evaluate} from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
for(const slug of process.argv.slice(2)){
 const dir="🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/"+slug+"/";
 const asset=JSON.parse(readFileSync(dir+"🔣️.json","utf8")).asset;
 const styled=JSON.parse(readFileSync(dir+"🎭️styles/futuristic/🔣️.json","utf8")).rendition;
 const variant={...asset,representations:styled.representations};
 for(const k of [50,100,200,500]){
  const errors=[];
  for(const p of asset.poses){
   const results=[asset,variant].map(a=>evaluate(a,{kind:"pose",pose:p.id},{kind:"scale",scale:{denominator:k}}).shapes);
   for(const v of ["elevation","front","plan"]){
    const edges=results.map(sh=>{const ps=sh[v].filter(s=>s.shape.role!=="ground").flatMap(s=>s.rings.flat().map(q=>({...q,id:s.shape.id})));return ["x","y"].flatMap(axis=>{ps.sort((a,b)=>a[axis]-b[axis]);return [ps[0],ps.at(-1)].map(q=>[q[axis],q.id]);});});
    for(let i=0;i<4;i++){const e=edges[0],f=edges[1],j=i-(i%2);errors.push({pose:p.id,view:v,axis:["x-","x+","y-","y+"][i],dev:100*Math.abs(e[i][0]-f[i][0])/(e[j+1][0]-e[j][0]),real:e[i],styled:f[i]});}
   }
  }
  errors.sort((a,b)=>b.dev-a.dev);console.log(slug,k,JSON.stringify(errors[0]),"excess",JSON.stringify([...new Set(errors.filter(e=>e.dev>6).map(e=>e.pose))]));
 }
}