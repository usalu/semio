import {expect,test} from "bun:test";
import {lstat,mkdir,readFile,readdir,readlink,realpath,symlink,writeFile} from "node:fs/promises";
import {dirname,join,relative} from "node:path";
import {createRequire} from "node:module";
import {pathToFileURL} from "node:url";

const checkout=process.cwd(),from=(path:string)=>import(pathToFileURL(join(checkout,path)).href);
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const dependencies=library+"/⚡️caching/🚀️bootstrap/📦️dependencies",storagePath=dependencies+"/💾️storage";
const processRoot="🧰️framework/🔨️modules/🏃️process";
const candidate=process.env.SEMIO_PROOF_NATIVE_REPO;
if(!candidate)throw Error("Exact candidate required");
const publicMode=process.env.SEMIO_PROOF_PUBLIC_DEPENDENCY;
const {Graph,alg}=createRequire(join(checkout,"package.json"))("graphlib");
const api=await from(storagePath+"/🟦️.ts");
const wire=JSON.parse(await readFile(join(checkout,dependencies,"🧭️ownership/🔣️.json"),"utf8"));
const port=wire.definitions.Port.const;
const corpus=JSON.parse(await readFile(join(checkout,storagePath,"🧪️tests/👓️reading/🔣️.json"),"utf8"));

const native=async(executable:string,input:unknown)=>{
 const child=Bun.spawn([executable,port.argument],{stdin:Buffer.from(JSON.stringify(input)),stdout:"pipe",stderr:"pipe"});
 const [status,out,err]=await Promise.all([child.exited,child.stdout.text(),child.stderr.text()]);
 return {status,out,err};
};
const exact=(value:unknown)=>JSON.stringify(value)+"\n";

test("native dependency owner bytes and closure match the independent graph and actual reference",async()=>{
 for(const row of corpus.sourceOwnerCases){
  const input={version:1,scopes:row.scopes},actual=await native(candidate,input);
  let reference:ReturnType<typeof api.readJavascriptDependencySourceOwnersV1>;
  try{reference=api.readJavascriptDependencySourceOwnersV1(input);}
  catch{expect(actual.status,row.name).toBe(2);expect(actual.out).toBe("");continue;}
  expect(actual.status,actual.err).toBe(0);
  const graph=new Graph({directed:true});
  for(const scope of reference.scopes)graph.setNode(scope.scope);
  for(const scope of reference.scopes)for(const owner of scope.owners)graph.setEdge(scope.scope,owner);
  const requirements=reference.scopes.map(scope=>{
   const reached=alg.dijkstra(graph,scope.scope);
   const expected=reference.scopes.map(row=>row.scope).filter(name=>Number.isFinite(reached[name].distance));
   expect(api.javascriptDependencySourceOwnerRequirementsV1(input,[scope.scope])).toEqual(expected);
   return expected;
  });
  expect(actual.out,row.name).toBe(exact({owners:reference,requirements}));
 }
 for(const input of [{version:1,scopes:[],extra:true},{version:1,scopes:Array.from({length:65},(_,i)=>({manifest:i?i+"/package.json":"package.json",packages:[]}))}]){
  const refused=await native(candidate,input);
  expect(refused.status).toBe(2);
  expect(refused.out).toBe("");
 }
});

