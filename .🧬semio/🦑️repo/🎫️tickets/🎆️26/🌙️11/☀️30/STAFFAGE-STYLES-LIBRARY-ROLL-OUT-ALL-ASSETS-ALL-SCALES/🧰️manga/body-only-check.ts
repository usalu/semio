import {readFileSync as read} from "node:fs";
import {resolve,join} from "node:path";
const staff=resolve("🎓️teaching/🏛️architecture/🧍️staffage");
const {restBounds,boundsDeviation}=await import(join(staff,"🔨️modules/🧊️volume/📦️bounds/🟦️.ts"));
for(const a of process.argv.slice(2)){
  const dir=join(staff,"🗂️catalog",a);
  const asset=JSON.parse(read(join(dir,"🔣️.json"),"utf8")).asset;
  const r=JSON.parse(read(join(dir,"🎭️styles/manga/🔣️.json"),"utf8")).rendition;
  for(const [scale,v] of Object.entries(r.volumes) as [string,any][]){
    if(r.representations[scale])continue;
    const d=Number(scale),delta=boundsDeviation(restBounds(asset,v.body,d),restBounds(asset,asset.volumes[scale].body,d));
    console.log(asset.id,scale,v.body.length,Math.max(...delta)*100);
  }
}