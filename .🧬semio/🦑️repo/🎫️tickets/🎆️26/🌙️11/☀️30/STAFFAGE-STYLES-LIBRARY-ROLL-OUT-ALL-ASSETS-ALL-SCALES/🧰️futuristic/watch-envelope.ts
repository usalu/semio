/** ⌚ Measure the extreme shapes in the watch-checking elevation. */
import { evaluate } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
import { readFileSync } from "node:fs";
const folder="🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans/person-checking-watch/";
const asset=JSON.parse(readFileSync(folder+"🔣️.json","utf8")).asset;
const styled=JSON.parse(readFileSync(folder+"🎭️styles/futuristic/🔣️.json","utf8")).rendition;
for(const geo of [asset.representations["500"].geometry,styled.representations["500"].geometry]){
asset.representations["500"].geometry=geo;
const s=evaluate(asset,{kind:"pose",pose:asset.presentation.defaultPose},{kind:"scale",scale:{denominator:500}});
const all=s.shapes[process.argv[2]??"elevation"].filter(s=>s.shape.role!=="ground").flatMap(s=>s.rings.flat().map(p=>({id:s.shape.id,x:p.x,y:p.y})));
console.log(["x","y"].map(k=>{all.sort((a,b)=>a[k]-b[k]);return [all[0],all.at(-1)]}));
}
