import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFile,writeFile,mkdir,readdir,symlink,link,lstat,unlink,chmod} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const capturedProof=process.env.SEMIO_PROOF_NATIVE_CAPTURE==="1";
const earlyProof=process.env.SEMIO_PROOF_NATIVE_EARLY_CATALOGUE==="1",previousGate=process.env.SEMIO_PROOF_PREVIOUS_CATALOGUE_REPO;
const projectFileProof=process.env.SEMIO_PROOF_NATIVE_PROJECT_FILE==="1";
const graphAudit=process.env.SEMIO_PROOF_NATIVE_GRAPH_AUDIT==="1";
const graphStreamProof=process.env.SEMIO_PROOF_NATIVE_GRAPH_STREAM==="1";
const graphStreamCancel=process.env.SEMIO_PROOF_NATIVE_GRAPH_STREAM_CANCEL==="1";
const graphFileProof=process.env.SEMIO_PROOF_NATIVE_GRAPH_FILE==="1";
const nativePreflight=process.env.SEMIO_PROOF_NATIVE_CURRENT_PREFLIGHT==="1";
const nativeIngress=process.env.SEMIO_PROOF_NATIVE_CURRENT_INGRESS==="1";
const projectIngress=process.env.SEMIO_PROOF_NATIVE_CURRENT_PROJECT_INGRESS==="1";
const directGraph=process.env.SEMIO_PROOF_NATIVE_CURRENT_GRAPH_INGRESS==="1";
const directGraphContracted=directGraph&&process.env.SEMIO_PROOF_NATIVE_CURRENT_GRAPH_CONTRACTED==="1";
const projectProof=projectIngress||projectFileProof||process.env.SEMIO_PROOF_NATIVE_EARLY_PROJECT==="1";
const inventoryProof=projectFileProof||process.env.SEMIO_PROOF_NATIVE_PROJECT_INVENTORY==="1";
const checkout=process.cwd(),source=resolve((capturedProof?process.env.SEMIO_PRIVATE_REPOSITORY:process.env.SEMIO_QUALIFICATION_SOURCE_CUT)??checkout),moduleRoot="🧰️framework/🛍️products/🦑️repo/🔨️modules",library=moduleRoot+"/📚️library";
const graph=library+"/🏗️build/🕸️graph";
if(capturedProof&&(!process.env.SEMIO_PRIVATE_REPOSITORY||source===checkout))throw Error("Separately staged private capture checkout required");
if(source!==checkout&&!capturedProof){
 const receipt=JSON.parse(await readFile(join(source,".snapshot.json"),"utf8"));
 const rows=await readFile(join(source,".snapshot.rows"));
 if(receipt.origin!==checkout||createHash("sha256").update(rows).digest("hex")!==receipt.digest)throw Error("Exact sealed catalogue source required");
 console.log(JSON.stringify({catalogueSourceDigest:receipt.digest}));
}
const trace=(phase:string)=>{if(process.env.SEMIO_PROOF_TRACE_START==="1")process.stderr.write("catalogue fixture "+phase+"\n");};
const from=async(path:string)=>{trace("loading "+path);const module=await import(pathToFileURL(join(source,path)).href);trace("loaded "+path);return module;};
const {privateRepositoryWorkspaceV1}=await from(library+"/🧪️testing/🧫️private-repository/🟦️.ts");
const {generationHostV1}=await from(graph+"/🕰️host/🟦️.ts");
const {readBuildOwnerRegistryV1}=await from(graph+"/🚪️admission/🟦️.ts");
const {createMockHost,ringFiles,seed}=await from(graph+"/🕰️generations/🧪️tests/🏃️world/🟦️.ts");
const {loadGenerationGraphV1}=await from(graph+"/🕰️generations/🔌️load/🟨️.mjs");
const {createIssuedResourceControlV1}=await from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
trace("opening private workspace");
const workspace=await privateRepositoryWorkspaceV1("graph"),root=workspace.root;
trace("opened private workspace");
if(capturedProof&&(workspace.owned||root!==source))throw Error("Exact private captured Source root required");
const here=dirname(fileURLToPath(import.meta.url));
const registryPath=moduleRoot+"/🚀️launcher/🗂️registry/🔣️.json";
const launcher=JSON.parse(await readFile(join(source,registryPath),"utf8"));
const gate=process.env.SEMIO_PROOF_NATIVE_REPO!;
const render=process.env.SEMIO_PROOF_NATIVE_CATALOGUE_OUTPUT==="1";
const projectAssembly=process.env.SEMIO_PROOF_NATIVE_PROJECT_ASSEMBLY==="1";
const fresh=process.env.SEMIO_PROOF_NATIVE_PROJECT_FRESH==="1";
const current=process.env.SEMIO_PROOF_NATIVE_CURRENT_CATALOGUE==="1";
const registryAuthority=current&&process.env.SEMIO_PROOF_NATIVE_OWNER_REGISTRY==="1";
const projectMarker=projectAssembly?"graph.native-project-assembly.served":"graph.native-project.served";

const directIngress=nativeIngress||directGraph||projectIngress;
const borrowedCurrent=process.env.SEMIO_PROOF_NATIVE_BORROWED_CURRENT;
const queryEnvironment=(language:"en"|"de",nativeWorker=true,currentWorker="native",baseline=false)=>({
 ...process.env,
 ...directIngress?{...borrowedCurrent?{}:{SEMIO_HOST_CAPACITY_GRANT:undefined,SEMIO_HOST_CAPACITY_PLAN:undefined},SEMIO_RUN_DIRECTORY:undefined,SEMIO_RUN_ID:undefined}:{},
 ...projectIngress?{SEMIO_BUILD_GRAPH_POLICY:undefined,SEMIO_BUILD_REUSE_GRAPH:undefined}:{},
 SEMIO_PROOF_PROJECT_WORKER:!current&&nativeWorker?process.env.SEMIO_PROOF_PROJECT_WORKER:undefined,
 SEMIO_PROOF_CURRENT_CATALOGUE:current?currentWorker:undefined,SEMIO_PROOF_CATALOGUE_BASELINE:baseline?"1":undefined,
 SEMIO_BUILD_GRAPH_VERIFY:directIngress&&baseline?"0":undefined,SEMIO_PROOF_SOURCE:source,SEMIO_PROOF_EXECUTION_CHECKOUT:checkout,
 SEMIO_PRIVATE_REPOSITORY:root,SEMIO_LANGUAGE:language,SEMIO_REPO_PROFILE:"1",
});
function query(args:readonly string[],language:"en"|"de"="en",nativeWorker=true,currentWorker="native",baseline=false,comparison?:{binary:string;kind:"prior"|"candidate";turn:number}){
 const begin=performance.now();
 const frontend=comparison?.binary??(!projectIngress&&!nativeIngress&&(earlyProof||projectProof||graphStreamProof||graphFileProof)&&baseline&&previousGate?previousGate:gate);
 const result=Bun.spawnSync([frontend,"--repo",root,...args],{cwd:root,env:queryEnvironment(language,nativeWorker,currentWorker,baseline),stderr:"pipe",stdout:"pipe",timeout:args.includes("reset")?90000:projectIngress&&!args.includes("--graph-policy=current")?3000:projectProof||graphStreamProof||graphFileProof||graphAudit||process.env.SEMIO_PROOF_NATIVE_EARLY_FILE==="1"?50000:fresh?46000:20000});
 const elapsedMs=performance.now()-begin;
 const phases=Object.fromEntries(result.stderr.toString().split("\n").map(line=>line.split("\t"))
  .filter(([, ,name])=>/^(?:graph\.(?:custody\.|current\.|query\.|native-(?:project|sealed-catalogue|current[.-]|assembly|stream))|fixture\.|nx\.(?:store|runtime-entry)\.|leases\.|door\.|source\.)/u.test(name??""))
  .map(([, ,name,start,elapsed,self])=>[name,{startMs:Number(start),elapsedMs:Number(elapsed),selfMs:Number(self)}]));
 console.log(JSON.stringify({version:1,args,language,elapsedMs,baseline,exit:result.exitCode,stdoutBytes:result.stdout.length,phases,...comparison&&{pair:comparison.kind,turn:comparison.turn}}));
 return result;
}

async function graphPointerV1():Promise<string>{
 const {withRepositoryCacheStoreV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts");
 const directory=await workspace.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"test:current-graph-pointer",0);
  return withRepositoryCacheStoreV1(root,"graph",original,phase,async store=>{await store.recheck();return store.root;});
 },{owner:"current-graph-observation-proof",maximumElapsedMilliseconds:20000,arguments:["graph"]});
 return join(directory,"generations","current.json");
}

async function materialize(){
 const authority=[library+"/🔣️taxonomy.json",library+"/⚡️caching/🔣️policy.json",moduleRoot+"/🚀️launcher/📦️workspaces/🧬️schema/🔣️.json"];
 const paths=[registryPath,launcher.implementation.entries.build.script,...authority].map(path=>path.split("/")),parents=new Map<string,Set<string>>();
 for(const path of paths)for(let length=1;length<path.length;length++){
  const key=path.slice(0,length).join("/");
  (parents.get(key)??parents.set(key,new Set()).get(key)!).add(path[length]!);
 }
 for(const [key,omitted] of parents){
  const directory=join(root,key);
  await mkdir(directory,{recursive:true});
  for(const name of await readdir(join(source,key))){
   if(omitted.has(name))continue;
   const link=join(directory,name);
   if(!await lstat(link).then(()=>true,()=>false))await symlink(join(source,key,name),link);
  }
 }
 await writeFile(join(root,"package.json"),'{"workspaces":[]}');
 await writeFile(join(root,"📋️project.json"),'{"name":"graph-fixture","root":".","targets":{}}');
 for(const path of authority)await writeFile(join(root,path),await readFile(join(source,path)));
 await writeFile(join(root,registryPath),JSON.stringify(launcher));
 const door=pathToFileURL(join(here,"current-catalogue-fixture-door.ts")).href;
 await writeFile(join(root,launcher.implementation.entries.build.script),`import ${JSON.stringify(door)};\n`);
}

