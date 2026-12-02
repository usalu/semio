/** 🛵 Replays the styled volume animations through stand touchdown. */
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { join,resolve } from "node:path";
import { Matrix4,Vector3 } from "three";
import v from "./vehicle-stand-vectors.json";
const root=resolve(import.meta.dir,"../../../../../../../");
const staffage=join(root,"🎓️teaching/🏛️architecture/🧍️staffage");
const { evaluateDrawing }=await import(join(staffage,"🔨️modules/🧮️evaluation/🟦️.ts"));
const { frameTimes,modelOf }=await import(join(staffage,"🔨️modules/🧊️volume/🟦️.ts"));
const { poseModel,tessellateSolid }=await import(join(root,"🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts"));
const read=(p:string)=>JSON.parse(readFileSync(p,"utf8"));
const main=read(join(staffage,"🧬️schema/🔣️.json")),styleSchema=read(join(staffage,"🧬️schema/🎭️style/🔣️.json"));
const validate=new Ajv({strict:false}).addSchema(main).addSchema(styleSchema).compile({$ref:styleSchema.$id+"#/$defs/RenditionDocument"});
for(const test of v.assets){
 const folder=join(staffage,"🗂️catalog",test.categoryFolder??"🚜️vehicles",test.asset),asset=read(join(folder,"🔣️.json")).asset;
 const clip=asset.clips.find(c=>c.id===test.clip),times=frameTimes(clip);
 for(const style of v.styles){
  const doc=read(join(folder,"🎭️styles",style,"🔣️.json"));
  if(!validate(doc))throw Error(JSON.stringify(validate.errors));
  const styling={style:read(join(staffage,"🗂️catalog/🎭️styles",style,"🔣️.json")).style,rendition:doc.rendition};
  const model=await modelOf(asset,{style,styling,scale:50,view:"light-solid",poses:[],clips:[test.clip]});
  const legs=model.solids.filter(s=>s.node==="stand");
  if(legs.length!==2)throw Error("Missing stand legs: "+style);
  let largest=0;
  for(const sample of test.timesS){
   const time=times.reduce((a,b)=>Math.abs(a-sample)<Math.abs(b-sample)?a:b);
   const pose=evaluateDrawing(asset,{kind:"clip",clip:test.clip,timeS:time});
   const replay=poseModel(model,{animation:test.clip,timeS:time});
   if(replay.issues.length)throw Error(JSON.stringify(replay.issues));
   const world=new Matrix4().fromArray(replay.world.stand);
   const vertices=legs.flatMap(leg=>{
    const mesh=tessellateSolid(leg,{chordM:.0002,minSegments:16,maxSegments:48});
    const result=[];
    for(let i=0;i<mesh.positions.length;i+=3)result.push(new Vector3(...mesh.positions.slice(i,i+3)).applyMatrix4(world));
    return result;
   });
   for(const id of (test.pads??["stand-foot-left","stand-foot-right"])){
    const {at,z}=pose.anchors[id],p=new Vector3(z,at.y,at.x);
    largest=Math.max(largest,Math.min(...vertices.map(v=>v.distanceTo(p))));
   }
  }
  console.log(test.asset,style,largest);
  if(largest>v.maxPadDistanceM)process.exitCode=1;
 }
}