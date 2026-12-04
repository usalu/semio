import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {copyFile,lstat,mkdir,readFile,writeFile} from "node:fs/promises";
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
const execTool=process.env.SEMIO_PROOF_CAPTURED_EXEC,stockTask=singleRun||execTool!==undefined;

test(execTool?"ordinary captured repo exec executes the admitted projects":singleRun?"ordinary captured repo run executes the Original task and its dependency":"literal repo watch reaches the real registered observer and drains the callback on interrupt",async()=>{
 const workspace=await privateRepositoryWorkspaceV1("graph"),root=workspace.root;
 const projects:Record<string,{name:string;root:string;targets:Record<string,unknown>}>=Object.fromEntries(["app","app-other"].map(name=>[name,{name,root:"src/"+name,targets:{build:{execution:{kind:"noop"}}}}]));
 if(singleRun)for(const project of Object.values(projects))project.targets.probe={
  execution:{kind:"command",cwd:project.root,command:"repo ./📜️script.ts probe",args:[project.name],env:{SEMIO_NATIVE_TASK_PROBE:project.name,SEMIO_NATIVE_TASK_PROOF_UNBOUNDED:"1"}},
  metadata:{semio:{execution:{version:1,kind:"source"}}},...(project.name==="app"?{inputs:["{workspaceRoot}/src/lib/changed file.ts"]}:{}),cache:false,outputs:[],
  dependsOn:project.name==="app"?["app-other:probe"]:[],
 };
 const owners=Object.values(projects).map(project=>({name:project.name,root:project.root,manifest:project.root+"/📋️project.json",packages:[]}));
 const registry=readBuildOwnerRegistryV1({version:1,owners,catalogProviders:[]});
 const sources=new Map<string,Uint8Array>(),localNames=new Set<string>(),externalNames=new Set<string>();
 const excludedDiscoveryPath=".storybook/📖️stories/🧭️coordination/🟦️.ts";
 const packageName=(specifier:string)=>specifier.split("/").slice(0,specifier.startsWith("@")?2:1).join("/");
 for(const entry of [...paths.slice(0,4),...stockTask?[build+"/⌨️command/🏃️task/🟦️.ts"]:[]]){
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
 const runtimeData:string[]=[];
 if(execTool==="default"){
  const policy=JSON.parse(await readFile(join(source,engine,"🔣️.json"),"utf8"));
  const {nxBuildEngineClosureV1}=await from(library+"/🟨️.mjs");
  const {files}=nxBuildEngineClosureV1();
  runtimeData.push(engine+"/🔣️.json",engine+"/🟨️.mjs",library+"/📦️packages/🟦️typescript/📋️executors.json",
   ...["🔣️executor.json","📥️native-caller.json","📥️source.json","🔣️command.json"].map(name=>nxPlugin+"/📤️arguments/🧬️schema/"+name),
   ...policy.semantics.surface,...files);
  const argumentsOwner=library+"/⚡️caching/🚀️bootstrap/🛠️tools/⚙️operations/🟦️.ts";
  await copyFile(join(source,argumentsOwner),join(root,argumentsOwner));
 }
 for(const path of [...paths,...runtimeData]){
  await mkdir(join(root,dirname(path)),{recursive:true});
  if(!await lstat(join(root,path)).then(()=>true,()=>false))await copyFile(join(source,path),join(root,path));
 }
 const parserManifest=JSON.parse(await readFile(join(source,build,"🚀️bootstrap","📦️parsers","package.json"),"utf8"));
 const locked=Bun.JSONC.parse(await readFile(join(checkout,"bun.lock"),"utf8")) as any;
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
 if(!stockTask||process.env.SEMIO_PROOF_CAPTURED_RUN_REUSE!=="1"){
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
 if(!stockTask&&compiler){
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
 }else if(!stockTask){
  const installed=await findInstalledResidentWatcherV1(checkout,{environment:{...process.env,SEMIO_TOOL_REPO_WATCH:undefined}});
  expect(installed).toBeDefined();
  const toolPath=relative(runtimeCache,installed);
  if(toolPath.split(/[\\/]/u).some(part=>!part||part===".."))throw Error("The verified watcher must be inside the ordinary tools store");
  const copied=join(root,".cache/b/t/m",toolPath);
  await mkdir(dirname(copied),{recursive:true});await copyFile(installed,copied);
 }
 for(const owner of owners){
  await mkdir(join(root,owner.root),{recursive:true});
  await writeFile(join(root,owner.manifest),JSON.stringify(projects[owner.name]));
  await writeFile(join(root,owner.root,"observed.txt"),"start");
  if(singleRun)await copyFile(join(source,"native-task-fixture-body.ts"),join(root,owner.root,"📜️script.ts"));
 }
 const receipt=join(root,".cache/watch-child.json");
 const code=`const fs=require("node:fs");fs.writeFileSync(process.argv[1],JSON.stringify({pid:process.pid,args:process.argv.slice(2),files:JSON.parse(process.env.SEMIO_BUILD_CHANGED_FILES),projects:JSON.parse(process.env.SEMIO_BUILD_CHANGED_PROJECTS)}));setInterval(()=>{},100)`;
 const literal=["space separated","--lang=de","","ß"],commandReceipt="exec-child.json";
 const execCode=`const fs=require("node:fs");fs.writeFileSync(${JSON.stringify(commandReceipt)},JSON.stringify({name:process.env.SEMIO_PROJECT_NAME,root:process.env.SEMIO_PROJECT_ROOT,cwd:process.cwd(),args:process.argv.slice(1)}));console.log("body stdout "+process.env.SEMIO_PROJECT_NAME);`;
 const request=execTool?[...execTool==="default"?[]:[`--tool=${execTool}`],"exec","--projects=app,app-other","--parallel=1","--",process.execPath,"-e",execCode,"--",...literal]:singleRun
  ?["--tool=semio","affected","--targets=probe","--all","--exclude-dependencies","--dry-run"]
  :["--tool=semio","watch","--projects=app","--",process.execPath,"-e",code,"--",receipt,...literal];
 const {parseBuildInvocationV1}=await from(build+"/🧭️invocation/🟦️.ts");
 const selection=buildInvocationGraphSelectionV1(parseBuildInvocationV1(request).args);
 const ownerImage=await closeBuildOwnerAdmissionV1(selection,registry,async owner=>{
  const files=singleRun?[owner.manifest,join(owner.root,"📜️script.ts")]:[owner.manifest];
  return {project:projects[owner.name],files,observedFiles:files,dependencies:singleRun&&owner.name==="app"?["app-other"]:[]};
 });
 const graph=readBuildGraphV1({version:1,projects,dependencies:singleRun?[{source:"app",target:"app-other"}]:[],admission:{selection,registry:digest(registry),closure:digest(ownerImage)}});
 await workspace.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"watch:private-graph-publication",0);
  await withRepositoryBuildGraphArtifactV1(root,graph,original,phase,async pin=>{
   const env={...envBase,SEMIO_BUILD_REUSE_GRAPH:"true",SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest};
   if(execTool){
    const child=Bun.spawn([binary,"--repo",root,`--lang=${process.env.SEMIO_PROOF_EXEC_LANGUAGE??"en"}`,...request],{cwd:root,env:{...env,SEMIO_BUILD_TOOL:undefined},stdout:"pipe",stderr:"pipe"});
    const timer=setTimeout(()=>child.kill("SIGINT"),60000);
    try{
     const [status,out,err]=await Promise.all([child.exited,child.stdout.text(),child.stderr.text()]);
     process.stderr.write(err);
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
    const cases=[
     {id:"all",args:["--all"],selected:["app:probe","app-other:probe"]},
     {id:"files",args:["--files=src/app/observed.txt"],selected:["app:probe"]},
     {id:"projects-all",args:["--all","--projects=app"],refused:true},
     {id:"short-files",args:["--files=src/app/observed.txt","-p","app"],refused:true},
     {id:"files-execute-literal",args:["--files=src/app/observed.txt"],execute:true},
     {id:"git-read-only",args:[],git:true,selected:["app:probe"]},
    ];
    const {selectBuildTasksV1}=await from(build+"/🧭️selection/🟦️.ts");
    for(const row of cases)for(const language of ["en","de"]){
     const args=["--tool=semio","affected","--targets=probe",...row.args,"--exclude-dependencies",...row.execute?["--skip-cache","--skip-remote-cache","--","space separated","--lang=de","","ß"]:["--dry-run"]];
     const trace=join(root,".cache/affected-execution-trace.jsonl");if(row.execute)await writeFile(trace,"");
     const child=Bun.spawn([binary,"--repo",root,`--lang=${language}`,...args],{cwd:root,env:{...env,SEMIO_NATIVE_TASK_PROOF_TRACE:trace,...row.git?{GIT_DIR:"/Volumes/semio-input-proof/n/r/ri.r58mK/.cache/fixture-git",GIT_WORK_TREE:"/Volumes/semio-input-proof/n/r/ri.r58mK"}:{}},stdout:"pipe",stderr:"pipe"});
     const timer=setTimeout(()=>child.kill("SIGINT"),45000);
     try{
      const [status,out,err]=await Promise.all([child.exited,child.stdout.text(),child.stderr.text()]);
      console.log(JSON.stringify({id:row.id,language,status,stdout:out,stderr:err}));
      if(row.refused){expect(status).toBe(1);expect(out).toBe("");expect(err).toContain("Affected cannot be narrowed with --projects");expect(err).not.toContain("affected.native-argv.served");}
      else if(row.execute){expect(status,err).toBe(0);if(process.env.SEMIO_EXPECT_AFFECTED_NATIVE_ARGV==="1")expect(err).toContain("affected.native-argv.served");expect(out).toContain("body stdout app:probe");expect((await readFile(trace,"utf8")).trim().split("\n").map(line=>JSON.parse(line))).toEqual([{name:"app",target:"probe",args:["probe","app","space separated","--lang=de","","ß"],cwd:"src/app",taskEnv:"app"}]);}
      else{expect(status,err).toBe(0);if(process.env.SEMIO_EXPECT_AFFECTED_NATIVE_ARGV==="1")expect(err).toContain("affected.native-argv.served");const result=JSON.parse(out),reference=await selectBuildTasksV1(root,graph,args.slice(1),original,undefined,row.git?()=>["src/lib/changed file.ts"]:undefined);expect(result.selected.map((name:string)=>name.split(":").slice(0,2).join(":"))).toEqual(reference.tasks.map((name:string)=>name.split(":").slice(0,2).join(":")));expect(reference.tasks).toEqual(row.selected);}
     }finally{clearTimeout(timer);}
    }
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
 },{owner:"public-watch-fixture",maximumElapsedMilliseconds:100000,arguments:request});
},150000);
