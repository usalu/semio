import {test,expect} from "bun:test";
import roles from "./🔣️native-site-owner-roles.json" with {type:"json"};
import {join,resolve} from "node:path";
import {readFile,writeFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import {loadProductFunctionsV1} from "@semio-tech/process/testing/extracted-function";
import {withRepositoryCacheStoreV1} from "@semio-tech/repo-lib/storage";
import {withArtifactScratchV1,withArtifactDestinationTaskV1,withRepositoryArtifactDestinationV1,stageRepositoryArtifacts} from "@semio-tech/repo-lib/artifacts";
import {viteStorageLayoutV1} from "@semio-tech/repo-lib/dev";
import {createIssuedResourceControlV1,createScriptProcessEnvelope,withScriptProcessEnvelope} from "@semio-tech/process/routing";


test("published Vite generation is consumed under its real retained artifact group",async()=>{
 const library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),{privateRepositoryWorkspaceV1}=await import(join(library,"🧪️testing/🧫️private-repository/🟦️.ts")),{withNativeSiteGenerationsV1}=await import(join(library,"🎛️commands/🛠️dev/🌐️browser-site/🎫️generation/🟦️.ts"));
 const candidatePath=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📥️candidate/🟦️.ts");
 const repository=await privateRepositoryWorkspaceV1("graph");await repository.prepare("leases","products");
 const {createNativeBuildCallerCapabilitiesV1}=await import(join(library,"🏗️build/📥️caller/🟦️.ts"));
 const caps=createNativeBuildCallerCapabilitiesV1(repository.root,["dev","browser-site","demo","release"],"semio",{...process.env,SEMIO_BUILD_MODE:"release"});
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:native-site-real-group",maximumElapsedMilliseconds:30000},caps,Date.now()),async invocation=>{
  const workspace=repository.root,control=createIssuedResourceControlV1(invocation,"site:actual-group",0),owner="os-dev:local-site:demo:react";
  await withRepositoryCacheStoreV1(workspace,"products",invocation,control,(store,phase)=>withArtifactScratchV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:phase,request:{version:1,mode:"release",owner:"browser/local-site-candidate/demo"}},scratch=>withArtifactDestinationTaskV1(scratch,invocation,async sink=>{
   const source=join(sink.directory,"index.html"),output=viteStorageLayoutV1(store.root,"release",owner).output;await writeFile(source,"<html>fixture</html>");
   await withNativeSiteGenerationsV1(invocation,sink.control,{version:1,mode:"release",outputs:[{path:output,owner}]},async collector=>{
    await collector.produce([{path:output,owner}],report=>withRepositoryArtifactDestinationV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:sink.control,directory:output},destination=>stageRepositoryArtifacts(destination,owner,new Map([["index.html",source]]),{onPublished:async(_generation,proof)=>report(proof)})));
    const api=await loadProductFunctionsV1(candidatePath,["withNativeLocalSiteCandidateV1"],{withLocalSiteCandidateV1:async(_o:any,_c:any,withVite:any)=>withVite(sink.control,async(artifact:any)=>{await artifact.recheck();expect(artifact.owner).toBe(owner);expect(artifact.files).toContain("index.html");return "held"})});
    expect(await api.withNativeLocalSiteCandidateV1({workspace,variant:"demo",invocation,scratch,expectedVitePath:output,generations:collector,source:{lane:{}}},async()=>{})).toBe("held");
   });
  })));
 });
},30000);


