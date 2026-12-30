import {resolve} from "node:path";
const root=resolve(process.argv[2]??"."),build=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const inference=await import(resolve(build,"🕸️graph/📥️inference/🟨️.mjs"));await inference.libraryBootstrap;
const observation=await import(resolve(build,"👁️observation/🟨️.mjs"));
const scripts=await import(resolve(build,"🕸️graph/📥️inference/🧭️script-inputs/🟨️.mjs"));
const nodes=await import(resolve(build,"🕸️graph/📥️inference/📦️project-nodes/🟨️.mjs"));
const owners=await import(resolve(build,"🕸️graph/📥️inference/🔎️owner-discovery/🟨️.mjs"));
const registryModule=await import(resolve(build,"🕸️graph/🧾️registry-reads/🟨️.mjs"));
const registry=process.argv.includes("--registry")?registryModule.currentOwnerRegistryV1(root):undefined;
console.log(JSON.stringify({registry:registry?registryModule.ownerRegistryDigestOnceV1(registry):null}));
const contracts=await observation.observeInferenceSnapshotV1(async()=>nodes.projectGeneratorContractsV1(root));
const controls=await observation.observeInferenceSnapshotV1(async()=>["🧰️framework/🔨️modules/🖼️assets/🔣️icons/🤖️generated/🔤️shortcodes/🟦️.ts","🧰️framework/🔨️modules/🖱️ui/🎨️styling/🤖️generated/🔤️tokens/🟦️.ts"].map(path=>owners.readBuildProducedCompileOutputV1(resolve(root,path),root,contracts,registry)));
console.log(JSON.stringify({controls}));
const cache=scripts.createScriptInputCache({workspaceRoot:root,registry,lateClosures:process.argv.includes("--late")});
cache.generatedOutput=(path:string,origin:unknown)=>owners.readBuildProducedCompileOutputV1(path,root,contracts,registry,origin);
if(process.argv.includes("--warm-styling")){const file=resolve(root,"🧰️framework/🔨️modules/🖱️ui/🎨️styling/🌓️theme/🌈️color/🟦️.ts");await observation.observeInferenceSnapshotV1(()=>scripts.closureApiV1(cache,root).closureOf([file],[],"test-discovery"));console.log(JSON.stringify({warmedGenerated:[...cache.generatedImports].map(([path,rows]:[string,unknown])=>({path,rows}))}));}
try{const result=await observation.observeInferenceSnapshotV1(()=>process.argv.includes("--detached")?scripts.deriveClosureRecipeV1(root,{fn:"tool-closure",name:"cargo-command",view:"native"},cache).then((row:any)=>row.value):process.argv.includes("--late")?scripts.closureApiV1(cache,root).derive({fn:"tool-closure",name:"cargo-command",view:"native"}):scripts.closureApiV1(cache,root).sharedClosureGroupReaders("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers","🔣️.json").find(([name]:[string,unknown])=>name==="toolClosure:cargo-command:native")[1]());console.log(JSON.stringify({ok:true,files:result.length,styling:result.filter((value:unknown)=>typeof value==="string"&&value.includes("🌈️color/🟦️.ts")),generated:[...cache.generatedImports]}));}
catch(error){console.log(JSON.stringify({ok:false,error:String(error),key:(error as any)?.key,values:(error as any)?.values,generated:[...cache.generatedImports]}));process.exitCode=1;}
