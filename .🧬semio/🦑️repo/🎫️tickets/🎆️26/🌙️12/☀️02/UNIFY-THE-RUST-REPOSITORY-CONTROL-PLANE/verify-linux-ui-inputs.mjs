/** 🎚️ Prove the sealed UI source owners can publish their Rust inputs as the Linux checkout user. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstatSync,readFileSync,statSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const root=process.cwd();
const owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/🎚️ui-inputs";
const {projectRepoUiRustInputsV1,publishRepoUiRustInputsV1}=await import(pathToFileURL(join(root,owner,"🟦️.ts")).href);
const plan=projectRepoUiRustInputsV1(root);
const digest=bytes=>createHash("sha256").update(bytes).digest("hex");
assert.equal(plan.length,2);
for(const {path} of plan)assert.equal(lstatSync(join(root,path),{throwIfNoEntry:false}),undefined);
assert.equal(publishRepoUiRustInputsV1(root,plan,()=>{}),2);
const observed=plan.map(({path,content})=>{
 const file=join(root,path),bytes=readFileSync(file),modified=statSync(file,{bigint:true}).mtimeNs;
 assert.equal(digest(bytes),digest(content));
 return {path,bytes:bytes.length,sha256:digest(bytes),modified};
});
assert.equal(publishRepoUiRustInputsV1(root,plan,()=>{}),0);
for(const {path,modified} of observed)assert.equal(statSync(join(root,path),{bigint:true}).mtimeNs,modified);
console.log("SEMIO_LINUX_PRISTINE_UI_INPUTS_PASS",JSON.stringify(observed.map(({modified,...evidence})=>evidence)));
