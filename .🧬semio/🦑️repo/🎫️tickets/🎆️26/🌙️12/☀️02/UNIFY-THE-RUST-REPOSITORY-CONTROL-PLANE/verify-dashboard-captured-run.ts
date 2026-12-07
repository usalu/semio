import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {copyFile,lstat,mkdir,readFile,readdir,rm,symlink,writeFile} from "node:fs/promises";
import {dirname,join,relative,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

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
const cacheSelection=singleRun&&process.env.SEMIO_PROOF_NATIVE_CACHE_SELECTION==="1";

const ptyWaitMs=(Number(process.env.SEMIO_PROOF_TASK_WAIT_SECONDS??110)+10)*1000;
const journeyMs=ptyWaitMs*2+120000;
test(cacheSelection?"ordinary Semio run reuses a retained cache key through native file selection":singleRun?"ordinary captured repo run executes the Original task and its dependency":"literal repo watch reaches the real registered observer and drains the callback on interrupt",async()=>{
 const workspace=await privateRepositoryWorkspaceV1("graph"),root=workspace.root;
 const projects:Record<string,{name:string;root:string;targets:Record<string,unknown>}>=Object.fromEntries(["app","app-other"].map(name=>[name,{name,root:"src/"+name,targets:{build:{execution:{kind:"noop"}}}}]));
 if(singleRun)for(const project of Object.values(projects))project.targets.probe={
  execution:{kind:"command",cwd:project.root,command:"repo ./📜️script.ts probe",args:[project.name],env:{SEMIO_NATIVE_TASK_PROBE:project.name,SEMIO_NATIVE_TASK_PROOF_UNBOUNDED:"1"}},
  metadata:{semio:{execution:{version:1,kind:"source"}}},cache:false,outputs:[],
  dependsOn:project.name==="app"?["app-other:probe"]:[],
 };
 if(cacheSelection)for(const project of Object.values(projects)){
  Object.assign(project.targets.probe as object,{cache:true,inputs:["{workspaceRoot}/**/*.sel","{workspaceRoot}/**/*.sel2","{workspaceRoot}/**/*.sel3"],outputs:["{projectRoot}/result.txt"],configurations:{prototype:{execution:{}}}});
 }
 const delegation=singleRun&&!cacheSelection&&process.env.SEMIO_PROOF_DELEGATED_ORIGINAL==="1";
 const stockParent=delegation&&process.env.SEMIO_PROOF_STOCK_PARENT==="1";
 if(delegation){
  try{
  const manifest=JSON.parse(await readFile(join(checkout,moduleRoot,"🧪️test/📋️project.json"),"utf8"));
  const includes=manifest.targets["test-discover"].inputs.filter((p:string)=>p.startsWith("{workspaceRoot}/")).map((p:string)=>p.slice("{workspaceRoot}/".length));
  const sourceRows=await readFile(join(checkout,".cache/s/279a1210177f/.snapshot.rows"),"utf8");
  if(createHash("sha256").update(sourceRows).digest("hex")!=="279a1210177f1b396c0adae8c4a8663ade7c9d1d112245baf99be6f039159ce3")throw Error("Source roster changed");
  const rows=sourceRows.split("\n").filter(row=>row.startsWith("f\t")).map(row=>row.split("\t")[1]!).sort();
  const {semioSelectFilesV1}=await from(build+"/🔧️tools/🐙️semio/🟦️.ts");
  const timings:number[]=[];let count=0;
  for(let i=0;i<3;i++){const start=performance.now();count=semioSelectFilesV1(rows,includes,[]).length;timings.push(performance.now()-start);}
  console.log("semio-selection-baseline "+JSON.stringify({task:manifest.name+":test-discover",source:"279a1210177f1b396c0adae8c4a8663ade7c9d1d112245baf99be6f039159ce3",files:rows.length,patterns:includes.length,selected:count,milliseconds:timings,scope:"literal workspace inputs only; default and dependency inputs excluded"}));
  }catch(error){console.log("semio-selection-baseline-unavailable "+String(error));}
  const parent=projects.app.targets.probe as any;
  parent.metadata.semio.execution={version:1,kind:"orchestration",children:[{project:"app-other",target:"probe"}]};
  parent.dependsOn=[];
  for(const project of Object.values(projects))(project.targets.probe as any).configurations={prototype:{execution:{}}};
 }
 const owners=Object.values(projects).map(project=>({name:project.name,root:project.root,manifest:project.root+"/📋️project.json",packages:[]}));
 const registry=readBuildOwnerRegistryV1({version:1,owners,catalogProviders:[]});
 const sources=new Map<string,Uint8Array>(),localNames=new Set<string>(),externalNames=new Set<string>();
 const liveOnly=new Set<string>(),externalCompanions=new Map<string,string>();
 const excludedDiscoveryPath=".storybook/📖️stories/🧭️coordination/🟦️.ts";
 const packageName=(specifier:string)=>specifier.split("/").slice(0,specifier.startsWith("@")?2:1).join("/");
 for(const entry of [...paths.slice(0,4),...singleRun?[build+"/⌨️command/🏃️task/🟦️.ts"]:[],...delegation?[build+"/📥️inputs/🧮️digest/🟨️.mjs"]:[]]){
  const captured=await captureNxAuthorizerSourcesV1(checkout,entry,AbortSignal.timeout(60000),{installed:true});
  for(const [path,bytes] of nxAuthorizerCapturedBytesV1(captured)){
   if(path==="package.json"||path.startsWith("node_modules/"))continue;
   if(staged&&!physicalWitness&&path===excludedDiscoveryPath){
    if(cacheSelection||process.env.SEMIO_PROOF_DASHBOARD_PTY){
      try{sources.set(path,await readFile(join(source,path)));}
      catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;sources.set(path,bytes);externalCompanions.set(path,createHash("sha256").update(bytes).digest("hex"));}
     }
    continue;
   }
   if(staged&&!physicalWitness){
    try{sources.set(path,await readFile(join(source,path)));}
    catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;liveOnly.add(path);}
   }else sources.set(path,staged?await readFile(join(source,path)):bytes);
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
 if(staged&&!physicalWitness&&process.env.SEMIO_PROOF_DASHBOARD_PTY){
  for(const [path,wanted] of externalCompanions)expect(createHash("sha256").update(await readFile(join(root,path))).digest("hex")).toBe(wanted);
  console.log("private-source-companions "+JSON.stringify({sealed:source,fixtureCompanions:Object.fromEntries(externalCompanions),otherUnsealed:[...liveOnly].sort()}));
 }
 for(const path of paths){
  await mkdir(join(root,dirname(path)),{recursive:true});
  if(!await lstat(join(root,path)).then(()=>true,()=>false))await copyFile(join(source,path),join(root,path));
 }
 if(process.env.SEMIO_PROOF_TRACE_PRIVATE_RECOVERY==="1"){
  const traceFile=fileURLToPath(new URL("./🗑️generated/routes/private-disk-recovery-trace.jsonl",import.meta.url));
  const trace=(kind:string)=>`{const fs=await import("node:fs");const row={root:${JSON.stringify(root)},kind:${JSON.stringify(kind)},pid:process.pid,parent:process.ppid,child:process.env.SEMIO_DISK_RECOVERY_CHILD??null,bunCache:process.env.SEMIO_DISK_RECOVERY_BUN_CACHE??null,argv:process.argv.slice(2,7),stack:new Error().stack};fs.appendFileSync(${JSON.stringify(traceFile)},JSON.stringify(row)+"\\n");if(row.kind==="door"&&row.argv.includes("gc")&&fs.readFileSync(${JSON.stringify(traceFile)},"utf8").split("\\n").filter(x=>{if(!x)return false;const record=JSON.parse(x);return record.root===row.root&&record.kind==="door"&&record.argv.includes("gc")}).length>=3)throw Error("Diagnostic recursion boundary");}`;
  for(const [name,needle,kind] of [
   ["🚪️door/📜️script.ts","if(mainEntryV1()){","door"],
   ["🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts"," const{graphCollectorEnvironmentV1}=await import","ledger"],
  ]){
   const file=join(root,build,name),bytes=await readFile(file,"utf8"),at=bytes.indexOf(needle);
   if(at<0)throw Error("Missing diagnostic source anchor "+name);
   const index=kind==="door"?at+needle.length:at;
   await writeFile(file,bytes.slice(0,index)+trace(kind)+bytes.slice(index));
  }
  console.log("Diagnostic private checkout with disk recovery trace");
 }
 if(process.env.SEMIO_PROOF_CURRENT_RECOVERY==="1"){
  const proof=JSON.parse(await readFile(new URL("./🗑️generated/routes/disk-recovery-collector-materials.json",import.meta.url),"utf8")) as Record<string,string>;
  for(const [path,digest] of Object.entries(proof).filter(([path])=>path.includes("/🔌️real/"))){
   expect(createHash("sha256").update(await readFile(join(root,path))).digest("hex")).toBe(digest);
   console.log("qualified private recovery module "+digest+" "+path);
  }
 }
 const parserManifest=JSON.parse(await readFile(join(source,build,"🚀️bootstrap","📦️parsers","package.json"),"utf8"));
 const lockBytes=await readFile(join(checkout,"bun.lock"));
 if(cacheSelection)console.log(JSON.stringify({retainedSourceFiles:sources.size,liveOnly:[...liveOnly].sort(),fixtureCompanions:Object.fromEntries(externalCompanions),dependencyLockSha256:createHash("sha256").update(lockBytes).digest("hex")}));
 const locked=Bun.JSONC.parse(lockBytes.toString("utf8")) as any;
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
  await mkdir(dirname(output),{recursive:true});await writeFile(output,JSON.stringify(projected));
  localPackages.set(path,{name:packageManifest.name,...packageManifest.version?{version:packageManifest.version}:{}});
 }
 if(localPackages.size!==localNames.size)throw Error("Exact private workspace export manifests required");
 if(delegation||cacheSelection){const authored=join(build,"🚀️bootstrap/📦️parsers/package.json");await mkdir(dirname(join(root,authored)),{recursive:true});await copyFile(join(source,authored),join(root,authored));}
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
 const envBase={...process.env,SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_TOOL_REPO:undefined,SEMIO_REPO_PROFILE:"1",SEMIO_OFFLOAD:"never",SEMIO_RUNTIME_CACHE:runtimeCache,SEMIO_MACHINE_STATE_DIRECTORY:join(root,".cache"),SEMIO_REPO_CHANGES:"off"};
 const physicalDependencies=process.env.SEMIO_PROOF_PHYSICAL_DEPENDENCIES;
 if(physicalDependencies){
  const staged=join(root,"node_modules");await mkdir(staged,{recursive:true});
  for(const name of await readdir(physicalDependencies))if(name!=="@semio-tech")await symlink(join(physicalDependencies,name),join(staged,name),"dir");
  if(cacheSelection){
   const supplement=new URL("./🗑️generated/cache-selection-extra-dependencies/node_modules/@iarna",import.meta.url);
   if(!await lstat(join(staged,"@iarna")).then(()=>true,()=>false))await symlink(fileURLToPath(supplement),join(staged,"@iarna"),"dir");
   for(const [name,version] of Object.entries(parserManifest.devDependencies)){
    const packagePath=join(staged,name,"package.json");
    if(JSON.parse(await readFile(packagePath,"utf8")).version!==version)throw Error("Exact physical parser pin required: "+name+"@"+version);
   }
  }
  if(process.env.SEMIO_PROOF_DASHBOARD_REPLAY_EVIDENCE||process.env.SEMIO_PROOF_DASHBOARD_PRECHECK==="1"){
   const pins=[];
   for(const [name,version] of Object.entries(devDependencies).sort(([a],[b])=>a.localeCompare(b))){
    const bytes=await readFile(join(staged,name,"package.json"));
    expect(JSON.parse(bytes.toString("utf8")).version,name).toBe(version);
    pins.push({name,version,manifestSha256:createHash("sha256").update(bytes).digest("hex")});
   }
   console.log("dashboard-fixture-dependencies "+JSON.stringify(pins));
  }
  await mkdir(join(staged,"@semio-tech"),{recursive:true});
  for(const [path,manifest] of localPackages){const name=String(manifest.name).slice("@semio-tech/".length);await symlink(join(root,path),join(staged,"@semio-tech",name),"dir");}
 }else if(!singleRun||process.env.SEMIO_PROOF_CAPTURED_RUN_REUSE!=="1"){
  await workspace.prepare("dependencies");
  const provisioned=Bun.spawn([process.env.SEMIO_PROOF_DEPENDENCY_REPO??binary,"--repo",root,"--lang=en","dependencies","sync","--scope","."],{cwd:root,env:{...envBase,SEMIO_SOURCE_SNAPSHOT_MODE:"off"},stdout:"pipe",stderr:"pipe"});
  const deadline=setTimeout(()=>provisioned.kill("SIGINT"),delegation||cacheSelection?150000:65000);
  const [provisionStatus, ,provisionErr]=await Promise.all([provisioned.exited,provisioned.stdout.text(),provisioned.stderr.text()]).finally(()=>clearTimeout(deadline));
  expect(provisionStatus,provisionErr).toBe(0);
 }
 expect(physicalDependencies?(await lstat(join(root,"node_modules"))).isDirectory():(await lstat(join(root,"node_modules"))).isSymbolicLink()).toBe(true);
 if(staged&&!physicalWitness&&process.env.SEMIO_PROOF_DASHBOARD_PTY){
  for(const entry of [...paths.slice(0,4),...singleRun?[build+"/⌨️command/🏃️task/🟦️.ts"]:[]]){
   const closed=await captureNxAuthorizerSourcesV1(root,entry,AbortSignal.timeout(60000),{installed:true});
   for(const [path,bytes] of nxAuthorizerCapturedBytesV1(closed)){
    if(path==="package.json"||path.startsWith("node_modules/"))continue;
    if(path==="📋️project.json"){expect(JSON.parse(new TextDecoder().decode(bytes))).toEqual({name:"watch-fixture",root:".",targets:{}});continue;}
    if(path==="📋️build-owners.json"){expect(JSON.parse(new TextDecoder().decode(bytes))).toEqual(registry);continue;}
    if(path.endsWith("/package.json")&&localPackages.has(dirname(path))){
     const manifest=JSON.parse(await readFile(join(source,path),"utf8"));
     const projected=Object.fromEntries(["name","version","private","type","main","module","exports"].filter(key=>key in manifest).map(key=>[key,manifest[key]]));
     expect(JSON.parse(new TextDecoder().decode(bytes))).toEqual(projected);
     continue;
    }
    const expected=externalCompanions.get(path)??createHash("sha256").update(await readFile(join(source,path))).digest("hex");
    expect(createHash("sha256").update(bytes).digest("hex")).toBe(expected);
   }
  }
  console.log("private-sealed-closure-verified "+JSON.stringify({excludedLiveOnly:[...liveOnly].sort(),companions:Object.fromEntries(externalCompanions)}));
 }
 console.log(JSON.stringify({localPackages:localPackages.size,sourceFiles:sources.size}));
 adoptInstalledNxToolkitIdentityV1(checkout);
 const compiler=process.env.SEMIO_PROOF_WATCH_RUSTC;
 if(!singleRun&&compiler){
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
 }else if(!singleRun){
  const installed=await findInstalledResidentWatcherV1(checkout,{environment:{...process.env,SEMIO_TOOL_REPO_WATCH:undefined}});
  expect(installed).toBeDefined();
  const toolPath=relative(runtimeCache,installed);
  if(toolPath.split(/[\\/]/u).some(part=>!part||part===".."))throw Error("The verified watcher must be inside the ordinary tools store");
  const copied=join(root,".cache/b/t/m",toolPath);
  await mkdir(dirname(copied),{recursive:true});await copyFile(installed,copied);
 }
 for(const owner of owners){
  await mkdir(join(root,owner.root),{recursive:true});
  let physicalProject=projects[owner.name]!;
  if(delegation||cacheSelection){
   const {neutralBuildTargetV1}=await from(build+"/🕸️graph/📜️contract/🟦️.ts"),target=physicalProject.targets.probe as any;
   const {execution,configurations,...rest}=target,{kind,...options}=execution;
   const declared={...rest,executor:kind==="noop"?"repo:noop":"repo:script",options,configurations:Object.fromEntries(Object.entries(configurations).map(([name,value])=>[name,(value as any).execution]))};
   expect(neutralBuildTargetV1(declared)).toEqual(target);
   physicalProject={...physicalProject,targets:{...physicalProject.targets,probe:declared}};
  }
  await writeFile(join(root,owner.manifest),JSON.stringify(physicalProject));
  await writeFile(join(root,owner.root,"observed.txt"),"start");
  if(singleRun&&!cacheSelection)await copyFile(process.env.SEMIO_PROOF_HOLD_BODY??fileURLToPath(new URL("./native-task-fixture-body.ts",import.meta.url)),join(root,owner.root,"📜️script.ts"));
 }
 if(delegation){
  const body=`import {appendFileSync} from "node:fs";
const original=JSON.parse(process.env.SEMIO_SCRIPT_PROCESS_INVOCATION!);
appendFileSync(process.env.SEMIO_NATIVE_TASK_PROOF_TRACE!,JSON.stringify({kind:"parent-grant",policy:original.policy,capabilities:original.capabilities})+"\\n");
${stockParent?`const child=Bun.spawn([${JSON.stringify(binary)},"run","app-other:probe"],{env:process.env,stdout:"inherit",stderr:"inherit"});
process.exitCode=await child.exited;`:`const {pathToFileURL}=await import("node:url"),{join}=await import("node:path");
const root=process.env.SEMIO_WORKSPACE_ROOT!;
const routing=await import(pathToFileURL(join(root,"🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts")).href);
const caller=await import(pathToFileURL(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/📤️child/🟦️.ts")).href);
await routing.receiveScriptProcessInvocation(process.env,async issued=>{
 const phase=routing.createIssuedResourceControlV1(issued,"fixture:declared-child",0);
 const childEnvironment=await caller.projectOwnedBuildChildEnvironmentV1(root,["run","app-other:probe"],issued,phase);
 const child=Bun.spawn([${JSON.stringify(binary)},"run","app-other:probe"],{env:{...childEnvironment,SEMIO_BUILD_REUSE_GRAPH:"true",SEMIO_BUILD_GRAPH_PATH:process.env.SEMIO_PROOF_CHILD_GRAPH_PATH,SEMIO_BUILD_GRAPH_DIGEST:process.env.SEMIO_PROOF_CHILD_GRAPH_DIGEST},stdout:"inherit",stderr:"inherit"});
 process.exitCode=await child.exited;
});`}`;
  await writeFile(join(root,"src/app/📜️script.ts"),body);
 }
 if(cacheSelection){
  const decoys=join(root,"inventory-decoy");
  await mkdir(decoys);
  for(let offset=0;offset<8200;offset+=128)await Promise.all(Array.from({length:Math.min(128,8200-offset)},(_,index)=>writeFile(join(decoys,String(offset+index)+".irrelevant"),"decoy")));
  for(const owner of owners){
   await writeFile(join(root,owner.root,"input.sel"),owner.name+" initial");
   await writeFile(join(root,owner.root,"📜️script.ts"),`import{appendFileSync,readFileSync,writeFileSync}from"node:fs";
const name=${JSON.stringify(owner.name)};
const value=readFileSync("input.sel","utf8");
writeFileSync("result.txt",value);
appendFileSync(process.env.SEMIO_NATIVE_TASK_PROOF_TRACE!,JSON.stringify({name,value})+"\n");
`);
  }
 }
 const receipt=join(root,".cache/watch-child.json");
 const code=`const fs=require("node:fs");fs.writeFileSync(process.argv[1],JSON.stringify({pid:process.pid,args:process.argv.slice(2),files:JSON.parse(process.env.SEMIO_BUILD_CHANGED_FILES),projects:JSON.parse(process.env.SEMIO_BUILD_CHANGED_PROJECTS)}));setInterval(()=>{},100)`;
 const literal=["space separated","--lang=de","","ß"],request=singleRun
  ?["--tool=semio","run","app:probe","--parallel=1",...cacheSelection?[]:["--skip-cache"],"--skip-remote-cache","--",...literal]
  :["--tool=semio","watch","--projects=app","--",process.execPath,"-e",code,"--",receipt,...literal];
 const selection=buildInvocationGraphSelectionV1(request.slice(1));
 const ownerImage=await closeBuildOwnerAdmissionV1(selection,registry,async owner=>{
  const files=singleRun?[owner.manifest,join(owner.root,"📜️script.ts")]:[owner.manifest];
  return {project:projects[owner.name],files,observedFiles:files,dependencies:singleRun&&owner.name==="app"?["app-other"]:[]};
 });
 const graph=readBuildGraphV1({version:1,projects,dependencies:singleRun?[{source:"app",target:"app-other"}]:[],admission:{selection,registry:digest(registry),closure:digest(ownerImage)}});
 let childPin:{path:string;digest:string}|undefined;
 if(delegation&&!stockParent){
  const childRequest=["run","app-other:probe"],childSelection=buildInvocationGraphSelectionV1(childRequest);
  const childOwnerImage=await closeBuildOwnerAdmissionV1(childSelection,registry,async owner=>{
   const files=[owner.manifest,join(owner.root,"📜️script.ts")];
   return {project:projects[owner.name],files,observedFiles:files,dependencies:owner.name==="app"?["app-other"]:[]};
  });
  const childGraph=readBuildGraphV1({version:1,projects,dependencies:[{source:"app",target:"app-other"}],admission:{selection:childSelection,registry:digest(registry),closure:digest(childOwnerImage)}});
  await workspace.invoke(async original=>{
   const phase=createIssuedResourceControlV1(original,"delegated-child:private-graph-publication",0);
   await withRepositoryBuildGraphArtifactV1(root,childGraph,original,phase,async pin=>{childPin={...pin};});
  },{owner:"delegated-child-fixture",maximumElapsedMilliseconds:100000,arguments:childRequest});
  if(!childPin)throw Error("Issued child-selected graph pin required");
 }
 await workspace.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"watch:private-graph-publication",0);
  await withRepositoryBuildGraphArtifactV1(root,graph,original,phase,async pin=>{
   const env={...envBase,SEMIO_BUILD_REUSE_GRAPH:"true",SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest};
   if(singleRun){
    const trace=join(root,".cache/dashboard-run-child-2.jsonl");
    if(cacheSelection){
     const retained=process.env.SEMIO_PROOF_RETAINED_REPO;
     expect(retained).toBeDefined();
     const execute=async(repo:string,language:"en"|"de")=>{
      const child=Bun.spawn([repo,"--repo",root,`--lang=${language}`,...request],{cwd:root,env:{...env,SEMIO_BUILD_MODE:"prototype",SEMIO_NATIVE_TASK_PROOF_TRACE:trace},stdout:"pipe",stderr:"pipe"});
      const timer=setTimeout(()=>child.kill("SIGINT"),90000);
      const [status,out,err]=await Promise.all([child.exited,child.stdout.text(),child.stderr.text()]).finally(()=>clearTimeout(timer));
      expect(status,out+"\n"+err).toBe(0);
      return out+"\n"+err;
     };
     const reports:string[]=[];
     try{
      const before=await execute(retained!,"en");reports.push(before);
      const originalTrace=await readFile(trace,"utf8");
      expect(before).toContain("[semio] executed app:probe");
      expect(before).not.toContain("build:semio:native-cache-selection");
      expect(originalTrace.trim().split("\n").map(line=>JSON.parse(line).name)).toEqual(["app-other","app"]);
      for(const owner of owners)await rm(join(root,owner.root,"result.txt"));
      const same=await execute(binary,"de");reports.push(same);
      expect(same).toContain("build:semio:native-cache-selection");
      for(const owner of owners){
       expect(same).toContain(`[semio] restored ${owner.name}:probe`);
       expect(await readFile(join(root,owner.root,"result.txt"),"utf8")).toBe(owner.name+" initial");
      }
      expect(await readFile(trace,"utf8")).toBe(originalTrace);
      await writeFile(join(root,"src/app/input.sel"),"app changed");
      const changed=await execute(binary,"en");reports.push(changed);
      expect(changed).toContain("build:semio:native-cache-selection");
      expect(changed).toContain("[semio] executed app:probe");
      expect(await readFile(join(root,"src/app/result.txt"),"utf8")).toBe("app changed");
      expect((await readFile(trace,"utf8")).trim().split("\n").map(line=>JSON.parse(line).value)).toContain("app changed");
     }finally{
      await writeFile(new URL("./🗑️generated/routes/semio-selection-public.log",import.meta.url),reports.join("\n----\n"));
     }
     return;
    }

    if(delegation){
     const child=Bun.spawn([binary,"--repo",root,"--lang=en",...request],{cwd:root,env:{...env,SEMIO_NATIVE_TASK_PROOF_TRACE:trace,...childPin?{SEMIO_PROOF_CHILD_GRAPH_PATH:childPin.path,SEMIO_PROOF_CHILD_GRAPH_DIGEST:childPin.digest}:{}},stdout:"pipe",stderr:"pipe"});
     const [status,out,err]=await Promise.all([child.exited,child.stdout.text(),child.stderr.text()]);
     await writeFile(new URL("./🗑️generated/delegated-original-public.log",import.meta.url),out+"\n"+err);
     process.stderr.write(err.slice(-6000));process.stdout.write(out.slice(-2000));
     expect(status,`public command exit ${status}; see delegated-original-public.log`).toBe(0);
     expect(out+err).toContain("orchestration.native-reachability");
     if(stockParent)expect(out+err).toContain("build:nested-selection");
     const rows=(await readFile(trace,"utf8")).trim().split("\n").map(line=>JSON.parse(line));
     expect(rows[0].kind).toBe("parent-grant");
     expect(rows[0].capabilities.tool).toBe("semio");
     expect(rows[1]).toMatchObject({name:"app-other",target:"probe",cwd:"src/app-other",taskEnv:"app-other"});
     console.log("delegated-original-grant "+JSON.stringify(rows[0]));
     console.log("delegated-observed-child "+JSON.stringify(rows[1]));
     return;
    }
    if(process.env.SEMIO_PROOF_DASHBOARD_PRECHECK==="1"){
     const child=Bun.spawn([binary,"--repo",root,"--lang=en",...request],{cwd:root,env:{...env,SEMIO_NATIVE_TASK_PROOF_TRACE:trace},stdout:"pipe",stderr:"pipe"});
     const timer=setTimeout(()=>child.kill("SIGINT"),90000);
     const [status,out,err]=await Promise.all([child.exited,child.stdout.text(),child.stderr.text()]).finally(()=>clearTimeout(timer));
     expect(status,out+"\n"+err).toBe(0);
     const observed=(await readFile(trace,"utf8")).trim().split("\n").map(line=>JSON.parse(line).name);
     expect(observed).toEqual(["app-other","app"]);
     console.log("dashboard-precheck "+JSON.stringify({root,graph:pin.digest,observed}));
     return;
    }
    const standalone=process.env.SEMIO_PROOF_DASHBOARD!;
    const projectPath=join(root,"📋️project.json"),project=JSON.parse(await readFile(projectPath,"utf8"));
    project.metadata={semio:{dashboard:{tools:[{id:"captured-run",verb:"run",command:[binary,"--repo",root,"--lang=en",...request],env:{SEMIO_BUILD_REUSE_GRAPH:"true",SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest,SEMIO_NATIVE_TASK_PROOF_TRACE:trace,...process.env.SEMIO_PROOF_HOLD_BODY?{SEMIO_NATIVE_TASK_PROOF_HOLD:"1"}:{},SEMIO_MACHINE_STATE_DIRECTORY:join(root,".cache"),SEMIO_RUNTIME_CACHE:runtimeCache,SEMIO_OFFLOAD:"never",SEMIO_REPO_CHANGES:"off"}}]}}};
    await writeFile(projectPath,JSON.stringify(project));
    const dashEnv={...env,SEMIO_DASHBOARD_RUNTIME_DIR:join(root,".cache/dash"),SEMIO_DASHBOARD_CONFIG:join(root,".cache/dashboard-preferences.jsonl")};
    const listing=Bun.spawnSync([standalone,"commands","captured-run","--json","--root",root],{cwd:root,env:dashEnv,stdout:"pipe",stderr:"pipe",timeout:15000});
    if(listing.exitCode!==0)throw Error("Dashboard command listing failed: "+listing.stderr.toString());
    console.log("dashboard-command-list "+listing.stdout.toString());
    if(process.env.SEMIO_PROOF_DASHBOARD_PTY){
     const list=()=>{const r=Bun.spawnSync([standalone,"tasks","--json","--root",root],{cwd:root,env:dashEnv,stdout:"pipe",stderr:"pipe",timeout:15000});if(r.exitCode!==0)throw Error("Dashboard task receipt unavailable: "+r.stderr.toString());return JSON.parse(r.stdout.toString()) as any[];};
     const previous=new Set(list().map(row=>row.session));
     const replayEvidence=process.env.SEMIO_PROOF_DASHBOARD_REPLAY_EVIDENCE;
     const journey:unknown[]=[];
     const replaySessions:string[]=[];
     const dashboard=(...args:string[])=>{
      const child=Bun.spawnSync([standalone,...args,"--root",root],{cwd:root,env:dashEnv,stdout:"pipe",stderr:"pipe",timeout:15000});
      if(child.exitCode!==0)throw Error(child.stderr.toString());
      return child.stdout.toString();
     };
     let primaryFailure:unknown;
     try{for(const language of (process.env.SEMIO_PROOF_DASHBOARD_LANGS??"en,de").split(",")){
      await writeFile(trace,"");
      await rm(trace+".pids",{force:true});await rm(trace+".late",{force:true});
      const hold=!!process.env.SEMIO_PROOF_HOLD_BODY;
      const args=hold?["--exact","integrated_reconnect","--nocapture"]:[standalone,root,language];
      const pty=Bun.spawn([process.env.SEMIO_PROOF_DASHBOARD_PTY,...args],{cwd:root,env:{...dashEnv,SEMIO_REAL_TASK_ROOT:root,SEMIO_REAL_TASK_LANGUAGE:language},stdout:"pipe",stderr:"pipe"});
      const timer=setTimeout(()=>pty.kill("SIGINT"),ptyWaitMs);
      try{
       const [status,out,err]=await Promise.all([pty.exited,pty.stdout.text(),pty.stderr.text()]);
       console.log(out);if(err)process.stderr.write(err);
       if(status!==0&&process.env.SEMIO_PROOF_DASHBOARD_FAILURE_EVIDENCE){
        const evidence=process.env.SEMIO_PROOF_DASHBOARD_FAILURE_EVIDENCE,records=list(),tasks=records.filter(row=>row.commandId==="tool:watch-fixture/captured-run"&&!previous.has(row.session));
        await mkdir(evidence,{recursive:true});
        const endpoint=await readFile(join(root,".🧬semio/🦑️repo/⚡️cache/🎛️dashboard/daemon.endpoint"),"utf8").catch(()=>"");
        const logs=tasks.map(row=>{const p=Bun.spawnSync([standalone,"logs",row.session,"--root",root,"--raw"],{cwd:root,env:dashEnv,stdout:"pipe",stderr:"pipe",timeout:15000});return {session:row.session,exit:p.exitCode,stdout:p.stdout.toString(),stderr:p.stderr.toString()};});
        await writeFile(join(evidence,language+".json"),JSON.stringify({root,language,status,ptyOut:out,ptyErr:err,endpoint,records,tasks,logs,command:project.metadata.semio.dashboard.tools[0].command},null,2));
       }
       expect(status,out+"\n"+err).toBe(0);
       const queued=process.env.SEMIO_PROOF_CANCEL_QUEUED==="1";
       const lines=(await readFile(trace,"utf8")).trim().split("\n").filter(Boolean).map(line=>JSON.parse(line));
       expect(lines).toEqual(queued?[]:[
        {name:"app-other",target:"probe",args:["probe","app-other"],cwd:"src/app-other",taskEnv:"app-other"},
        {name:"app",target:"probe",args:["probe","app",...literal],cwd:"src/app",taskEnv:"app"},
       ]);
       let receipt:any;
       for(let i=0;i<100;i++){receipt=list().find(row=>row.commandId==="tool:watch-fixture/captured-run"&&!previous.has(row.session)&&row.status==="exited");if(receipt)break;await Bun.sleep(200);}
       expect(receipt).toBeDefined();if(hold){expect(receipt.code).not.toBe(0);const pids=JSON.parse(await readFile(trace+".pids","utf8"));await Bun.sleep(21000);for(const pid of [pids.parent,pids.child])expect(()=>process.kill(pid,0)).toThrow();expect(await lstat(trace+".late").then(()=>true,()=>false)).toBe(false);}else if(queued){expect(receipt.code).not.toBe(0);expect(()=>process.kill(receipt.pid,0)).toThrow();}else expect(receipt.code).toBe(0);previous.add(receipt.session);
       console.log("dashboard-task-receipt "+JSON.stringify(receipt));
       if(replayEvidence){
        const matching=list().filter(row=>row.commandId==="tool:watch-fixture/captured-run");
        expect(matching.map(row=>row.session).sort()).toEqual([...replaySessions,receipt.session].sort());
        expect(receipt.code).toBe(130);
        const pids=JSON.parse(await readFile(trace+".pids","utf8"));
        replaySessions.push(receipt.session);
        journey.push({language,receipt,pids,trace:lines});
       }
      }finally{
       clearTimeout(timer);
       for(const row of list().filter(row=>row.commandId==="tool:watch-fixture/captured-run"&&!previous.has(row.session)&&row.status!=="exited")){
        const stopped=Bun.spawnSync([standalone,"stop",row.session,"--root",root],{cwd:root,env:dashEnv,stdout:"pipe",stderr:"pipe",timeout:15000});
        if(stopped.exitCode!==0)throw Error("Own dashboard task stop failed: "+stopped.stderr.toString());
       }
      }
     }
     if(replayEvidence){
      const retained=()=>({receipts:list().filter(row=>replaySessions.includes(row.session)).sort((a,b)=>a.session.localeCompare(b.session)),
       logs:replaySessions.map(session=>dashboard("logs",session,"--raw"))});
      const online=retained();
      expect(online.receipts).toHaveLength(replaySessions.length);
      for(const output of online.logs){expect(output).toContain("real child ready for cancellation");expect(output).toContain("body stdout app:probe");}
      dashboard("daemon","stop");
      const offline=retained();
      expect(offline).toEqual(online);
      dashboard("daemon","start");
      const restarted=retained();
      expect(restarted).toEqual(online);
      await writeFile(replayEvidence,JSON.stringify({root,sourceDigest:physicalWitness,graphDigest:pin.digest,journey,online,offline,restarted},null,2)+"\n");
     }
     }catch(error){primaryFailure=error;throw error;}finally{
      try{if(list().every(row=>row.status==="exited")){
       const stopped=Bun.spawnSync([standalone,"daemon","stop","--root",root],{cwd:root,env:dashEnv,stdout:"pipe",stderr:"pipe",timeout:15000});
       if(stopped.exitCode!==0)throw Error("Private dashboard daemon did not stop: "+stopped.stderr.toString());
      }}catch(error){if(primaryFailure!==undefined)throw new AggregateError([primaryFailure,error],"Dashboard task and cleanup both failed",{cause:primaryFailure});throw error;}
     }
     return;
    }
    const child=Bun.spawn([standalone,"run","tool:watch-fixture/captured-run","--root",root,"--raw"],{cwd:root,env:dashEnv,stdout:"pipe",stderr:"pipe"});
    const timer=setTimeout(()=>child.kill("SIGINT"),110000);
    try{
     const [status,out,err]=await Promise.all([child.exited,child.stdout.text(),child.stderr.text()]);
     process.stderr.write(err);
     expect(status,out+"\n"+err).toBe(0);
     expect(out+err).toContain("source.materialized");
     expect(out+err).toContain("run.native-argv.served");
     expect(out+err).toContain("graph.native-execution-plan.served");
     expect(out.match(/body stdout [^\r\n]+/gu)).toEqual(["body stdout app-other:probe","body stdout app:probe"]);
     expect((await readFile(trace,"utf8")).trim().split("\n").map(line=>JSON.parse(line))).toEqual([
      {name:"app-other",target:"probe",args:["probe","app-other"],cwd:"src/app-other",taskEnv:"app-other"},
      {name:"app",target:"probe",args:["probe","app",...literal],cwd:"src/app",taskEnv:"app"},
     ]);
    }finally{clearTimeout(timer);}
    return;
   }
   const child=Bun.spawn([binary,"--repo",root,"--lang=en",...request],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
   const logs=Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text()]);
   try{
    let observed:any;
    for(let i=0;i<120;i++){
     if(child.exitCode!==null)break;
     await writeFile(join(root,"src/app-other/observed.txt"),String(i));
     await writeFile(join(root,"src/app/observed.txt"),String(i));
     await Bun.sleep(350);
     observed=await readFile(receipt,"utf8").then(JSON.parse,()=>undefined);
     if(observed)break;
    }
    child.kill("SIGINT");
    const killer=setTimeout(()=>child.kill("SIGTERM"),10000);
    try{
     const [status,[stdout,stderr]]=await Promise.all([child.exited,logs]);
     process.stderr.write(stderr);
     expect(observed,stderr).toBeDefined();
     expect(status,stderr).toBe(130);
     expect(stdout).toBe("");
     expect(stderr).toContain("watch.native");
     expect(observed.files).toEqual(["src/app/observed.txt"]);
     expect(observed.projects).toEqual(["app"]);
     expect(observed.args).toEqual(literal);
     expect(()=>process.kill(observed.pid,0)).toThrow();
    }finally{clearTimeout(killer);}
   }finally{if(child.exitCode===null){child.kill("SIGTERM");await child.exited;}}
  });
 },{owner:"public-watch-fixture",maximumElapsedMilliseconds:process.env.SEMIO_PROOF_DASHBOARD_PTY?journeyMs:cacheSelection?240000:100000,arguments:request});
},process.env.SEMIO_PROOF_DASHBOARD_PTY?journeyMs+60000:cacheSelection||process.env.SEMIO_PROOF_DELEGATED_ORIGINAL==="1"?300000:150000);
