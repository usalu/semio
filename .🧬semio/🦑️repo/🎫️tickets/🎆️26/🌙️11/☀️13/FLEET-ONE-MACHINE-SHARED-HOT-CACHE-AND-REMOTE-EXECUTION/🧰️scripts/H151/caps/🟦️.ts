import{test}from"bun:test";
import{existsSync}from"node:fs";
import{dirname,join}from"node:path";
const rootOf=()=>{let d=import.meta.dir;while(!existsSync(join(d,"MODULE.bazel"))&&dirname(d)!==d)d=dirname(d);return d;};
const B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
test("caps",async()=>{
 const code=rootOf(),log:string[]=[],root="/Users/ueli/.l/hcaps";
 const caller=await import(join(code,B+"📥️caller/📤️child/🟦️.ts")),routing=await import(join(code,"🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"));
 const bootstrap=await caller.createBuildBootstrapCapabilitiesV1(code,["show","projects"],{...process.env,SEMIO_WORKSPACE_ROOT:code,SEMIO_BUILD_TOOL:"nx"});
 log.push("keys "+Object.keys(bootstrap).join(","),"native "+("native" in bootstrap),"tool "+("tool" in bootstrap),"root "+bootstrap.workspaceRoot);
 const native=await import(join(code,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts"));
 try{log.push("authority "+native.readNativeCallerAuthorityV1(bootstrap).repositoryRoot);}catch(e){log.push("ERR "+String((e as Error).message).slice(0,600));}
 await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"h151-caps",maximumElapsedMilliseconds:60000},bootstrap,Date.now()),async(inv:any)=>{
  const control=routing.createIssuedResourceControlV1(inv,"graph:caps",0);
  try{const issued=await import("@semio-tech/process/leases");log.push("issued keys "+Object.keys(issued).filter(k=>/Capab/.test(k)).join(","));const caps=issued.readIssuedResourceControlCapabilitiesV1(control);log.push("control caps keys "+Object.keys(caps).join(",")+" native "+("native" in caps));}catch(e){log.push("ERR2 "+String((e as Error).message).slice(0,400));}
 });
 throw Error("REPORT\n"+log.join("\n"));
});
