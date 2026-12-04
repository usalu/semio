import {spawn} from "node:child_process";
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFile,writeFile,mkdir,readdir,symlink,lstat,unlink} from "node:fs/promises";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const capturedProof=process.env.SEMIO_PROOF_NATIVE_CAPTURE==="1";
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

function query(args:readonly string[],language:"en"|"de"="en",nativeWorker=true,currentWorker="native",baseline=false){
 const begin=performance.now();
 const result=Bun.spawnSync([gate,"--repo",root,...args],{cwd:root,env:{...process.env,SEMIO_PROOF_PROJECT_WORKER:!current&&nativeWorker?process.env.SEMIO_PROOF_PROJECT_WORKER:undefined,SEMIO_PROOF_CURRENT_CATALOGUE:current?currentWorker:undefined,SEMIO_PROOF_CATALOGUE_BASELINE:baseline?"1":undefined,SEMIO_PROOF_SOURCE:source,SEMIO_PROOF_EXECUTION_CHECKOUT:checkout,SEMIO_PRIVATE_REPOSITORY:root,SEMIO_LANGUAGE:language,SEMIO_REPO_PROFILE:"1"},stderr:"pipe",stdout:"pipe",timeout:fresh?46000:20000});
 const elapsedMs=performance.now()-begin;
 const phases=Object.fromEntries(result.stderr.toString().split("\n").map(line=>line.split("\t"))
  .filter(([, ,name])=>/^(?:graph\.(?:current\.|query\.|native-(?:project|sealed-catalogue|current-catalogue))|fixture\.|nx\.(?:store|runtime-entry)\.|leases\.|door\.|source\.)/u.test(name??""))
  .map(([, ,name,start,elapsed,self])=>[name,{startMs:Number(start),elapsedMs:Number(elapsed),selfMs:Number(self)}]));
 console.log(JSON.stringify({version:1,args,language,elapsedMs,baseline,exit:result.exitCode,stdoutBytes:result.stdout.length,phases}));
 return result;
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

test("actual public native catalogue queries consume the owned generation store",async()=>{
 const files=ringFiles(3),projects=["p0","p1","p2"],wide=Array.from({length:2500},(_,i)=>"wide"+String(i).padStart(6,"0")+"x".repeat(40));
 const sourceFile="pkg/p0/src/index.ts",leaf=JSON.stringify({version:1,files:[sourceFile]}),digest=createHash("sha256").update(leaf).digest("hex");
 let leafPath:string|undefined;
 await seed(root,files);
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
 await workspace.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"test:publish-query-generation",0);
  const production=generationHostV1(root,original,phase,registry),testHost=createMockHost(root).host;
  const host={...testHost,identity:production.identity,implementationRows:production.implementationRows,storeOptions:production.storeOptions,withShared:production.withShared,clock:production.clock,
   withBuilder:((body,...args)=>production.withBuilder(async(store,control,claim)=>{
    const directory=join(store.root,"build-input-closures");
    await store.recheck();await mkdir(directory,{recursive:true});
    leafPath=join(directory,digest+".json");await writeFile(leafPath,leaf,{flag:"wx"});
    return body(store,control,claim);
   },...args)) as typeof production.withBuilder,
   async discoverPart(...args:Parameters<typeof testHost.discoverPart>){
    const value=await testHost.discoverPart(...args);
    return {...value,parseUnavailable:[{root:"pkg/pending",project:"pending",source:"pkg/pending/project.json",sha256:"a".repeat(64),reason:"fixture unavailable"}],owners:value.owners.map(row=>row.node?{...row,node:{name:row.name,root:row.root,targets:{build:{execution:{kind:"noop"},...(row.name==="p0"?{inputs:[{env:"SEMIO_SOURCE_CLOSURE_"+digest}]}:{})},...(row.name==="p0"?Object.fromEntries(wide.map(name=>[name,{execution:{kind:"noop"}}])):{})}}}:row)};
   },
  };
  await loadGenerationGraphV1(host);
 },{owner:"catalogue-fixture-publisher",maximumElapsedMilliseconds:100000,arguments:["graph"]});
 const graph=await workspace.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"test:reference-current-generation",0);
  return (await loadGenerationGraphV1(generationHostV1(root,original,phase,registry),{policy:"current"})).graph;
 },{owner:"catalogue-fixture-reference",maximumElapsedMilliseconds:20000,arguments:["graph"]});
 expect(graph.projects.p0.targets.build.inputs).toEqual(["{workspaceRoot}/"+sourceFile]);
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
      const request={...store,version:wire.version,workspace:root,subject:"targets",presentation:"json",implementation:{mode:"workspace"}};
      const file=join(root,"current-output-request.json");await writeFile(file,JSON.stringify(request));
      for(const action of ["resume","interrupt"]){
       const python=process.env.SEMIO_TOOL_PYTHON!;
       const child=Bun.spawn([python,join(here,"verify-current-output-pipe.py"),receiptWorker,wire.argument,root,file,action],{cwd:root,stdout:"pipe",stderr:"pipe"});
       const [status,out,err]=await Promise.all([child.exited,child.stdout.text(),child.stderr.text()]);console.log(out);expect(status,err).toBe(0);
      }
      return true;
     });
     expect(result).toBe(true);
    },{diagnostics:false});
   },{owner:"catalogue-fixture-native-receipts",maximumElapsedMilliseconds:40000,arguments:["graph"]});
  }
  return;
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


},fresh?150000:110000);
