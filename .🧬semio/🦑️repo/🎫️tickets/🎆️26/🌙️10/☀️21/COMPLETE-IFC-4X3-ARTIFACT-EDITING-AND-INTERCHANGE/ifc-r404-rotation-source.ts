/** 🛠️ Preserves exact STEP when rotating native 3D placements with optional axes. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,previewReadUpdates} from "./ifc-r403-preview-read-once.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const root=resolve(dirname(planar),"../../🧪️prototype");
const app=resolve(root,"app.ts"),edits=resolve(root,"source-edits.ts");
const previous="db32f9536904de7d6fb0138d58d3adbc605536083bd3459f25bc3fbb4d633112";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function replace(text:string,anchor:string,result:string){
 assert.equal(text.split(anchor).length,2,anchor);
 return text.replace(anchor,()=>result);
}

/** 🧭 Admits only IFC placement references to newly authored type-matched records. */
export async function rotationSourceUpdates(){
 const live=await Bun.file(edits).text(),upstream=hash(live)===previous?new Map<string,string>():(await previewReadUpdates()).delta;
 const base=upstream.get(edits)??live;
 assert.equal(hash(base),previous);
 let updated=replace(base,"quantityLength = false, placementSlot?:number","quantityLength = false, placementSlots?:ReadonlyMap<number,boolean>");
 updated=replace(updated,'} else if (!kind || kind !== replacementKind || kind==="placement-reference"&&slot!==placementSlot) return false;',`} else if(replacementKind==="placement-reference"){
          const optional=placementSlots?.get(slot);
          if(optional===undefined||before.kind!=="reference"&&!(optional&&before.kind==="unset"))return false;
        } else if (!kind || kind !== replacementKind) return false;`);
 updated=replace(updated,'      if(entity.name==="IFCCARTESIANPOINT"||entity.name==="IFCAXIS2PLACEMENT3D")placementTargets.set(entity.id,entity.name);',
  '      if(entity.name==="IFCCARTESIANPOINT"||entity.name==="IFCAXIS2PLACEMENT3D"||entity.name==="IFCDIRECTION")placementTargets.set(entity.id,entity.name);');
 const start=updated.indexOf('        const placement=name==="IFCLOCALPLACEMENT"'),end=updated.indexOf('        if (!await inspectArguments(',start);
 assert.ok(start>0&&end>start);
 updated=updated.slice(0,start)+`        const placementSlots=new Map<number,boolean>();
        if(placementTargets.size)for(const [slot,value] of slots){
          if(value.kind!=="reference")continue;
          const target=placementTargets.get(value.value);
          if(name==="IFCLOCALPLACEMENT"&&slot===1&&target==="IFCAXIS2PLACEMENT3D")placementSlots.set(slot,false);
          if(name==="IFCAXIS2PLACEMENT3D"&&slot===0&&target==="IFCCARTESIANPOINT")placementSlots.set(slot,false);
          if(name==="IFCAXIS2PLACEMENT3D"&&(slot===1||slot===2)&&target==="IFCDIRECTION")placementSlots.set(slot,true);
        }
`+updated.slice(end);
 updated=replace(updated,"sectionStation, quantityLength, placementSlot))","sectionStation, quantityLength, placementSlots))");
 return {upstream,delta:new Map([[edits,updated]])};
}

if(import.meta.main){
 const {upstream,delta}=await rotationSourceUpdates(),body=delta.get(edits)!;
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-rotation-placement-source",updates:new Map([...upstream,...delta]),
  plan:[{file:relative(process.cwd(),edits),before:previous,after:hash(body),bytes:Buffer.byteLength(body)}],
  planFile:"ifc-standalone-r404-plan.json"});
}
