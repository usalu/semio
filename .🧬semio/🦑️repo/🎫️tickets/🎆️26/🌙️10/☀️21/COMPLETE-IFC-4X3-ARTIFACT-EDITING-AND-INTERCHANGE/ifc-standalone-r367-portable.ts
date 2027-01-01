/** 🧩 Composes bounded import liveness and adaptive owned preview over admitted R366. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {dirname,relative,resolve} from "node:path";
import {updates as liveness} from "./ifc-worker-liveness-overlay";
import {ifcAdaptiveSweepOverlay,kernel,triangulated} from "./ifc-adaptive-sweep-overlay";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command";
import sourcePlan from "./ifc-r366-source-plan.json";
const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts"),root=dirname(app),sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const expected=new Map([[kernel,"09f6476cbc6347dcc683dd45e7fb55957873eab06d5cc23e3e7bf050b029102b"],[triangulated,"3428b7a46ea46acd4216702299cf0962acbf79516a396339c9544ac0291fa301"]]);
const livenessExpected=new Map([[app,"6bde16351723d5e4775869045c01016d974b6885b47942046f29d49ca12c50b6"],[resolve(root,"edition.ts"),"d7f5515af8a90532e75fa876da3875f95ef6c7419b9d38d854542e8d0e32fbd9"],[resolve(root,"ifc-worker-liveness.ts"),"053a1c880ca8a261da221554644d103885f08ca3a2925195a8d076d5dc70d658"]]);
for(const [file,digest] of livenessExpected){const text=liveness.get(file);assert.ok(text!==undefined,file);assert.equal(sha(text),digest,file)}
export const updates=new Map(liveness);
for(const [file,text] of ifcAdaptiveSweepOverlay()){assert.ok(!updates.has(file),file);assert.equal(sha(text),expected.get(file));updates.set(file,text)}
assert.equal(updates.size,17);
const retired=sourcePlan.files.filter(row=>row.after===null);assert.equal(retired.length,2);
export const plan=[...[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:existsSync(file)?sha(readFileSync(file,"utf8")):null,after:sha(text) as string|null,bytes:Buffer.byteLength(text)})),...retired.map(row=>{const file=resolve(row.file),before=existsSync(file)?sha(readFileSync(file,"utf8")):null;assert.ok(before===null||before===row.before,file);return {file:row.file,before,after:null,bytes:0}})];
if(import.meta.main)await standaloneReleaseCommand({app,html:resolve(root,"index.html"),build:resolve(root,"build.ts"),scope:"ifc-standalone-liveness-and-adaptive-preview",updates,plan,planFile:"ifc-standalone-r367-plan.json"});
