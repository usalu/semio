import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve,join} from "node:path";
import {mkdirSync,mkdtempSync,writeFileSync,readFileSync,rmSync} from "node:fs";
import {createHash} from "node:crypto";
import {createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1} from "@semio-tech/process/routing";
import {stageArtifacts,requirePublishedArtifactGenerationV1} from "@semio-tech/process/artifact-publication";
import {loadProductFunctionsV1} from "@semio-tech/process/testing/extracted-function";
import fixture from "./🧪️native-site-candidate.json";

const candidate=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📥️candidate/🟦️.ts"),stage=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️stage/🟦️.ts");
test("native candidate holds the exact Vite generation through consumption",async()=>{
 let mutation="exact",active=false;const events:string[]=[],invocation={},control={signal:new AbortController().signal},artifact={path:fixture.path,owner:fixture.owner,files:["index.html"],control,recheck:async()=>{if(!active)throw Error("released early");events.push("artifact")}},group={};
 const collector={use:async(value:any,body:any)=>{expect(value).toBe(group);if(mutation==="changed-group")throw Error("generation differs");active=true;try{return await body()}finally{active=false}}};
 const ports={withLocalSiteCandidateV1:async(_o:any,_c:any,withVite:any)=>withVite(control,async(a:any)=>{expect(active).toBe(true);expect(a).toBe(artifact);events.push("body");return "receipt"}),withRepositoryCacheStoreV1:async(_w:any,_n:any,_i:any,_c:any,body:any)=>body({root:"/products",storage:{},control},control),viteStorageLayoutV1:()=>({output:fixture.path}),artifactsStorageSchema:{definitions:{Protocol:{const:{maximumOutputBytes:100,maximumFiles:5}}}},requireNativeSiteGenerationsV1:(value:any,_i:any,expected:any)=>{if(value!==collector)throw Error("foreign collector");expect(expected).toEqual([{path:fixture.path,owner:fixture.owner}]);return collector},withRepositoryArtifactGroupV1:async(options:any,body:any)=>{expect(options.retainFileDigests).toBe(true);return body(group)},withRepositoryArtifactGroupTaskV1:async(_g:any,_i:any,body:any)=>body({artifacts:[artifact],recheck:async()=>{expect(active).toBe(true);events.push("group")}})};
 const api=await loadProductFunctionsV1(candidate,["withNativeLocalSiteCandidateV1"],ports),base={workspace:"/workspace",variant:fixture.variant,invocation,scratch:{},expectedVitePath:fixture.path,generations:collector,source:{lane:{}}};
 expect(await api.withNativeLocalSiteCandidateV1(base,async()=>{})).toBe("receipt");expect(events).toEqual(["group","body","artifact","group"]);
 await expect(api.withNativeLocalSiteCandidateV1({...base,expectedVitePath:"/other"},async()=>{})).rejects.toThrow("path");
 await expect(api.withNativeLocalSiteCandidateV1({...base,generations:{}},async()=>{})).rejects.toThrow("foreign collector");
 mutation="changed-group";await expect(api.withNativeLocalSiteCandidateV1(base,async()=>{})).rejects.toThrow("generation differs");
});
test("native stage refuses a foreign selected variant",async()=>{
 const ports={requireIssuedResourceControlInvocationV1:()=>{},readNativeCallerAuthorityV1:()=>({role:"build-orchestration",original:{buildMode:"release",arguments:["repo","dev","browser-site","other","release"]}}),nativeBrowserSiteSelectionV1:(args:string[])=>({variant:args[3]}),stageSiteCandidateV1:()=>{throw Error("unexpected stage")}};
 const api=await loadProductFunctionsV1(stage,["stageNativeLocalSiteCandidateV1"],ports);expect(()=>api.stageNativeLocalSiteCandidateV1("/workspace",fixture.variant,{}, {},fixture.path,{})).toThrow("selection");
});

