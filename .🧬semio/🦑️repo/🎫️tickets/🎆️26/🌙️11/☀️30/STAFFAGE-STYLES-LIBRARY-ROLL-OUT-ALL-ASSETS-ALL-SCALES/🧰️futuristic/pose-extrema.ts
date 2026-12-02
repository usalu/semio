/** 📐 Inspect posed projection extrema and the shapes that determine them. */
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { readFileSync } from "node:fs";
const folder="🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/"+(process.argv[2].includes("/")?process.argv[2]:"👤️humans/"+process.argv[2])+"/";
const asset=JSON.parse(readFileSync(folder+"🔣️.json","utf8")).asset;
const styled=JSON.parse(readFileSync(folder+"🎭️styles/futuristic/🔣️.json","utf8")).rendition;
for(const geo of [asset.representations[process.argv[3]].geometry,styled.representations[process.argv[3]].geometry]){
asset.representations[process.argv[3]].geometry=geo;
const s=evaluate(asset,process.argv[5]&&!isNaN(Number(process.argv[5]))?{kind:"clip",clip:asset.presentation.defaultClip,timeS:Number(process.argv[5])}:{kind:"pose",pose:process.argv[5]??asset.presentation.defaultPose},{kind:"scale",scale:{denominator:Number(process.argv[3])}});
const all=s.shapes[process.argv[4]??"elevation"].filter(s=>s.shape.role!=="ground").flatMap(s=>s.rings.flat().map(p=>({id:s.shape.id,x:p.x,y:p.y})));
console.log([...new Set(all.sort((a,b)=>b.x-a.x).map(p=>p.id))].slice(0,5).map(id=>all.find(p=>p.id===id)));
console.log(["x","y"].map(k=>{all.sort((a,b)=>a[k]-b[k]);return [all[0],all.at(-1)]}));
}
