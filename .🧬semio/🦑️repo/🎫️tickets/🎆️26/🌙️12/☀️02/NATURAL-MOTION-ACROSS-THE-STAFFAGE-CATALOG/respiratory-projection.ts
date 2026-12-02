/** 📐 Prove surface binding preserves projected tapered and weighted geometry at zero airflow displacement. */
import assert from "node:assert/strict";
import {readFileSync,readdirSync,writeFileSync} from "node:fs";
import {resolve,join} from "node:path";
import {solidDrawingProjector,flattenGeometry,evaluateDrawing} from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🧮️evaluation/🟦️.ts";
const read=p=>JSON.parse(readFileSync(p,"utf8"));
const cat=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"), manifest=read(join(cat,"🔣️.json"));
const rows=[];
for(const [id,v] of Object.entries(read(join(import.meta.dir,"respiratory-modeling-vectors.json")))){
 const c=manifest.entries.find(e=>e.id===id).category;
 const folder=join(cat,manifest.categories.find(e=>e.id===c).folder,id);
 const a=read(join(folder,"🔣️.json")).asset;
 const map=new Map(a.rig.bones.filter(b=>b.surfaceOnly).map(b=>[b.id,b.parent]));
 assert(map.size>0,id);
 a.thermal.respiration.motion=[];
 const [clip,,timeS]=v.contacts[0];
 let tapers=0,skins=0,points=0,worst=0,followTips=0;
 for(const q of [{kind:"pose",pose:a.presentation.defaultPose},{kind:"clip",clip,timeS}]){
  const proj=solidDrawingProjector(a,q);
  if(id==="dairy-cow")for(const [lod,rep] of Object.entries(a.representations)){
   const followed=rep.geometry?.plan.filter(s=>map.has(s.bone)&&s.followTip)??[];
   if(!followed.length)continue;
   const source=JSON.parse(JSON.stringify(a),(k,v)=>["bone","axisBone"].includes(k)?map.get(v)??v:v);
   const selector={kind:"scale",scale:{denominator:Number(lod)}};
   const actual=evaluateDrawing(a,q,selector).shapes.plan,expected=evaluateDrawing(source,q,selector).shapes.plan;
   for(const s of followed){
    assert.deepEqual(actual.find(x=>x.shape.id===s.id).rings,expected.find(x=>x.shape.id===s.id).rings);
    followTips++;
   }
  }
  for(const r of [a,...readdirSync(join(folder,"🎭️styles")).map(style=>read(join(folder,"🎭️styles",style,"🔣️.json")).rendition)]){
   for(const rep of Object.values(r.representations))for(const [view,ss] of Object.entries(rep.geometry??{}))for(const s of ss){
    if(!map.has(s.bone) || (!s.solid?.zTip && !s.weights && !s.solid?.weights))continue;
    const source=JSON.parse(JSON.stringify(s),(k,v)=>["bone","axisBone"].includes(k)?map.get(v)??v:v);
    const profile=flattenGeometry(s).rings;
    const live=proj(s,profile,view),old=proj(source,profile,view);
    assert.equal(live.length,old.length,id+" "+s.id);
    for(let i=0;i<live.length;i++){
     assert.equal(live[i].length,old[i].length,id+" "+s.id);
     for(let j=0;j<live[i].length;j++){
      worst=Math.max(worst,Math.hypot(live[i][j].x-old[i][j].x,live[i][j].y-old[i][j].y));
      points++;
     }
    }
    if(s.solid?.zTip)tapers++;else skins++;
   }
  }
 }
 assert(worst<1e-9,id+" "+worst);rows.push({id,tapers,skins,followTips,points,worst});
}
writeFileSync(join(import.meta.dir,"🗑️generated","respiratory-projection.json"),JSON.stringify(rows));console.log(rows.reduce((n,r)=>n+r.points,0),"projected points");