test("Vite publication reports its live proof before writer release",async()=>{
 const generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated");mkdirSync(generated,{recursive:true});const scratch=mkdtempSync(join(generated,"vite-proof-")),destination=join(scratch,"output"),source=join(scratch,"source"),leases=join(scratch,"leases");writeFileSync(source,"fixture");
 try { await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:vite-proof",maximumElapsedMilliseconds:120000},{},Date.now()),async invocation=>{
 let configuration="config", buildConfiguration:string|undefined, commitConfiguration:string|undefined, commitInputs:string|undefined;
 let observedInputs="initial";
 const events:string[]=[],control=createIssuedResourceControlV1(invocation,"test:vite-proof",0),storage={allocation:{kind:"artifact-publication"},backing:{root:scratch},recheck:async()=>{}},store={root:scratch,environment:{},storage,control,recheck:async()=>{}},layout={state:"/state",output:fixture.path};let proof:unknown;
 const ports={readViteRuntimeChannelsV1:()=>[],withoutViteRuntimeEnvironmentV1:(v:any)=>v,createRequestedIssuedResourceControlV1:()=>control,requireViteBuildIntentV1:()=>{},createRequire:()=>({resolve:()=>"/vite/package.json"}),join:(...v:string[])=>v.join("/"),dirname:()=>"/vite",readFileSync:(path:string)=>path.endsWith("package.json")?'{"version":"1"}':configuration,runtimeKeyV1:()=>"test",withRepositoryCacheStoreV1:async(_w:any,_n:any,_i:any,_c:any,body:any)=>body({},control),withViteStorageV1:async(_w:any,_m:any,_o:any,_i:any,_c:any,body:any)=>body(store,layout,"/tmp",control),withViteCompilerCapacityV1:async(_o:any,body:any)=>body({},control),withAdditionalViteInputsV1:async(_s:any,_c:any,body:any)=>body(control,async()=>{if(observedInputs==="additional")throw Error("Additional input changed");}),withViteArtifactInputsV1:async(_o:any,body:any)=>body(control,async()=>{if(observedInputs==="repository")throw Error("Repository input changed");}),withCompilerState:async(_o:any,body:any)=>body("/state",{},control),acquireResourceLease:async()=>({release:()=>events.push("release")}),readNativeStorageReservationPolicyV1:()=>({leaseDirectory:"/lease"}),viteWriterResourceV1:()=>"writer",requireNativeStoragePathV1:()=>{},runOwnedCommand:async()=>{configuration=buildConfiguration??configuration},readViteConfigLoaderV1:()=>"native",buildModeEnvironment:()=>({}),viteRuntimeEnvironmentV1:()=>({}),collectArtifactFiles:async()=>new Map([["index.html",source]]),storageSchema:{definitions:{Protocol:{const:{maximumOutputFiles:10,maximumOutputBytes:100}}}},publishViteAfterValidationV1:async(validate:any,publish:any)=>{await validate();return publish()},withRepositoryArtifactDestinationV1:async(_o:any,body:any)=>body({}),stageRepositoryArtifacts:async(_d:any,owner:string,files:Map<string,string>,options:any)=>{await stageArtifacts(destination,owner,files,{control,leaseDirectory:leases,beforeCommit:async()=>{configuration=commitConfiguration??configuration;observedInputs=commitInputs??observedInputs;await options.beforeCommit?.()},onPublished:async(generation,issued)=>{events.push("publish");proof=issued;await options.onPublished(generation,issued);events.push("published");}})}};
 const api=await loadProductFunctionsV1(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts"),["buildViteArtifact"],ports);
 const result=await api.buildViteArtifact({invocation,control,workspace:"/workspace",root:"/root",owner:fixture.owner,config:"/config",mode:"release",onPublished:async(value:any,issued:any)=>{expect(issued).toBe(proof);expect(requirePublishedArtifactGenerationV1(issued,invocation)).toBe(value);events.push("proof")}});
 expect(result).toBe(fixture.path);expect(events).toEqual(["publish","proof","published","release"]);
 expect(()=>requirePublishedArtifactGenerationV1(proof,invocation)).toThrow("Live published generation proof required");
 events.length=0;await expect(api.buildViteArtifact({invocation,control,workspace:"/workspace",root:"/root",owner:fixture.owner,config:"/config",mode:"release",onPublished:async()=>{events.push("refused");throw Error("proof refused")}})).rejects.toThrow("proof refused");
 expect(events).toEqual(["publish","refused","release"]);
 const db=new Database(":memory:");
 try {
  const oracle=db.query<{allowed:number},[string,string,string]>("SELECT ?1 COLLATE BINARY = ?2 AND ?1 COLLATE BINARY = ?3 AS allowed");
  for(const vector of fixture.configChanges){
   expect(Boolean(oracle.get(vector.initial,vector.afterBuild,vector.atCommit)?.allowed)).toBe(vector.publish);
   events.length=0;configuration=vector.initial;buildConfiguration=vector.afterBuild;commitConfiguration=vector.atCommit;
   const built=api.buildViteArtifact({invocation,control,workspace:"/workspace",root:"/root",owner:fixture.owner,config:"/config",mode:"release",onPublished:async()=>{events.push("proof")}});
   if(vector.publish){
    expect(await built).toBe(fixture.path);
    expect(events).toEqual(["publish","proof","published","release"]);
   }else{
    await expect(built).rejects.toThrow("Vite configuration changed during build");
    expect(events).toEqual(["release"]);
   }
  }
  const inputOracle=db.query<{allowed:number},[string,string]>("SELECT ?1 COLLATE BINARY = ?2 AS allowed");
  for(const vector of fixture.commitInputs){
   expect(Boolean(inputOracle.get(vector.beforeStage,vector.atCommit)?.allowed)).toBe(vector.publish);
   events.length=0;configuration="config";buildConfiguration=commitConfiguration=undefined;
   observedInputs=vector.beforeStage;commitInputs=vector.atCommit;
   const built=api.buildViteArtifact({
    invocation,control,workspace:"/workspace",root:"/root",owner:fixture.owner,config:"/config",mode:"release",
    artifactInputs:[{path:"/products/input",owner:"fixture"}],
    ...(vector.borrowGroup?{artifactInputScope:()=>{}}:{}),
    beforePublish:async(actual:any)=>{
     expect(actual).toBe(control);
     if(observedInputs==="linked-source")throw Error("Linked source input changed");
    },
    onPublished:async()=>{events.push("proof")}
   });
   if(vector.publish){
    expect(await built).toBe(fixture.path);
    expect(events).toEqual(["publish","proof","published","release"]);
   }else{
    await expect(built).rejects.toThrow("input changed");
    expect(events).toEqual(["release"]);
   }
  }
 }finally{db.close();}
 }); } finally { rmSync(scratch,{recursive:true,force:true}); }
});

