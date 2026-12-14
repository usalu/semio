import {strict as assert} from "node:assert";
import {join,resolve} from "node:path";

const workspace=process.cwd(),cut="/Users/ueli/.lv/o/3f08/c/5f12a533bfec",digest="5f12a533bfece42248b41697355de5ac01071777a30562b7c2339c2a54aa4047";
assert.equal(resolve(workspace),"/Users/ueli/Documents/semio");
const load=(path:string)=>import(join(cut,path));
const {withExistingCheckoutSnapshotV1}=await load("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
await withExistingCheckoutSnapshotV1(workspace,cut,new AbortController().signal,async snapshot=>{
 assert.equal(snapshot.digest,digest);
 const routing=await load("🧰️framework/🔨️modules/🏃️process/🧭️routing/🟦️.ts");
 const entry=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts");
 const birth=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🌱️birth/🟦️.ts");
 const request=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts");
 const native=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts");
 const workflow=await load("🧰️framework/🛍️products/💻️os/🔨️modules/🏃️run/🏗️bootstrap/🟦️.ts");
 const cases=[{args:["dev","playground","sourcing","native","prototype"],mode:"prototype"},{args:["dev","workflow",digest,"sourcing,puzzle","--","--host-driver-policy","policy.json","bundle"],mode:"release"}];
 assert.equal(request.rootDevPlaygroundRequestV1([...cases[0]!.args,`--source-cut=${digest}`]),null);
 assert.equal(request.rootDevPlaygroundRequestV1(cases[0]!.args)?.renderer,"native");
 assert.deepEqual([...workflow.readWorkflowRunRequestV1(cases[1]!.args.slice(2)).pluginIds],["sourcing","puzzle"]);
 for(const row of cases){
  class Inspect extends routing.Script{async run(words:string[]){assert.deepEqual(words,row.args.slice(1));assert.equal(native.sameCallerCheckoutV1(this.invocation.capabilities,workspace),true);assert.equal(native.readNativeCallerAuthorityV1(this.invocation.capabilities).original.buildMode,row.mode);console.log(JSON.stringify({version:1,implementationCut:snapshot.digest,request:row.args.slice(0,2),mode:row.mode,issuedOriginal:true}));}}
  await entry.runWorkspaceScriptMain(new routing.ScriptRouter(workspace,workspace).register("dev",Inspect),{argv:row.args,freshCapabilities:()=>birth.rootCommandFreshCapabilitiesV1(workspace,row.args,process.env)});
 }
});