test("site staging uses a portable scratch owner and retains the publication owner",async()=>{
 for(const row of roles){
 const {variant,publication}=row,seen:any={};
 const api=await loadProductFunctionsV1(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️stage/🟦️.ts"),["stageSiteCandidateV1"],{
  join,withLocalSiteSessionV1:async(_w:any,_i:any,_v:any,body:any)=>body({}, {playgrounds:[{variant,devContribution:"site"}]},{}),
  withRepositoryCacheStoreV1:async(_w:any,_p:any,_i:any,_c:any,body:any)=>body({root:"/products",storage:{},control:{}},{}),
  viteStorageLayoutV1:(_root:any,_mode:any,owner:any)=>{seen.layout=owner;return {output:"/products/site"};},
  withArtifactScratchV1:async(options:any,body:any)=>{seen.scratch=options.request.owner;return body({});},
  withRepositoryArtifactDestinationV1:async(_options:any,body:any)=>body({}),
  stageRepositoryArtifacts:async(_destination:any,owner:any)=>{seen.published=owner;},
  artifactsStorageSchema:{definitions:{Protocol:{const:{maximumOutputBytes:4096,maximumFiles:8}}}},
  withRepositoryArtifactGroupV1:async(options:any,body:any)=>{seen.group=options.requests[0];return body(options.requests[0]);},
  withRepositoryArtifactGroupTaskV1:async(request:any,_invocation:any,body:any)=>body({artifacts:[{path:request.path,owner:request.owner,files:["candidate/index.html"],fileDigests:{"candidate/index.html":seen.corrupt?"b".repeat(64):"a".repeat(64)},fileBytes:{"candidate/index.html":7}}],control:{signal:new AbortController().signal},recheck:async()=>{seen.rechecks=(seen.rechecks??0)+1;}}),
  readSitePromotionCandidateV1:async()=>{},
 });
 const source={receiptSha256:"abc",files:[{path:"index.html",bytes:7,sha256:"a".repeat(64)}],path:"/candidate",recheck:async()=>{}};
 const run=()=>api.stageSiteCandidateV1("/workspace",variant,{},undefined,async(_scratch:any,_contribution:any,consume:any)=>consume(source,{}));
 const result=await run();expect(seen.scratch).toBe(row.scratch);expect(seen.layout).toBe(publication);expect(seen.published).toBe(publication);expect(result.owner).toBe(publication);expect(seen.group.owner).toBe(publication);expect(seen.rechecks).toBe(2);
 seen.corrupt=true;await expect(run()).rejects.toThrow("Published site candidate differs from held input");
 }
});

test("staging re-admits the exact published candidate in a real Store",async()=>{
 const library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),stagePath=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️stage/🟦️.ts");
 const {privateRepositoryWorkspaceV1}=await import(join(library,"🧪️testing/🧫️private-repository/🟦️.ts")),artifacts=await import("@semio-tech/repo-lib/artifacts");
 const repository=await privateRepositoryWorkspaceV1();await repository.prepare("products");
 await repository.invoke(async invocation=>{const workspace=repository.root,control=createIssuedResourceControlV1(invocation,"site:published-recheck",0),digest=createHash("sha256").update("fixture").digest("hex");
  const api=await loadProductFunctionsV1(stagePath,["stageSiteCandidateV1"],{join,withLocalSiteSessionV1:async(_w:any,_i:any,variant:string,body:any,phase:any)=>body({}, {playgrounds:[{variant,devContribution:"site"}]},phase),withRepositoryCacheStoreV1,viteStorageLayoutV1,withArtifactScratchV1,withRepositoryArtifactDestinationV1,stageRepositoryArtifacts,withRepositoryArtifactGroupV1:artifacts.withRepositoryArtifactGroupV1,withRepositoryArtifactGroupTaskV1:artifacts.withRepositoryArtifactGroupTaskV1,artifactsStorageSchema:artifacts.artifactsStorageSchema,readSitePromotionCandidateV1:async(path:string)=>{expect((await readFile(join(path,"index.html"))).toString()).toBe("fixture");}});
  const result=await api.stageSiteCandidateV1(workspace,"demo",invocation,control,async(scratch:any,_contribution:any,consume:any)=>withArtifactDestinationTaskV1(scratch,invocation,async sink=>{const path=join(sink.directory,"input");await import("node:fs/promises").then(fs=>fs.mkdir(path));await writeFile(join(path,"index.html"),"fixture");return consume({path,receiptSha256:"a".repeat(64),files:[{path:"index.html",bytes:7,sha256:digest}],recheck:async()=>expect((await readFile(join(path,"index.html"))).toString()).toBe("fixture")},sink.control)}));
  expect((await readFile(join(result.path,"index.html"))).toString()).toBe("fixture");expect(result.owner).toBe("os-dev:local-site-candidate:demo:react");
 });
},30000);

