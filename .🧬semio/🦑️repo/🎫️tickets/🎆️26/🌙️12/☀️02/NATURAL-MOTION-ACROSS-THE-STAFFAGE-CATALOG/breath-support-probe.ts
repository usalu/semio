import {readFileSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";
const staffage=resolve("🎓️teaching/🏛️architecture/🧍️staffage");
const {evaluateDrawing}=await import(join(staffage,"🔨️modules/🧮️evaluation/🟦️.ts"));
const cat=join(staffage,"🗂️catalog"), read=p=>JSON.parse(readFileSync(p,"utf8")), manifest=read(join(cat,"🔣️.json"));
const folders=new Map(manifest.categories.map(x=>[x.id,x.folder])); const out=[];
for(const e of manifest.entries.filter(e=>["humans","animals"].includes(e.category))){
 const a=read(join(cat,folders.get(e.category),e.id,"🔣️.json")).asset;
 if(process.argv.length>2 && !process.argv.slice(2).includes(e.id))continue; if(!a.thermal?.respiration?.motion?.length)continue;
 const b=structuredClone(a);b.thermal.respiration.motion=[];
 for(const c of a.clips){if(!c.contacts.length)continue;
  const times=new Set(); for(const s of c.contacts)for(let i=0;i<8;i++)times.add(s.fromS+(s.toS-s.fromS)*(i+.5)/8);
  const metrics=new Map(c.contacts.map((s,i)=>[i,{max:0,time:0}]));
  for(const t of times){const x=evaluateDrawing(a,{kind:"clip",clip:c.id,timeS:t}),y=evaluateDrawing(b,{kind:"clip",clip:c.id,timeS:t});
   c.contacts.forEach((s,i)=>{if(t<s.fromS||t>=s.toS)return;let p=x.anchors[s.anchor],q=y.anchors[s.anchor];if(!p||!q)return;let d=Math.hypot(p.at.x-q.at.x,p.at.y-q.at.y,p.z-q.z);if(d>metrics.get(i).max)metrics.set(i,{max:d,time:t})})}
  c.contacts.forEach((s,i)=>{const m=metrics.get(i);if(m.max>.0001){const an=a.anchors.find(x=>x.id===s.anchor);out.push({asset:e.id,category:e.category,clip:c.id,anchor:s.anchor,kind:an?.kind,support:an?.support,bone:an?.bone,span:[s.fromS,s.toS],...m})}})
 }
 console.error(e.id);
}
out.sort((a,b)=>b.max-a.max);writeFileSync(resolve(import.meta.dir,"🗑️generated","breath-support-results.json"),JSON.stringify(out,null,2));console.log(JSON.stringify(out.slice(0,40),null,2));