test("native stage returns the published durable candidate receipt",async()=>{
 const generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated");mkdirSync(generated,{recursive:true});
 const scratch=mkdtempSync(join(generated,"candidate-group-")),leases=join(scratch,"leases"),sourcePath=join(scratch,"input"),output=join(scratch,"output"),receipt="a".repeat(64),hash=createHash("sha256").update("abc").digest("hex"),events:string[]=[];mkdirSync(sourcePath);writeFileSync(join(sourcePath,"index.html"),"abc");
 try { await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:candidate-group",maximumElapsedMilliseconds:120000},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"test:candidate-group",0),source={lane:{}},collector={},storage={allocation:{kind:"artifact-publication"},backing:{root:scratch},recheck:async()=>{}},candidate={path:sourcePath,receiptSha256:receipt,files:[{path:"index.html",bytes:3,sha256:hash}],recheck:async()=>{events.push("candidate-recheck")}};
  const groupPath=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/👓️reading/📚️group/🟦️.ts");
  const groups=await loadProductFunctionsV1(groupPath,["withRepositoryArtifactGroupV1","withRepositoryArtifactGroupTaskV1"],{
   readNativeCallerAuthorityV1:()=>({repositoryRoot:scratch,originalRoot:scratch}),machinePathV1:()=>leases,
   requireNativeStorageReservationV1:(actual:any,authority:any)=>{expect(actual).toBe(storage);expect(authority).toBe(control);},
   withArtifactStorageOperationV1:async(options:any,body:any)=>{expect(options.storage).toBe(storage);return body(options.phaseControl??options.control);},
  });
  let capturedGroup:unknown;
  const ports={readNativeCallerAuthorityV1:()=>({role:"build-orchestration",original:{buildMode:"release",arguments:["repo","dev","browser-site","demo","release"]}}),nativeBrowserSiteSelectionV1:(args:string[])=>({variant:args[3]}),join,
   withLocalSiteSessionV1:async(_w:any,_i:any,_v:any,body:any,actual:any)=>{expect(actual).toBe(control);return body({}, {playgrounds:[{variant:"demo",devContribution:"site.toml"}]},control)},
   withRepositoryCacheStoreV1:async(_w:any,_n:any,_i:any,_p:any,body:any)=>body({root:scratch,storage,control},control),viteStorageLayoutV1:()=>({output}),withArtifactScratchV1:async(_r:any,body:any)=>body({}),
   withNativeLocalSiteCandidateV1:async(options:any,body:any)=>{expect(options.generations).toBe(collector);expect(options.source).toBe(source);expect(options.expectedVitePath).toBe(fixture.path);return body(candidate,control)},
   withRepositoryArtifactDestinationV1:async(options:any,body:any)=>{expect(options.directory).toBe(join(output,receipt));return body(options.directory)},
   stageRepositoryArtifacts:async(destination:string,owner:string,files:Map<string,string>)=>{expect(owner).toBe("os-dev:local-site-candidate:demo:react");expect([...files]).toEqual([["candidate/index.html",join(sourcePath,"index.html")]]);await stageArtifacts(destination,owner,files,{control,leaseDirectory:leases});events.push("staged")},
   withRepositoryArtifactGroupV1:async(options:any,body:any)=>{expect(options.retainFileDigests).toBe(true);return groups.withRepositoryArtifactGroupV1(options,async(group:any)=>{capturedGroup=group;return body(group)})},
   withRepositoryArtifactGroupTaskV1:async(group:any,actual:any,body:any)=>groups.withRepositoryArtifactGroupTaskV1(group,actual,async(held:any)=>body({...held,recheck:async()=>{events.push("group-recheck");return held.recheck()}})),
   readSitePromotionCandidateV1:async(path:string,pin:string)=>{expect(path).toBe(join(output,receipt,"candidate"));expect(pin).toBe(receipt);events.push("verified")}
  };
  const api=await loadProductFunctionsV1(stage,["stageNativeLocalSiteCandidateV1"],ports);
  expect(await api.stageNativeLocalSiteCandidateV1(scratch,"demo",invocation,control,fixture.path,collector,source)).toEqual({version:1,owner:"os-dev:local-site-candidate:demo:react",variant:"demo",path:join(output,receipt,"candidate"),receiptSha256:receipt});
  expect(events).toEqual(["candidate-recheck","staged","group-recheck","verified","candidate-recheck","group-recheck"]);
  expect(()=>groups.withRepositoryArtifactGroupTaskV1(capturedGroup,invocation,async()=>{})).toThrow("Live original artifact group required");
 }); } finally { rmSync(scratch,{recursive:true,force:true}); }
});