test.skipIf(Boolean(publicMode))("native ownership plans match retained current Source generations in an issued private store",async()=>{
 const {privateRepositoryWorkspaceV1}=await from(library+"/🧪️testing/🧫️private-repository/🟦️.ts");
 const {withRepositoryCacheStoreV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts");
 const {javascriptDependencyReadContextV1}=await from(storagePath+"/📥️read-context/🟦️.ts");
 const {withCurrentBunWorkspaceOwnershipV1}=await from(library+"/🗂️workspaces/🟦️bun/🟦️.ts");
 const {createIssuedResourceControlV1}=await from(processRoot+"/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const {repoProfileV1}=await from(library+"/🏗️build/⏱️profile/🟨️.mjs");
 const workspace=await privateRepositoryWorkspaceV1("store"),root=workspace.root;
 await mkdir(join(root,"p"),{recursive:true});
 const manifest={name:"proof",private:true,workspaces:["p"],semio:{workspace:{schemaVersion:1,members:["p"],owners:[]}}},pkg={name:"proof-member",version:"1.0.0"};
 await writeFile(join(root,"package.json"),exact(manifest));
 await writeFile(join(root,"p","package.json"),exact(pkg));
 await writeFile(join(root,"bun.lock"),exact({lockfileVersion:1,workspaces:{"":{name:manifest.name},p:pkg},packages:{}}));
 const previous=[process.env.SEMIO_TOOL_REPO,process.env[port.environment]];
 try{
  await workspace.invoke(async(original:unknown)=>{
   const control=createIssuedResourceControlV1(original,"dependencies:owned-native-projection",20000);
   await withRepositoryCacheStoreV1(root,"dependencies",original,control,async(store:unknown,phase:any)=>{
    const context=await javascriptDependencyReadContextV1(root,store);
    await withCurrentBunWorkspaceOwnershipV1(root,{kind:"all"},{signal:phase.signal,advance:()=>phase.yieldContinuation()},async(custody:any)=>{
     const request={version:1,scopes:custody.scopes};
     delete process.env[port.environment];
     const retained=await api.inspectJavascriptDependencyInputPlansReadV1(root,context,phase,request,"sync");
     process.env.SEMIO_TOOL_REPO=candidate;
     process.env[port.environment]=candidate;
     const projected=await api.inspectJavascriptDependencyInputPlansReadV1(root,context,phase,request,"sync");
     expect(projected.owners.sha256).toBe(retained.owners.sha256);
     expect(projected.plans.map((row:any)=>row.plan.generation)).toEqual(retained.plans.map((row:any)=>row.plan.generation));
     expect(exact(projected)).toBe(exact(retained));
     const phases=repoProfileV1().summary().rows.filter((row:any)=>row.phase==="dependencies.ownership.native");
     expect(phases).toHaveLength(1);
     console.log(JSON.stringify({nativePlanningMs:phases[0].duration,sourceSha256:projected.sourceSha256}));
     await custody.recheck();
    });
   });
  },{owner:"dependency-ownership-proof",maximumElapsedMilliseconds:45000});
 }finally{
  for(const [index,name] of ["SEMIO_TOOL_REPO",port.environment].entries()){if(previous[index]===undefined)delete process.env[name];else process.env[name]=previous[index];}
 }
},60000);

test.skipIf(!publicMode)("public provisioning produces and binds the real dependency generation",async()=>{
 const {privateRepositoryWorkspaceV1}=await from(library+"/🧪️testing/🧫️private-repository/🟦️.ts");
 const {captureNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1}=await from(library+"/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts");
 const bootPath=library+"/🏗️build";
 const workspace=await privateRepositoryWorkspaceV1("graph"),root=workspace.root;
 const registryPath="🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json",registry=await readFile(join(checkout,registryPath));
 const door=JSON.parse(registry.toString()).implementation.entries.build.script;
 const starts=[door,bootPath+"/📜️script.ts",bootPath+"/⌨️command/📦️dependencies/🟦️.ts"];
 const copied=new Set<string>();
 for(const entry of starts){
  const closure=await captureNxAuthorizerSourcesV1(checkout,entry,AbortSignal.timeout(60000),{installed:true});
  for(const [path,bytes] of nxAuthorizerCapturedBytesV1(closure)){
   if(copied.has(path)||["package.json","bun.lock","📋️project.json"].includes(path)||path.startsWith("node_modules/"))continue;
   const target=join(root,path);
   if(relative(root,target).startsWith(".."))throw Error("Private checkout source boundary required");
   await mkdir(dirname(target),{recursive:true});
   const existing=await lstat(target).catch(()=>undefined);
   if(existing&&!existing.isFile())throw Error("Private source file required: "+path);
   await writeFile(target,bytes);copied.add(path);
  }
 }
 await mkdir(dirname(join(root,registryPath)),{recursive:true});
 await writeFile(join(root,registryPath),registry);
 const namespace=dirname(dirname(registryPath))+"/📦️workspaces/🧬️schema/🔣️.json";
 await mkdir(dirname(join(root,namespace)),{recursive:true});
 await writeFile(join(root,namespace),await readFile(join(checkout,namespace)));
 await mkdir(join(root,"p"),{recursive:true});
 const frontier=publicMode==="ensure-frontier",ensure=publicMode==="ensure"||frontier;
 const manifest={name:"dependency-proof",private:true,workspaces:["p"],semio:{workspace:{schemaVersion:1,members:frontier?["p","frontier/**"]:["p"],owners:[]}}};
 if(frontier){
  await mkdir(join(root,"frontier"));
  for(let page=0;page<90;page++){
   const folder=join(root,"frontier",String(page));
   await mkdir(folder);
   await Promise.all(Array.from({length:100},(_,i)=>mkdir(join(folder,String(i)))));
  }
 }
 const parserManifest=JSON.parse(await readFile(join(checkout,bootPath,"🚀️bootstrap","📦️parsers","package.json"),"utf8"));
 const parserDependencies=ensure?parserManifest.devDependencies:{};
 await writeFile(join(root,"package.json"),exact({...manifest,devDependencies:parserDependencies}));
 await writeFile(join(root,"📋️project.json"),exact({name:"dependency-proof",root:".",targets:{}}));
 const member={name:"dependency-proof-member",version:"1.0.0"};
 await writeFile(join(root,"p","package.json"),exact(member));
 const locked=Bun.JSONC.parse(await readFile(join(checkout,"bun.lock"),"utf8")) as any;
 const packages=Object.fromEntries(Object.keys(parserDependencies).map(name=>[name,locked.packages[name]]));
 if(Object.values(packages).some(row=>!row))throw Error("Actual pinned parser lock entries required");
 await writeFile(join(root,"bun.lock"),exact({lockfileVersion:locked.lockfileVersion,configVersion:locked.configVersion,workspaces:{"":{name:manifest.name,devDependencies:parserDependencies},p:member},packages}));
 await workspace.prepare("dependencies");
 const env={...process.env,SEMIO_SOURCE_SNAPSHOT_MODE:"off",SEMIO_REPO_PROFILE:"1",SEMIO_PRIVATE_REPOSITORY:root,SEMIO_WORKSPACE_ROOT:root,SEMIO_MACHINE_STATE_DIRECTORY:join(root,".cache"),SEMIO_RUNTIME_CACHE:join(checkout,".cache/b/t/m")};
 const run=async(executable:string)=>{
  const command=ensure?["ensure"]:["sync","--scope","."];
  const started=performance.now(),child=Bun.spawn([executable,"--repo",root,"--lang=en","dependencies",...command],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
  const [status,out,err]=await Promise.all([child.exited,child.stdout.text(),child.stderr.text()]);
  console.log(JSON.stringify({executable,status,elapsedMs:performance.now()-started,copied:copied.size}));
  return {status,out,err};
 };
 const result=await run(candidate);
 await Bun.write(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,`dependency-ownership-public.${publicMode??"sync"}.stderr`),result.err);
 expect(result.status,result.err).toBe(0);
 expect(result.err).toContain("dependencies.ownership.native");
 const link=join(root,"node_modules");
 expect((await lstat(link)).isSymbolicLink()).toBe(true);
 const binding=await realpath(link);
 expect(await readlink(link)).toBe(binding);
 expect(relative(root,binding).startsWith(".cache/")).toBe(true);
 const receipt=JSON.parse(await readFile(join(dirname(binding),"bindings.json"),"utf8"));
 expect(receipt.scope).toBe(".");
 expect(receipt.purpose).toBe("current-dependency-source-owner-ready");
 expect((await readdir(join(root,"p"))).includes("node_modules")).toBe(true);
 if(ensure){
  expect((await readdir(join(root,".cache/b/d/m/bootstrap"))).some(name=>name.endsWith(".json"))).toBe(true);
  const warm=await run(candidate);
  expect(warm.status,warm.err).toBe(0);
  await Bun.write(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,`dependency-ownership-public.${publicMode}-warm.stderr`),warm.err);
  if(frontier){
   expect(warm.err).toContain("dependencies.frontier.native");
   expect(warm.err).toContain("dependencies.frontier.filtered");
   expect(warm.err).toContain("dependencies:frontier:");
   const added=join(root,"frontier/0/0/package.json");
   await writeFile(added,exact({name:"new-dependency-member",version:"1.0.0"}));
   const moved=await run(candidate);
   await Bun.write(join(process.env.SEMIO_TEST_ARTIFACT_DIR!,"dependency-ownership-public.frontier-moved.stderr"),moved.err);
   expect(moved.err).toContain("membership");
   expect(moved.status).not.toBe(0);
  }
 }
},155000);

test.skipIf(!process.env.SEMIO_PROOF_OWNER_BENCHMARK)("benchmark admitted ownership over the actual owned child protocol",async()=>{
 const file=process.env.SEMIO_PROOF_OWNER_BENCHMARK!,worker=process.env.SEMIO_PROOF_OWNER_OPTIMIZED!;
 const {privateRepositoryWorkspaceV1}=await from(library+"/🧪️testing/🧫️private-repository/🟦️.ts");
 const {nativeDependencyOwnershipV1}=await from(dependencies+"/🧭️ownership/🟦️.ts");
 const {createIssuedResourceControlV1}=await from(processRoot+"/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
 const input=JSON.parse(await readFile(file,"utf8")),workspace=await privateRepositoryWorkspaceV1("store");
 const saved=[process.env.SEMIO_TOOL_REPO,process.env[port.environment]];
 const reference=()=>{
  const owners=api.readJavascriptDependencySourceOwnersV1(input);
  return {owners,requirements:owners.scopes.map((row:any)=>api.javascriptDependencySourceOwnerRequirementsV1(input,[row.scope]))};
 };
 try{
  process.env.SEMIO_TOOL_REPO=worker;
  process.env[port.environment]=worker;
  await workspace.invoke(async(original:unknown)=>{
   const control=createIssuedResourceControlV1(original,"dependencies:benchmark-native-ownership",20000);
   const measurements:{retained:number[];native:number[]}={retained:[],native:[]};
   for(let index=0;index<17;index++){
    const benchmark=async(mode:"retained"|"native")=>{
     const start=performance.now(),reply=mode==="retained"?reference():await nativeDependencyOwnershipV1(workspace.root,control,()=>input);
     if(index)measurements[mode].push(performance.now()-start);
     return exact(reply);
    };
    const order=index%2?["retained","native"]as const:["native","retained"]as const;
    expect(await benchmark(order[0])).toBe(await benchmark(order[1]));
   }
   console.log(JSON.stringify({scopes:input.scopes.length,...measurements}));
  },{owner:"dependency-ownership-benchmark",maximumElapsedMilliseconds:45000});
 }finally{
  for(const [index,name] of ["SEMIO_TOOL_REPO",port.environment].entries()){if(saved[index]===undefined)delete process.env[name];else process.env[name]=saved[index];}
 }
},60000);
