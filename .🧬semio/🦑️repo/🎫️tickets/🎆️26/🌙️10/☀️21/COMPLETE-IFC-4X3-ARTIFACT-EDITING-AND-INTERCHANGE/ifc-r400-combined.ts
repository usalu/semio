/** 📦 Plans the combined exact topology and single-pass coordinate release over R398. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {dirname,relative,resolve} from "node:path";
import {planar,onePassSolidUpdates} from "./ifc-r400-one-pass-solid-source.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

export {planar,onePassSolidUpdates};
const app=resolve(dirname(planar),"../../🧪️prototype/app.ts");
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");

if(import.meta.main){
 const updates=await onePassSolidUpdates(),root=dirname(app);
 assert.equal(updates.size,6);
 const plan=await Promise.all([...updates].map(async([file,source])=>({
  file:relative(process.cwd(),file),before:hash(await Bun.file(file).text()),
  after:hash(source),bytes:Buffer.byteLength(source),
 })));
 await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),
  scope:"ifc-standalone-single-pass-solid-source",updates,plan,planFile:"ifc-standalone-r400-plan.json"});
}
