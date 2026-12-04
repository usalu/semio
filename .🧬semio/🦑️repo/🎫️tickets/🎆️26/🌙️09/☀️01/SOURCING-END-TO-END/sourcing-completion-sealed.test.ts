import {test,expect} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,resolve} from "node:path";

const library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),ticket=import.meta.dir;
const browser=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🚀️commands/🟦️.ts");
const patch=readFileSync(join(ticket,"sourcing-prepared-browser-completion.patch"),"utf8");
const section=patch.split(/^--- a\//mu).find(part=>resolve(part.split("\t")[0]!)===browser);
if(!section)throw Error("Browser completion candidate missing");
let candidate=readFileSync(browser,"utf8");
for(const hunk of section.split(/^@@[^\n]*\n/mu).slice(1)){
 const lines=hunk.split("\n");while(lines.at(-1)==="")lines.pop();
 const before=lines.filter(line=>line.startsWith(" ")||line.startsWith("-")).map(line=>line.slice(1)).join("\n");
 const after=lines.filter(line=>line.startsWith(" ")||line.startsWith("+")).map(line=>line.slice(1)).join("\n");
 if(!before||candidate.indexOf(before)<0||candidate.indexOf(before)!==candidate.lastIndexOf(before))throw Error("Browser candidate hunk mismatch");
 candidate=candidate.replace(before,after);
}
Bun.plugin({name:"ticket-browser-completion-candidate",setup(build){build.onLoad({filter:/🌐️browser-bundle\/🏗️materialization\/🚀️commands\/🟦️\.ts$/u},()=>({contents:candidate,loader:"ts"}));}});

test("genuine sealed preparation rejects forged completion and expired proof",async()=>{
 const base=join(ticket,"🗑️generated");mkdirSync(base,{recursive:true});
 const box=mkdtempSync(join(base,"sealed-")),root=join(box,"w"),cache=join(box,"c"),leases=join(box,"l");
 mkdirSync(join(root,"kernel"),{recursive:true});mkdirSync(cache);mkdirSync(leases);
 writeFileSync(join(root,"Cargo.toml"),'[workspace]\nresolver="2"\nmembers=["kernel"]\n[workspace.metadata.semio.repository]\nschema-version=1\nexclude-patterns=[]\nowner-manifests=["*/Cargo.toml"]\nmember-manifests=["kernel/Cargo.toml"]\n');
 writeFileSync(join(root,"kernel/Cargo.toml"),'[package]\nname="held"\nversion="0.1.0"\n[package.metadata.component]\npackage="semio:held"\n[package.metadata.semio]\ncomponent-kind="plugin"\n[lib]\npath="lib.rs"\n');
 writeFileSync(join(root,"kernel/lib.rs"),"pub fn a() {}\n");writeFileSync(join(root,"Cargo.lock"),"version = 4\n");
 const policy=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json");mkdirSync(join(policy,".."),{recursive:true});writeFileSync(policy,JSON.stringify({generatedDirectories:[]}));
 try{
  const routing=await import("@semio-tech/process/routing");
  const {createNativeBuildCallerCapabilitiesV1}=await import(join(library,"🏗️build/📥️caller/🟦️.ts"));
  const {nativeCallerPhaseV1}=await import(join(library,"⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts"));
  const {cargoPreparationControlV1}=await import(join(library,"⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts"));
  const {withPreparedCargoDependencyBatchV1}=await import(join(library,"🗂️workspaces/🦀️cargo/🛠️preparation/🟦️.ts"));
  const {withOwnedPlaygroundSourceCutV1}=await import(join(library,"🎛️commands/🛠️dev/📸️cut/🟦️.ts"));
  const {prepareComponentCutSealV1,sealPreparedComponentCutV1,requirePreparedComponentCutV1}=await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts"));
  const {requirePreparedBrowserCompletionV1}=await import(browser);
  const argv=["dev","playground","s","react","prototype","--source-cut"],caps=createNativeBuildCallerCapabilitiesV1(root,argv,"nx",{SEMIO_BUILD_MODE:"prototype"});
  await routing.withScriptProcessEnvelope(routing.createScriptProcessEnvelope({version:1,owner:"test:sealed-completion",maximumElapsedMilliseconds:45000},caps,Date.now()),async invocation=>{
   const control=routing.createIssuedResourceControlV1(invocation,"test:prepare",0),phase=nativeCallerPhaseV1(invocation,root,control),storage={version:1,directory:cache,leaseDirectory:leases,program:join(root,"program.ts")};
   let expired:unknown;
   await withOwnedPlaygroundSourceCutV1(root,invocation,argv,async cut=>{
    const pending=await withPreparedCargoDependencyBatchV1(storage,root,[{manifest:"Cargo.toml",packages:["held"]}],phase.leaseControl,async args=>{if(args[0]==="update")writeFileSync(join(root,"Cargo.lock"),"version = 4\n");},async()=>"cargo fixture",cargoPreparationControlV1(phase),async(held,receipt)=>prepareComponentCutSealV1(invocation,cut,phase.leaseControl,held,receipt,new Set(["held"])));
    const proof=sealPreparedComponentCutV1(pending,invocation,phase.leaseControl);expired=proof;
    expect(requirePreparedComponentCutV1(proof,invocation,phase.leaseControl).sourceRoot).toBe(cut.sourceRoot);
    expect(()=>requirePreparedComponentCutV1({...proof},invocation,phase.leaseControl)).toThrow();
    expect(()=>requirePreparedComponentCutV1(proof,invocation,{} as never)).toThrow();
    expect(()=>requirePreparedBrowserCompletionV1({},proof,invocation,phase.leaseControl,"held")).toThrow("Exact prepared browser completion required");
   });
   expect(()=>requirePreparedComponentCutV1(expired,invocation,phase.leaseControl)).toThrow();
  });
 }finally{rmSync(box,{recursive:true,force:true});}
},60000);
