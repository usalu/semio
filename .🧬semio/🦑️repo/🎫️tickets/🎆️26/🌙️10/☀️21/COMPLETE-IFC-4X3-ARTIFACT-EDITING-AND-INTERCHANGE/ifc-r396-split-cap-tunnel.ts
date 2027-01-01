/** 🛟 Certifies connected high-genus planar IFC shells with individual single-loop faces. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,bentEdgeUpdates} from "./ifc-r395-bent-planar-edge.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const app=resolve(dirname(planar),"../../🧪️prototype/app.ts");
const previous="2a28d28753526e109c414bf9fb02ef3b62bacef6efaa709608beed0fead7ae7e";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
function once(text:string,before:string,after:string){
 assert.equal(text.split(before).length,2,before);
 return text.replace(before,()=>after);
}

/** 🪢 Applies IFC's shell Euler relation with full manifold validation for nonzero genus. */
export async function splitCapUpdates(){
 let source=await Bun.file(planar).text();
 const updates=hash(source)===previous?new Map<string,string>():await bentEdgeUpdates();
 source=updates.get(planar)??source;
 assert.equal(hash(source),previous);
 source=once(source,'   if(holeCount?euler>2||euler%2!==0:euler!==2)return refuse("shell-topology");',
  '   if(euler>2||euler%2!==0||requireSupportingPlanes&&euler!==2)return refuse("shell-topology");');
 source=once(source,'   if(withVoids||coplanar||reentrant||concave||holeCount||subdivisions){',
  '   if(withVoids||coplanar||reentrant||concave||holeCount||subdivisions||euler!==2){');
 updates.set(planar,source);
 return updates;
}

if(import.meta.main){
 const updates=await splitCapUpdates(),root=dirname(app),source=updates.get(planar)!;
 const plan=[{file:relative(process.cwd(),planar),before:previous,after:hash(source),bytes:Buffer.byteLength(source)}];
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-split-cap-tunnel",updates,plan,planFile:"ifc-standalone-r396-plan.json"});
}
