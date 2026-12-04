import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {copyFile,lstat,mkdir,readFile,realpath,writeFile} from "node:fs/promises";
import {dirname,join,relative,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const checkout=resolve(process.env.SEMIO_PROOF_WATCH_CHECKOUT??process.cwd());
const moduleRoot="🧰️framework/🛍️products/🦑️repo/🔨️modules",library=moduleRoot+"/📚️library",build=library+"/🏗️build";
const source=resolve(process.env.SEMIO_QUALIFICATION_SOURCE_CUT??checkout);
const physicalWitness=process.env.SEMIO_PROOF_WATCH_STAGED_SOURCE_SHA;
const staged=source!==checkout||physicalWitness!==undefined;
if(physicalWitness!==undefined){
 const witness=JSON.parse(await readFile(join(source,".proof-source.json"),"utf8"));
 if(witness.sourceDigest!==physicalWitness||witness.root!==source)throw Error("Exact physical Watch source required");
 for(const [name,digest] of Object.entries(witness.files)){
  if(createHash("sha256").update(await readFile(join(source,name))).digest("hex")!==digest)throw Error("Physical Watch source changed: "+name);
 }
 console.log(JSON.stringify({watchSourceDigest:physicalWitness,verifiedMaterialFiles:Object.keys(witness.files).length}));
}else if(staged){
 const receipt=JSON.parse(await readFile(join(source,".snapshot.json"),"utf8"));
 const rows=await readFile(join(source,".snapshot.rows"));
 if(receipt.origin!==checkout||createHash("sha256").update(rows).digest("hex")!==receipt.digest)throw Error("Exact sealed Watch source required");
 console.log(JSON.stringify({watchSourceDigest:receipt.digest}));
}
const from=(path:string)=>import(pathToFileURL(join(source,path)).href);
const {privateRepositoryWorkspaceV1,adoptInstalledNxToolkitIdentityV1}=await from(library+"/🧪️testing/🧫️private-repository/🟦️.ts");
const {captureNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1,nxAuthorizerCapturedImportsV1}=await from(library+"/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts");
const {readBuildGraphV1}=await from(build+"/🕸️graph/🟦️.ts");
const {withRepositoryBuildGraphArtifactV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/🟦️.ts");
const {buildInvocationGraphSelectionV1,closeBuildOwnerAdmissionV1,readBuildOwnerRegistryV1}=await from(build+"/🕸️graph/🚪️admission/🟦️.ts");
const {createIssuedResourceControlV1}=await from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const {findInstalledResidentWatcherV1}=await from(build+"/🏡️resident/🔭️watch/🏗️provision/🔌️tools/🟨️.mjs");
const runtimeCache=process.env.SEMIO_RUNTIME_CACHE??join(checkout,".cache/b/t/m"),registryFile=moduleRoot+"/🚀️launcher/🗂️registry/🔣️.json";
const launcher=JSON.parse(await readFile(join(source,registryFile),"utf8"));
const paths=[launcher.implementation.entries.build.script,build+"/⌨️command/⚙️runtime/🟦️.ts",build+"/📜️script.ts",build+"/⌨️command/📦️dependencies/🟦️.ts",build+"/🏡️resident/🔭️watch/🦀️rust/🦀️.rs",build+"/🏡️resident/🔭️watch/🦀️rust/🔣️.json",registryFile,moduleRoot+"/🚀️launcher/📦️workspaces/🧬️schema/🔣️.json"];
const digest=(value:unknown)=>createHash("sha256").update(typeof value==="string"?value:JSON.stringify(value)).digest("hex");
const binary=process.env.SEMIO_PROOF_NATIVE_REPO!, singleRun=process.env.SEMIO_PROOF_CAPTURED_RUN==="1";
const watchRun=process.env.SEMIO_PROOF_CAPTURED_WATCH_RUN==="1",hasProbe=singleRun||watchRun;
const execTool=process.env.SEMIO_PROOF_CAPTURED_EXEC,stockTask=hasProbe||execTool!==undefined;

test(execTool?"ordinary captured repo exec executes the admitted projects":singleRun?"ordinary captured repo run executes the Original task and its dependency":watchRun?"registered Watch runs its declared scheduled task and drains descendants":"literal repo watch reaches the real registered observer and drains the callback on interrupt",async()=>{
 const workspace=await privateRepositoryWorkspaceV1("graph"),root=workspace.root;
 const projects:Record<string,{name:string;root:string;targets:Record<string,unknown>}>=Object.fromEntries(["app","app-other"].map(name=>[name,{name,root:"src/"+name,targets:{build:{execution:{kind:"noop"}}}}]));
 if(hasProbe)for(const project of Object.values(projects))project.targets.probe={
  execution:{kind:"command",cwd:project.root,command:"repo ./📜️script.ts probe",args:[project.name],env:{SEMIO_NATIVE_TASK_PROBE:project.name,SEMIO_NATIVE_TASK_PROOF_UNBOUNDED:"1"}},
  metadata:{semio:{execution:{version:1,kind:"source"}}},cache:false,outputs:[],
  dependsOn:project.name==="app"?["app-other:probe"]:[],
 };
 const owners=Object.values(projects).map(project=>({name:project.name,root:project.root,manifest:project.root+"/📋️project.json",packages:[]}));
 const registry=readBuildOwnerRegistryV1({version:1,owners,catalogProviders:[]});
 const sources=new Map<string,Uint8Array>(),localNames=new Set<string>(),externalNames=new Set<string>();
 const excludedDiscoveryPath=".storybook/📖️stories/🧭️coordination/🟦️.ts";
 const packageName=(specifier:string)=>specifier.split("/").slice(0,specifier.startsWith("@")?2:1).join("/");
 const tooling=library+"/⚡️caching/🚀️bootstrap/🛠️tools";
 const toolkitEntries=execTool==="default"?[tooling+"/🔏️authorizers/📜️script.ts",tooling+"/🔏️authorizers/📦️runtime/🟦️.ts"]:[];
 const serviceEntries=watchRun?[build+"/⌨️command/🧰️utility/🟦️.ts",build+"/⌨️command/🌐️host/🟦️.ts",build+"/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/👷️worker.ts"]:[];
 const revisionFiles:string[]=watchRun?(await from(build+"/🕸️graph/📥️inference/🟨️.mjs")).loadedImplementationRowsV1.map(({path}:{path:string})=>{
  const local=relative(source,path);
  if(!local||local.split(/[\\/]/u).includes(".."))throw Error("Graph revision Source must stay inside the witnessed fixture");
  return local;
 }):[];
 for(const entry of [...paths.slice(0,4),...stockTask?[build+"/⌨️command/🏃️task/🟦️.ts"]:[],...serviceEntries,...toolkitEntries]){
  const captured=await captureNxAuthorizerSourcesV1(checkout,entry,AbortSignal.timeout(60000),{installed:true});
  for(const [path,bytes] of nxAuthorizerCapturedBytesV1(captured)){
   if(path==="package.json"||path.startsWith("node_modules/"))continue;
   if(staged&&!physicalWitness&&path===excludedDiscoveryPath)continue;
   sources.set(path,staged?await readFile(join(source,path)):bytes);
  }
  for(const row of captured.manifest.resolutions)if(row.specifier.startsWith("@semio-tech/"))localNames.add(packageName(row.specifier));
  for(const imports of nxAuthorizerCapturedImportsV1(checkout,captured).values()){
   for(const name of Object.keys(imports))if(!name.startsWith(".")&&!name.startsWith("/")&&!name.includes(":")&&!name.startsWith("@semio-tech/"))externalNames.add(packageName(name));
  }
 }
 for(const [path,bytes] of sources){
  if(path==="package.json"||path.startsWith("node_modules/"))continue;
  await mkdir(join(root,dirname(path)),{recursive:true});
  if(!await lstat(join(root,path)).then(()=>true,()=>false))await writeFile(join(root,path),bytes,{flag:"wx"});
 }
 const nxPlugin=library+"/⚡️caching/🚀️bootstrap/🔌️nx-plugin",engine=nxPlugin+"/🧮️engine-digest";
 const locked=Bun.JSONC.parse(await readFile(join(checkout,"bun.lock"),"utf8")) as any;
 const runtimeData:string[]=[],nxExternal:string[]=[];
 const parserRoot=build+"/🚀️bootstrap/📦️parsers";
 if(watchRun)runtimeData.push(parserRoot+"/package.json");
 if(execTool==="default"){
  const policy=JSON.parse(await readFile(join(source,engine,"🔣️.json"),"utf8"));
  const {nxBuildEngineClosureV1}=await from(library+"/🟨️.mjs");
  const {files,packages}=nxBuildEngineClosureV1();
  nxExternal.push(...packages);
  for(const name of packages)externalNames.add(name);
  for(const [path,row] of Object.entries(locked.workspaces)){
   const name=(row as {name:string}).name;
   if(path&&name?.startsWith("@semio-tech/")&&files.some((file:string)=>file.startsWith(path+"/"))&&await realpath(join(source,"node_modules",name)).catch(()=>undefined)===join(source,path))localNames.add(name);
  }
  const toolkitRecipe=JSON.parse(await readFile(join(source,tooling,"package.json"),"utf8"));
  await copyFile(join(source,tooling,"package.json"),join(root,tooling,"package.json"));
  runtimeData.push("nx.json",tooling+"/package.json",tooling+"/bun.lock",...Object.values(toolkitRecipe.semio.toolPatches) as string[]);
  runtimeData.push(engine+"/🔣️.json",engine+"/🟨️.mjs",library+"/📦️packages/🟦️typescript/📋️executors.json",
   ...["🔣️executor.json","📥️native-caller.json","📥️source.json","🔣️command.json"].map(name=>nxPlugin+"/📤️arguments/🧬️schema/"+name),
   ...policy.semantics.surface,...files);
  const argumentsOwner=library+"/⚡️caching/🚀️bootstrap/🛠️tools/⚙️operations/🟦️.ts";
  await copyFile(join(source,argumentsOwner),join(root,argumentsOwner));
 }
 for(const path of [...paths,...runtimeData,...serviceEntries,...revisionFiles,...watchRun?["rust-toolchain.toml"]:[]]){
  await mkdir(join(root,dirname(path)),{recursive:true});
  if(!await lstat(join(root,path)).then(()=>true,()=>false))await copyFile(join(source,path),join(root,path));
 }
 const parserManifest=JSON.parse(await readFile(join(source,build,"🚀️bootstrap","📦️parsers","package.json"),"utf8"));
 const packagePins=locked.packages;
 const devDependencies={...parserManifest.devDependencies},member={name:"watch-fixture-member",version:"1.0.0"};
 for(const name of externalNames){
  const coordinate=packagePins[name]?.[0];
  if(typeof coordinate!=="string"||!coordinate.startsWith(name+"@"))throw Error("Pinned package from the captured runtime required: "+name);
  devDependencies[name]=coordinate.slice(name.length+1);
 }
 const localPackages=new Map<string,Record<string,unknown>>();
 for(const [path,row] of Object.entries(locked.workspaces)){
  if(!localNames.has((row as any).name))continue;
  const output=join(root,path,"package.json");
  const packageManifest=JSON.parse(await readFile(join(source,path,"package.json"),"utf8"));
  const projected=Object.fromEntries(["name","version","private","type","main","module","exports"].filter(key=>key in packageManifest).map(key=>[key,packageManifest[key]]));
  await mkdir(dirname(output),{recursive:true});
  if(execTool==="default"&&path===tooling||watchRun&&path===parserRoot)await copyFile(join(source,path,"package.json"),output);
  else await writeFile(output,JSON.stringify(projected));
  localPackages.set(path,{name:packageManifest.name,...packageManifest.version?{version:packageManifest.version}:{}});
 }
 if(localPackages.size!==localNames.size)throw Error("Exact private workspace export manifests required");
 const workspacePaths=["p",...localPackages.keys()];
 const manifest={name:"watch-fixture",private:true,workspaces:workspacePaths,semio:{workspace:{schemaVersion:1,members:workspacePaths,owners:[]}},devDependencies};
 await mkdir(join(root,"p"),{recursive:true});
 await writeFile(join(root,"p/package.json"),JSON.stringify(member));
 await writeFile(join(root,"package.json"),JSON.stringify(manifest));
 await writeFile(join(root,"📋️project.json"),'{"name":"watch-fixture","root":".","targets":{}}');
 await writeFile(join(root,"📋️build-owners.json"),JSON.stringify(registry));
 const localLockEntries=Object.fromEntries(localPackages);
 const packages=Object.fromEntries(Object.entries(packagePins).filter(([name,row])=>!String((row as any)?.[0]).includes("@workspace:")||localNames.has(name)));
 if(Object.values(packages).some(row=>!row))throw Error("Actual pinned dependency lock entries required");
 await writeFile(join(root,"bun.lock"),JSON.stringify({lockfileVersion:locked.lockfileVersion,configVersion:locked.configVersion,workspaces:{"":{name:manifest.name,devDependencies},p:member,...localLockEntries},packages}));
 const graphRuntime=watchRun&&process.platform!=="win32"?join(root,".cache","h"):undefined;
 if(graphRuntime)await mkdir(graphRuntime,{recursive:true});
 const envBase={...process.env,SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_TOOL_REPO:undefined,SEMIO_REPO_PROFILE:"1",SEMIO_OFFLOAD:"never",SEMIO_RUNTIME_CACHE:runtimeCache,SEMIO_MACHINE_STATE_DIRECTORY:join(root,".cache"),SEMIO_REPO_CHANGES:"off",...watchRun?{SEMIO_CAS_ROOT:join(root,".cache","cas-watch")}: {},...graphRuntime?{XDG_RUNTIME_DIR:graphRuntime}:{}};
 if(process.env.SEMIO_PROOF_CAPTURED_RUN_REUSE!=="1"){
  await workspace.prepare("dependencies");
  const provisioned=Bun.spawn([process.env.SEMIO_PROOF_DEPENDENCY_REPO??binary,"--repo",root,"--lang=en","dependencies","sync","--scope","."],{cwd:root,env:{...envBase,SEMIO_SOURCE_SNAPSHOT_MODE:"off"},stdout:"pipe",stderr:"pipe"});
  const deadline=setTimeout(()=>provisioned.kill("SIGINT"),65000);
  const [provisionStatus, ,provisionErr]=await Promise.all([provisioned.exited,provisioned.stdout.text(),provisioned.stderr.text()]).finally(()=>clearTimeout(deadline));
  expect(provisionStatus,provisionErr).toBe(0);
 }
 expect((await lstat(join(root,"node_modules"))).isSymbolicLink()).toBe(true);
 console.log(JSON.stringify({localPackages:localPackages.size,sourceFiles:sources.size}));
 adoptInstalledNxToolkitIdentityV1(checkout);
 const compiler=process.env.SEMIO_PROOF_WATCH_RUSTC;
 if((!stockTask||watchRun||execTool==="default")&&compiler){
  const {ensureWatcherV1}=await from(build+"/🏡️resident/🔭️watch/🏗️provision/🟨️.mjs");
  const outputRoot=join(root,".cache/b/t/m/repo-watch"),workRoot=join(root,".cache");
  const built=await ensureWatcherV1({
   outputRoot,workRoot,sourcePath:join(source,paths[4]!),pinPath:join(source,paths[5]!),
   locate:async()=>undefined,writable:async()=>true,signal:AbortSignal.timeout(30000),
   compile:async({directory,signal}:{directory:string;signal:AbortSignal})=>{
    const target=join(directory,process.platform==="win32"?"watcher.exe":"watcher");
    const step=Bun.spawn([compiler,"--edition=2021","-O",join(directory,"main.rs"),"-o",target],{signal,stderr:"pipe"});
    if(await step.exited!==0)throw Error(await step.stderr.text());
    return target;
   },
  });
  const installed=await findInstalledResidentWatcherV1(root,{environment:{...envBase,SEMIO_TOOL_REPO_WATCH:undefined}});
  expect(installed).toBe(built.path);
 }else if(!stockTask||watchRun){
  const installed=await findInstalledResidentWatcherV1(checkout,{environment:{...process.env,SEMIO_TOOL_REPO_WATCH:undefined}});
  expect(installed).toBeDefined();
  const toolPath=relative(runtimeCache,installed);
  if(toolPath.split(/[\\/]/u).some(part=>!part||part===".."))throw Error("The verified watcher must be inside the ordinary tools store");
  const copied=join(root,".cache/b/t/m",toolPath);
  await mkdir(dirname(copied),{recursive:true});await copyFile(installed,copied);
 }
 for(const owner of owners){
  await mkdir(join(root,owner.root),{recursive:true});
  const project=projects[owner.name]!;
  const manifest=watchRun?{name:project.name,root:project.root,targets:{
   probe:{executor:"repo:script",cache:false,outputs:[],inputs:["{projectRoot}/observed.txt","{projectRoot}/📜️script.ts"],
    options:{command:"repo ./📜️script.ts probe "+project.name,cwd:project.root,env:{SEMIO_NATIVE_TASK_PROBE:project.name,SEMIO_NATIVE_TASK_PROOF_UNBOUNDED:"1"}},
    metadata:{semio:{execution:{version:1,kind:"source"}}},dependsOn:project.name==="app"?["app-other:probe"]:[]},
  }}:project;
  await writeFile(join(root,owner.manifest),JSON.stringify(manifest));
  await writeFile(join(root,owner.root,"observed.txt"),"start");
  if(hasProbe)await copyFile(join(watchRun?import.meta.dir:source,"native-task-fixture-body.ts"),join(root,owner.root,"📜️script.ts"));
 }
 const receipt=join(root,".cache/watch-child.json");
 const code=`const fs=require("node:fs");fs.writeFileSync(process.argv[1],JSON.stringify({pid:process.pid,args:process.argv.slice(2),files:JSON.parse(process.env.SEMIO_BUILD_CHANGED_FILES),projects:JSON.parse(process.env.SEMIO_BUILD_CHANGED_PROJECTS)}));setInterval(()=>{},100)`;
 const literal=["space separated","--lang=de","","ß"],commandReceipt="exec-child.json";
 const execCode=`const fs=require("node:fs");fs.writeFileSync(${JSON.stringify(commandReceipt)},JSON.stringify({name:process.env.SEMIO_PROJECT_NAME,root:process.env.SEMIO_PROJECT_ROOT,cwd:process.cwd(),args:process.argv.slice(1)}));console.log("body stdout "+process.env.SEMIO_PROJECT_NAME);`;
 const request=execTool?[...execTool==="default"?[]:[`--tool=${execTool}`],"exec","--projects=app,app-other","--parallel=1","--",process.execPath,"-e",execCode,"--",...literal]:singleRun
  ?["--tool=semio","run","app:probe","--parallel=1","--skip-cache","--skip-remote-cache","--",...literal]
  :["--tool=semio","watch","--projects=app","--",...watchRun
   ?["repo","run","app:probe","--parallel=1","--skip-cache","--skip-remote-cache","--",...literal]
   :[process.execPath,"-e",code,"--",receipt,...literal]];
 const {parseBuildInvocationV1}=await from(build+"/🧭️invocation/🟦️.ts");
 const selection=buildInvocationGraphSelectionV1(parseBuildInvocationV1(request).args);
 const ownerImage=await closeBuildOwnerAdmissionV1(selection,registry,async owner=>{
  const files=hasProbe?[owner.manifest,join(owner.root,"📜️script.ts")]:[owner.manifest];
  return {project:projects[owner.name],files,observedFiles:files,dependencies:hasProbe&&owner.name==="app"?["app-other"]:[]};
 });
 const dependencies=hasProbe?[{source:"app",target:"app-other"}]:[];
 const externalInputs=nxExternal.map(name=>"npm:"+name).sort();
 let externalNodes:Record<string,unknown>|undefined;
 if(externalInputs.length){
  const {bunLockGraph}=await from(build+"/🕸️graph/📥️inference/🧶️bun-lock/🟨️.mjs");
  const model=bunLockGraph(Bun.JSONC.parse(await readFile(join(root,"bun.lock"),"utf8")));
  const closure=new Set(externalInputs),pending=[...externalInputs];
  const edges=new Map<string,(typeof model.dependencies)[number][]>();
  for(const edge of model.dependencies)edges.set(edge.source,[...edges.get(edge.source)??[],edge]);
  for(const name of pending){
   expect(model.externalNodes[name]).toBeDefined();
   for(const edge of edges.get(name)??[]){
    dependencies.push(edge);
    if(!closure.has(edge.target)){closure.add(edge.target);pending.push(edge.target);}
   }
  }
  externalNodes=Object.fromEntries(pending.map(name=>[name,model.externalNodes[name]]));
 }
 const graph=readBuildGraphV1({version:1,projects,dependencies,...externalNodes?{externalNodes}:{},admission:{selection,registry:digest(registry),closure:digest(ownerImage),...externalInputs.length?{externalInputs}:{}}});
 await workspace.invoke(async original=>{
  if(execTool==="default"&&process.env.SEMIO_PROOF_NX_RESET_PRIVATE==="1"){
   const {resetInactiveRepositoryCacheNamespaceV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🟦️.ts");
   const reset=await resetInactiveRepositoryCacheNamespaceV1(original,createIssuedResourceControlV1(original,"cache:reset-inactive-nx",0),"nx");
   expect(reset.retiredImages,JSON.stringify(reset)).toBe(1);
   console.log(JSON.stringify({retiredNxPartition:reset}));
  }
  const phase=createIssuedResourceControlV1(original,"watch:private-graph-publication",0);
  await withRepositoryBuildGraphArtifactV1(root,graph,original,phase,async pin=>{
   const env={...envBase,SEMIO_BUILD_REUSE_GRAPH:"true",SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest};
   if(execTool){
    const child=Bun.spawn([binary,"--repo",root,`--lang=${process.env.SEMIO_PROOF_EXEC_LANGUAGE??"en"}`,...request],{cwd:root,env:{...env,SEMIO_BUILD_TOOL:undefined},stdout:"pipe",stderr:"pipe"});
    const timer=setTimeout(()=>child.kill("SIGINT"),execTool==="default"?215000:60000);
    const chunks:Uint8Array[]=[];
    const diagnostics=child.stderr.pipeTo(new WritableStream({write(chunk){chunks.push(chunk);process.stderr.write(chunk);}}));
    try{
     const [status,out]=await Promise.all([child.exited,child.stdout.text(),diagnostics]);
     const err=Buffer.concat(chunks).toString("utf8");
     if(execTool==="default"&&process.env.SEMIO_PROOF_NX_EXPECT_IMAGE_FLOOR==="1"){
      expect(status).toBe(1);
      expect(err).toMatch(/The "nx" cache image holds \d+ MiB but at least 673 MiB are needed/u);
      expect(err).toMatch(/Das Cache-Abbild "nx" fasst \d+ MiB, mindestens 673 MiB sind nötig/u);
      expect(err).toMatch(/graph\.native-exec-argv[^\n]*\texecute/u);
      expect(err).not.toContain("nx:graph-capacity");
      return;
     }
     expect(status,out+"\n"+err).toBe(0);
     expect(err).toContain("source.materialized");
     expect(err).toMatch(/graph\.native-exec-argv[^\n]*\texecute/u);
     for(const name of ["app","app-other"]){
      const relativeRoot="src/"+name,path=join(root,relativeRoot,commandReceipt);
      expect(JSON.parse(await readFile(path,"utf8"))).toEqual({name,root:relativeRoot,cwd:join(root,relativeRoot),args:literal});
      expect(out).toContain("body stdout "+name);
     }
    }finally{clearTimeout(timer);}
    return;
   }
   if(singleRun){
    const trace=join(root,".cache/run-child.jsonl");
    const child=Bun.spawn([binary,"--repo",root,"--lang=en",...request],{cwd:root,env:{...env,SEMIO_NATIVE_TASK_PROOF_TRACE:trace},stdout:"pipe",stderr:"pipe"});
    const timer=setTimeout(()=>child.kill("SIGINT"),45000);
    try{
     const [status,out,err]=await Promise.all([child.exited,child.stdout.text(),child.stderr.text()]);
     process.stderr.write(err);
     expect(status,out+"\n"+err).toBe(0);
     expect(err).toContain("source.materialized");
     expect(err).toContain("run.native-argv.served");
     expect(err).toContain("graph.native-execution-plan.served");
     expect(out.match(/body stdout [^\n]+/gu)).toEqual(["body stdout app-other:probe","body stdout app:probe"]);
     expect((await readFile(trace,"utf8")).trim().split("\n").map(line=>JSON.parse(line))).toEqual([
      {name:"app-other",target:"probe",args:["probe","app-other"],cwd:"src/app-other",taskEnv:"app-other"},
      {name:"app",target:"probe",args:["probe","app",...literal],cwd:"src/app",taskEnv:"app"},
     ]);
    }finally{clearTimeout(timer);}
    return;
   }
    const trace=join(root,".cache/watch-task.jsonl"),changesPath=trace+".changes";
    const child=Bun.spawn([binary,"--repo",root,`--lang=${process.env.SEMIO_PROOF_WATCH_LANGUAGE??"en"}`,...request],{cwd:root,env:{...env,...watchRun?{SEMIO_NATIVE_TASK_PROOF_TRACE:trace,SEMIO_NATIVE_TASK_PROOF_HOLD:"1",SEMIO_NATIVE_TASK_PROOF_WATCH_CHANGES:changesPath}:{}},stdout:"pipe",stderr:"pipe"});
    let diagnostic="",launching=false,changedAt=0,startedAt=0,observedAt=0;
    const stderr=child.stderr.pipeTo(new WritableStream({write(chunk:Uint8Array){
     diagnostic+=Buffer.from(chunk).toString();
     if(watchRun)process.stderr.write(chunk);
     if(!launching&&diagnostic.includes('"command":"build:neutral-child"')){launching=true;startedAt=performance.now();}
    }}));
    const logs=Promise.all([new Response(child.stdout).text(),stderr.then(()=>diagnostic)]);
   try{
    let observed:any;
     const expires=performance.now()+(watchRun?210000:42000);
     for(let i=0;performance.now()<Math.min(expires,launching?startedAt+105000:Infinity);i++){
     if(child.exitCode!==null)break;
      if(!watchRun||!launching&&i%6===0){
       await writeFile(join(root,"src/app-other/observed.txt"),String(i));
       changedAt=performance.now();
       await writeFile(join(root,"src/app/observed.txt"),String(i));
      }
      await Bun.sleep(watchRun?250:350);
      observed=await readFile(watchRun?trace+".pids":receipt,"utf8").then(JSON.parse,()=>undefined);
      if(observed){observedAt=performance.now();break;}
    }
     const stoppedAt=performance.now();
    child.kill("SIGINT");
    const killer=setTimeout(()=>child.kill("SIGTERM"),10000);
    try{
     const [status,[stdout,stderr]]=await Promise.all([child.exited,logs]);
      if(!watchRun)process.stderr.write(stderr);
     expect(observed,stderr).toBeDefined();
     expect(status,stderr).toBe(130);
     expect(stderr).toContain("watch.native");
      if(process.env.SEMIO_PROOF_WATCH_NATIVE_SCOPE==="1"){
       expect(stderr).toContain("watch.native.scope");
       expect(stderr).toContain("watch.native.custody");
      }
      if(watchRun){
       console.log(JSON.stringify({watchEventToOwnedLaunchMs:startedAt-changedAt,watchEventToTaskMs:observedAt-changedAt,watchCancelMs:performance.now()-stoppedAt}));
       const changes=JSON.parse(await readFile(changesPath,"utf8"));
       expect(changes).toEqual({files:["src/app/observed.txt"],projects:["app"]});
       const observedTasks=(await readFile(trace,"utf8")).trim().split("\n").map(line=>JSON.parse(line));
       expect(observedTasks).toEqual([
        {name:"app-other",target:"probe",args:["probe","app-other"],cwd:"src/app-other",taskEnv:"app-other"},
        {name:"app",target:"probe",args:["probe","app",...literal],cwd:"src/app",taskEnv:"app"},
       ]);
       expect(stdout).toContain("real child ready for cancellation");
       expect(()=>process.kill(observed.parent,0)).toThrow();
       expect(()=>process.kill(observed.child,0)).toThrow();
      }else{
       expect(stdout).toBe("");
       expect(observed.files).toEqual(["src/app/observed.txt"]);
       expect(observed.projects).toEqual(["app"]);
       expect(observed.args).toEqual(literal);
       expect(()=>process.kill(observed.pid,0)).toThrow();
      }
    }finally{clearTimeout(killer);}
    }finally{
     if(child.exitCode===null){child.kill("SIGTERM");await child.exited;}
     if(graphRuntime){
      const {hostEndpointsV1}=await from(build+"/🏡️resident/🟨️.mjs");
      const {liveServicesV1}=await from(build+"/🏡️resident/🏛️service/🌐️host/🟨️.mjs");
      const {directory}=hostEndpointsV1("watch-fixture-retirement",env,process.platform,undefined,root);
      const active=()=>liveServicesV1({directory,root}) as {pid:number;busy:number}[];
      const deadline=performance.now()+8000;
      while(active().some(service=>service.busy>0)&&performance.now()<deadline)await Bun.sleep(50);
      for(const service of active())if(service.busy===0)try{process.kill(service.pid,"SIGTERM");}catch(error){if((error as NodeJS.ErrnoException).code!=="ESRCH")throw error;}
      while(active().length&&performance.now()<deadline)await Bun.sleep(50);
      expect(active()).toEqual([]);
     }
    }
  });
  },{owner:"public-watch-fixture",maximumElapsedMilliseconds:execTool==="default"?250000:watchRun?235000:100000,arguments:request});
},execTool==="default"?280000:watchRun?260000:150000);
