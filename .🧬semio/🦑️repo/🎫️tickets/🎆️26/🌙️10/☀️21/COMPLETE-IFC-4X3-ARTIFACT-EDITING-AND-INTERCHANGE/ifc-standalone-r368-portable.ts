/** 📦 Composes the bounded earlier-edition initial open over admitted R367. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {updates as composed} from "./ifc-earlier-open-liveness-overlay";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command";
import sourcePlan from "./ifc-r367-source-plan.json";
import r366Plan from "./ifc-r366-source-plan.json";
const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts"),root=dirname(app),edition=resolve(root,"edition.ts"),helper=resolve(root,"ifc-worker-liveness.ts");
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
export const updates=new Map(composed);assert.equal(updates.size,17);
for(const row of sourcePlan.files)if(row.after!==null){
 const file=resolve(row.file),text=updates.get(file);assert.ok(text!==undefined,file);
 assert.equal(sha(text),file===edition?"00629b79120083357c46afa3f72c9bbf9b44d087d67939c289e7899cabf1e446":row.after,file);
}
assert.equal(sha(updates.get(helper)!),"053a1c880ca8a261da221554644d103885f08ca3a2925195a8d076d5dc70d658");
const retired=r366Plan.files.filter(row=>row.after===null);assert.equal(retired.length,2);
export const plan=[...[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:existsSync(file)?sha(readFileSync(file,"utf8")):null,after:sha(text) as string|null,bytes:Buffer.byteLength(text)})),...retired.map(row=>{const file=resolve(row.file),before=existsSync(file)?sha(readFileSync(file,"utf8")):null;assert.ok(before===null||before===row.before,file);return {file:row.file,before,after:null,bytes:0}})];
if(import.meta.main)await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),scope:"ifc-standalone-earlier-open-and-adaptive-preview",updates,plan,planFile:"ifc-standalone-r368-plan.json"});