test("repository pre-commit refusal preserves the published generation and success runs in order",async()=>{
 const library=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),{privateRepositoryWorkspaceV1}=await import(join(library,"🧪️testing/🧫️private-repository/🟦️.ts"));
 const {withRepositoryArtifactGroupV1,withRepositoryArtifactGroupTaskV1}=await import(join(library,"⚡️caching/📦️artifacts/👓️reading/📚️group/🟦️.ts"));
 const repository=await privateRepositoryWorkspaceV1();await repository.prepare("products");
 const contains=(error:unknown):boolean=>error instanceof AggregateError&&error.errors.some(contains)||error instanceof Error&&(error.message==="Original artifact group bytes or identity changed"||contains(error.cause));let terminal:unknown;
 try{await repository.invoke(async invocation=>{
  const workspace=repository.root,control=createIssuedResourceControlV1(invocation,"site:commit-fence-test",0),owner="os-dev:local-site:fence:react";
  await withRepositoryCacheStoreV1(workspace,"products",invocation,control,(store,phase)=>withArtifactScratchV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:phase,request:{version:1,mode:"release",owner:"browser/local-site-candidate/fence"}},scratch=>withArtifactDestinationTaskV1(scratch,invocation,async sink=>{
   const source=join(sink.directory,"index.html"),output=viteStorageLayoutV1(store.root,"release",owner).output,events:string[]=[],digest=async(path:string)=>createHash("sha256").update(await readFile(path)).digest("hex"),publish=(options:Parameters<typeof stageRepositoryArtifacts>[3]={})=>withRepositoryArtifactDestinationV1({workspace,invocation,storage:store.storage,control:store.control,phaseControl:sink.control,directory:output},destination=>stageRepositoryArtifacts(destination,owner,new Map([["index.html",source]]),options));
   const inputOwner="os-dev:local-site:dependency:react",input=viteStorageLayoutV1(store.root,"release",inputOwner).output;
   const access={workspace,invocation,storage:store.storage,control:store.control};
   await writeFile(source,"held input");
   await withRepositoryArtifactDestinationV1({...access,phaseControl:sink.control,directory:input},destination=>stageRepositoryArtifacts(destination,inputOwner,new Map([["index.html",source]])));
   await writeFile(source,"previous generation");await publish();const oldDigest=await digest(join(output,"index.html"));expect((await readFile(join(output,"index.html"))).toString()).toBe("previous generation");
   await withRepositoryArtifactGroupV1({...access,phaseControl:sink.control,requests:[{version:1,path:input,owner:inputOwner,maximumBytes:1024,maximumFiles:5}],retainFileDigests:true},group=>withRepositoryArtifactGroupTaskV1(group,invocation,async held=>{
    const publishHeld=(options:Parameters<typeof stageRepositoryArtifacts>[3])=>withRepositoryArtifactDestinationV1({...access,phaseControl:held.control,directory:output},destination=>stageRepositoryArtifacts(destination,owner,new Map([["index.html",source]]),options));
    await writeFile(source,"new generation");await publishHeld({beforeCommit:async()=>{await held.recheck();events.push("before");expect(await digest(join(output,"index.html"))).toBe(oldDigest)},onPublished:async()=>{events.push("published");expect((await readFile(join(output,"index.html"))).toString()).toBe("new generation")}});expect(events).toEqual(["before","published"]);const currentBytes=await readFile(join(output,"index.html")),currentDigest=await digest(join(output,"index.html")),currentMarker=await digest(join(output,".semio-artifact.json"));expect(currentDigest).toBe(createHash("sha256").update("new generation").digest("hex"));
    events.length=0;await writeFile(source,"refused generation");let failure:unknown;
    try{await publishHeld({beforeCommit:async()=>{events.push("refuse");await writeFile(join(input,"index.html"),"changed held input");await held.recheck();},onPublished:async()=>{events.push("incorrect publication")}})}catch(error){failure=error}
    if(!contains(failure))throw Error("Expected held input refusal",{cause:failure});expect(events).toEqual(["refuse"]);expect(await digest(join(output,"index.html"))).toBe(currentDigest);expect(await digest(join(output,".semio-artifact.json"))).toBe(currentMarker);expect(await readFile(join(output,"index.html"))).toEqual(currentBytes);
   }));
  })));
 });}catch(error){terminal=error}if(!contains(terminal))throw Error("Expected terminal held input refusal",{cause:terminal});
},30000);