async function verifyReportWaitV1(request:readonly string[],cancelled:string,marker:string,
 options:Readonly<{native?:boolean;invalidate?:()=>Promise<void>}>={}):Promise<void>{
 const [{acquireResourceLease},{machinePathV1}]=await Promise.all([
  from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts"),
  from("🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts"),
 ]);
 await workspace.invoke(async original=>{
  const control=createIssuedResourceControlV1(original,"test:current-graph-report-cancel",0),resource="repository-build-reports";
  const directory=machinePathV1(root,".cache/b/l/m/data");
  const lease=await acquireResourceLease({directory,resource,mode:"exclusive",signal:control.signal,control});
  let held=true;
  try{
   const child=Bun.spawn([gate,"--repo",root,...request],{
    cwd:root,env:queryEnvironment("en"),stderr:"pipe",stdout:"pipe",
   });
   const stdout=new Response(child.stdout).text();
   const imageHeld=async()=>{
    const {repositoryCacheBudgetV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts");
    const resource="native-fixed-image:"+repositoryCacheBudgetV1(root).partitions.graph.directory;
    const queue=join(directory,createHash("sha256").update(resource).digest("hex")+".queue");
    for(const entry of await readdir(queue).catch(()=>[])){
     const row=await readFile(join(queue,entry),"utf8").then(JSON.parse).catch(()=>undefined);
     if(row?.pid===child.pid&&row.mode==="shared")return true;
    }
    return false;
   };

   let seen="",queued!:()=>void;
   const waiting=new Promise<void>(resolve=>{queued=resolve;});
   const diagnostic=(async()=>{
    for await(const text of child.stderr.pipeThrough(new TextDecoderStream())){
     seen+=text;
     if(seen.includes('"resource":"'+resource+'"')||(directGraph||options.native)&&seen.includes("Waiting for "+resource))queued();
    }
   })();
   try{
    expect(await Promise.race([waiting.then(()=>true),child.exited.then(()=>false),Bun.sleep(20000).then(()=>false)]),seen).toBe(true);
    if(options.native)expect(await imageHeld()).toBe(true);
    const before=performance.now();
    if(options.invalidate){
     await options.invalidate();
     lease.release();held=false;
    }else child.kill("SIGINT");
    const result=await Promise.race([child.exited,Bun.sleep(options.invalidate?40000:10000).then(()=>null)]);
    expect(result,seen).not.toBeNull();
    expect(result,seen).not.toBe(0);
    if(!options.invalidate&&(directGraph||options.native))expect(child.exitCode).toBe(130);
    if(options.native){
     expect(await imageHeld()).toBe(false);
     console.log(JSON.stringify({retainedGraphReader:true,releasedGraphReader:true,reportExit:child.exitCode,
      reportWaitOutcome:options.invalidate?"source-changed":"cancelled",elapsedMs:performance.now()-before}));
    }
    await diagnostic;
    expect(await stdout).toBe("");
    expect(seen).toContain(resource);
    expect(seen).not.toContain(marker);
    if(!options.invalidate){
     expect(await lstat(cancelled).catch(()=>undefined)).toBeUndefined();
     if(options.native)expect(seen).not.toContain("door.runtime");
    }else expect(seen).toContain("door.runtime");
   }finally{
    if(child.exitCode===null)child.kill();
    await child.exited;
    await diagnostic;
   }
  }finally{if(held)lease.release();}
 },{owner:"graph-fixture-report-cancel",maximumElapsedMilliseconds:45000,arguments:["graph"]});
}

test("actual public native catalogue queries consume the owned generation store",async()=>{
 const files=ringFiles(3),projects=["p0","p1","p2"];
 const sourceFile="pkg/p0/src/index.ts",leaf=JSON.stringify({version:1,files:[sourceFile]}),digest=createHash("sha256").update(leaf).digest("hex");
 const manifestPath="pkg/p0/Cargo.toml",lockLeaf=JSON.stringify({version:1,manifest:manifestPath}),lockDigest=createHash("sha256").update(lockLeaf).digest("hex");
 const portable=["{workspaceRoot}/"+sourceFile,...inventoryProof?["{workspaceRoot}/Cargo.lock","{workspaceRoot}/"+manifestPath,"{workspaceRoot}/"+sourceFile]:[]];
 let leafPath:string|undefined;
 await seed(root,files);
 if(inventoryProof)await writeFile(join(root,manifestPath),'[package]\nname = "catalogue-fixture"\nversion = "0.1.0"\n');
 for(const name of projects)await writeFile(join(root,"pkg",name,"📋️project.json"),files["pkg/"+name+"/project.json"]);
 const owners=projects.map(name=>({name,root:"pkg/"+name,manifest:"pkg/"+name+"/📋️project.json",packages:[]}));
 if(fresh){
  const project={name:"fresh-reader",root:"src/fresh-reader",targets:{build:{executor:"repo:noop"}}};
  const manifest=project.root+"/📋️project.json";
  await mkdir(join(root,project.root),{recursive:true});
  await writeFile(join(root,manifest),JSON.stringify(project));
  owners.push({name:project.name,root:project.root,manifest,packages:[]});
 }
 const catalogProviders=registryAuthority?[{ownerRoot:"pkg/p0",sourcePath:sourceFile,consumerRoots:["pkg/p2"]}]:[];
 const registry=readBuildOwnerRegistryV1({version:1,owners,catalogProviders});
 const registryFile=join(root,"📋️build-owners.json"),registryText=JSON.stringify(registry);
 await writeFile(registryFile,registryText);
 if(current&&!capturedProof){
  await materialize();
  await workspace.invoke(async original=>{
   const phase=createIssuedResourceControlV1(original,"test:current-catalogue-empty-store",0);
   await expect(loadGenerationGraphV1(generationHostV1(root,original,phase,registry),{policy:"current",headOnly:true})).rejects.toMatchObject({code:"GENERATION_NONE_SEALED"});
  },{owner:"catalogue-fixture-empty-store",maximumElapsedMilliseconds:20000,arguments:["graph"]});
  const missing=query(["show","projects","--graph-policy=current","--json"]);
  expect(missing.exitCode,missing.stderr.toString()).toBe(1);
  expect(missing.stdout.length).toBe(0);
  expect(missing.stderr.toString()).toContain("this machine holds no sealed generation");
  expect(missing.stderr.toString()).toContain("graph.native-current-catalogue.unavailable");
  expect(missing.stderr.toString()).toContain("graph.current.shared-open");
 }
 const resetProof=process.env.SEMIO_PROOF_SEMIO_RESET==="1";
 const fleetRefusal=process.env.SEMIO_PROOF_DASHBOARD_FLEET_REFUSAL==="1";
 if(nativeIngress||directGraph||projectIngress||resetProof||fleetRefusal)await workspace.prepare("tools","dependencies","products","diagnostics","nx","rust");
 if(directGraph&&["candidate","native-oracle"].includes(process.env.SEMIO_PROOF_NATIVE_CURRENT_GRAPH_STALE??"")){
  const pointer=await graphPointerV1();
  const read=()=>readFile(pointer).catch(error=>{if(error.code==="ENOENT")return undefined;throw error;});
  const before=await read();
  if(before!==undefined)expect(JSON.parse(before.toString()).manifest).toBeNull();
  const absent=query(["graph","--tool=semio","--graph-policy=current","--json"],"en");
  expect(absent.exitCode,absent.stderr.toString()).toBe(1);
  expect(absent.stdout.toString()).toBe("");
  expect(absent.stderr.toString()).toContain("this machine holds no sealed generation");
  expect(absent.stderr.toString()).not.toContain("graph.native-current.ingress-served");
  expect(await read()).toEqual(before);
 }
 if(fleetRefusal){
  if(!capturedProof||root===checkout)throw Error("Separate physical dashboard workspace required");
  const projectPath=join(root,"📋️project.json"),project=JSON.parse(await readFile(projectPath,"utf8"));
  const tool=project.metadata.semio.dashboard.tools.find((row:{id:string})=>row.id==="fleet-test-worker");
  if(!tool||tool.command[0]!=="repo")throw Error("Authored fleet action required");
  tool.command.splice(0,1,gate,"--repo",root);
  tool.env={...tool.env,SEMIO_FLEET_NATIVE_SOURCE:"invalid",SEMIO_MACHINE_STATE_DIRECTORY:join(root,".cache"),SEMIO_RUNTIME_CACHE:join(root,".cache/runtime")};
  await writeFile(projectPath,JSON.stringify(project));
  const control=Bun.spawn([gate,"--repo",root,"fleet","run","--on=g1-m01","test-file","--","--on=worker-b"],{cwd:root,env:{...process.env,...tool.env,SEMIO_LANGUAGE:"en"},stdout:"pipe",stderr:"pipe"});
  const [controlStatus,controlOut,controlErr]=await Promise.all([control.exited,control.stdout.text(),control.stderr.text()]);
  expect(controlStatus,controlOut+controlErr).toBe(2);expect(controlOut+controlErr).toContain("SEMIO_FLEET_NATIVE_SOURCE");
  console.log("direct public pre-admission control",controlStatus);
  const child=Bun.spawn([process.env.SEMIO_TOOL_PYTHON!,join(here,"dashboard-fleet-refusal.py"),root,process.env.SEMIO_PROOF_DASHBOARD!],{cwd:root,env:process.env,stdout:"inherit",stderr:"inherit"});
  expect(await child.exited).toBe(0);return;
 }
 await workspace.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"test:publish-query-generation",0);
  const production=generationHostV1(root,original,phase,registry),testHost=createMockHost(root).host;
  const host={...testHost,...(directGraph||projectIngress)?{assemblyAuthority:production.assemblyAuthority,namedInputs:production.namedInputs,registryDigest:production.registryDigest,expand:production.expand}:{},identity:production.identity,implementationRows:production.implementationRows,storeOptions:production.storeOptions,withShared:production.withShared,clock:production.clock,
   withBuilder:((body,...args)=>production.withBuilder(async(store,control,claim)=>{
    const directory=join(store.root,"build-input-closures");
    await store.recheck();await mkdir(directory,{recursive:true});
    leafPath=join(directory,digest+".json");await writeFile(leafPath,leaf,{flag:"wx"});
    if(inventoryProof){
     const locks=join(store.root,"build-lock-closures");await mkdir(locks,{recursive:true});
     await writeFile(join(locks,lockDigest+".json"),lockLeaf,{flag:"wx"});
    }
    return body(store,control,claim);
   },...args)) as typeof production.withBuilder,
   async discoverPart(...args:Parameters<typeof testHost.discoverPart>){
    const value=await testHost.discoverPart(...args);
    const pending=projectProof?"pkg/p1/pending":"pkg/pending";
    return {...value,...projectProof?{edges:value.edges.filter(row=>row.source!=="p1"&&(!projectIngress||row.source!=="p0")).map(row=>row.source==="p2"?{...row,target:"p1"}:row)}:{},parseUnavailable:[{root:pending,project:"pending",source:pending+"/project.json",sha256:"a".repeat(64),reason:"fixture unavailable"}],owners:value.owners.map(row=>row.node?{...row,node:{name:row.name,root:row.root,targets:{build:{execution:{kind:"noop"},...(row.name==="p0"?{inputs:[...directGraph&&!directGraphContracted?["{workspaceRoot}/"+sourceFile]:[{env:"SEMIO_SOURCE_CLOSURE_"+digest}],...graphStreamCancel?Array.from({length:6000},(_,index)=>"{workspaceRoot}/long/"+String(index).padStart(6,"0")+"-"+"x".repeat(85)):[],...inventoryProof?[{env:"SEMIO_CARGO_LOCK_"+lockDigest},{env:"SEMIO_SOURCE_CLOSURE_"+digest}]:[]]}:{})}}}}:row)};
   },
  };
  await loadGenerationGraphV1(host);
 },{owner:"catalogue-fixture-publisher",maximumElapsedMilliseconds:100000,arguments:["graph"]});
 if(resetProof){
  if(!capturedProof||root===checkout)throw Error("Separate physical reset workspace required");
  const fixture=JSON.parse(await readFile(join(here,"public-semio-reset.json"),"utf8"));
  const productsProof=process.env.SEMIO_PROOF_NATIVE_PRODUCTS_RESET==="1";
  const physicalCases=(productsProof||process.env.SEMIO_PROOF_PRODUCTS_RESET_WITNESS==="1")&&process.platform!=="win32";
  const target=join(root,"reset-external-witness.txt");
  if(physicalCases)await writeFile(target,"unrelated physical bytes");

  const {withRepositoryCacheStoreV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts");
  const {SemioStoreV1}=await from(library+"/🏗️build/🔧️tools/🐙️semio/🗄️store/🟦️.ts");
  const {semioStoreDirectoryV1}=await from(library+"/🏗️build/🔧️tools/🐙️semio/🔌️backend/🟦️.ts");
  const locations=await workspace.invoke(async original=>{
   const phase=createIssuedResourceControlV1(original,"test:publish-before-reset",0);
   const actions=await withRepositoryCacheStoreV1(root,"products",original,phase,async store=>{
    const action=new SemioStoreV1(semioStoreDirectoryV1(store.root)),bytes=Buffer.from("reset-payload");
    await action.putBlob(createHash("sha256").update(bytes).digest("hex"),bytes);
    for(const name of ["ac/12/reset-entry.json",...fixture.cachePreserved]){
     await mkdir(dirname(join(action.directory,name)),{recursive:true});await writeFile(join(action.directory,name),bytes);
    }
    if(physicalCases){
     const readonly=join(action.directory,"tmp/readonly");
     await mkdir(readonly,{recursive:true});
     await writeFile(join(readonly,"temporary"),bytes);
     await symlink(target,join(readonly,"external-link"));
     await link(target,join(readonly,"external-hard-link"));
     await chmod(readonly,0o555);
    }
    await store.recheck();return action.directory;
   });
   const graph=await withRepositoryCacheStoreV1(root,"graph",original,phase,async store=>{
    for(const name of [...fixture.graphRemoved,...fixture.graphPreserved])await writeFile(join(store.root,name),"private reset witness");
    await store.recheck();return store.root;
   });
   return {actions,graph};
  },{owner:"private-reset-witness",maximumElapsedMilliseconds:20000,arguments:["graph"]});
  const pointer=join(locations.graph,"generations","current.json"),before=JSON.parse(await readFile(pointer,"utf8"));
  expect(typeof before.manifest).toBe("string");
  const manifest=join(locations.graph,"generations","m",before.manifest+".json"),prior=await readFile(manifest);
  if(productsProof&&process.env.SEMIO_PROOF_PRODUCTS_RESET_INTERRUPT==="1"){
   await workspace.invoke(async original=>{
    const phase=createIssuedResourceControlV1(original,"test:hold-products-reader",0);
    await withRepositoryCacheStoreV1(root,"products",original,phase,async store=>{
     await store.verify();
     const resource="native-fixed-image:"+dirname(store.image.image);
     const child=Bun.spawn([gate,"--repo",root,...fixture.argv],{cwd:root,env:queryEnvironment("de"),stdout:"pipe",stderr:"pipe"});
     const stdout=new Response(child.stdout).text();
     let diagnostics="",waited!:()=>void;
     const waiting=new Promise<void>(resolve=>{waited=resolve;});
     const stderr=(async()=>{
      for await(const text of child.stderr.pipeThrough(new TextDecoderStream())){
       diagnostics+=text;
       if(diagnostics.split("\n").some(line=>line.includes(JSON.stringify(resource))&&line.includes('"mode":"exclusive"')))waited();
      }
     })();
     let deadline:ReturnType<typeof setTimeout>;
     try{
      const timeout=new Promise<boolean>(resolve=>{deadline=setTimeout(()=>resolve(false),40000);});
      expect(await Promise.race([waiting.then(()=>true),child.exited.then(()=>false),timeout]),diagnostics).toBe(true);
      const entry=join(locations.actions,"ac/12/reset-entry.json");
      expect(await readFile(entry,"utf8")).toBe("reset-payload");
      expect(JSON.parse(await readFile(pointer,"utf8"))).toEqual(before);
      const interrupted=performance.now();
      child.kill("SIGINT");
      clearTimeout(deadline!);
      const settle=new Promise<null>(resolve=>{deadline=setTimeout(()=>resolve(null),10000);});
      expect(await Promise.race([child.exited,settle]),diagnostics).toBe(130);
      await stderr;
      expect(await stdout).toBe("");
      expect(diagnostics).not.toContain("semio.products-reset.native-plan");
      expect(await readFile(entry,"utf8")).toBe("reset-payload");
      expect(JSON.parse(await readFile(pointer,"utf8"))).toEqual(before);
      console.log(JSON.stringify({version:1,productsInterruptedAfterWait:true,elapsedMs:performance.now()-interrupted}));
     }finally{
      clearTimeout(deadline!);
      if(child.exitCode===null)child.kill();
      await child.exited;
      await stderr;
     }
    });
   },{owner:"private-products-reset-reader",maximumElapsedMilliseconds:65000,arguments:["graph"]});
  }
  if(process.env.SEMIO_PROOF_RESET_OWNER==="1"){
   const {backend}=await from(library+"/🏗️build/🔧️tools/🐙️semio/🔌️backend/🟦️.ts");
   const actor=process.env.SEMIO_PROOF_PRODUCTS_RETIRE_WORKER;
   const keys=["SEMIO_TOOL_REPO","SEMIO_ADMITTED_GRAPH_WORKER","SEMIO_ADMITTED_SEMIO_PRODUCTS_RETIRE","SEMIO_REPO_PROFILE"];
   const priorEnvironment=Object.fromEntries(keys.map(key=>[key,process.env[key]]));
   if(actor){
    expect(physicalCases).toBe(true);
    Object.assign(process.env,{SEMIO_TOOL_REPO:actor,SEMIO_ADMITTED_GRAPH_WORKER:"1",SEMIO_ADMITTED_SEMIO_PRODUCTS_RETIRE:"1",SEMIO_REPO_PROFILE:"1"});
   }
   try{
    await workspace.invoke(async invocation=>{
     const phase=createIssuedResourceControlV1(invocation,"test:execute-semio-reset",0);
     await backend.reset({root,invocation,phase,args:["reset"],tool:"semio"});
    },{owner:"original-semio-reset",maximumElapsedMilliseconds:45000,arguments:fixture.argv});
   }finally{
    for(const key of keys){
     const value=priorEnvironment[key];
     if(value===undefined)delete process.env[key];
     else process.env[key]=value;
    }
   }
  }else{
   const output=query(fixture.argv,"en");
   expect(output.exitCode,output.stderr.toString()).toBe(0);
   if(process.env.SEMIO_PROOF_NATIVE_RESET_PLAN==="1")expect(output.stderr.toString()).toContain("build:reset-native-plan");
   if(productsProof){
    expect(output.stderr.toString()).toContain("semio.products-reset.native-plan");
    if(process.env.SEMIO_PROOF_NATIVE_PRODUCTS_RETIRE==="1")expect(output.stderr.toString()).toContain("semio.products-reset.native-retired");
    expect(output.stdout.toString()).toBe("");
   }
  }
  if(physicalCases)expect(await readFile(target,"utf8")).toBe("unrelated physical bytes");
  const after=JSON.parse(await readFile(pointer,"utf8"));
  expect(after).toMatchObject({generation:before.generation+1,manifest:null,parent:before.manifest,reason:fixture.reason});
  expect(await readFile(manifest)).toEqual(prior);
  for(const [directory,removed,kept] of [[locations.actions,fixture.cacheRemoved,fixture.cachePreserved],[locations.graph,fixture.graphRemoved,fixture.graphPreserved]]){
   for(const name of removed)expect(await lstat(join(directory,name)).then(()=>true,error=>error.code==="ENOENT"?false:Promise.reject(error))).toBe(false);
   for(const name of kept)expect((await lstat(join(directory,name))).isFile()).toBe(true);
  }
  return;
 }
 if(capturedProof&&graphStreamCancel){
  const python=process.env.SEMIO_TOOL_PYTHON;
  if(!python)throw Error("Pinned Python required for the public pipe oracle");
  let prefix:string|undefined;
  for(const action of ["interrupt","drain"] as const){
   const run=Bun.spawnSync([python,join(here,"verify-public-current-graph-pipe.py"),gate,root,action],{cwd:root,env:queryEnvironment("en"),timeout:70000,stdout:"pipe",stderr:"pipe"});
   expect(run.exitCode,run.stderr.toString()).toBe(0);
   const answer=JSON.parse(run.stdout.toString());
   expect(answer.queuedBytes).toBeGreaterThanOrEqual(16384);
   expect(answer.action).toBe(action);
   if(prefix)expect(answer.prefixSha256).toBe(prefix);
   prefix=answer.prefixSha256;
   console.log(JSON.stringify(answer));
  }
  return;
 }
 const graph=await workspace.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"test:reference-current-generation",0);
  return (await loadGenerationGraphV1(generationHostV1(root,original,phase,registry),{policy:"current"})).graph;
 },{owner:"catalogue-fixture-reference",maximumElapsedMilliseconds:20000,arguments:["graph"]});
 expect(graph.projects.p0.targets.build.inputs).toEqual(portable);
 if(borrowedCurrent){
  if(!capturedProof||!process.env.SEMIO_HOST_CAPACITY_GRANT||!process.env.SEMIO_HOST_CAPACITY_PLAN)throw Error("Physical inherited grant required by this Graph fixture");
  if(borrowedCurrent!=="baseline"&&borrowedCurrent!=="candidate")throw Error("Supported borrowed Graph fixture actor required");
  const candidate=borrowedCurrent==="candidate",carried=process.env.SEMIO_HOST_CAPACITY_GRANT,plan=JSON.parse(process.env.SEMIO_HOST_CAPACITY_PLAN);
  expect(plan.id).toBe(carried);
  const {hostCapacityDirectoryV1}=await from("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts");
  const capacity=hostCapacityDirectoryV1(),grantPath=join(capacity,"grants",carried+".json");
  const grant=JSON.parse(await readFile(grantPath,"utf8"));
  expect(grant.id).toBe(carried);
  expect(grant.pid).not.toBe(process.pid);
  if(candidate)expect(await readFile(join(capacity,"ledger.version"),"utf8")).toBe("repo-capacity-ledger-v1\n");
  const sameGrant=async()=>{
   const held=JSON.parse(await readFile(grantPath,"utf8"));
   expect([held.id,held.pid,held.startMs,held.reservedMegabytes]).toEqual([grant.id,grant.pid,grant.startMs,grant.reservedMegabytes]);
  };
  const names=[...new Set(Object.values(graph.projects as Record<string,{targets:Record<string,unknown>}>).flatMap(row=>Object.keys(row.targets)))].sort();
  const options=["--tool=semio","--graph-policy=current"];
  for(const [args,language,expected,marker] of [
   [["show","project","p2","--json"],"de",graph.projects.p2,"graph.native-current-project.ingress-served"],
   [["graph","--json"],"en",graph,"graph.native-current.ingress-served"],
   [["show","targets","--json"],"de",names,"graph.native-current-catalogue.ingress-served"],
   [["show","projects","--json"],"en",Object.keys(graph.projects).sort(),"graph.native-current-catalogue.ingress-served"],
  ] as const){
   const answer=query([...args,...options],language);
   const notes=answer.stderr.toString();
   expect(answer.exitCode,notes).toBe(0);
   expect(JSON.parse(answer.stdout.toString())).toEqual(expected);
   expect(notes.includes("door.runtime")).toBe(!candidate);
   expect(notes.includes(marker)).toBe(candidate);
   expect(notes.includes("graph.native-current.borrowed")).toBe(candidate);
   await sameGrant();
  }
  if(candidate){
   const {withRepositoryCacheStoreV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts");
   await workspace.invoke(async original=>{
    const phase=createIssuedResourceControlV1(original,"test:borrowed-graph-diagnostics",0);
    await withRepositoryCacheStoreV1(root,"diagnostics",original,phase,async store=>{await store.recheck();});
   },{owner:"borrowed-graph-report-fixture",maximumElapsedMilliseconds:20000,arguments:["graph"]});
   const request=["graph",...options,"--file=borrowed-report.json"],marker="graph.native-current.ingress-served";
   const saved=query(request,"de"),notes=saved.stderr.toString(),report=saved.stdout.toString().trim();
   expect(saved.exitCode,notes).toBe(0);
   expect(notes).toContain(marker);
   expect(notes).toContain("graph.native-current.borrowed");
   expect(notes).not.toContain("door.runtime");
   expect(report.startsWith(root+"/")).toBe(true);
   expect(await readFile(report,"utf8")).toBe(JSON.stringify(graph,null,2)+"\n");
   await verifyReportWaitV1(request.map(word=>word.startsWith("--file=")?"--file=borrowed-cancelled.json":word),
    join(dirname(report),"borrowed-cancelled.json"),marker,{native:true});
   await sameGrant();
   const badPlan={...plan,cpu:plan.cpu+1};
   const refused=Bun.spawnSync([gate,"--repo",root,"show","projects","--json",...options],{
    cwd:root,env:{...queryEnvironment("de"),SEMIO_HOST_CAPACITY_PLAN:JSON.stringify(badPlan)},stdout:"pipe",stderr:"pipe",timeout:40000,
   });
   expect(refused.stderr.toString()).not.toContain("graph.native-current.borrowed");
   expect(refused.stderr.toString()).toContain("door.runtime");
   await sameGrant();
   const sdk=process.env.SEMIO_PROOF_NATIVE_CURRENT_SDK;
   if(sdk){
    const [{Client},{StdioClientTransport}]=await Promise.all([
     import(pathToFileURL(join(sdk,"dist/esm/client/index.js")).href),import(pathToFileURL(join(sdk,"dist/esm/client/stdio.js")).href),
    ]);
    const client=new Client({name:"borrowed-current-graph",version:"1"});
    let session:string|undefined;
    try{
     await client.connect(new StdioClientTransport({command:gate,args:["mcp","codex","--repo",root],cwd:root,env:queryEnvironment("en")}));
     const body=(await client.callTool({name:"show_project",arguments:{name:"p2",agent:"borrowed-graph-proof",language:"de",tool:"semio"}},undefined,{timeout:45000})).structuredContent;
     session=body?.agent?.session;
     expect(body?.ok,JSON.stringify(body)).toBe(true);
     expect(body?.data).toEqual(graph.projects.p2);
     expect(body?.stderr).toContain("graph.native-current.borrowed");
     expect(body?.stderr).toContain("graph.native-current-project.ingress-served");
     expect(body?.stderr).not.toContain("door.runtime");
     await sameGrant();
     console.log(JSON.stringify({mcp:"show_project",borrowed:true,durationMs:body?.durationMs}));
    }finally{
     await client.close();
     if(session){
      const ended=Bun.spawnSync([gate,"--repo",root,"--lang=en","session","close",session,"--json"],{cwd:root,env:queryEnvironment("en"),stdout:"pipe",stderr:"pipe",timeout:15000});
      expect(ended.exitCode,ended.stderr.toString()).toBe(0);
     }
    }
   }
  }
  return;
 }
 const staleReport=process.env.SEMIO_PROOF_NATIVE_STALE_REPORT;
 if(staleReport){
  if(!capturedProof||!["project-baseline","graph-baseline","project-candidate","graph-candidate","catalogue-candidate"].includes(staleReport))throw Error("Exact private stale report mode required");
  const isProject=staleReport.startsWith("project"),isCatalogue=staleReport.startsWith("catalogue"),native=staleReport.endsWith("candidate");
  const selected="p2",marker=isProject?"graph.native-current-project.ingress-served":
   isCatalogue?"graph.native-current-catalogue.ingress-served":"graph.native-current.ingress-served";
  const request=[...isProject?["show","project",selected]:isCatalogue?["show","targets"]:["graph"],"--tool=semio","--graph-policy=current","--file=stale-report.json"];
  const pointer=await graphPointerV1(),pointerBytes=await readFile(pointer),generation=JSON.parse(pointerBytes.toString()).generation;
  const path=join(root,library,"🏗️build/🕸️graph/📌️retained/🟦️.ts"),implementation=await readFile(path);
  const {withRepositoryCacheStoreV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts");
  await workspace.invoke(async original=>{
   const phase=createIssuedResourceControlV1(original,"test:stale-report-diagnostics",0);
   await withRepositoryCacheStoreV1(root,"diagnostics",original,phase,async store=>{await store.recheck();});
  },{owner:"stale-report-diagnostics-fixture",maximumElapsedMilliseconds:20000,arguments:request});
  const names=(value:typeof graph)=>[...new Set(Object.values(value.projects as Record<string,{targets:Record<string,unknown>}>)
   .flatMap(row=>Object.keys(row.targets)))].sort();
  const expected=JSON.stringify(isProject?graph.projects[selected]:isCatalogue?names(graph):graph,null,2)+"\n";
  const readOutput=async(result:ReturnType<typeof query>)=>{
   const report=result.stdout.toString().trim();
   expect(report.startsWith(root+"/")).toBe(true);
   expect(report.endsWith("/reports/stale-report.json")).toBe(true);
   expect(await readFile(report,"utf8")).toBe(expected);
   return report;
  };
  const ready=query(request);
  expect(ready.exitCode,ready.stderr.toString()).toBe(0);
  expect(ready.stderr.toString()).toContain(marker);
  const report=await readOutput(ready);
  try{
   await writeFile(path,Buffer.concat([implementation,Buffer.from("\n ")]));
   const observed=await workspace.invoke(async original=>{
    const phase=createIssuedResourceControlV1(original,"test:stale-report-reader",0);
    const host=generationHostV1(root,original,phase,registry);
    if(!isProject){
     const retained=(await loadGenerationGraphV1(host,{policy:"current"})).graph;
     return isCatalogue?names(retained):retained;
    }
    return (await loadGenerationGraphV1(host,{policy:"current",closure:[selected],sealedOnly:true,
     project:async (value:{projects:Record<string,unknown>})=>value.projects[selected]})).graph;
   },{owner:"stale-report-independent-reference",maximumElapsedMilliseconds:20000,arguments:request});
   expect(JSON.stringify(observed,null,2)+"\n").toBe(expected);
   const {renderGenerationMessageV1}=await from(library+"/🏗️build/🕸️graph/🕰️generations/🗣️messages/🟨️.mjs");
   for(const language of ["en","de"] as const){
    const result=query(request,language),notes=result.stderr.toString();
    expect(result.exitCode,notes).toBe(0);
    expect(await readOutput(result)).toBe(report);
    expect(notes).toContain(renderGenerationMessageV1("stale",{generation},language));
    expect(notes.includes(marker)).toBe(native);
    expect(notes.includes("door.runtime")).toBe(!native);
    expect(await readFile(pointer)).toEqual(pointerBytes);
   }
   if(native){
    const before=await lstat(report,{bigint:true});
    await verifyReportWaitV1(request.map(word=>word.startsWith("--file=")?"--file=cancelled-stale-report.json":word),
     join(dirname(report),"cancelled-stale-report.json"),marker,{native:true});
    if(isProject){
     const originalRegistry=await readFile(registryFile);
     try{
      await verifyReportWaitV1(request,report,marker,{native:true,invalidate:()=>writeFile(registryFile,"{")});
     }finally{await writeFile(registryFile,originalRegistry);}
    }
    expect(await readFile(report,"utf8")).toBe(expected);
    const after=await lstat(report,{bigint:true});
    expect([after.dev,after.ino,after.mtimeNs,after.ctimeNs]).toEqual([before.dev,before.ino,before.mtimeNs,before.ctimeNs]);
    expect(await readFile(pointer)).toEqual(pointerBytes);
   }
  }finally{await writeFile(path,implementation);}
  return;
 }
 const staleProject=process.env.SEMIO_PROOF_NATIVE_CURRENT_PROJECT_STALE;
 if(projectIngress&&staleProject){
  if(!capturedProof||!["baseline","candidate"].includes(staleProject))throw Error("Exact private stale project mode required");
  const name="p2",marker="graph.native-current-project.ingress-served",request=["show","project",name,"--tool=semio","--graph-policy=current","--json"];
  const pointer=await graphPointerV1(),pointerBytes=await readFile(pointer);
  const implementationFile=join(root,library+"/🏗️build/🕸️graph","📌️retained","🟦️.ts"),implementation=await readFile(implementationFile);
  const expected=JSON.stringify(graph.projects[name],null,2)+"\n";
  const ready=query(request);
  expect(ready.exitCode,ready.stderr.toString()).toBe(0);
  expect(ready.stdout.toString()).toBe(expected);
  expect(ready.stderr.toString()).toContain(marker);
  try{
   await writeFile(implementationFile,Buffer.concat([implementation,Buffer.from("\n ")]));
   const observed=await workspace.invoke(async original=>{
    const phase=createIssuedResourceControlV1(original,"test:reference-stale-project",0);
    return (await loadGenerationGraphV1(generationHostV1(root,original,phase,registry),{
     policy:"current",closure:[name],sealedOnly:true,project:async (selected:{projects:Record<string,unknown>})=>selected.projects[name],
    })).graph;
   },{owner:"stale-project-independent-reference",maximumElapsedMilliseconds:20000,arguments:request});
   expect(JSON.stringify(observed,null,2)+"\n").toBe(expected);
   const {renderGenerationMessageV1}=await from(library+"/🏗️build/🕸️graph/🕰️generations/🗣️messages/🟨️.mjs");
   const generation=JSON.parse(pointerBytes.toString()).generation;
   for(const language of ["en","de"] as const){
    const result=query(request,language),diagnostic=result.stderr.toString();
    expect(result.exitCode,diagnostic).toBe(0);
    expect(result.stdout.toString()).toBe(expected);
    expect(diagnostic).toContain(renderGenerationMessageV1("stale",{generation},language));
    expect(diagnostic.includes(marker)).toBe(staleProject==="candidate");
    expect(diagnostic.includes("door.runtime")).toBe(staleProject==="baseline");
    expect(await readFile(pointer)).toEqual(pointerBytes);
   }
   if(staleProject==="candidate"){
    const {interruptStaleProjectV1}=await import("./verify-public-stale-project.ts");
    await interruptStaleProjectV1({root,gate,request,environment:queryEnvironment("de"),workspace,
     marker,load:from,library,pointer,pointerBytes});
    const registryBytes=await readFile(registryFile);
    try{
     await writeFile(registryFile,Buffer.concat([registryBytes,Buffer.from("\n ")]));
     const changed=query(request,"en"),diagnostic=changed.stderr.toString();
     expect(changed.exitCode,diagnostic).toBe(0);
     expect(changed.stdout.toString()).toBe(expected);
     expect(diagnostic).not.toContain(marker);
     expect(diagnostic).toContain("door.runtime");
     expect(await readFile(pointer)).toEqual(pointerBytes);
    }finally{await writeFile(registryFile,registryBytes);}

   }
  }finally{await writeFile(implementationFile,implementation);}
  const restored=query(request);
  expect(restored.exitCode,restored.stderr.toString()).toBe(0);
  expect(restored.stdout.toString()).toBe(expected);
  expect(restored.stderr.toString()).toContain(marker);
  expect(restored.stderr.toString()).not.toContain("built by another implementation");
  expect(await readFile(pointer)).toEqual(pointerBytes);
  return;
 }
 if(projectIngress){
  if(!capturedProof)throw Error("Private captured Source required");
  const fixture=JSON.parse(await readFile(join(here,"public-current-project.json"),"utf8"));
  expect(graph.dependencies.some((edge:{source:string})=>edge.source==="p0")).toBe(false);
  expect(graph.dependencies.some((edge:{source:string;target:string})=>edge.source==="p2"&&edge.target==="p1")).toBe(true);
  const part=process.env.SEMIO_PROOF_CURRENT_PROJECT_PART??"all";
  if(!["all","interfaces","queries","custody"].includes(part))throw Error("Unknown current-project acceptance group");
  if(part==="all"||part==="interfaces"){
  let projectReport="";
  for(const [name,language] of [["p1","en"],["p2","de"]] as const){
   const args=["show","project",name,"--tool=semio","--graph-policy=current","--file=current-project.json"];
   const expected=JSON.stringify(graph.projects[name],null,2)+"\n";
   const reference=query(args,language,true,"native",true);
   expect(reference.exitCode,reference.stderr.toString()).toBe(0);
   projectReport=reference.stdout.toString().trim();
   expect(await readFile(projectReport,"utf8")).toBe(expected);
   const actual=query(args,language);
   expect(actual.exitCode,actual.stderr.toString()).toBe(0);
   expect(actual.stderr.toString()).toContain(fixture.marker);
   projectReport=actual.stdout.toString().trim();
   expect(actual.stdout.toString()).toBe(reference.stdout.toString());
   expect(await readFile(projectReport,"utf8")).toBe(expected);
  }
  const sdk=process.env.SEMIO_PROOF_NATIVE_CURRENT_SDK;
  if(!sdk)throw Error("Actual MCP SDK required for public project acceptance");
  const [{Client},{StdioClientTransport}]=await Promise.all([import(pathToFileURL(join(sdk,"dist/esm/client/index.js")).href),import(pathToFileURL(join(sdk,"dist/esm/client/stdio.js")).href)]);
  for(const language of fixture.mcp.languages){
   const invoke=async(baseline:boolean)=>{
    const client=new Client({name:"current-project-proof",version:"1"});
    try{
     await client.connect(new StdioClientTransport({command:gate,args:["mcp","codex","--repo",root],cwd:root,env:queryEnvironment(language,true,"native",baseline)}));
     return (await client.callTool({name:fixture.mcp.tool,arguments:{name:fixture.mcp.name,agent:"current-project-proof",language}},undefined,{timeout:45000})).structuredContent;
    }finally{await client.close();}
   };
   const reference=await invoke(true),actual=await invoke(false);
   expect(reference?.ok,JSON.stringify(reference)).toBe(true);
   expect(actual?.ok,JSON.stringify(actual)).toBe(true);
   expect(actual?.command).toEqual(["repo","show","project",fixture.mcp.name,"--json","--graph-policy=current"]);
   expect(actual?.data).toEqual(reference?.data);
   expect(actual?.data).toEqual(graph.projects[fixture.mcp.name]);
   expect(actual?.stderr).toContain(fixture.marker);
   console.log(JSON.stringify({mcp:fixture.mcp.tool,language,verified:true}));
  }
   if(part==="interfaces")return;
  }
  if(part==="all"||part==="queries"){
  const quietArgs=["--repo",root,"show","project","p1","--tool=semio","--graph-policy=current","--json"];
  const quiet=Bun.spawnSync([gate,...quietArgs],{cwd:root,env:{...queryEnvironment("en"),SEMIO_REPO_PROFILE:"0"},stdout:"pipe",stderr:"pipe",timeout:20000});
  expect(quiet.exitCode,quiet.stderr.toString()).toBe(0);
  expect(quiet.stderr.toString()).not.toContain("graph.custody.");
  expect(quiet.stdout.toString()).toBe(JSON.stringify(graph.projects.p1,null,2)+"\n");
  for(const row of fixture.cases){
   const args=["show","project",row.name,"--tool=semio",...row.policy==="current"?["--graph-policy=current"]:[],...row.json?["--json"]:[]];
   if(row.policy==="default"){
    const observed=query(args,row.language);
    expect(observed.stderr.toString()).not.toContain(fixture.marker);
    expect(observed.stderr.toString()).toContain("door.runtime");
    if(observed.exitCode===0)expect(JSON.parse(observed.stdout.toString()).name).toBe(row.name);
    continue;
   }
   const expected=query(args,row.language,true,"native",true),actual=query(args,row.language);
   const baseline=expected.stderr.toString(),notice=actual.stderr.toString();
   expect(baseline).not.toContain(fixture.marker);
   expect(expected.exitCode,baseline).toBe(0);
   expect(actual.exitCode,notice).toBe(0);
   expect(actual.stdout.toString()).toBe(expected.stdout.toString());
   expect(actual.stdout.toString()).toBe(JSON.stringify(graph.projects[row.name],null,2)+"\n");
   const withheld=(text:string)=>text.split("\n").filter(line=>line.includes("fixture unavailable"));
   expect(withheld(notice),row.id).toEqual(withheld(baseline));
   if(row.withheld==="inside"&&row.policy==="current")expect(withheld(baseline).length,row.id).toBeGreaterThan(0);
   expect(notice.includes(fixture.marker),row.id+"\n"+notice).toBe(row.policy==="current");
   expect(notice).not.toContain("door.runtime");
   for(const stage of ["aggregate-capture","registry-capture","implementation-capture","store","generation-read","implementation-recheck","registry-recheck","aggregate-recheck"])expect(notice).toContain("graph.custody."+stage+"\t");
  }
   if(part==="queries")return;
  }
  const indexSource=join(root,library,"🏗️build/🕸️graph","🕰️generations/🧩️assembly/💾️publication/project-frames.mjs");
  const originalIndex=await readFile(indexSource);
  const scopeArgs=["show","project","p2","--tool=semio","--graph-policy=current","--json"];
  try{
   await writeFile(indexSource,Buffer.concat([originalIndex,Buffer.from("\n")]));
   const changed=query(scopeArgs);
   expect(changed.exitCode,changed.stderr.toString()).toBe(0);
   const retained=query(scopeArgs,"en",true,"native",true);
   expect(retained.exitCode,retained.stderr.toString()).toBe(0);
   const generationNotice=(text:string)=>text.split("\n").find(line=>line.startsWith("graph: serving generation"));
   expect(generationNotice(changed.stderr.toString())).toBe(generationNotice(retained.stderr.toString()));
   expect(changed.stderr.toString()).toContain(fixture.marker);
   await unlink(indexSource);
   const missing=query(scopeArgs);
   expect(missing.stderr.toString()).not.toContain(fixture.marker);
   expect(changed.stdout.toString()).toBe(JSON.stringify(graph.projects.p2,null,2)+"\n");
  }finally{await writeFile(indexSource,originalIndex);}
  const restored=query(scopeArgs);
  expect(restored.exitCode,restored.stderr.toString()).toBe(0);
  expect(restored.stderr.toString()).toContain(fixture.marker);
  expect(restored.stderr.toString()).not.toContain("built by another implementation");
  return;
 }
 if(directGraph){
  const {withRepositoryCacheStoreV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts");
  const diagnostics=await workspace.invoke(async original=>{
   const phase=createIssuedResourceControlV1(original,"test:prepare-physical-diagnostics",0);
   return withRepositoryCacheStoreV1(root,"diagnostics",original,phase,async store=>{await store.recheck();return store.root;});
  },{owner:"current-whole-diagnostics-proof",maximumElapsedMilliseconds:20000,arguments:["graph"]});
  const helper=process.env.SEMIO_PROOF_NATIVE_CURRENT_GRAPH_HELPER;
  if(helper){
   const {machinePathV1}=await from("🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts");
   const fromStore=(...args:string[])=>Bun.spawnSync([helper,root,machinePathV1(root,".cache/b"),...args],{cwd:root,env:queryEnvironment("en"),stdout:"pipe",stderr:"pipe",timeout:15000});
   const seen=fromStore();
   expect(seen.exitCode,seen.stderr.toString()).toBe(0);
   expect(seen.stdout.toString()).toBe(JSON.stringify(graph,null,2)+"\n");
   const written=fromStore("owned.json");
   expect(written.exitCode,written.stderr.toString()).toBe(0);
   expect(await readFile(written.stdout.toString().trim(),"utf8")).toBe(seen.stdout.toString());
   if(directGraphContracted&&leafPath){
    await writeFile(leafPath,leaf.replace("index.ts","index.js"));
    try{
     const refused=fromStore();
     expect(refused.exitCode).not.toBe(0);
     expect(refused.stdout.length).toBe(0);
     expect(refused.stderr.toString()).toContain("Corrupt");
    }finally{await writeFile(leafPath,leaf);}
    expect(fromStore().stdout.toString()).toBe(seen.stdout.toString());
   }
   const implementationFile=join(root,library,"🏗️build/🕸️graph/📌️retained/🟦️.ts"),sourceBytes=await readFile(implementationFile);
   try{
    await writeFile(implementationFile,Buffer.concat([sourceBytes,Buffer.from("\n ")]));
    const stale=fromStore();
    expect(stale.exitCode).not.toBe(0);
    expect(stale.stdout.length).toBe(0);
    expect(stale.stderr.toString()).toContain("Unsupported");
   }finally{await writeFile(implementationFile,sourceBytes);}
   expect(fromStore().stdout.toString()).toBe(seen.stdout.toString());
   return;
  }
  const retained=process.env.SEMIO_PROOF_NATIVE_CURRENT_GRAPH_RETAINED==="1";
  const marker="graph.native-current.ingress-served",args=["graph","--graph-policy=current","--tool=semio","--json"];
   const staleProof=process.env.SEMIO_PROOF_NATIVE_CURRENT_GRAPH_STALE;
   if(staleProof){
    const comparator=process.env.SEMIO_PROOF_NATIVE_CURRENT_GRAPH_STALE_COMPARATOR;
    const oracle=staleProof==="native-oracle";
    if(!oracle&&staleProof!=="baseline"&&(!comparator||staleProof!=="candidate"))throw Error("Exact current Graph comparator required");
    const pointer=await graphPointerV1(),pointerBytes=await readFile(pointer);
    const implementationFile=join(root,library,"🏗️build/🕸️graph/📌️retained/🟦️.ts"),implementation=await readFile(implementationFile);
    const expected=JSON.stringify(graph,null,2)+"\n";
    const ordinary=["graph","--tool=semio","--json"];
    const ready=query(ordinary,"en");
    expect(ready.exitCode,ready.stderr.toString()).toBe(0);
    expect(ready.stdout.toString()).toBe(expected);
    expect(ready.stderr.toString()).toContain(marker);
    try{
     await writeFile(implementationFile,Buffer.concat([implementation,Buffer.from("\n ")]));
     for(const [turn,language,request] of [[0,"en",ordinary],[1,"de",args]] as const){
      if(oracle){
       const {renderGenerationMessageV1}=await from(library+"/🏗️build/🕸️graph/🕰️generations/🗣️messages/🟨️.mjs");
       const observed=await workspace.invoke(async original=>{
        const phase=createIssuedResourceControlV1(original,"test:reference-stale-generation",0);
        return (await loadGenerationGraphV1(generationHostV1(root,original,phase,registry),{policy:"current"})).graph;
       },{owner:"stale-graph-independent-reference",maximumElapsedMilliseconds:20000,arguments:request});
       expect(JSON.stringify(observed,null,2)+"\n").toBe(expected);
       const generation=JSON.parse(pointerBytes.toString()).generation;
       const notice=renderGenerationMessageV1("stale",{generation},language);
       const actual=query(request,language),diagnostic=actual.stderr.toString();
       expect(actual.exitCode,diagnostic).toBe(0);
       expect(actual.stdout.toString()).toBe(expected);
       expect(diagnostic).toContain(marker);
       expect(diagnostic).toContain(notice);
       expect(diagnostic).not.toContain("door.runtime");
       expect(diagnostic).not.toContain("source.materialized");
       expect(await readFile(pointer)).toEqual(pointerBytes);
       continue;
      }
      const reference=()=>query(request,language,true,"native",false,comparator?{binary:comparator,kind:"prior",turn}:undefined);
      const native=()=>query(request,language,true,"native",false,{binary:gate,kind:"candidate",turn});
      const tested=turn===1&&comparator?native():undefined;
      const fallback=reference(),note=fallback.stderr.toString();
      expect(fallback.exitCode,note).toBe(0);
      expect(fallback.stdout.toString()).toBe(expected);
      expect(note).toContain("door.runtime");expect(note).not.toContain(marker);
      const staleLine=note.split("\n").find(line=>line.includes(language==="en"?"built by another implementation":"anderen Implementierung"));
      expect(staleLine,note).toBeDefined();
      if(comparator){
       const actual=tested??native(),diagnostic=actual.stderr.toString();
       expect(actual.exitCode,diagnostic).toBe(0);
       expect(actual.stdout.toString()).toBe(expected);
       expect(diagnostic).toContain(marker);
       expect(diagnostic).toContain(staleLine!);
       expect(diagnostic).not.toContain("door.runtime");
       expect(diagnostic).not.toContain("source.materialized");
      }
      expect(await readFile(pointer)).toEqual(pointerBytes);
     }
     if(comparator){
      const registryBytes=await readFile(registryFile);
      try{
       await writeFile(registryFile,Buffer.concat([registryBytes,Buffer.from("\n ")]));
       const prior=query(args,"en",true,"native",false,{binary:comparator,kind:"prior",turn:2});
       const actual=query(args,"en",true,"native",false,{binary:gate,kind:"candidate",turn:2});
       expect(actual.exitCode,actual.stderr.toString()).toBe(prior.exitCode);
       expect(actual.stdout.toString()).toBe(prior.stdout.toString());
       expect(actual.stderr.toString()).not.toContain(marker);
       expect(await readFile(pointer)).toEqual(pointerBytes);
      }finally{await writeFile(registryFile,registryBytes);}
     }
    }finally{await writeFile(implementationFile,implementation);}
    const restored=query(ordinary,"en");
    expect(restored.exitCode,restored.stderr.toString()).toBe(0);
    expect(restored.stdout.toString()).toBe(expected);
    expect(restored.stderr.toString()).toContain(marker);
    expect(await readFile(pointer)).toEqual(pointerBytes);
    return;
   }
  for(const language of ["en","de"] as const){
   const direct=query(args,language);
   expect(direct.exitCode,direct.stderr.toString()).toBe(0);
   expect(direct.stdout.toString()).toBe(JSON.stringify(graph,null,2)+"\n");
   expect(direct.stderr.toString()).toContain(marker);
   expect(direct.stderr.toString()).not.toContain("door.script");
   expect(direct.stderr.toString()).toContain("fixture unavailable");
   if(retained){
    const original=query(args,language,true,"native",true);
    expect(original.exitCode,original.stderr.toString()).toBe(0);
    expect(direct.stdout.toString()).toBe(original.stdout.toString());
    expect(original.stderr.toString()).not.toContain(marker);
   }
  }
  const fileArgs=[...args,"--file=whole-graph.json"];
  const report=join(diagnostics,"reports","whole-graph.json"),first=JSON.stringify(graph,null,2)+"\n";
  if(retained){
   const referenceFile=query(fileArgs,"en",true,"native",true);
   expect(referenceFile.exitCode,referenceFile.stderr.toString()).toBe(0);
   expect(referenceFile.stdout.toString()).toBe(report+"\n");
   expect(await readFile(report,"utf8")).toBe(first);
  }
  const published=query(fileArgs,"en");
  expect(published.exitCode,published.stderr.toString()).toBe(0);
  expect(published.stdout.toString()).toBe(report+"\n");
  expect(published.stderr.toString()).toContain(marker);
  expect(published.stderr.toString()).not.toContain("door.script");
  expect(await readFile(report,"utf8")).toBe(first);
  const comparison=process.env.SEMIO_PROOF_NATIVE_CURRENT_GRAPH_COMPARISON;
  if(comparison){
   const frontends=[{binary:comparison,kind:"prior"},{binary:gate,kind:"candidate"}] as const;
   for(let turn=0;turn<5;turn++){
    const order=turn%2===0?frontends:[frontends[1],frontends[0]];
    for(const frontend of order){
     for(const request of [args,fileArgs]){
      const output=query(request,"en",true,"native",false,{...frontend,turn});
      expect(output.exitCode,output.stderr.toString()).toBe(0);
      expect(output.stderr.toString()).toContain(marker);
      expect(output.stderr.toString()).not.toContain("door.script");
      expect(output.stdout.toString()).toBe(request===args?first:report+"\n");
      if(request===fileArgs)expect(await readFile(report,"utf8")).toBe(first);
     }
    }
   }
  }
  await verifyReportWaitV1([...args,"--file=cancelled-graph.json"],join(dirname(report),"cancelled-graph.json"),marker);
  expect(await readFile(report,"utf8")).toBe(first);
  const sdk=process.env.SEMIO_PROOF_NATIVE_CURRENT_SDK;
  if(sdk){
   const [{Client},{StdioClientTransport}]=await Promise.all([
    import(pathToFileURL(join(sdk,"dist/esm/client/index.js")).href),import(pathToFileURL(join(sdk,"dist/esm/client/stdio.js")).href),
   ]);
   const client=new Client({name:"current-whole-graph",version:"1"});
   let session:string|undefined;
   try{
    await client.connect(new StdioClientTransport({command:gate,args:["mcp","codex","--repo",root],cwd:root,env:queryEnvironment("en")}));
    const body=(await client.callTool({name:"graph",arguments:{agent:"current-whole-graph-proof",language:"en"}},undefined,{timeout:45000})).structuredContent;
    session=body?.agent?.session;
    expect(body?.ok,JSON.stringify(body)).toBe(true);
    expect(body?.data).toEqual(graph);
    expect(body?.stderr).toContain(marker);
    expect(body?.stderr).not.toContain("door.script");
    console.log(JSON.stringify({mcp:"graph",durationMs:body?.durationMs}));
   }finally{
    await client.close();
    if(session){
     const closed=Bun.spawnSync([gate,"--repo",root,"session","close",session,"--json"],{cwd:root,env:queryEnvironment("en"),stdout:"pipe",stderr:"pipe",timeout:15000});
     expect(closed.exitCode,closed.stderr.toString()).toBe(0);
    }
   }
  }
  if(retained){
   const implementationFile=join(root,library,"🏗️build/🕸️graph/📌️retained/🟦️.ts"),sourceBytes=await readFile(implementationFile);
  try{
   await writeFile(implementationFile,Buffer.concat([sourceBytes,Buffer.from("\n ")]));
   const stale=query(args);
   expect(stale.exitCode,stale.stderr.toString()).toBe(0);
   expect(JSON.parse(stale.stdout.toString())).toEqual(graph);
   expect(stale.stderr.toString()).toContain("built by another implementation");
   expect(stale.stderr.toString()).not.toContain(marker);
  }finally{await writeFile(implementationFile,sourceBytes);}
  }
  return;
 }
 if(capturedProof&&graphStreamProof){
  if(!previousGate||!leafPath)throw Error("A separate captured control and held inventory are required");
  const marker="graph.native-current-whole.front-door", args=["graph","--graph-policy=current","--tool=semio","--json"];
  for(const language of ["en","de"] as const){
   const native=query(args,language),baseline=query(args,language,true,"native",true);
   expect(native.exitCode,native.stderr.toString()).toBe(0);
   expect(baseline.exitCode,baseline.stderr.toString()).toBe(0);
   expect(native.stdout.equals(baseline.stdout)).toBe(true);
   const observed=JSON.parse(native.stdout.toString());
   expect(observed.projects).toEqual(graph.projects);
   expect(observed.dependencies).toEqual(graph.dependencies);
   for(const result of [native,baseline]){
    expect(result.stderr.toString()).toContain("fixture unavailable");
    expect(result.stderr.toString()).toContain("graph.native-assembly.served");
   }
   expect(native.stderr.toString()).toContain(marker);
   expect(native.stderr.toString()).not.toContain("source.materialize.native\t");
   expect(baseline.stderr.toString()).toContain("source.materialize.native\t");
  }
  await unlink(leafPath);
  try{
   const native=query(args),baseline=query(args,"en",true,"native",true);
   expect(native.exitCode).toBe(baseline.exitCode);
   expect(native.exitCode).not.toBe(0);
   for(const result of [native,baseline]){
    expect(result.stdout.length).toBe(0);
    expect(result.stderr.toString()).toContain("closure-missing:"+digest);
    expect(result.stderr.toString()).not.toContain(marker);
   }
  }finally{await writeFile(leafPath,leaf,{flag:"wx"});}
  return;
 }
 if(capturedProof&&graphFileProof){
  if(!previousGate)throw Error("A separate captured control is required");
  const marker="graph.native-current-whole.front-door", args=["graph","--graph-policy=current","--tool=semio"];
  const fileArgs=[...args,"--file=whole-graph.json"];
  const native=query(fileArgs,"de");
  expect(native.exitCode,native.stderr.toString()).toBe(0);
  const path=native.stdout.toString().trim(),published=await readFile(path,"utf8");
  expect(published).toBe(JSON.stringify(graph,null,2)+"\n");
  const control=query(fileArgs,"de",true,"native",true);
  expect(control.exitCode,control.stderr.toString()).toBe(0);
  expect(native.stdout.toString()).toBe(control.stdout.toString());
  expect(await readFile(path,"utf8")).toBe(published);
  expect(native.stderr.toString()).toContain(marker);
  expect(native.stderr.toString()).toContain("fixture unavailable");
  expect(native.stderr.toString()).toContain("nx.runtime-entry.capture");
  expect(native.stderr.toString()).not.toContain("source.materialize.native\t");
  expect(control.stderr.toString()).toContain("source.materialize.native\t");
  const before=await readFile(path,"utf8"),cancelled=join(dirname(path),"cancelled.json"),retryArgs=[...args,"--file=cancelled.json"];
  await verifyReportWaitV1(retryArgs,cancelled,marker);
  expect(await readFile(path,"utf8")).toBe(before);
  const retry=query(retryArgs);
  expect(retry.exitCode,retry.stderr.toString()).toBe(0);
  expect(retry.stdout.toString().trim()).toBe(cancelled);
  expect(await readFile(cancelled,"utf8")).toBe(before);
  expect(retry.stderr.toString()).toContain(marker);
  return;
 }
 if(capturedProof&&graphAudit){
  const args=["graph","--graph-policy=current","--tool=semio"];
  const streamed=query([...args,"--json"]);
  expect(streamed.exitCode,streamed.stderr.toString()).toBe(0);
  expect(streamed.stderr.toString()).toContain("source.materialize.native\t");
  expect(streamed.stderr.toString()).toContain("graph.native-assembly.served");
  const observed=JSON.parse(streamed.stdout.toString());
  expect(observed.projects).toEqual(graph.projects);
  expect(observed.dependencies).toEqual(graph.dependencies);
  const file=query([...args,"--file=whole-graph.json"],"de");
  expect(file.exitCode,file.stderr.toString()).toBe(0);
  expect(file.stderr.toString()).toContain("source.materialize.native\t");
  expect(file.stderr.toString()).not.toContain("graph.native-assembly.served");
  const saved=JSON.parse(await readFile(file.stdout.toString().trim(),"utf8"));
  expect(saved).toEqual(observed);
  return;
 }
 if(capturedProof&&projectFileProof){
  if(!previousGate)throw Error("A separate captured-control frontend is required");
  const marker="graph.native-current-project.front-door";
  const request=(name:string,file:string)=>["show","project",name,"--graph-policy=current","--tool=semio","--file="+file];
  let path="";
  for(const [name,language] of [["p1","en"],["p2","de"],["p0","en"]] as const){
   const args=request(name,"project.json"),expected=JSON.stringify(graph.projects[name],null,2)+"\n";
   const native=query(args,language),notice=native.stderr.toString();
   expect(native.exitCode,notice).toBe(0);
   const report=native.stdout.toString().trim();
   expect(report.endsWith("/reports/project.json")).toBe(true);
   if(path)expect(report).toBe(path);
   path=report;
   expect(await readFile(path,"utf8")).toBe(expected);
   const reference=query(args,language,true,"native",true);
   expect(reference.exitCode,reference.stderr.toString()).toBe(0);
   expect(native.stdout.toString()).toBe(reference.stdout.toString());
   expect(await readFile(path,"utf8")).toBe(expected);
   expect(notice).toContain(marker);
   expect(notice).toContain("graph.native-current-project-source.attestation\t");
   expect(notice).toContain("nx.runtime-entry.capture");
   expect(notice).not.toContain("graph.native-project.served\t");
   expect(notice).not.toContain("source.materialize.native\t");
   expect(reference.stderr.toString()).toContain("source.materialize.native\t");
   expect(notice).toContain("fixture unavailable");
   expect(reference.stderr.toString()).toContain("fixture unavailable");
   if(name==="p2")expect(notice).toContain("graph.native-current-project-source.members\t");
   if(name==="p0")expect(notice).toContain("graph.native-current-project-source.inventories\t");
  }
  const last=await readFile(path,"utf8");
  for(const [name,file,diagnostic] of [
   ["p0","../outside.json","Declared build report name required"],
   ["not-in-generation","unknown.json","Unknown project in the closure: not-in-generation"],
  ]){
   const args=request(name,file),native=query(args),reference=query(args,"en",true,"native",true);
   expect(native.exitCode).toBe(reference.exitCode);
   expect(native.exitCode).not.toBe(0);
   for(const result of [native,reference]){
    expect(result.stdout.toString()).toBe("");
    expect(result.stderr.toString()).toContain(diagnostic);
    expect(result.stderr.toString()).not.toContain(marker);
   }
  }
  expect(await lstat(join(dirname(path),"..","outside.json")).catch(()=>undefined)).toBeUndefined();
  expect(await lstat(join(dirname(path),"unknown.json")).catch(()=>undefined)).toBeUndefined();
  const retryArgs=request("p0","cancelled.json"),cancelled=join(dirname(path),"cancelled.json");
  await verifyReportWaitV1(retryArgs,cancelled,marker);
  expect(await readFile(path,"utf8")).toBe(last);
  const retry=query(retryArgs);
  expect(retry.exitCode,retry.stderr.toString()).toBe(0);
  expect(retry.stdout.toString().trim()).toBe(cancelled);
  expect(await readFile(cancelled,"utf8")).toBe(last);
  expect(retry.stderr.toString()).toContain(marker);
  return;
 }
 if(capturedProof&&projectProof&&inventoryProof){
  if(!leafPath)throw Error("Held inventory required");
  if(process.env.SEMIO_PROOF_NATIVE_PROJECT_INVENTORY_RECHECK==="1"){
   const storeModule=library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
   const captureModule="🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
   const [{withExistingRepositoryGraphStoreV1},{captureOwnedCommandResultV1},{withRepositoryCommandDiagnosticsV1}]=await Promise.all([
    from(storeModule),from(captureModule),from(library+"/🏗️build/⌨️command/📥️context/🟦️.ts"),
   ]);
   const wire=JSON.parse(await readFile(join(source,library,"🏗️build/🕸️graph/🕰️generations/📖️documents/📡️worker/🔣️.json"),"utf8")).definitions.Policy.const;
   await workspace.invoke(async original=>{
    const control=createIssuedResourceControlV1(original,"test:current-project-inventory-recheck",0);
    await withRepositoryCommandDiagnosticsV1(root,original,control,async actual=>{
     const run=(fields:Record<string,unknown>)=>withExistingRepositoryGraphStoreV1(root,original,actual,async store=>{
      const request={...store,version:wire.version,workspace:root,subject:"project",name:"p0",presentation:"names",implementation:{mode:"workspace"},...fields};
      return captureOwnedCommandResultV1(gate,[wire.argument],root,{control:actual,input:{version:1,base64:Buffer.from(JSON.stringify(request)).toString("base64")},
       env:{SEMIO_REPO_PROFILE:"0"},output:{maximumBytes:16384,maximumLines:1}});
     });
     const base=await run({});
     expect(base?.status,base?.stderr).toBe(0);
     const witness=JSON.parse(base!.stdout).current.witness;
     const inputs=[{namespace:"build-input-closures",digest},{namespace:"build-lock-closures",digest:lockDigest}];
     const picked=await run({witness,selectInputs:inputs});
     expect(picked?.status,picked?.stderr).toBe(0);
     expect(JSON.parse(picked!.stdout).current.inventorySources.map(({base64}: {base64:string})=>Buffer.from(base64,"base64").toString())).toEqual([leaf,lockLeaf]);
     const production=generationHostV1(root,original,actual,registry);
     const replace=(bytes:string)=>production.withBuilder(async store=>{await store.recheck();await writeFile(leafPath!,bytes);},undefined,undefined,"restore");
     try{
      await replace(leaf+"\n");
      const rejected=await run({witness,attestMembers:["p1"],attestInputs:inputs});
      expect(rejected?.status,rejected?.stderr).toBe(75);
      expect(rejected?.stdout).toBe("");
     }finally{await replace(leaf);}
     const restored=await run({witness,attestMembers:["p1"],attestInputs:inputs});
     expect(restored?.status,restored?.stderr).toBe(0);
     expect(JSON.parse(restored!.stdout).current.witness).toBe(witness);
    },{diagnostics:false});
   },{owner:"catalogue-fixture-inventory-recheck",maximumElapsedMilliseconds:45000,arguments:["graph"]});
   return;
  }
  if(!previousGate)throw Error("A captured-control frontend required");
  const args=["show","project","p0","--graph-policy=current","--tool=semio"];
  const reference=query(args,"en",true,"native",true);
  expect(reference.exitCode,reference.stderr.toString()).toBe(0);
  expect(reference.stdout.toString()).toBe(JSON.stringify(graph.projects.p0,null,2)+"\n");
  for(const language of ["en","de"] as const){
   const native=query(args,language),notice=native.stderr.toString();
   expect(native.exitCode,notice).toBe(0);
   expect(native.stdout.toString()).toBe(reference.stdout.toString());
   expect(JSON.parse(native.stdout.toString()).targets.build.inputs).toEqual(portable);
   expect(notice).toContain("graph.native-current-project-source.inventories\t");
   expect(notice).toContain("graph.native-current-project-source.attestation\t");
   expect(notice).toContain("graph.native-current-project.front-door");
   expect(notice).not.toContain("source.capture\t");
   expect(notice).toContain("fixture unavailable");
  }
  const mutate=async(action:()=>Promise<unknown>)=>workspace.invoke(async original=>{
   const control=createIssuedResourceControlV1(original,"test:current-project-inventory-mutation",0),production=generationHostV1(root,original,control,registry);
   await production.withBuilder(async store=>{await store.recheck();await action();},undefined,undefined,"restore");
  },{owner:"catalogue-fixture-inventory-mutation",maximumElapsedMilliseconds:20000,arguments:["graph"]});
  const alias=leafPath+".fixture-link";
  for(const change of ["corrupt","hardlink","missing"] as const){
   try{
    await mutate(()=>change==="corrupt"?writeFile(leafPath!,leaf+"\n"):change==="hardlink"?link(leafPath!,alias):unlink(leafPath!));
    const native=query(args,"en"),previous=query(args,"en",true,"native",true),notice=native.stderr.toString();
    expect(native.exitCode).toBe(previous.exitCode);
    expect(native.exitCode).not.toBe(0);
    expect(native.stdout.toString()).toBe("");
    expect(previous.stdout.toString()).toBe("");
    expect(notice).toContain("graph.native-current-project-source.inventories.unavailable");
    expect(notice).not.toContain("graph.native-current-project-source.attestation\t");
    expect(notice).not.toContain("graph.native-current-project.front-door");
    const diagnostic=change==="corrupt"?"Inventory record content differs from its name":
     change==="hardlink"?"Single-link bounded regular inventory record required":"closure-missing:"+digest;
    expect(notice).toContain(diagnostic);
    expect(previous.stderr.toString()).toContain(diagnostic);
   }finally{await mutate(()=>change==="hardlink"?unlink(alias):writeFile(leafPath!,leaf));}
  }
  const retry=query(args);
  expect(retry.exitCode,retry.stderr.toString()).toBe(0);
  expect(retry.stdout.toString()).toBe(reference.stdout.toString());
  expect(retry.stderr.toString()).toContain("graph.native-current-project.front-door");
  return;
 }
 if(capturedProof&&projectProof){
  if(process.env.SEMIO_PROOF_NATIVE_PROJECT_CANCEL==="1"){
   const args=["show","project","p2","--graph-policy=current","--tool=semio"];
   const {withRepositoryCacheStoreQueuedMaintenanceV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts");
   await workspace.invoke(async original=>{
    const control=createIssuedResourceControlV1(original,"test:current-project-cancel",0);
    const held=await withRepositoryCacheStoreQueuedMaintenanceV1(root,"graph",original,control,
     {version:1,mode:"queued",maximumWaitMilliseconds:20000},async()=>{
      const child=Bun.spawn([gate,"--repo",root,...args],{cwd:root,env:queryEnvironment("en"),stderr:"pipe",stdout:"pipe"});
      const stdout=new Response(child.stdout).text();
      let seen="",started!:()=>void;
      const waiting=new Promise<void>(resolve=>{started=resolve;});
      const diagnostic=(async()=>{
       for await(const text of child.stderr.pipeThrough(new TextDecoderStream())){
        seen=(seen+text).slice(-65536);
        if(seen.includes('"resource":'+JSON.stringify(gate)))started();
       }
      })();
      try{
       expect(await Promise.race([waiting.then(()=>true),child.exited.then(()=>false),Bun.sleep(20000).then(()=>false)]),seen).toBe(true);
       child.kill("SIGINT");
       expect(await Promise.race([child.exited,Bun.sleep(10000).then(()=>null)])).not.toBe(0);
       expect(child.exitCode).not.toBeNull();
       await diagnostic;
       expect(await stdout).toBe("");
       expect(seen).not.toContain("graph.native-current-project.front-door");
       expect(seen).not.toContain("source.materialize.native\t");
      }finally{
       if(child.exitCode===null)child.kill();
       await child.exited;
       await diagnostic;
      }
      return true;
     });
    expect(held).toBe(true);
   },{owner:"catalogue-fixture-project-cancel",maximumElapsedMilliseconds:45000,arguments:["graph"]});
   const retry=query(args);
   expect(retry.exitCode,retry.stderr.toString()).toBe(0);
   expect(retry.stdout.toString()).toBe(JSON.stringify(graph.projects.p2,null,2)+"\n");
   expect(retry.stderr.toString()).toContain("graph.native-current-project.front-door");
   return;
  }
  if(!previousGate)throw Error("A separate previously qualified frontend is required");
  for(const [name,language] of [["p1","en"],["p1","de"],...process.env.SEMIO_PROOF_NATIVE_PROJECT_CLOSURE==="1"?[["p2","en"] as const]:[],["p0","en"],["not-in-generation","en"]] as const){
   const args=["show","project",name,"--graph-policy=current","--tool=semio"];
   const exact=query(args,language),previous=query(args,language,true,"native",true);
   const report=exact.stderr.toString(),baseline=previous.stderr.toString();
   expect(exact.exitCode,report).toBe(previous.exitCode);
   expect(exact.stdout.toString()).toBe(previous.stdout.toString());
   expect(baseline).toContain("source.materialize.native\t");
   if(name==="p1"||name==="p2"){
    expect(exact.exitCode,report).toBe(0);
    if(name==="p2")expect(report).toContain("graph.native-current-project-source.members\t");
    expect(exact.stdout.toString()).toBe(JSON.stringify(graph.projects[name],null,2)+"\n");
    expect(report).toContain("graph.native-current-project-source.workspace-verified");
    expect(report).toContain("graph.native-current-project-source.attestation");
    expect(report).toContain("graph.native-current-project.front-door");
    expect(report).not.toContain("source.capture\t");
    expect(report).toContain("fixture unavailable");
    expect(baseline).toContain("fixture unavailable");
    expect(report).not.toContain(language==="de"?"versiegelten Generation":"answering from sealed generation");
   }else if(name==="p0"&&report.includes("graph.native-current-project.front-door")){
    expect(exact.exitCode,report).toBe(0);
    expect(report).toContain("graph.native-current-project-source.inventories\t");
    expect(report).not.toContain("source.capture\t");
   }else{
    expect(report).not.toContain("graph.native-current-project.front-door");
    expect(report).not.toContain("graph.native-current-project-source.attestation\t");
    expect(report).toContain("source.materialize.native\t");
    if(name==="p0"){
     expect(exact.exitCode,report).toBe(0);
     expect(report).toContain("graph.native-current-project-source.scope-unavailable");
    }else{
     expect(report).toContain("graph.native-current-project-source.probe.unavailable");
     expect(report).toContain("Unknown project in the closure: "+name);
    }
   }
  }
  const input=join(root,library,"🏗️build/🕸️graph/📌️retained/🟦️.ts"),physical=await readFile(input,"utf8");
  try{
   await writeFile(input,physical+"\n");
   const args=["show","project","p1","--graph-policy=current","--tool=semio"];
   const observed=query(args),previous=query(args,"en",true,"native",true);
   expect(observed.exitCode,observed.stderr.toString()).toBe(0);
   expect(previous.exitCode,previous.stderr.toString()).toBe(0);
   expect(observed.stdout.toString()).toBe(previous.stdout.toString());
   expect(observed.stderr.toString()).toContain("graph.native-current-project.front-door");
   for(const result of [observed,previous])expect(result.stderr.toString()).toContain("built by another implementation");
  }finally{await writeFile(input,physical);}
  return;
 }
 if(capturedProof){
  const cases=[
   [["show","projects","--graph-policy=current","--json","--tool=semio"],"en",JSON.stringify(projects,null,2)+"\n"],
   [["show","targets","--graph-policy=current","--json","--tool=semio"],"de",JSON.stringify(["build"],null,2)+"\n"],
  ] as const;
  expect(current).toBe(true);
  const receiptWorker=process.env.SEMIO_PROOF_NATIVE_RECEIPT_WORKER;
  if(receiptWorker!==undefined){
   const storeModule=library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts";
   const captureModule="🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
   const [{withExistingRepositoryGraphStoreV1},{captureOwnedCommandResultV1}]=await Promise.all([from(storeModule),from(captureModule)]);
   const {withRepositoryCommandDiagnosticsV1}=await from(library+"/🏗️build/⌨️command/📥️context/🟦️.ts");
   const wire=JSON.parse(await readFile(join(source,library+"/🏗️build/🕸️graph/🕰️generations/📖️documents/📡️worker/🔣️.json"),"utf8")).definitions.Policy.const;
   await workspace.invoke(async original=>{
    const phase=createIssuedResourceControlV1(original,"test:current-catalogue-native-receipts",0);
    await withRepositoryCommandDiagnosticsV1(root,original,phase,async actual=>{
     const result=await withExistingRepositoryGraphStoreV1(root,original,actual,async store=>{
      const run=(request:unknown)=>captureOwnedCommandResultV1(receiptWorker,[wire.argument],root,{
       control:actual,input:{version:1,base64:Buffer.from(JSON.stringify(request)).toString("base64")},
       env:{SEMIO_REPO_PROFILE:"0"},output:{maximumBytes:16384,maximumLines:1},
      });
      for(const [args,,expected] of cases){
       const request={...store,version:wire.version,workspace:root,subject:args[1],presentation:"json",implementation:{mode:"workspace"}};
       const began=performance.now(),native=await run(request);
       console.log(JSON.stringify({version:1,nativeReceipts:args[1],status:native.status,elapsedMs:performance.now()-began}));
       expect(native.status,native.stderr).toBe(0);
       expect(native.stderr).toBe("");
       expect(JSON.parse(native.stdout).current.catalogue.document+"\n").toBe(expected);
       expect(JSON.parse(native.stdout).current.catalogue.unavailable[0].reason).toBe("fixture unavailable");
       if(args[1]==="projects"){
        const callerDigest=await run({...request,implementation:{mode:"workspace",schemaSha256:"a".repeat(64)}});
        expect(callerDigest.status).toBe(2);
        expect(callerDigest.stdout).toBe("");
        const foreign=await run({...request,workspace:checkout});
        expect(foreign.status).toBe(75);
        expect(foreign.stdout).toBe("");
       }
      }
      return true;
     });
     expect(result).toBe(true);
    },{diagnostics:false});
   },{owner:"catalogue-fixture-native-receipts",maximumElapsedMilliseconds:40000,arguments:["graph"]});
  }
  if(earlyProof){
   if(process.env.SEMIO_PROOF_NATIVE_EARLY_FALLBACK==="1"){
    const schema=join(root,library,"🏗️build/🕸️graph/🕰️generations/🧬️schema/🔣️.json");
    const physicalBytes=await readFile(schema,"utf8");
    try{
     await writeFile(schema,physicalBytes+"\n");
     const [args,language,expected]=cases[0];
     const result=query(args,language),diagnostic=result.stderr.toString();
     expect(result.exitCode,diagnostic).toBe(0);
     expect(result.stdout.toString()).toBe(expected);
     expect(diagnostic).toContain("graph.native-current-catalogue.unavailable");
     expect(diagnostic).not.toContain("graph.native-current-catalogue.front-door");
     expect(diagnostic).toContain("source.capture\t");
     expect(diagnostic).toContain("fixture unavailable");
    }finally{await writeFile(schema,physicalBytes);}
    return;
   }
   if(!nativeIngress&&!previousGate)throw Error("A separate previously qualified frontend is required");
   if(process.env.SEMIO_PROOF_NATIVE_EARLY_FILE==="1"){
    let priorPath:string|undefined;
    for(const [args,language,expected] of cases){
     const request=[...args,"--file=catalogue.json"];
     const native=query(request,language),diagnostic=native.stderr.toString();
     expect(native.exitCode,diagnostic).toBe(0);
     const path=native.stdout.toString().trim();
     expect(path.endsWith("/reports/catalogue.json")).toBe(true);
     if(priorPath!==undefined)expect(path).toBe(priorPath);
     priorPath=path;
     expect(await readFile(path,"utf8")).toBe(expected);
     const previous=query(request,language,true,"native",true);
     expect(previous.exitCode,previous.stderr.toString()).toBe(0);
     expect(native.stdout.toString()).toBe(previous.stdout.toString());
     expect(await readFile(path,"utf8")).toBe(expected);
     expect(diagnostic).toContain("graph.native-current-catalogue.workspace-verified");
     expect(diagnostic).toContain("graph.native-current-catalogue.front-door");
     expect(diagnostic).toContain("nx.runtime-entry.capture");
     expect(diagnostic).not.toContain("source.materialize.native\t");
     expect(previous.stderr.toString()).toContain("source.materialize.native\t");
     for(const result of [native,previous]){
      expect(result.stderr.toString()).toContain("fixture unavailable");
      expect(result.stderr.toString()).toContain(language==="de"?"Generation 0":"generation 0");
     }
    }
    const invalid=["show","projects","--graph-policy=current","--tool=semio","--file=../outside.json"];
    const previous=query(invalid,"en",true,"native",true),native=query(invalid,"en");
    expect(native.exitCode).toBe(previous.exitCode);
    expect(native.exitCode).not.toBe(0);
    for(const result of [native,previous]){
     expect(result.stdout.toString()).toBe("");
     expect(result.stderr.toString()).toContain("Declared build report name required");
    }
    expect(await lstat(join(dirname(priorPath!),"..","outside.json")).catch(()=>undefined)).toBeUndefined();
    expect(await readFile(priorPath!,"utf8")).toBe(cases[1][2]);
    if(process.env.SEMIO_PROOF_NATIVE_EARLY_FILE_CANCEL==="1"){
     const request=[...cases[0][0],"--file=cancelled.json"];
     await verifyReportWaitV1(request,join(dirname(priorPath!),"cancelled.json"),"graph.native-current-catalogue.front-door");
     expect(await readFile(priorPath!,"utf8")).toBe(cases[1][2]);
     const retry=query(request);
     expect(retry.exitCode,retry.stderr.toString()).toBe(0);
     expect(await readFile(retry.stdout.toString().trim(),"utf8")).toBe(cases[0][2]);
    }
    return;
   }
   const textCases=[
    [["show","projects","--tool=semio"],"de",projects.join("\n")+"\n"],
    [["show","targets","--graph-policy","current","--tool=nx"],"en","build\n"],
   ] as const;
   for(const [args,language,expected] of [...cases,...textCases]){
    const native=query(args,language),previous=query(args,language,true,"native",true);
    expect(native.exitCode,native.stderr.toString()).toBe(0);
    expect(previous.exitCode,previous.stderr.toString()).toBe(0);
    expect(native.stdout.toString()).toBe(expected);
    expect(previous.stdout.toString()).toBe(expected);
    const diagnostic=native.stderr.toString(),baseline=previous.stderr.toString();
    if(nativeIngress){
     expect(diagnostic).toContain("graph.native-current-catalogue.ingress-served");
     expect(diagnostic).not.toContain("door.script\t");
     expect(diagnostic).not.toContain("door.runtime\t");
     const marker=/Run (\S+): output and log/u.exec(diagnostic);
     expect(marker).not.toBeNull();
     const runPath=join(root,".cache/f/runs",marker![1]!);
     expect(JSON.parse(await readFile(join(runPath,"run.json"),"utf8"))).toMatchObject({state:"finished",exitCode:0});
     expect(await readFile(join(runPath,"output.log"),"utf8")).toContain(expected);
    }else{
     expect(diagnostic).toContain("graph.native-current-catalogue.workspace-verified");
     expect(diagnostic).toContain("graph.native-current-catalogue.front-door");
    }
    if(nativePreflight&&!nativeIngress){
     expect(diagnostic).toContain("graph.native-current-catalogue.preflight-verified");
     expect(diagnostic).not.toContain("graph.current.preflight\t");
    }
    expect(diagnostic).not.toContain("source.capture\t");
    expect(diagnostic).not.toContain("source.materialize.native\t");
    if(nativeIngress){
    expect(baseline).toContain("graph.native-current-catalogue.preflight-verified");
    expect(baseline).not.toContain("graph.native-current-catalogue.ingress-served");
   }else expect(baseline).toContain("source.capture\t");
    expect(diagnostic).toContain("fixture unavailable");
    expect(baseline).toContain("fixture unavailable");
    expect(diagnostic).toContain(language==="de"?"Generation 0":"generation 0");
   }
   if(nativeIngress&&(process.env.SEMIO_PROOF_NATIVE_CURRENT_CANCEL==="1"||process.env.SEMIO_PROOF_NATIVE_CURRENT_STDERR==="1")){
    const [{acquireResourceLease},{machinePathV1},{repositoryCacheBudgetV1}]=await Promise.all([
     from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts"),
     from("🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts"),
     from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts"),
    ]);
    await workspace.invoke(async original=>{
     const control=createIssuedResourceControlV1(original,"test:current-catalogue-read-cancel",0);
     const directory=machinePathV1(root,".cache/b/l/m/data"),image=repositoryCacheBudgetV1(root).partitions.graph.directory;
     const resource="native-fixed-image:"+image;
     const queue=join(directory,createHash("sha256").update(resource).digest("hex")+".queue");
     const writer=await acquireResourceLease({directory,resource,mode:"exclusive",signal:control.signal,control});
     let held=true;
     try{
      if(process.env.SEMIO_PROOF_NATIVE_CURRENT_STDERR==="1"){
       const ready=join(root,".cache","catalogue-stderr-ready");
       const fixture=JSON.parse(await readFile(join(here,"public-catalogue-stderr.json"),"utf8"));
       const child=Bun.spawn([process.env.SEMIO_TOOL_PYTHON!,join(here,"verify-public-catalogue-stderr.py"),gate,root,queue,ready],
        {cwd:root,env:queryEnvironment(fixture.language),stdout:"pipe",stderr:"pipe"});
       const output=child.stdout.text(),diagnostics=child.stderr.text();
       try{
        const deadline=performance.now()+9000;
        while(!await lstat(ready).catch(()=>undefined)&&child.exitCode===null&&performance.now()<deadline)await Bun.sleep(15);
        const readyState=await lstat(ready).catch(()=>undefined);
        writer.release();held=false;
        const exit=await child.exited;
        const [result,error]=await Promise.all([output,diagnostics]);
        expect(readyState?.isFile(),error).toBe(true);
        expect(exit,error).toBe(0);
        const proof=JSON.parse(result);
        expect(proof.exit).toBe(fixture.interrupt.exitCode);
        expect(proof.stdoutBytes).toBe(fixture.interrupt.stdoutBytes);
        expect(proof.pipeBytes).toBeGreaterThanOrEqual(fixture.minimumPipeBytes);
        expect(proof.elapsedMs).toBeLessThan(fixture.interrupt.maximumMilliseconds);
        console.log(result.trim());
       }finally{if(child.exitCode===null)child.kill("SIGTERM");await child.exited;await unlink(ready).catch(()=>{});}
       return;
      }
      const child=Bun.spawn([gate,"--repo",root,...cases[0][0]],{cwd:root,env:queryEnvironment("en"),stdout:"pipe",stderr:"pipe"});
      const stdout=new Response(child.stdout).text(),stderr=new Response(child.stderr).text();
      const queued=async()=>{
       for(const entry of await readdir(queue).catch(()=>[])){
        const row=await readFile(join(queue,entry),"utf8").then(JSON.parse,()=>undefined).catch(()=>undefined);
        if(row?.pid===child.pid&&row?.mode==="shared")return true;
       }
       return false;
      };
      try{
       const deadline=performance.now()+7000;
       while(!await queued()&&child.exitCode===null&&performance.now()<deadline)await Bun.sleep(20);
       expect(await queued()).toBe(true);
       const before=performance.now();
       child.kill("SIGINT");
       const exit=await Promise.race([child.exited,Bun.sleep(3000).then(()=>null)]);
       expect(exit).toBe(130);
       expect(await stdout).toBe("");
       expect(await queued()).toBe(false);
       const diagnostic=await stderr,marker=/Run (\S+): output and log/u.exec(diagnostic);
       expect(diagnostic).not.toContain("graph.native-current-catalogue.ingress-served");
       expect(marker).not.toBeNull();
       const run=JSON.parse(await readFile(join(root,".cache/f/runs",marker![1]!,"run.json"),"utf8"));
       expect(run).toMatchObject({state:"finished",exitCode:130});
       console.log(JSON.stringify({cli:"show_projects",queued:true,cancelled:true,exit,elapsedMs:performance.now()-before}));
      }finally{if(child.exitCode===null)child.kill("SIGTERM");await child.exited;}
     }finally{if(held)writer.release();}
    },{owner:"catalogue-fixture-direct-cancel",maximumElapsedMilliseconds:30000,arguments:["show","projects"]});
   }
   if(process.env.SEMIO_PROOF_NATIVE_CURRENT_STDERR==="1")return;
   const sdk=process.env.SEMIO_PROOF_NATIVE_CURRENT_SDK;
   if(nativeIngress&&sdk){
    const [{Client},{StdioClientTransport}]=await Promise.all([
     import(pathToFileURL(join(sdk,"dist/esm/client/index.js")).href),import(pathToFileURL(join(sdk,"dist/esm/client/stdio.js")).href),
    ]);
    const client=new Client({name:"current-catalogue-original",version:"1"});
    const transport=new StdioClientTransport({command:gate,args:["mcp","codex","--repo",root],cwd:root,env:queryEnvironment("en")});
    let session:string|undefined;
    try{
     await client.connect(transport);
     const answer=await client.callTool({name:"show_projects",arguments:{agent:"current-catalogue-proof",language:"en"}},undefined,{timeout:45000});
     const body=answer.structuredContent;
     session=body?.agent?.session;
     expect(body?.ok,JSON.stringify(body)).toBe(true);
     expect(body?.command).toEqual(["repo","show","projects","--json","--graph-policy=current"]);
     expect(body?.data).toEqual(projects);
     expect(body?.stderr).toContain("fixture unavailable");
     expect(body?.stderr).toContain("graph.native-current-catalogue.ingress-served");
     console.log(JSON.stringify({mcp:"show_projects",data:body?.data,durationMs:body?.durationMs}));
     const tools=[];let cursor:string|undefined;
     for(let round=0;round<4;round++){
      const page=await client.listTools({cursor});tools.push(...page.tools);cursor=page.nextCursor;if(!cursor)break;
     }
     expect(cursor).toBeUndefined();
     for(const [tool,command,language] of [["stage_test","test","en"],["stage_typecheck","typecheck","de"]] as const){
      const schema=tools.find(row=>row.name===tool)?.inputSchema;
      expect(schema?.required).toEqual(["stage"]);
      expect(schema?.additionalProperties).toBe(false);
      const missing="./missing stage proof";
      const rejected=await client.callTool({name:tool,arguments:{stage:missing,agent:"current-catalogue-proof",language}},undefined,{timeout:45000});
      const result=rejected.structuredContent;
      expect(result?.command).toEqual(["repo","stage",command,missing,"--json"]);
      expect(result?.ok).toBe(false);
      expect(result?.exitCode,JSON.stringify(result)).toBe(2);
      expect(result?.stderr).toContain("missing stage proof");
      expect(result?.stderr).toContain(language==="en"?"No stage folder":"Kein Stage-Ordner");
     }

    }finally{
     await client.close();
     if(session){
      const closed=Bun.spawnSync([gate,"--repo",root,"session","close",session,"--json"],{cwd:root,env:queryEnvironment("en"),stdout:"pipe",stderr:"pipe",timeout:15000});
      expect(closed.exitCode,closed.stderr.toString()).toBe(0);
     }
    }
   }
   if(nativePreflight){
    const manifest=join(root,library,"⚡️caching/📋️project.json"),bytes=await readFile(manifest),invalid=JSON.parse(bytes.toString());
    invalid.targets.test.dependsOn.push("test");
    try{
     await writeFile(manifest,JSON.stringify(invalid));
     for(const language of ["en","de"] as const){
      const args=cases[0][0],native=query(args,language),previous=query(args,language,true,"native",true);
      expect(native.exitCode).toBe(previous.exitCode);
      expect(native.exitCode).not.toBe(0);
      for(const result of [native,previous]){
       expect(result.stdout.toString()).toBe("");
       expect(result.stderr.toString()).not.toContain("graph.native-current-catalogue.preflight-verified");
       if(nativeIngress)expect(result.stderr.toString()).not.toContain("graph.native-current-catalogue.ingress-served");
      }
     }
    }finally{await writeFile(manifest,bytes);}
   }
   const implementationFile=join(root,library,"🏗️build/🕸️graph/📌️retained/🟦️.ts"),implementationSource=await readFile(implementationFile,"utf8");
   try{
    await writeFile(implementationFile,implementationSource+"\n");
    const [args,language,expected]=cases[0];
    const native=query(args,language),previous=query(args,language,true,"native",true);
    expect(native.exitCode,native.stderr.toString()).toBe(0);
    expect(previous.exitCode,previous.stderr.toString()).toBe(0);
    expect(native.stdout.toString()).toBe(expected);
    expect(previous.stdout.toString()).toBe(expected);
    expect(native.stderr.toString()).toContain(nativeIngress?"graph.native-current-catalogue.ingress-served":"graph.native-current-catalogue.front-door");
    for(const result of [native,previous])expect(result.stderr.toString()).toContain("built by another implementation");
   }finally{await writeFile(implementationFile,implementationSource);}
   const args=["show","targets","--graph-policy=current","--tool=semio","--file=targets.json"];
   const retained=query(args,"en",true,"native",true);
   expect(retained.exitCode,retained.stderr.toString()).toBe(0);
   const file=query(args,"en");
   expect(file.exitCode,file.stderr.toString()).toBe(0);
   expect(file.stdout.toString()).toBe(retained.stdout.toString());
   if(nativeIngress){
    expect(file.stderr.toString()).toContain("graph.native-current-catalogue.ingress-served");
    expect(file.stderr.toString()).not.toContain("door.runtime\t");
   }
   expect(await readFile(file.stdout.toString().trim(),"utf8")).toBe(JSON.stringify(["build"],null,2)+"\n");
   return;
  }
  const compare=process.env.SEMIO_PROOF_NATIVE_CAPTURE_COMPARE==="1";
  for(const baseline of compare?[false,true,true,false]:[false])for(const [args,language,expected] of cases){
   const native=query(args,language,true,"native",baseline);
   expect(native.exitCode,native.stderr.toString()).toBe(0);
   expect(native.stdout.toString()).toBe(expected);
   expect(native.stderr.toString()).toContain("graph.native-current-catalogue.served");
   if(baseline)expect(native.stderr.toString()).not.toContain("graph.native-current-catalogue.capture-verified");
   else{
    expect(native.stderr.toString()).toContain("graph.current.implementation.capture-served");
    expect(native.stderr.toString()).toContain("graph.native-current-catalogue.capture-verified");
   }
   expect(native.stderr.toString()).not.toContain("graph.current.shared-open");
   expect(native.stderr.toString()).toContain("fixture unavailable");
  }
  return;
 }
 await materialize();
 if(current){
  for(const [args,language,expected] of [
   [["show","projects","--json","--tool=semio"],"en",JSON.stringify(projects,null,2)+"\n"],
   [["show","targets","--graph-policy=current","--json","--tool=nx"],"de",JSON.stringify(["build"],null,2)+"\n"],
   [["show","targets","--graph-policy","current"],"en","build\n"],
   [["show","projects","--graph-policy=current"],"de",projects.join("\n")+"\n"],
  ] as const){
   const native=query(args,language),retained=query(args,language,true,"retained");
   expect(native.exitCode,native.stderr.toString()).toBe(0);
   expect(retained.exitCode,retained.stderr.toString()).toBe(0);
   expect(native.stdout.toString()).toBe(expected);
   expect(native.stdout.toString()).toBe(retained.stdout.toString());
   expect(native.stderr.toString()).toContain("graph.native-current-catalogue.served");
   expect(native.stderr.toString()).not.toContain("graph.current.shared-open");
   expect(retained.stderr.toString()).toContain("graph.current.shared-open");
   expect(retained.stderr.toString()).not.toContain("graph.native-current-catalogue.served");
   const notices=(value:typeof native)=>value.stderr.toString().split("\n").filter(line=>/^(?:graph:|Graph:|\[repo graph\])/u.test(line)).map(line=>line.replace(/\b\d+ s\b/gu,"<age>"));
   expect(notices(native)).toEqual(notices(retained));
   expect(native.stderr.toString()).toContain("fixture unavailable");
  }
  if(registryAuthority){
   const args=["show","projects","--graph-policy=current","--json"],expected=JSON.stringify(projects,null,2)+"\n";
   const probe=async(label:string,text:string|undefined,eligible:boolean,diagnostic?:string)=>{
    await unlink(registryFile);
    if(text!==undefined)await writeFile(registryFile,text,{flag:"wx"});
    try{
     console.log("registry fixture: "+label);
     const native=query(args),retained=query(args,"en",true,"retained");
     expect(native.exitCode,native.stderr.toString()).toBe(diagnostic===undefined?0:1);
     expect(native.exitCode).toBe(retained.exitCode);
     expect(native.stdout.toString()).toBe(retained.stdout.toString());
     expect(native.stdout.toString()).toBe(diagnostic===undefined?expected:"");
     if(eligible){
      expect(native.stderr.toString()).toContain("graph.native-current-catalogue.served");
      expect(native.stderr.toString()).not.toContain("graph.current.registry\t");
      expect(retained.stderr.toString()).toContain("graph.current.registry\t");
     }else{
      expect(native.stderr.toString()).toContain("graph.native-current-catalogue.unavailable");
      expect(native.stderr.toString()).not.toContain("graph.native-current-catalogue.served");
     }
     if(diagnostic!==undefined){
      expect(native.stderr.toString()).toContain(diagnostic);
      expect(retained.stderr.toString()).toContain(diagnostic);
     }
    }finally{
     await writeFile(registryFile,registryText);
    }
   };
   await probe("owner and consumer changes retain the ordered provider identity",JSON.stringify({
    ...registry,owners:[...owners,{...owners[0]!,name:"extra",root:"extra",manifest:"extra/Cargo.toml"}],
    catalogProviders:[{...catalogProviders[0],consumerRoots:["pkg/p1"]}],
   }),true);
   await probe("a provider source change requires a different seal",JSON.stringify({
    ...registry,catalogProviders:[{...catalogProviders[0],sourcePath:"pkg/p1/src/index.ts"}],
   }),false,"this machine holds no sealed generation");
   await probe("an owner collision refuses an otherwise matching provider digest",JSON.stringify({
    ...registry,owners:[...owners,{...owners[0]!,packages:["conflict"]}],
   }),false,"Canonical build owner identity collision");
   await probe("a missing registry cannot use the provider-bearing seal",undefined,false,"this machine holds no sealed generation");
   if(process.env.SEMIO_PROOF_NATIVE_OWNER_REGISTRY_REAL==="1"){
    const checkoutRegistry=readBuildOwnerRegistryV1(JSON.parse(await readFile(join(source,"📋️build-owners.json"),"utf8")));
    await probe("checkout-scale owner roster",JSON.stringify({...registry,owners:checkoutRegistry.owners}),true);
   }
  }
  const file=query(["show","targets","--graph-policy=current","--file=targets.json"]);
  expect(file.exitCode,file.stderr.toString()).toBe(0);
  expect(await readFile(file.stdout.toString().trim(),"utf8")).toBe(JSON.stringify(["build"],null,2)+"\n");
  expect(file.stderr.toString()).toContain("graph.current.shared-open");
  expect(file.stderr.toString()).not.toContain("graph.native-current-catalogue.served");
  return;
 }
 for(const [args,expected] of [
  [["graph","--graph-policy=current","--json"],graph],
  [["show","projects","--graph-policy=current","--json","--tool=semio"],projects],
  [["show","targets","--graph-policy=current","--json","--tool=nx"],["build"]],
  [["show","project","p2","--graph-policy=current"],{name:"p2",root:"pkg/p2",targets:{build:{execution:{kind:"noop"}}}}],
 ] as const){
  if(process.env.SEMIO_PROOF_CATALOGUE_ONLY==="1"&&args[0]==="graph")continue;
  const result=query(args);
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  expect(JSON.parse(result.stdout.toString())).toEqual(expected);
  if(args[0]==="graph")expect(result.stdout.toString()).toBe(JSON.stringify(graph,null,2)+"\n");
  expect(result.stderr.toString()).toContain(args[0]==="graph"?"graph.native-assembly.served":args[1]==="project"?projectMarker:"graph.native-sealed-catalogue.served");
  if(args[1]==="projects"||args[1]==="targets"){
   expect(result.stdout.toString()).toBe(JSON.stringify(expected,null,2)+"\n");
   if(render)expect(result.stderr.toString()).toContain("graph.native-catalogue-rendered");
  }
 }
 for(const [language,diagnostic] of [["en","answering from sealed generation"],["de","Antwort aus der versiegelten Generation"]] as const){
  const result=query(["show","targets","--graph-policy","current"],language);
  expect(result.exitCode,result.stderr.toString()).toBe(0);
  expect(result.stdout.toString()).toBe("build\n");
  expect(result.stderr.toString()).toContain(diagnostic);
  expect(result.stderr.toString()).toContain("fixture unavailable");
  expect(result.stderr.toString()).toContain("graph.native-sealed-catalogue.served");
  if(render)expect(result.stderr.toString()).toContain("graph.native-catalogue-rendered");
 }
 const namesFile=query(["show","targets","--graph-policy=current","--file=targets.json"]);
 expect(namesFile.exitCode,namesFile.stderr.toString()).toBe(0);
 const namesPath=namesFile.stdout.toString().trim();
 expect(namesPath.startsWith(root+"/")).toBe(true);
 expect(await readFile(namesPath,"utf8")).toBe(JSON.stringify(["build"],null,2)+"\n");
 expect(namesFile.stderr.toString()).not.toContain("graph.native-catalogue-rendered");
 const file=query(["show","project","p2","--graph-policy=current","--file=project.json"]);
 expect(file.exitCode,file.stderr.toString()).toBe(0);
 const path=file.stdout.toString().trim();
 expect(path.startsWith(root+"/")).toBe(true);
 expect(await readFile(path,"utf8")).toBe(JSON.stringify({name:"p2",root:"pkg/p2",targets:{build:{execution:{kind:"noop"}}}},null,2)+"\n");
 expect(file.stderr.toString()).not.toContain("graph.native-project.served");
 expect(file.stderr.toString()).not.toContain("graph.native-project-assembly.served");
 if(projectAssembly){
  for(const [language,diagnostic] of [["en","graph: serving generation"],["de","Graph: Generation"]] as const){
   const result=query(["show","project","p0","--graph-policy","current","--tool=semio"],language);
   expect(result.exitCode,result.stderr.toString()).toBe(0);
   expect(result.stdout.toString()).toBe(JSON.stringify(graph.projects.p0,null,2)+"\n");
   expect(result.stderr.toString()).toContain(projectMarker);
   expect(result.stderr.toString()).toContain(diagnostic);
  }
  const missing=query(["show","project","missing-project","--graph-policy=current"]);
  expect(missing.exitCode).toBe(1);
  expect(missing.stdout.length).toBe(0);
  expect(missing.stderr.toString()).toContain("Unknown project in the closure: missing-project");
 }
 if(fresh){
  const command=["show","project","fresh-reader","--tool=semio"];
  const native=query(command,"de"),reference=query(command,"en",false);
  expect(reference.exitCode,reference.stderr.toString()).toBe(0);
  expect(native.exitCode,native.stderr.toString()).toBe(0);
  expect(JSON.parse(reference.stdout.toString()).name).toBe("fresh-reader");
  expect(native.stdout.toString()).toBe(reference.stdout.toString());
  expect(reference.stderr.toString()).not.toContain("graph.native-project-selection.served");
  expect(native.stderr.toString()).toContain("graph.native-project-selection.served");
 }
 if(process.env.SEMIO_PROOF_CATALOGUE_ONLY!=="1"){
  expect(leafPath).toBeDefined();
  await workspace.invoke(async original=>{
   const phase=createIssuedResourceControlV1(original,"test:remove-private-closure",0),production=generationHostV1(root,original,phase,registry);
   await production.withBuilder(async store=>{await store.recheck();await unlink(leafPath!);},undefined,undefined,"restore");
  },{owner:"catalogue-fixture-remove-leaf",maximumElapsedMilliseconds:20000,arguments:["graph"]});
  const refused=query(["graph","--graph-policy=current","--json"]);
  expect(refused.exitCode).toBe(1);
  expect(refused.stdout.length).toBe(0);
  expect(refused.stderr.toString()).toContain("closure-missing:"+digest);
  if(projectAssembly){
   const project=query(["show","project","p0","--graph-policy=current"]);
   expect(project.exitCode).toBe(1);
   expect(project.stdout.length).toBe(0);
   expect(project.stderr.toString()).toContain("closure-missing:"+digest);
  }
 }


},process.env.SEMIO_PROOF_DASHBOARD_FLEET_REFUSAL==="1"?230000:projectProof||graphFileProof||graphStreamCancel||process.env.SEMIO_PROOF_NATIVE_EARLY_FILE==="1"?190000:fresh?150000:110000);
