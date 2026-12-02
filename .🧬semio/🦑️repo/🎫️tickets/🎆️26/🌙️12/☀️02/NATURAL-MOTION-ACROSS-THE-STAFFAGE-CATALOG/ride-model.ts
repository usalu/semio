/** 🛴 Compares native animated model transforms with independent Three.js world points. */
import Ajv from "ajv";
import { readFileSync } from "node:fs";
import { resolve, join } from "node:path";
import { Matrix4, Vector3 } from "three";
import ride from "./ride-support-vectors.json";
import parked from "./parked-support-vectors.json";

const root = resolve(import.meta.dir, "../../../../../../../");
const base = join(root, "🎓️teaching/🏛️architecture/🧍️staffage");
const { evaluateDrawing } = await import(join(base,"🔨️modules/🧮️evaluation/🟦️.ts"));
const { frameTimes, modelOf } = await import(join(base,"🔨️modules/🧊️volume/🟦️.ts"));
const { validateAsset } = await import(join(base,"🔨️modules/🗂️catalog/🟦️.ts"));
const { validateRendition } = await import(join(base,"🔨️modules/🗂️catalog/🎭️styles/🟦️.ts"));
const { poseModel } = await import(join(root,"🧰️framework/🔨️modules/🧊️3d/🗿️model/🟦️.ts"));
const read = p => JSON.parse(readFileSync(p,"utf8"));
const main = read(join(base,"🧬️schema/🔣️.json"));
const styleSchema = read(join(base,"🧬️schema/🎭️style/🔣️.json"));
const ajv = new Ajv({strict:false}).addSchema(main).addSchema(styleSchema);
const assetValid = ajv.compile({$ref:main.$id+"#/$defs/AssetDocument"});
const styleValid = ajv.compile({$ref:styleSchema.$id+"#/$defs/RenditionDocument"});
for (const test of [...Object.values(ride),...parked,{asset:ride.scooter.asset,clip:ride.scooter.cruise.clip}]) {
  if(process.argv[2]&&test.clip!==process.argv[2])continue;
  const space=test.clip===ride.scooter.cruise.clip?"world":"in-place";
  const folder = join(base,"🗂️catalog/👤️humans",test.asset);
  const doc = read(join(folder,"🔣️.json"));
  if(!assetValid(doc))throw Error(JSON.stringify(assetValid.errors));
  const a = doc.asset;
  const ids = test.asset==="e-scooter-rider"?["ball-r","grip-l","contact-f"]:test.asset==="person-pushing-bicycle"?["stand-foot-l","heel-r","grip-r"]:["wheel-rear-r","wheel-front-l","heel-r","grip-r"];
  const c = a.clips.find(q=>q.id===test.clip);
  const errors = validateAsset(a);
  console.log(test.asset,errors.length,errors.slice(0,8).map(e=>[e.code,e.path,e.message.en]));
  if(errors.length)process.exitCode=1;
  for (const style of ["aquarell","manga","goofy","retro","futuristic","realistic"]) {
    const doc = style==="realistic"?undefined:read(join(folder,"🎭️styles",style,"🔣️.json"));
    if(doc&&!styleValid(doc))throw Error(style+" "+JSON.stringify(styleValid.errors));
    const styling = doc?{style:read(join(base,"🗂️catalog/🎭️styles",style,"🔣️.json")).style,rendition:doc.rendition}:undefined;
    if(styling){const errors=validateRendition(a,styling.style,styling.rendition);if(errors.length){console.log(test.asset,style,errors.slice(0,8));process.exitCode=1;}}
    if(!["realistic","goofy","manga"].includes(style))continue;
    const model = await modelOf(a,{style,styling,scale:style==="manga"?200:50,view:"light-solid",poses:[],clips:[c.id],...(space==="world"?{clipSpace:space}:{})});
    let max = 0;
    for(const time of frameTimes(c).filter((_,i)=>!(i%3))) {
      const pose = evaluateDrawing(a,{kind:"clip",clip:c.id,timeS:time,...(space==="world"?{space}:{})});
      const replay = poseModel(model,{animation:c.id,timeS:time});
      if(replay.issues.length)throw Error(JSON.stringify(replay.issues));
      for(const id of ids) {
        const anchor=a.anchors.find(x=>x.id===id);
        const point=new Vector3(anchor.x,anchor.y,-(anchor.z??0)).applyMatrix4(new Matrix4().fromArray(replay.world[anchor.bone]));
        const expected=pose.anchors[id];
        max=Math.max(max,point.distanceTo(new Vector3(expected.z,expected.at.y,expected.at.x)));
      }
    }
    console.log(test.asset,style,max);
    if(max>.00001)process.exitCode=1;
  }
}