test("owned artifact destination forwards commit validation to its publisher",async()=>{
 const generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated");mkdirSync(generated,{recursive:true});
 const scratch=mkdtempSync(join(generated,"commit-proof-")),leases=join(scratch,"leases"),source=join(scratch,"source"),destination=join(scratch,"output"),events:string[]=[];writeFileSync(source,"fixture");
 try { const run=(deny:boolean)=>withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:commit-proof",maximumElapsedMilliseconds:120000},{},Date.now()),async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"test:commit-proof",0),storage={allocation:{kind:"artifact-publication"},backing:{root:scratch},recheck:async()=>{}};
  const artifactPath=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🟦️.ts");
  const publication=await loadProductFunctionsV1(artifactPath,["withRepositoryArtifactDestinationV1","stageRepositoryArtifacts"],{
   requireNativeStorageReservationV1:(actual:any,authority:any)=>{expect(actual).toBe(storage);expect(authority).toBe(control)},readNativeCallerAuthorityV1:()=>({repositoryRoot:scratch}),
   withArtifactStorageOperationV1:async(options:any,body:any)=>body(options.phaseControl??options.control),repositoryCachePartitionRootDataV1:()=>scratch,
   withAcceptedPhysicalCleanupV1:async(actual:any,_request:any,body:any)=>body({},actual),machinePathV1:()=>leases,callerMachineWorkspaceV1:()=>scratch,
   artifactReceiptLocationV1:()=>({workspace:scratch,path:destination}),recordStoreContentV1:async()=>{},
   stageOwnedArtifactsV1:async(path:string,owner:string,files:Map<string,string>,options:any)=>stageArtifacts(path,owner,files,{control:options.control,leaseDirectory:leases,beforeCommit:options.beforeCommit,onPublished:options.onPublished}),
  });
  let captured:unknown;
  await publication.withRepositoryArtifactDestinationV1({workspace:scratch,invocation,storage,control,directory:destination},async(token:any)=>{
   await publication.stageRepositoryArtifacts(token,"test:commit-owner",new Map([["index.html",source]]),{beforeCommit:async()=>{events.push("commit");if(deny)throw Error("commit denied")},onPublished:async(generation:any,proof:any)=>{captured=proof;expect(requirePublishedArtifactGenerationV1(proof,invocation)).toBe(generation);events.push("published")}});
  });
  if(!deny)expect(()=>requirePublishedArtifactGenerationV1(captured,invocation)).toThrow("Live published generation proof required");
 });
 await run(false);expect(events).toEqual(["commit","published"]);events.length=0;writeFileSync(source,"changed");
 await expect(run(true)).rejects.toThrow("commit denied");expect(events).toEqual(["commit"]);expect(readFileSync(join(destination,"index.html"),"utf8")).toBe("fixture");
 } finally { rmSync(scratch,{recursive:true,force:true}); }
});
