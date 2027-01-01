/** 📦 Plans the combined cavities, bent edges and split-cap tunnel release over installed R393. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,splitCapUpdates} from "./ifc-r396-split-cap-tunnel.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar};
const app=resolve(dirname(planar),"../../🧪️prototype/app.ts");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");

/** 🧰 Carries native cavity admission through the browser's real Type view dispatcher. */
export async function combinedUpdates(){
 const updates=await splitCapUpdates(),source=await Bun.file(app).text();
 const prior='item.id===row.entityIds[2]&&item.name==="IFCADVANCEDBREP"';
 const next='item.id===row.entityIds[2]&&(item.name==="IFCADVANCEDBREP"||item.name==="IFCADVANCEDBREPWITHVOIDS")';
 assert.equal(source.split(prior).length,2);
 updates.set(app,source.replace(prior,()=>next));
 return updates;
}

if(import.meta.main){
 const updates=await combinedUpdates(),root=dirname(app);
 assert.equal(updates.size,6);
 const plan=await Promise.all([...updates].map(async([file,source])=>({
  file:relative(process.cwd(),file),before:hash(await Bun.file(file).text()),
  after:hash(source),bytes:Buffer.byteLength(source),
 })));
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-split-cap-tunnel-combined",updates,plan,planFile:"ifc-standalone-r396-plan.json"});
}
