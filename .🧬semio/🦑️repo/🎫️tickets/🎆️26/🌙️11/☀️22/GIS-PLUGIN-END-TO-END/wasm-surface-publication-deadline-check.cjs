const assert = require("node:assert/strict");
const {readFileSync}=require("node:fs");
const {stripTypeScriptTypes}=require("node:module");
const policy="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🕸️wasm/🔣️policy/🟦️.ts";
const source=readFileSync(policy,"utf8");
const anchor="destination=>stageRepositoryArtifacts(destination,request.owner,package_.files,";
const from=source.indexOf(anchor),to=source.indexOf("\n",from);
assert(from>=0&&to>=0);
const invocation=source.slice(from,to).trimEnd().replace(/\);$/,"");
const base=stripTypeScriptTypes("const invoke="+invocation+";",{mode:"transform"})+"\nreturn invoke;";
const files=new Map([["surface.wasm","/owned/surface.wasm"]]),sha256="b".repeat(64),inventory={files:[{name:"surface.wasm",sha256}]};
const owner="surface",beforeCommit=async()=>{};
for(const timeout of [undefined,5000,0]){
 const calls=[];
 const handler=Function("stageRepositoryArtifacts","request","package_","beforeCommit","publicationTimeoutMs",base)((...args)=>{calls.push(args);return "staged";},{owner},{files,inventory},beforeCommit,timeout);
 assert.equal(handler("owned"),"staged");
 assert.deepEqual(calls,[["owned",owner,files,{beforeCommit,expectedDigests:new Map([["surface.wasm",sha256]]),...(timeout===undefined?{}:{timeoutMs:timeout})}]]);
}
const surface=readFileSync("🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust/📜️script.ts","utf8");
assert.match(surface,/publicationTimeoutMs: 5000/);
console.log("Surface uses a bounded exclusive publication wait and retains commit verification");
