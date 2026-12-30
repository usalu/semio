import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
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
 let configuration="config", buildConfiguration:string|undefined, commitConfiguration:string|undefined, commitInputs:string|undefined;
 let observedInputs="initial";
 const events:string[]=[],proof={},control={signal:new AbortController().signal},store={root:"/products",environment:{},storage:{},control,recheck:async()=>{}},layout={state:"/state",output:fixture.path};
 const ports={requireIssuedResourceControlInvocationV1:()=>{},readViteRuntimeChannelsV1:()=>[],withoutViteRuntimeEnvironmentV1:(v:any)=>v,createRequestedIssuedResourceControlV1:()=>control,requireViteBuildIntentV1:()=>{},createRequire:()=>({resolve:()=>"/vite/package.json"}),join:(...v:string[])=>v.join("/"),dirname:()=>"/vite",readFileSync:(path:string)=>path.endsWith("package.json")?'{"version":"1"}':Buffer.from(configuration),runtimeKeyV1:()=>"test",withRepositoryCacheStoreV1:async(_w:any,_n:any,_i:any,_c:any,body:any)=>body({},control),withViteStorageV1:async(_w:any,_m:any,_o:any,_i:any,_c:any,body:any)=>body(store,layout,"/tmp",control),withViteCompilerCapacityV1:async(_o:any,body:any)=>body({},control),withAdditionalViteInputsV1:async(_s:any,_c:any,body:any)=>body(control,async()=>{if(observedInputs==="additional")throw Error("Additional input changed");}),withViteArtifactInputsV1:async(_o:any,body:any)=>body(control,async()=>{if(observedInputs==="repository")throw Error("Repository input changed");}),withCompilerState:async(_o:any,body:any)=>body("/state",{},control),acquireResourceLease:async()=>({release:()=>events.push("release")}),readNativeStorageReservationPolicyV1:()=>({leaseDirectory:"/lease"}),viteWriterResourceV1:()=>"writer",requireNativeStoragePathV1:()=>{},runOwnedCommand:async()=>{configuration=buildConfiguration??configuration},readViteConfigLoaderV1:()=>"native",buildModeEnvironment:()=>({}),viteRuntimeEnvironmentV1:()=>({}),collectArtifactFiles:async()=>new Map(),storageSchema:{definitions:{Protocol:{const:{maximumOutputFiles:10,maximumOutputBytes:100}}}},publishViteAfterValidationV1:async(validate:any,publish:any)=>{await validate();return publish()},withRepositoryArtifactDestinationV1:async(_o:any,body:any)=>body({}),stageRepositoryArtifacts:async(_d:any,_o:any,_f:any,options:any)=>{configuration=commitConfiguration??configuration;observedInputs=commitInputs??observedInputs;await options.beforeCommit?.();events.push("publish");await options.onPublished({},proof);events.push("published")}};
 const api=await loadProductFunctionsV1(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🟦️.ts"),["buildViteArtifact"],ports);
 const result=await api.buildViteArtifact({invocation:{},control,workspace:"/workspace",root:"/root",owner:fixture.owner,config:"/config",mode:"release",onPublished:async(value:any)=>{expect(value).toBe(proof);events.push("proof")}});
 expect(result).toBe(fixture.path);expect(events).toEqual(["publish","proof","published","release"]);
 events.length=0;await expect(api.buildViteArtifact({invocation:{},control,workspace:"/workspace",root:"/root",owner:fixture.owner,config:"/config",mode:"release",onPublished:async()=>{events.push("refused");throw Error("proof refused")}})).rejects.toThrow("proof refused");
 expect(events).toEqual(["publish","refused","release"]);
 const db=new Database(":memory:");
 try {
  const oracle=db.query<{allowed:number},[string,string,string]>("SELECT ?1 COLLATE BINARY = ?2 AND ?1 COLLATE BINARY = ?3 AS allowed");
  for(const vector of fixture.configChanges){
   expect(Boolean(oracle.get(vector.initial,vector.afterBuild,vector.atCommit)?.allowed)).toBe(vector.publish);
   events.length=0;configuration=vector.initial;buildConfiguration=vector.afterBuild;commitConfiguration=vector.atCommit;
   const built=api.buildViteArtifact({invocation:{},control,workspace:"/workspace",root:"/root",owner:fixture.owner,config:"/config",mode:"release",onPublished:async()=>{events.push("proof")}});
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
    invocation:{},control,workspace:"/workspace",root:"/root",owner:fixture.owner,config:"/config",mode:"release",
    artifactInputs:[{path:"/products/input",owner:"fixture"}],
    ...(vector.borrowGroup?{artifactInputScope:()=>{}}:{}),
    recheckSources:async(signal:AbortSignal)=>{
     expect(signal).toBe(control.signal);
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
});

test("native stage returns the published durable candidate receipt",async()=>{
 const events:string[]=[],invocation={},control={signal:new AbortController().signal},receipt="a".repeat(64),source={lane:{}},candidate={path:"/scratch/candidate",receiptSha256:receipt,files:[{path:"index.html",bytes:3,sha256:"b".repeat(64)}],recheck:async()=>events.push("candidate-recheck")},collector={};
 const ports={requireIssuedResourceControlInvocationV1:()=>{},readNativeCallerAuthorityV1:()=>({role:"build-orchestration",original:{buildMode:"release",arguments:["repo","dev","browser-site","demo","release"]}}),nativeBrowserSiteSelectionV1:(args:string[])=>({variant:args[3]}),join:(...parts:string[])=>parts.join("/"),withLocalSiteSessionV1:async(_w:any,_i:any,_v:any,body:any,actual:any)=>{expect(actual).toBe(control);return body({}, {playgrounds:[{variant:"demo",devContribution:"site.toml"}]},control)},withRepositoryCacheStoreV1:async(_w:any,_n:any,_i:any,_p:any,body:any)=>body({root:"/products",storage:{},control},control),viteStorageLayoutV1:()=>({output:"/output"}),withArtifactScratchV1:async(_r:any,body:any)=>body({}),withNativeLocalSiteCandidateV1:async(options:any,body:any)=>{expect(options.generations).toBe(collector);expect(options.source).toBe(source);expect(options.expectedVitePath).toBe(fixture.path);return body(candidate,control)},withRepositoryArtifactDestinationV1:async(options:any,body:any)=>{expect(options.directory).toBe(`/output/${receipt}`);return body({})},stageRepositoryArtifacts:async(_destination:any,owner:string,files:Map<string,string>)=>{expect(owner).toBe("os-dev:local-site-candidate:demo:react");expect([...files]).toEqual([["candidate/index.html","/scratch/candidate/index.html"]]);events.push("staged")},readSitePromotionCandidateV1:async(path:string,pin:string)=>{expect(path).toBe(`/output/${receipt}/candidate`);expect(pin).toBe(receipt);events.push("verified")}};
 const api=await loadProductFunctionsV1(stage,["stageNativeLocalSiteCandidateV1"],ports);
 expect(await api.stageNativeLocalSiteCandidateV1("/workspace","demo",invocation,control,fixture.path,collector,source)).toEqual({version:1,owner:"os-dev:local-site-candidate:demo:react",variant:"demo",path:`/output/${receipt}/candidate`,receiptSha256:receipt});
 expect(events).toEqual(["candidate-recheck","staged","verified"]);
});
