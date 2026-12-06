import {expect,test} from "bun:test";
import {copyFile,link,mkdir,readFile,writeFile,symlink,readdir,lstat,realpath,unlink} from "node:fs/promises";
import {delimiter,join,dirname,relative,resolve} from "node:path";
import {pathToFileURL, fileURLToPath} from "node:url";
import {createHash} from "node:crypto";
import {deflateSync} from "node:zlib";

const mode=process.env.SEMIO_PROOF_RUN_MANY;
if((mode==="1"||mode==="split-prepare"||mode==="split-plan")&&process.env.SEMIO_NATIVE_STORAGE_BACKEND==="directory-partition"&&process.env.SEMIO_PRIVATE_REPOSITORY_PARENT){
 const {runSplitFixture}=await import("./verify-run-many-receipt.ts");
 test("public native inputs and split run-many producer receipts",()=>runSplitFixture(fileURLToPath(import.meta.url),mode==="1"?"execute":mode==="split-plan"?"plan":"prepare"),260000);
}else{
const source=resolve(process.env.SEMIO_QUALIFICATION_SOURCE_CUT??process.cwd()),library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const runtimeCache=process.env.SEMIO_RUNTIME_CACHE??join(process.cwd(),".cache/b/t/m");
const from=(path:string)=>import(pathToFileURL(join(source,path)).href);
const {privateRepositoryWorkspaceV1}=await from(library+"/🧪️testing/🧫️private-repository/🟦️.ts");
const {withRepositoryBuildGraphArtifactV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/🟦️.ts");
const {neutralBuildTargetV1,readBuildGraphV1}=await from(library+"/🏗️build/🕸️graph/🟦️.ts");
const {buildInvocationGraphSelectionV1,closeBuildOwnerAdmissionV1,readBuildOwnerRegistryV1}=await from(library+"/🏗️build/🕸️graph/🚪️admission/🟦️.ts");
const {createIssuedResourceControlV1}=await from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const sourceFixture=JSON.parse(await readFile(join(source,library,"🏗️build/🧮️task-model/📥️declared-inputs/🧪️tests/🔣️.json"),"utf8"));
const ingressFixture=JSON.parse(await readFile(join(dirname(fileURLToPath(import.meta.url)),"public-inputs-ingress.json"),"utf8"));
const {parseBuildInvocationV1,resolveBuildInvocationV1}=await from(library+"/🏗️build/🧭️invocation/🟦️.ts");
sourceFixture.graph.projects.app.targets.build.dependsOn=["lib:build"];
sourceFixture.graph.projects.app.targets.test={execution:{kind:"noop"},dependsOn:["app:build"]};
if(process.env.SEMIO_PROOF_PINNED_RUN==="1")sourceFixture.graph.projects.app.targets["mode-check"]={
 execution:{kind:"noop"},defaultConfiguration:"release",configurations:{prototype:{execution:{}},release:{execution:{}}},dependsOn:["app:build"],
};

sourceFixture.graph.projects.app.targets["loop-a"]={execution:{kind:"noop"},dependsOn:["loop-b"]};
sourceFixture.graph.projects.app.targets["loop-b"]={execution:{kind:"noop"},dependsOn:["loop-a"]};
sourceFixture.graph.projects.lib.targets.build={execution:{kind:"noop"},dependsOn:["leaf:build"]};
sourceFixture.graph.projects.leaf.root="src/leaf";
const task=(owner:string,command:string,args:string[],dependsOn:string[]=[])=>({
 execution:{kind:"command",cwd:`src/${owner}`,command:`repo ./📜️script.ts ${command}`,args,env:{SEMIO_NATIVE_TASK_PROBE:owner}},
 metadata:{semio:{execution:{version:1,kind:"source"}}},cache:false,outputs:[],dependsOn,
});
sourceFixture.graph.projects.leaf.targets.execute=task("leaf","probe",["dependency"]);
sourceFixture.graph.projects.app.targets.execute=task("app","probe",["default"],["leaf:execute"]);
sourceFixture.graph.projects.app.targets.failure=task("app","fail",[]);
sourceFixture.graph.projects.app.targets.cancel=task("app","cancel",[]);
sourceFixture.graph.projects.leaf.targets.cache={...task("leaf","cache-input",[]),cache:true,inputs:["{projectRoot}/observed.txt","{projectRoot}/cache-inputs/*.txt"],outputs:["{projectRoot}/leaf-result.txt"]};
sourceFixture.graph.projects.app.targets.cache={...task("app","probe",[],["leaf:cache"]),cache:true,inputs:[]};
const registryRelative="🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json";
const registry=await readFile(join(source,registryRelative));
const testPolicy=library+"/🏗️build/🔬️test-file/🔣️.json";
const entry=JSON.parse(registry.toString()).implementation.entries.build.script as string;
const artifacts=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated");
const executableSuffix=process.platform==="win32"?".exe":"";
const gate=process.env.SEMIO_PROOF_NATIVE_REPO??join(artifacts,"input-stage","repo"+executableSuffix);
const retained=process.env.SEMIO_PROOF_RETAINED_REPO??join(artifacts,"input-stage","repo-build"+executableSuffix);
const repo=await privateRepositoryWorkspaceV1("graph");

async function materialize(root:string,lightweight=false){
 const workspaces:string[]=[];
 if(process.env.SEMIO_PROOF_PINNED_GRAPH_KERNEL==="1"){
  const sourceRoot=process.env.SEMIO_PROOF_KERNEL_SOURCE??source;
  const {captureNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1}=await from(library+"/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts");
  const pinned=library+"/🏗️build/⌨️command/🔎️graph-query/🧷️pinned/🟦️.ts",hasPinned=await Bun.file(join(sourceRoot,pinned)).exists();
  const starts=[library+"/🏗️build/📜️script.ts",hasPinned?pinned:library+(sourceRoot===source?"/🏗️build/⌨️command/🔎️graph-query/🚪️current/🟦️.ts":"/🏗️build/⌨️command/⚙️runtime/🟦️.ts")];
  if(process.env.SEMIO_PROOF_PINNED_GRAPH_GENERAL==="1")starts.push(library+"/🏗️build/⌨️command/⚙️runtime/🟦️.ts");
  const inventoryRoot=process.env.SEMIO_PROOF_RELEASE_SOURCE_INVENTORY;
  const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
  let sealed:Map<string,string>|undefined;
  if(inventoryRoot){
   if(sourceRoot!==source)throw Error("Use one sealed fixture source root");
   const receipt=JSON.parse(await readFile(join(source,".snapshot.json"),"utf8"));
   const rows=await readFile(join(source,".snapshot.rows"));
   if(receipt.origin!==inventoryRoot||digest(rows)!==receipt.digest)throw Error("Exact sealed fixture source required");
   sealed=new Map();
   for(const line of rows.toString("utf8").split("\n")){
    const [kind,path,sha]=line.split("\t");
    if(kind==="f"&&path&&sha)sealed.set(path,sha);
   }
  }
  const files=new Map<string,Uint8Array>();
  const extra=new Set<string>();
  const excluded=new Set<string>();
  for(const entry of starts){
   const closed=await captureNxAuthorizerSourcesV1(inventoryRoot??sourceRoot,entry,AbortSignal.timeout(60000),{installed:true});
   for(const [path,bytes] of nxAuthorizerCapturedBytesV1(closed)){
    if(path.startsWith("node_modules/")||files.has(path))continue;
    if(path.split("/").some(part=>!part||part==="."||part===".."))throw Error("Checkout-relative fixture source required");
    if(!sealed){files.set(path,bytes);continue;}
    const expected=sealed.get(path);
    if(expected){
     const retained=await readFile(join(source,path));
     if(digest(retained)!==expected)throw Error("Sealed fixture material changed: "+path);
     files.set(path,retained);
    }else{
     if(!path.startsWith(".storybook/")||process.env.SEMIO_PROOF_STRICT_SEALED==="1"){excluded.add(path);continue;}
     files.set(path,bytes);
     extra.add(path);
    }
   }
  }
  if(sealed)console.log(JSON.stringify({exactReleaseFixtureFiles:files.size-extra.size,storybookInventoryFiles:extra.size,excludedLiveOnlySources:[...excluded].sort()}));
  for(const [path,bytes] of files){
   if(path.split("/").some(part=>!part||part==="."||part==="..")||path.startsWith(".cache/"))continue;
   const parts=path.split("/");
   for(let index=1;index<parts.length;index++){
    const directory=join(root,...parts.slice(0,index));
    const status=await lstat(directory).catch((error:NodeJS.ErrnoException)=>{if(error.code!=="ENOENT")throw error;});
    if(status&&!status.isDirectory())throw Error("Expected physical fixture directory: "+directory);
    if(!status)await mkdir(directory);
   }
   const pathInFixture=join(root,path);
   const present=await lstat(pathInFixture).catch((error:NodeJS.ErrnoException)=>{if(error.code!=="ENOENT")throw error;});
   if(present&&!present.isFile())throw Error("Expected physical fixture source: "+pathInFixture);
   if(!present||!Buffer.from(bytes).equals(await readFile(pathInFixture)))await writeFile(pathInFixture,bytes);
   if(process.env.SEMIO_PROOF_PINNED_GRAPH_GENERAL==="1"&&path.endsWith("/package.json")){
    const record=JSON.parse(new TextDecoder().decode(bytes));
    if(typeof record.name==="string"&&record.name.startsWith("@semio-tech/"))workspaces.push(path.slice(0,-"/package.json".length));
   }
  }
  const modules=join(root,"node_modules"), installed=join(source,"node_modules");
  await mkdir(modules);
  const linkPackage=async(name:string)=>{
   const actual=await realpath(join(installed,name)),local=relative(inventoryRoot??source,actual);
   const privatePackage=!local.startsWith("../")&&!local.startsWith(".cache/")&&!local.startsWith("/");
   const copied=privatePackage&&await lstat(join(root,local)).then(status=>status.isDirectory(),()=>false);
   await symlink(copied?join(root,local):actual,join(modules,name));
  };
  for(const name of await readdir(installed)){
   if(name.startsWith("."))continue;
   if(!name.startsWith("@")){await linkPackage(name);continue;}
   await mkdir(join(modules,name));
   for(const packageName of await readdir(join(installed,name)))await linkPackage(name+"/"+packageName);
  }
  console.log(JSON.stringify({physicalFixtureFiles:files.size}));
 }
 const dependencyLaw=library+"/🏗️build/🧬️schema/📥️dependencies.json",dependencyProof=process.env.SEMIO_PROOF_DEPENDENCY_INGRESS==="1";
 const ingressLaw=library+"/🏗️build/📥️inputs/⌨️command/ingress.json",ingressSource=process.env.SEMIO_PROOF_INPUTS_CONTRACT;
 const storageLaw="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧬️schema/🔣️.json";
 const manyLaws=["SEMIO_PROOF_PINNED_RUN_MANY","SEMIO_PROOF_PINNED_AFFECTED","SEMIO_PROOF_PINNED_RUN"].some(name=>process.env[name]==="1")?[library+"/🏗️build/🧭️selection/🏃️run-many/🧬️schema/🔣️.json",library+"/🏗️build/🧬️schema/🚪️admission.json",library+"/🏗️build/📊️reporting/🧬️schema/🔣️.json",library+"/🏗️build/📊️reporting/🔣️policy.json",...process.env.SEMIO_PROOF_PINNED_RUN==="1"?[library+"/🏗️build/🧬️schema/📋️project/🔣️.json"]:[]]:[];
 const pinnedCatalogueProof=process.env.SEMIO_PROOF_PINNED_CATALOGUE_COMPARATOR!==undefined||process.env.SEMIO_PROOF_PINNED_PROJECT_COMPARATOR!==undefined||process.env.SEMIO_PROOF_PINNED_GRAPH_COMPARATOR!==undefined;
 const graphRecords=library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph";
 const pinnedWorkerLaw=library+"/🏗️build/🕸️graph/🕰️generations/📖️documents/📡️worker/🔣️.json";
 const pinnedCatalogueLaws=pinnedCatalogueProof?[ingressLaw,storageLaw,graphRecords+"/🔣️policy.json",graphRecords+"/📇️records/🧬️schema/🔣️manifest.json",pinnedWorkerLaw]:[];
 if(process.env.SEMIO_PROOF_PINNED_PROJECT_COMPARATOR)pinnedCatalogueLaws.push(library+"/🏗️build/🧬️schema/🚪️admission.json");
 if(process.env.SEMIO_PROOF_PINNED_GRAPH_REPORT)pinnedCatalogueLaws.push(library+"/🏗️build/📊️reporting/🧬️schema/🔣️.json",library+"/🏗️build/📊️reporting/🔣️policy.json");
 const paths=[registryRelative,entry,testPolicy,...dependencyProof?[dependencyLaw]:[],...ingressSource?[ingressLaw,storageLaw]:[],...manyLaws,...pinnedCatalogueLaws].map(path=>path.split("/")),records=new Map<string,Set<string>>();
 for(const path of paths)for(let length=1;length<path.length;length++){
  const key=path.slice(0,length).join("/");
  (records.get(key)??records.set(key,new Set()).get(key)!).add(path[length]!);
 }
 for(const [key,omitted] of records){
  const directory=join(root,key),original=join(source,key);
  await mkdir(directory,{recursive:true});
  for(const name of await readdir(original)){
   if(omitted.has(name))continue;
   const link=join(directory,name);
   if(await lstat(link).then(()=>true,()=>false))continue;
   await symlink(join(original,name),link);
  }
 }
 const workerCut=process.env.SEMIO_PROOF_PINNED_GRAPH_CONTRACT_CUT;
 for(const path of pinnedCatalogueLaws)await writeFile(join(root,path),await readFile(path===pinnedWorkerLaw&&process.env.SEMIO_PROOF_PINNED_GRAPH_CONTRACT_FILE?process.env.SEMIO_PROOF_PINNED_GRAPH_CONTRACT_FILE:join(path===pinnedWorkerLaw&&workerCut?workerCut:source,path)));
 const door=join(dirname(fileURLToPath(import.meta.url)),"input-fixture-door.ts");
 await writeFile(join(root,entry),`import ${JSON.stringify(pathToFileURL(door).href)};\n`);
 await writeFile(join(root,registryRelative),registry);
 if(dependencyProof)await writeFile(join(root,dependencyLaw),await readFile(join(source,dependencyLaw)),{flag:"wx"});
 if(ingressSource){
  await writeFile(join(root,ingressLaw),await readFile(ingressSource),{flag:"wx"});
  await writeFile(join(root,storageLaw),await readFile(join(source,storageLaw)),{flag:"wx"});
 }
 for(const [index,law] of manyLaws.entries())await writeFile(join(root,law),await readFile(join(process.env.SEMIO_PROOF_PINNED_MANY_FIXTURES!,`law-${index}.json`)));
 await writeFile(join(root,"package.json"),JSON.stringify({workspaces}));
 const declared:Record<string,string>={};
 if(lightweight){
  await copyFile(join(repo.root,"📋️project.json"),join(root,"📋️project.json"));
  const policy=JSON.parse(await readFile(join(source,testPolicy),"utf8"));
  policy.tables=[{id:"fixture",root:"src",table:"src/suites.json",owner:"fixture",route:"fixture",project:"@fixture/input",launchers:false}];
  policy.affected.scanRoots=["src"];
  await writeFile(join(root,testPolicy),JSON.stringify(policy));
  await mkdir(join(root,"src/app/🧪️tests"),{recursive:true});
  await writeFile(join(root,"src/app/main.ts"),"export const input=1;\n");
  await writeFile(join(root,"src/app/🧪️tests/🟦️.ts"),'import {expect,test} from "bun:test";\nimport {input} from "../main.ts";\ntest("fixture input",()=>expect(input).toBe(1));\n');
  await writeFile(join(root,"src/suites.json"),JSON.stringify({version:1,suites:[{id:"app",budgetMs:300000,typecheck:"none",trees:["app"]}],codeSuites:[],helpers:[]}));
  return declared;
 }
 await writeFile(join(root,"📋️project.json"),JSON.stringify({name:"fixture-workspace",root:".",targets:{}}));
 for(const value of Object.values(sourceFixture.graph.projects)){
  const owner=value as {root:string};
  const directory=join(root,owner.root);
  await mkdir(directory,{recursive:true});
  const path=join(directory,"📋️project.json"),bytes=JSON.stringify(value);
  await writeFile(path,bytes);
  declared[relative(root,path)]=createHash("sha256").update(bytes).digest("hex");
  if(owner.root==="src/app"||owner.root==="src/leaf"){
   const body=join(dirname(fileURLToPath(import.meta.url)),"native-task-fixture-body.ts"),entry=join(directory,"📜️script.ts");
   const program=await readFile(body);
   await writeFile(entry,program);
   declared[relative(root,entry)]=createHash("sha256").update(program).digest("hex");
  }
 }
 return declared;
}

async function materializeGitFacts(root:string,tracked=false){
 const git=join(root,".cache","fixture-git");
 await Promise.all(["objects","refs/heads","info"].map(directory=>mkdir(join(git,directory),{recursive:true})));
 const object=async(type:string,contents:string|Buffer)=>{
  const body=Buffer.from(contents),bytes=Buffer.concat([Buffer.from(`${type} ${body.length}\0`),body]),id=createHash("sha1").update(bytes).digest("hex");
  await mkdir(join(git,"objects",id.slice(0,2)),{recursive:true});
  await writeFile(join(git,"objects",id.slice(0,2),id.slice(2)),deflateSync(bytes));
  return id;
 };
 let tree=await object("tree","");
 if(tracked){
  const before="export const tracked=false;\n", blob=await object("blob",before);
  const withEntry=(mode:string,name:string,id:string)=>object("tree",Buffer.concat([Buffer.from(`${mode} ${name}\0`),Buffer.from(id,"hex")]));
  const app=await withEntry("100644","tracked.ts",blob),src=await withEntry("40000","app",app);
  tree=await withEntry("40000","src",src);
  const path=Buffer.from("src/app/tracked.ts"),entry=Buffer.alloc(Math.ceil((62+path.length+1)/8)*8),header=Buffer.alloc(12);
  header.write("DIRC");
  header.writeUInt32BE(2,4);
  header.writeUInt32BE(1,8);
  entry.writeUInt32BE(0o100644,24);
  entry.writeUInt32BE(Buffer.byteLength(before),36);
  Buffer.from(blob,"hex").copy(entry,40);
  entry.writeUInt16BE(path.length,60);
  path.copy(entry,62);
  const index=Buffer.concat([header,entry]);
  await writeFile(join(git,"index"),Buffer.concat([index,createHash("sha1").update(index).digest()]));
  await writeFile(join(root,"src/app/tracked.ts"),"export const tracked=true;\n");
 }
 const commit=await object("commit",`tree ${tree}\nauthor Fixture <fixture@example.invalid> 1700000000 +0000\ncommitter Fixture <fixture@example.invalid> 1700000000 +0000\n\nEmpty fixture baseline\n`);
 await writeFile(join(git,"HEAD"),"ref: refs/heads/fixture\n");
 await writeFile(join(git,"refs/heads/fixture"),commit+"\n");
 await writeFile(join(git,"config"),"[core]\n\trepositoryformatversion = 0\n\tbare = false\n");
 await writeFile(join(git,"info/exclude"),"/*\n!/src/\n/src/*\n!/src/lib/\n/src/lib/*\n!/src/lib/changed file.ts\n");
 await writeFile(join(root,"src/lib/changed file.ts"),"export const changed=true;\n");
 return git;
}

const projectOnly=process.env.SEMIO_PROOF_PROJECT_ONLY==="1";
const executionTable=process.env.SEMIO_PROOF_NATIVE_EXECUTION_TABLE;

test.skipIf(process.env.SEMIO_PROOF_DEPENDENCY_INGRESS!=="1")("public dependency admission passes literal requests to the selected checkout owner",async()=>{
 const root=repo.root,base={...process.env,SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined};
 await materialize(root);
 const corpus=JSON.parse(await readFile(join(source,library,"🏗️build/🧭️invocation/📥️dependencies/🧪️tests/🔣️.json"),"utf8"));
 for(const row of corpus.cases){
  for(const language of ["en","de"]){
   const env={...base,SEMIO_REPO_PROFILE:"1",SEMIO_PRIVATE_REPOSITORY:root,SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(row.args)};
   const child=Bun.spawn([gate,"--lang="+language,...row.args],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
   const [status,out,err]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
   expect(status,err).toBe(0);
   expect(JSON.parse(out)).toEqual(row.value);
   expect(err).toContain("dependencies.ingress.checked");
   expect(err).toContain("door.runtime");
  }
 }
 const law=join(root,library,"🏗️build/🧬️schema/📥️dependencies.json");
 await writeFile(law,(await readFile(law,"utf8"))+"\n");
 const row=corpus.cases[0],env={...base,SEMIO_REPO_PROFILE:"1",SEMIO_PRIVATE_REPOSITORY:root,SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(row.args)};
 const child=Bun.spawn([gate,"--lang=en",...row.args],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
 const [status,output,errors]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
 expect(status,errors).toBe(0);expect(JSON.parse(output)).toEqual(row.value);
 expect(errors).not.toContain("dependencies.ingress.checked");expect(errors).toContain("door.runtime");
},60000);

test.skipIf(projectOnly)("public native inputs and dry runs consume owned, retained graph publications",async()=>{
 const ingress=process.env.SEMIO_PROOF_INPUTS_INGRESS==="1";
 const pinnedMany=process.env.SEMIO_PROOF_PINNED_RUN_MANY==="1";
 const pinnedAffected=process.env.SEMIO_PROOF_PINNED_AFFECTED==="1";
 const pinnedRun=process.env.SEMIO_PROOF_PINNED_RUN==="1";
 const pinnedTaskPlan=pinnedMany||pinnedAffected||pinnedRun;
 const pinnedIngress=ingress||pinnedTaskPlan;
 const servedMarker=pinnedRun?"run.native-ingress.served":pinnedAffected?"affected.native-ingress.served":pinnedMany?"run-many.native-ingress.served":ingressFixture.parentMarker;

 const custodyProbe=process.env.SEMIO_PROOF_INPUTS_CUSTODY_PROBE==="1";
 const affectedMode=process.env.SEMIO_PROOF_AFFECTED,affectedRead=affectedMode==="read",onlyAffected=affectedRead||affectedMode==="execute",onlyTaskPlan=process.env.SEMIO_PROOF_TASK_PLAN==="1",runManyMode=process.env.SEMIO_PROOF_RUN_MANY,onlyMany=pinnedMany||runManyMode==="1"||runManyMode==="planning"||runManyMode==="execute"||(runManyMode==="publish"||runManyMode==="publish-only"),onlyInputs=ingress||process.env.SEMIO_PROOF_TASK_INPUTS==="1",retainedInputs=onlyInputs&&process.env.SEMIO_PROOF_INPUTS_RETAINED_ONLY==="1";
 const onlySingle=process.env.SEMIO_PROOF_NATIVE_RUN_ARGV==="1";
 const root=repo.root,declared=await materialize(root);
 if(pinnedIngress)await repo.prepare("tools","dependencies","products","diagnostics","nx","rust");
 if(pinnedMany&&process.platform!=="win32"){
  const {withRepositoryCacheStoreV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts");
  await repo.invoke(async original=>{
   const phase=createIssuedResourceControlV1(original,"run-many:diagnostics-proof",0);
   await withRepositoryCacheStoreV1(root,"diagnostics",original,phase,async store=>store.recheck());
  },{owner:"run-many-diagnostics-proof",maximumElapsedMilliseconds:20000,arguments:["run-many","--graph=plan.json"]});
 }

 const git=await materializeGitFacts(root,pinnedAffected);
 const gitIndex=pinnedAffected?await readFile(join(git,"index")):undefined;
 const owners=Object.values(sourceFixture.graph.projects).map(value=>{
  const {name,root}=value as {name:string;root:string};
  return {name,root,manifest:join(root,"📋️project.json"),packages:[]};
 });
 const registry=readBuildOwnerRegistryV1({version:1,owners,catalogProviders:[]});
 const registrySource=JSON.stringify(registry);
 await writeFile(join(root,"📋️build-owners.json"),registrySource);
 const digest=(value:unknown)=>createHash("sha256").update(JSON.stringify(value)).digest("hex");
 const manyMcp=onlyMany?(JSON.parse(await readFile(process.env.SEMIO_PROOF_PINNED_MANY_FIXTURES?join(process.env.SEMIO_PROOF_PINNED_MANY_FIXTURES,"mcp.json"):join(source,library,"../🔌️mcp/🧪️tests/🧫️fixtures/🏗️build-surface.json"),"utf8")).vectors as {id:string;tool:string;argv:string[];arguments:Record<string,unknown>}[]).find(row=>row.id==="run-many-semio-plan"):undefined;
 const onlyExec=process.env.SEMIO_PROOF_EXEC_DRY_RUN==="1";
 const liveExec=process.env.SEMIO_PROOF_EXEC_RUN==="1",cancelExec=liveExec&&process.env.SEMIO_PROOF_EXEC_CANCEL==="1";
 const literalExec=["space separated","--dry-run","","ß","--"],execReceipt="exec-receipt.json";
 const execTool=process.env.SEMIO_PROOF_EXEC_TOOL??"semio";
 const childCode=`require("node:fs").writeFileSync(${JSON.stringify(execReceipt)},JSON.stringify({name:process.env.SEMIO_PROJECT_NAME,root:process.env.SEMIO_PROJECT_ROOT,cwd:process.cwd(),args:process.argv.slice(1)}))`;
 const delayed='setTimeout(()=>require("node:fs").writeFileSync("exec-descendant.json","escaped"),700);';
 const cancelBody=`${childCode};const child=require("node:child_process").spawn(process.execPath,["-e",${JSON.stringify(delayed)}],{stdio:"ignore"});require("node:fs").writeFileSync("exec-descendant.pid",String(child.pid));console.log("exec child ready");setInterval(()=>{},1000);`;
 const examples=liveExec?[{args:["exec",cancelExec?"--projects=app":"--projects=app,leaf","--",process.execPath,"-e",cancelExec?cancelBody:childCode,"--",...literalExec],kind:"exec-run",selected:cancelExec?["app"]:["app","leaf"],tool:execTool}]:onlyExec?["semio","nx","bazel"].flatMap(tool=>[
  {args:["exec","--projects=app,leaf","--dry-run"],kind:"exec",selected:["app","leaf"]},
  {args:["exec","--projects=*","--exclude=lib","--dry-run","--","--projects=lib"],kind:"exec",selected:["app","leaf"]},
  {args:["exec","--projects=app","--graph=exec-proof.json"],kind:"exec-report",selected:["app"]},
 ].map(row=>({...row,tool}))):onlyInputs?[
  ...ingressFixture.targets.map((selected:string)=>({args:["inputs",selected],kind:"inputs",selected,capture:false,error:undefined})),
  ...["app:cycle","app:configured:absent","app:bad-edge"].map(selected=>({args:["inputs",selected],kind:"inputs-refused",selected,capture:false,error:sourceFixture.refusals[selected]??sourceFixture.targetRefusals[selected]})),
 ]:onlySingle?[
  {args:["run","app:build","--dry-run","--","space separated","ä's literal",""],kind:"plan",selected:"app:build"},
  {args:["run","-c","prototype","app:test","--dry-run"],kind:"plan",selected:"app:test"},
 ]:pinnedRun?[
  {args:["run","app:build","--dry-run","--","a b","ä's",""],kind:"plan",selected:"app:build"},
  {args:["run","app:build:release","--exclude-dependencies","--graph=stdout"],kind:"run-isolated",selected:"app:build"},
  {args:["run","app:mode-check","--dry-run"],kind:"run-mode",selected:"app:mode-check"},
 ]:pinnedAffected?[
  {args:["affected","-t","build","--files=src/lib/ä.ts","--dry-run"],kind:"affected",selected:["app:build","leaf:build","lib:build"]},
  {args:["affected","--targets=build","--files=outside.txt","--dry-run"],kind:"affected",selected:[]},
  {args:["affected","--targets=build","--all","--graph=stdout"],kind:"affected",selected:["app:build","leaf:build","lib:build"]},
  {args:["affected","--targets=build","--dry-run"],kind:"affected",selected:["app:build","leaf:build","lib:build"],capture:true},
  {args:["affected","--targets=build","--uncommitted","--dry-run"],kind:"affected",selected:["app:build","leaf:build","lib:build"],capture:true},
  {args:["affected","--targets=build","--untracked","--dry-run"],kind:"affected",selected:["app:build","leaf:build","lib:build"],capture:true},
  {args:["affected","--targets=build","--base=HEAD","--head=HEAD","--dry-run"],kind:"affected",selected:[],capture:true},
 ]:onlyMany?[
  {args:["run-many","-t","build","-p","app,leaf","--dry-run"],kind:"many",selected:["app:build","leaf:build"]},
  {args:manyMcp!.argv,kind:"many-mcp",selected:["app:build","leaf:build"]},
  ...pinnedMany?[
   {args:["run-many","--targets=build","--projects=app,leaf","--configuration=release","--graph=stdout","--","a b","ä's",""],kind:"many-options",selected:["app:build","leaf:build"]},
   ...process.platform==="win32"?[]:[{args:["run-many","--targets=build","--projects=app,leaf","--graph=plan.json"],kind:"many-report",selected:["app:build","leaf:build"]}],
  ]:[],
 ]:[
  {args:["inputs","app:build"],kind:"inputs",selected:"app:build"},
  {args:["run","app:build","--dry-run","--json"],kind:"plan",selected:"app:build"},
  {args:["run","app:test","--dry-run","--json"],kind:"plan",selected:"app:test"},
  {args:["affected","--targets=build","--files=src/lib/ä.ts","--dry-run","--json"],kind:"affected",selected:["app:build","leaf:build","lib:build"]},
  {args:["affected","--targets=build","--dry-run","--json"],kind:"affected",selected:["app:build","leaf:build","lib:build"],capture:true},
  {args:["affected","--targets=build","--files=outside.txt","--dry-run","--json"],kind:"affected",selected:[]},
  {args:["affected","--targets=loop-a","--configuration=prototype","--files=src/app/main.ts","--dry-run","--json"],kind:"cycle",error:"Build task dependency cycle: app:loop-a:prototype -> app:loop-b:prototype -> app:loop-a:prototype"},
 ];
 for(const row of executionTable||onlyAffected||onlyTaskPlan||runManyMode==="execute"||runManyMode==="publish-only"?[]:examples){
  const selectedTool=("tool" in row&&row.tool)||"semio";
  const request=selectedTool==="default"?row.args:[`--tool=${selectedTool}`,...row.args];
  const resolved=resolveBuildInvocationV1(root,parseBuildInvocationV1(request).args);
  const selection=buildInvocationGraphSelectionV1(resolved.args);
  const closure=await closeBuildOwnerAdmissionV1(selection,registry,async (owner:{name:string;manifest:string})=>{
   const project=JSON.parse(await readFile(join(root,owner.manifest),"utf8"));
   const dependencies=[...new Set(sourceFixture.graph.dependencies.filter((edge:{source:string})=>edge.source===owner.name).map((edge:{target:string})=>edge.target))];
   const files=[owner.manifest,join(project.root,"📜️script.ts")].filter(file=>file in declared);
   return {project,files,observedFiles:files,dependencies};
  });
  expect(closure.owners).toContain("app");
  if(!onlyExec&&!liveExec&&!row.kind.startsWith("inputs"))expect(closure.owners.toSorted()).toEqual(row.kind==="run-isolated"?["app"]:["app","leaf","lib"]);
  const graph=readBuildGraphV1({...sourceFixture.graph,admission:{selection,registry:digest(registry),closure:digest(closure)}});
 await repo.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"graph:public-inputs-fixture",0);
  let cancelEnvironment:NodeJS.ProcessEnv|undefined,cancelPin:string|undefined,cancelReport:string|undefined;
  await withRepositoryBuildGraphArtifactV1(root,graph,original,phase,async(pin:{path:string;digest:string},artifactPhase:typeof phase)=>{
   expect(createHash("sha256").update(await readFile(pin.path)).digest("hex")).toBe(pin.digest);
   let ingressEvidence="";
   const environment=(implementation:string)=>({...process.env,SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_ADMITTED_GRAPH_WORKER:undefined,SEMIO_ADMITTED_TASK_INPUTS:undefined,SEMIO_TOOL_REPO:undefined,
      SEMIO_BUILD_REUSE_GRAPH:pinnedIngress?"true":process.env.SEMIO_BUILD_REUSE_GRAPH,
      SEMIO_SCRIPT_PROCESS_INVOCATION:pinnedIngress?undefined:process.env.SEMIO_SCRIPT_PROCESS_INVOCATION,
      SEMIO_SCRIPT_PROCESS_OWNER:pinnedIngress?undefined:process.env.SEMIO_SCRIPT_PROCESS_OWNER,
      SEMIO_RUN_ID:pinnedIngress?undefined:process.env.SEMIO_RUN_ID,
      SEMIO_RUN_DIRECTORY:pinnedIngress?undefined:process.env.SEMIO_RUN_DIRECTORY,
      SEMIO_HOST_CAPACITY_GRANT:pinnedIngress?undefined:process.env.SEMIO_HOST_CAPACITY_GRANT,
      SEMIO_HOST_CAPACITY_PLAN:pinnedIngress?undefined:process.env.SEMIO_HOST_CAPACITY_PLAN,
      SEMIO_PROOF_INPUTS_FORBID_DOOR:pinnedIngress&&implementation==="rust"?"1":undefined,
      SEMIO_REPO_PROFILE:"1",SEMIO_BUILD_SERVICE:"off",SEMIO_PRIVATE_REPOSITORY:root,SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(request),
      GIT_DIR:row.capture?git:undefined,GIT_WORK_TREE:row.capture?root:undefined,GIT_OPTIONAL_LOCKS:row.capture?"0":undefined,
      SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest,SEMIO_INPUTS_OWNER_DECLARATIONS:JSON.stringify(declared),SEMIO_RUNTIME_CACHE:runtimeCache});
   const run=async(executable:string,language:string,implementation:string)=>{
    const env=environment(implementation);
    const started=performance.now();
    const child=Bun.spawn([executable,`--lang=${language}`,...request],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
    const timer=setTimeout(()=>child.kill("SIGTERM"),45000);
    try{
     const readOutput=async()=>{
      if(!cancelExec)return new Response(child.stdout).text();
      let text="",sent=false;
      const decoder=new TextDecoder();
      for await(const bytes of child.stdout){
       text+=decoder.decode(bytes,{stream:true});
       if(!sent&&text.includes("exec child ready")){sent=true;child.kill("SIGINT");}
      }
      expect(sent,text).toBe(true);
      return text+decoder.decode();
     };
     const [code,stdout,stderr]=await Promise.all([child.exited,readOutput(),new Response(child.stderr).text()]);
     if(row.kind==="cycle"){
      expect(code,stderr).toBe(1);
      expect(stdout).toBe("");
      expect(stderr.includes("build:semio:native-dry-run")).toBe(false);
      const refusal=stderr.split("\n").find(line=>line===`error: ${row.error}`);
      expect(refusal,stderr).toBeDefined();
      return refusal;
     }
     if(row.kind==="inputs-refused"){
      expect(code,stderr).toBe(1);
      expect(stdout).toBe("");
      expect(stderr).toContain(row.error);
      if(ingress){
       if(implementation==="rust")ingressEvidence=stderr;
       return row.error;
      }
      expect(stderr.includes("inputs.native-task.refused"),stderr).toBe(implementation==="rust");
      if(process.env.SEMIO_PROOF_PINNED_NATIVE_RECORDS==="1")expect(stderr.includes("inputs.pinned-records.served"),stderr).toBe(implementation==="rust");
      return row.error;
     }
     expect(code,`${request.join(" ")}: ${stdout}\n${stderr}`).toBe(cancelExec?130:0);
     if(row.kind==="exec-run"){
      if(selectedTool==="semio")expect(stderr,stderr).toContain("build:semio:native-task-plan");
      if(process.env.SEMIO_PROOF_NATIVE_EXEC_ARGV==="1")expect(stderr,stderr).toMatch(/graph\.native-exec-argv[^\n]*\texecute/u);
      for(const name of row.selected as string[]){
       const owner="src/"+name,receipt=join(root,owner,execReceipt);
       expect(JSON.parse(await readFile(receipt,"utf8"))).toEqual({name,root:owner,cwd:join(root,owner),args:literalExec});
       await unlink(receipt);
      }
      expect(await Bun.file(join(root,"src/lib",execReceipt)).exists()).toBe(false);
      if(cancelExec){
       await Bun.sleep(900);
       expect(await Bun.file(join(root,"src/app","exec-descendant.json")).exists()).toBe(false);
       const descendant=join(root,"src/app","exec-descendant.pid");
       const pid=Number(await readFile(descendant,"utf8"));
       expect(Number.isInteger(pid)&&pid>0).toBe(true);
       expect(()=>process.kill(pid,0)).toThrow();
       await unlink(descendant);
      }
      return "exec-complete";
     }
     let document=stdout;
     if(row.kind==="many-report"){
      const report=stdout.trim();
      expect(report.endsWith("/reports/plan.json"),stdout).toBe(true);
      document=await readFile(report,"utf8");
      cancelReport=report;
     }
     const result=JSON.parse(row.kind==="exec-report"?await readFile(stdout.trim(),"utf8"):document);
     if(row.kind==="inputs"){
      if(ingress){
       if(implementation==="rust")ingressEvidence=stderr;
       else expect(stderr).not.toContain(ingressFixture.parentMarker);
      }else{
       expect(stderr.split("\n").some(line=>line.includes("inputs.projection")&&line.endsWith("\t"+implementation)),stderr).toBe(true);
       if(onlyInputs)expect(stderr.includes("inputs.native-task.served"),stderr).toBe(implementation==="rust");
       if(process.env.SEMIO_PROOF_PINNED_NATIVE_RECORDS==="1")expect(stderr.includes("inputs.pinned-records.served"),stderr).toBe(implementation==="rust");
      }
      expect(result).toEqual(sourceFixture.projections[String(row.selected)].map((item:{pattern?:string})=>item.pattern==="declared"?{...item,pattern:"src/leaf/declared"}:item));
     }else{
      if(row.kind==="exec"||row.kind==="exec-report"){
       expect(stderr,stderr).toContain("graph.native-exec-plan");
       if(process.env.SEMIO_PROOF_NATIVE_EXEC_ARGV==="1")expect(stderr,stderr).toMatch(/graph\.native-exec-argv[^\n]*\tplan/u);
       const names=row.selected as string[],ids=names.map(name=>name+":repo-exec");
       expect(result).toEqual({tasks:{roots:ids,tasks:Object.fromEntries(names.map((name,index)=>[ids[index],{id:ids[index],target:{project:name,target:"repo-exec"}}])),dependencies:Object.fromEntries(ids.map(id=>[id,[]]))}});
       return stdout;
      }
      if(pinnedTaskPlan){
       const native=implementation==="rust";
       expect(stderr.includes(servedMarker),stderr).toBe(native);
       if(native){
        expect(stderr,stderr).not.toContain("door.runtime");
        if(pinnedAffected)expect(stderr.includes("affected.native-git.served"),stderr).toBe(row.capture===true);
       }
       if(gitIndex)expect(await readFile(join(git,"index"))).toEqual(gitIndex);
       console.log(JSON.stringify({pinnedOperation:request[1],implementation,language,bytes:Buffer.byteLength(stdout),elapsedMilliseconds:Math.round(performance.now()-started)}));
      }else expect(stderr.includes("build:semio:native-dry-run"),stderr).toBe(implementation==="rust");
      if(onlySingle)expect(stderr.includes("run.native-argv.served"),stderr).toBe(implementation==="rust");
      const task=(id:string)=>id.split(":").slice(0,2).join(":");
      expect(result.selected.map(task)).toEqual(Array.isArray(row.selected)?row.selected:[row.selected]);
      const edges=Object.fromEntries(Object.entries(result.tasks.dependencies).map(([id,dependencies])=>[task(id),(dependencies as string[]).map(task)]));
      const expected={"app:build":["lib:build"],"lib:build":["leaf:build"],"leaf:build":[]};
      expect(edges).toEqual(row.kind==="run-isolated"?{"app:build":[]}
       :row.kind==="run-mode"?{...expected,"app:mode-check":["app:build"]}
       :row.kind==="affected"&&Array.isArray(row.selected)&&!row.selected.length?{}
       :row.selected==="app:test"?{...expected,"app:test":["app:build"]}:expected);
      if(row.kind==="run-mode"||row.kind==="run-isolated")expect(result.selected).toEqual([row.selected+":release"]);

     }
     return document;
    }finally{clearTimeout(timer);}
   };
   let output:string;
   if(ingress){
    output="";
    for(const language of ingressFixture.languages){
     const expected=await run(retained,language,"typescript");
     expect(await run(gate,language,"rust")).toBe(expected);
     expect(ingressEvidence).toContain(custodyProbe?"inputs.native-custody.probe":row.kind==="inputs-refused"?"inputs.native-ingress.refused":ingressFixture.parentMarker);
     expect(ingressEvidence).not.toContain(ingressFixture.runtimeMarker);
     output=expected;
    }
    if(!custodyProbe&&row.selected==="app:build"){
     cancelEnvironment=environment("rust");
     cancelPin=pin.path;
     const outside=join(root,"foreign-graph.json");
     await copyFile(pin.path,outside);
     try{
      const another=["--tool=semio","inputs","app:empty"];
      const cases=[
       {argv:request,env:{SEMIO_BUILD_GRAPH_PATH:outside},refusal:true},
       {argv:request,env:{SEMIO_BUILD_GRAPH_DIGEST:"0".repeat(64)},refusal:true},
       {argv:another,env:{SEMIO_INPUTS_REQUEST:JSON.stringify(another)},refusal:true},
       {argv:request,env:{SEMIO_BUILD_REUSE_GRAPH:undefined},refusal:false},
       {argv:request,env:{SEMIO_SCRIPT_PROCESS_INVOCATION:"{}"},refusal:false},
      ];
      for(const row of cases){
       const child=Bun.spawn([gate,"--lang=en",...row.argv],{cwd:root,env:{...environment("typescript"),...row.env},stdout:"pipe",stderr:"pipe"});
       const [code,stdout,stderr]=await Promise.all([child.exited,child.stdout.text(),child.stderr.text()]);
       expect(stderr).not.toContain(ingressFixture.parentMarker);
       expect(stderr).toContain(ingressFixture.runtimeMarker);
       if(row.refusal){expect(code).not.toBe(0);expect(stdout).toBe("");}
       else{expect(code,stderr).toBe(0);expect(stdout).toBe(output);}
      }
     }finally{await unlink(outside);}
     const hardlink=join(root,"alternate-graph-link.json");
     await link(pin.path,hardlink);
     try{
      const child=Bun.spawn([gate,"--lang=en",...request],{cwd:root,env:environment("typescript"),stdout:"pipe",stderr:"pipe"});
      const [code,stdout,stderr]=await Promise.all([child.exited,child.stdout.text(),child.stderr.text()]);
      expect(code).not.toBe(0);
      expect(stdout).toBe("");
      expect(stderr).not.toContain(ingressFixture.parentMarker);
     }finally{await unlink(hardlink);}
    }
   }else{
    output=await run(retainedInputs?retained:gate,"en",retainedInputs?"typescript":"rust");
    expect(await run(onlyExec||liveExec?gate:retained,"de",onlyExec||liveExec?"rust":"typescript")).toBe(output);
    if(pinnedTaskPlan){
     expect(await run(gate,"de","rust")).toBe(output);
     expect(await run(retained,"en","typescript")).toBe(output);
     if(row.kind==="many"||row.kind==="many-report"||pinnedAffected&&row.args.includes("--all")||pinnedRun&&row.kind==="plan"){
      cancelEnvironment=environment("rust");
      cancelPin=pin.path;
     }
     if(pinnedAffected&&process.platform!=="win32"&&row.capture===true&&row.args.length===3){
      const directory=join(root,".cache","slow-git"),started=join(directory,"started"),completed=join(directory,"completed");
      await mkdir(directory,{recursive:true});
      const real=Bun.which("git");
      expect(real).not.toBeNull();
      await writeFile(join(directory,"git"),'#!/bin/sh\nprintf "%s\\n" "$$" > "$GIT_FIXTURE_MARKER"\nsleep 20\nprintf run > "$GIT_FIXTURE_COMPLETED"\nexec "$GIT_FIXTURE_REAL" "$@"\n',{mode:0o755});
      const child=Bun.spawn([gate,"--lang=en",...request],{cwd:root,env:{
       ...environment("rust"),PATH:[directory,process.env.PATH??""].join(delimiter),
       GIT_FIXTURE_MARKER:started,GIT_FIXTURE_COMPLETED:completed,GIT_FIXTURE_REAL:real!,
      },stdout:"pipe",stderr:"pipe"});
      const stdout=child.stdout.text(),stderr=child.stderr.text();
      try{
       const deadline=performance.now()+20000;
       let owned=0;
       while(child.exitCode===null&&performance.now()<deadline){
        owned=Number(await readFile(started,"utf8").catch(()=>""));
        if(Number.isInteger(owned)&&owned>0)break;
        await Bun.sleep(20);
       }
       expect(Number.isInteger(owned)&&owned>0).toBe(true);
       child.kill("SIGINT");
       expect(await Promise.race([child.exited,Bun.sleep(5000).then(()=>null)])).toBe(130);
       expect(await stdout).toBe("");
       const profile=await stderr;
       expect(profile).toContain("affected.native-git.capture");
       expect(profile).not.toContain("affected.native-git.served");
       expect(profile).not.toContain("door.runtime");
       expect(()=>process.kill(owned,0)).toThrow();
       expect(await Bun.file(completed).exists()).toBe(false);
      }finally{if(child.exitCode===null)child.kill("SIGTERM");await child.exited;}
     }
     if(row.kind==="many"){
      const mismatch=["--tool=semio","run-many","--projects=app","--targets=build","--dry-run"];
      const changed=Bun.spawn([gate,"--lang=en",...mismatch],{cwd:root,env:{...environment("typescript"),SEMIO_INPUTS_REQUEST:JSON.stringify(mismatch)},stdout:"pipe",stderr:"pipe"});
      const [status,out,err]=await Promise.all([changed.exited,changed.stdout.text(),changed.stderr.text()]);
      expect(status).not.toBe(0);
      expect(out).toBe("");
      expect(err).not.toContain(servedMarker);
      expect(err).toContain("Original selected build graph admission required");
     }
    }
    if(onlySingle||onlyInputs&&!retainedInputs){
     expect(await run(gate,"de","rust")).toBe(output);
     expect(await run(retained,"en","typescript")).toBe(output);
    }
   }
   if(process.env.SEMIO_PROOF_RESIDENT_INPUTS==="1"&&row.kind==="inputs"&&row.selected==="app:build"){
    const [{createHostServiceV1},{createGraphPlannerPortV1},{hostEndpointsV1},{hostImplementationV1},{withRepositoryBuildGraphPublicationV1}]=await Promise.all([
     from(library+"/🏗️build/🏡️resident/🏛️service/🌐️host/🟨️.mjs"),
     from(library+"/🏗️build/🏡️resident/🔌️ports/🧭️plan/🟨️.mjs"),
     from(library+"/🏗️build/🏡️resident/📨️protocol/📍️endpoint/🏠️host/🟨️.mjs"),
     from(library+"/🏗️build/🧭️invocation/🛰️plan/🟦️.ts"),
     from(library+"/🏗️build/🕸️graph/🟦️.ts"),
    ]);
    const env={...process.env,XDG_RUNTIME_DIR:join(root,".cache","rt"),LOCALAPPDATA:join(root,".cache","rt"),
     SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_ADMITTED_GRAPH_WORKER:undefined,SEMIO_ADMITTED_TASK_INPUTS:undefined,SEMIO_TOOL_REPO:undefined,
     SEMIO_REPO_PROFILE:"1",SEMIO_BUILD_SERVICE:undefined,SEMIO_PRIVATE_REPOSITORY:root,SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(request),
     SEMIO_BUILD_REUSE_GRAPH:undefined,SEMIO_BUILD_GRAPH_PATH:undefined,SEMIO_BUILD_GRAPH_DIGEST:undefined,SEMIO_INPUTS_OWNER_DECLARATIONS:JSON.stringify(declared),
     SEMIO_PROOF_INPUTS_RESIDENT:"1",SEMIO_RUNTIME_CACHE:runtimeCache};
    await mkdir(env.XDG_RUNTIME_DIR,{recursive:true,mode:0o700});
    const implementation=hostImplementationV1(root,env),runtime=hostEndpointsV1(implementation,env,undefined,undefined,root);
    const saved={path:process.env.SEMIO_BUILD_GRAPH_PATH,digest:process.env.SEMIO_BUILD_GRAPH_DIGEST};
    process.env.SEMIO_BUILD_GRAPH_PATH=pin.path;
    process.env.SEMIO_BUILD_GRAPH_DIGEST=pin.digest;
    try{
     await withRepositoryBuildGraphPublicationV1(root,artifactPhase,async(owned:typeof graph)=>{
      let answered=0;
      const planner=createGraphPlannerPortV1({loadSlice:async()=>{answered++;return{graph:owned};},taskState:async()=>{throw Error("The inputs request tried to key tasks");}});
      const service=createHostServiceV1({runtime,implementation,environment:env,ports:{planner}});
      await service.start();
      const started=performance.now();
      const child=Bun.spawn([gate,"--lang=en",...request],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
      const timer=setTimeout(()=>child.kill("SIGINT"),30000);
      try{
       const [code,stdout,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
       expect(code,stderr).toBe(0);
       expect(stderr).toContain("\tinputs.authority\t");
       expect(stderr).toContain("\tinputs.native-task.served\t");
       expect(stderr).not.toMatch(/\t(?:dependencies\.opening|tools\.storage|graph\.pinning)\t/u);
       expect(stdout).toBe(output);
       expect(answered).toBe(1);
       await writeFile(join(artifacts,"inputs-public-resident-profile.log"),stderr);
       process.stderr.write(JSON.stringify({residentInputMilliseconds:Math.round(performance.now()-started)})+"\n");
      }finally{clearTimeout(timer);await service.stop("fixture-complete");}
     });
    }finally{
     if(saved.path===undefined)delete process.env.SEMIO_BUILD_GRAPH_PATH;else process.env.SEMIO_BUILD_GRAPH_PATH=saved.path;
     if(saved.digest===undefined)delete process.env.SEMIO_BUILD_GRAPH_DIGEST;else process.env.SEMIO_BUILD_GRAPH_DIGEST=saved.digest;
    }
   }
   if(row.kind==="many-mcp"){
    const [{Client},{StdioClientTransport}]=await Promise.all([import("@modelcontextprotocol/sdk/client/index.js"),import("@modelcontextprotocol/sdk/client/stdio.js")]);
    const env=Object.fromEntries(Object.entries({...pinnedMany?environment("rust"):process.env,SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_ADMITTED_GRAPH_WORKER:undefined,SEMIO_TOOL_REPO:undefined,
     SEMIO_REPO_PROFILE:"1",SEMIO_BUILD_SERVICE:"off",SEMIO_PRIVATE_REPOSITORY:root,SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(row.args),
     SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest,SEMIO_INPUTS_OWNER_DECLARATIONS:JSON.stringify(declared),SEMIO_RUNTIME_CACHE:runtimeCache,
    }).flatMap(([key,value])=>value===undefined?[]:[[key,value]]));
    const client=new Client({name:"semio-run-many-fixture",version:"1.0.0"});
    try{
     await client.connect(new StdioClientTransport({command:gate,args:["mcp","--repo",root],cwd:root,env}));
     const result=await client.callTool({name:manyMcp!.tool,arguments:manyMcp!.arguments},undefined,{timeout:45000});
     const details=result.structuredContent;
     expect(result.isError,JSON.stringify(result.content)).not.toBe(true);
     expect(details?.command).toEqual(["repo",...row.args]);
     expect(details?.data).toEqual(JSON.parse(output));
     expect(details?.stderr).toContain(pinnedMany?servedMarker:"dry-run.native");
     if(pinnedMany)expect(details?.stderr).not.toContain("door.runtime");
    }finally{await client.close();}
   }
  });
  if(pinnedIngress&&cancelEnvironment&&cancelPin&&process.platform!=="win32"){
   const [{acquireResourceLease},{machinePathV1}]=await Promise.all([
    from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts"),
    from("🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts"),
   ]);
   const directory=machinePathV1(root,".cache/b/l/m/data"),resource=cancelReport?"repository-build-reports":"build-graph:"+cancelPin;
   const before=cancelReport?await readFile(cancelReport):undefined;
   const queue=join(directory,createHash("sha256").update(resource).digest("hex")+".queue");
   const writer=await acquireResourceLease({directory,resource,mode:"exclusive",signal:phase.signal,control:phase});
   try{
    const child=Bun.spawn([gate,"--lang=de",...request],{cwd:root,env:cancelEnvironment,stdout:"pipe",stderr:"pipe"});
    const stdout=child.stdout.text();
    let notes="";
    const stderr=(async()=>{
     const decoder=new TextDecoder();
     for await(const bytes of child.stderr)notes+=decoder.decode(bytes,{stream:true});
     notes+=decoder.decode();
    })();
    const queued=async()=>{
     if(cancelReport)return notes.includes("Warten auf repository-build-reports");
     for(const entry of await readdir(queue).catch(()=>[])){
      const row=await readFile(join(queue,entry),"utf8").then(JSON.parse).catch(()=>undefined);
      if(row?.pid===child.pid&&row?.mode==="shared")return true;
     }
     return false;
    };
    try{
     const deadline=performance.now()+7000;
     while(!await queued()&&child.exitCode===null&&performance.now()<deadline)await Bun.sleep(20);
     expect(await queued()).toBe(true);
     child.kill("SIGINT");
     expect(await Promise.race([child.exited,Bun.sleep(3000).then(()=>null)])).toBe(130);
     expect(await stdout).toBe("");
     await stderr;
     expect(notes).not.toContain(servedMarker);
     expect(notes).not.toContain(ingressFixture.runtimeMarker);
     if(cancelReport)expect(await readFile(cancelReport)).toEqual(before!);
     else expect(await queued()).toBe(false);
    }finally{if(child.exitCode===null)child.kill("SIGTERM");await child.exited;}
   }finally{writer.release();}
  }
 },{owner:"public-inputs-publisher",maximumElapsedMilliseconds:120000,arguments:request});
 }
 if(liveExec||onlyExec||onlyInputs||pinnedTaskPlan||runManyMode==="planning")return;
 const taskCases:ReadonlyArray<readonly [string,readonly string[],("explicit"|"git"|"outside"|"many")?]>=affectedRead?[
  ["unpublished",[],"explicit"],["unpublished",[],"git"],["unpublished",[],"outside"],
 ]:[
  ["execute",["--","one with spaces","ä's literal"]],["execute",["--","one with spaces","ä's literal"],"many"],["failure",[]],...(process.platform==="win32"?[]:[["cancel",[]] as const]),
  ["execute",["--","one with spaces","ä's literal"],"explicit"],["execute",[],"git"],["execute",[],"outside"],
 ];
 for(const [target,forwarded,scope] of taskCases){
  const many=scope==="many",affected=many?undefined:scope;
  if(onlySingle&&(many||affected)||onlyAffected&&!affected||onlyTaskPlan&&affected||onlyMany&&!many)continue;
  const command=many?["run-many","-t",target,"-p","app,leaf"]:affected?["affected",`--targets=${target}`,...affected==="git"?[]:[affected==="outside"?"--files=outside.txt":"--files=src/lib/ä.ts"]]:["run",`app:${target}`];
  const request=["--tool=semio",...command,"--skip-cache","--skip-remote-cache",...forwarded];
  const selected=buildInvocationGraphSelectionV1(resolveBuildInvocationV1(root,parseBuildInvocationV1(request).args).args);
  const closure=await closeBuildOwnerAdmissionV1(selected,registry,async (owner:{name:string;manifest:string})=>{
   const project=JSON.parse(await readFile(join(root,owner.manifest),"utf8"));
   const files=[owner.manifest,join(project.root,"📜️script.ts")].filter(file=>file in declared);
   const dependencies=[...new Set(sourceFixture.graph.dependencies.filter((edge:{source:string})=>edge.source===owner.name).map((edge:{target:string})=>edge.target))];
   return {project,files,observedFiles:files,dependencies};
  });
  const graph=readBuildGraphV1({...sourceFixture.graph,admission:{selection:selected,registry:digest(registry),closure:digest(closure)}});
  await repo.invoke(async original=>{
   const phase=createIssuedResourceControlV1(original,"graph:public-native-task",0);
   await withRepositoryBuildGraphArtifactV1(root,graph,original,phase,async(pin:{path:string;digest:string})=>{
    if(runManyMode==="publish"||runManyMode==="publish-only"){
     await writeFile(join(root,".cache","run-many-proof.json"),JSON.stringify({pin,request,declared}));
     console.log(JSON.stringify({phase:"publisher",rssBytes:process.memoryUsage().rss}));
     return;
    }
    const run=async(executable:string,language:string,implementation:string,sample=0)=>{
     const rust=implementation==="rust"||implementation==="baseline",started=performance.now();
     const trace=join(root,".cache",`task-${scope??target}-${implementation}-${sample}.jsonl`);
     const env={...process.env,SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_ADMITTED_GRAPH_WORKER:undefined,SEMIO_TOOL_REPO:undefined,SEMIO_NATIVE_REPO_TASK_EXECUTABLE:undefined,SEMIO_ADMITTED_TASK_EXECUTION_PLAN:undefined,
      ...(executionTable?{PATH:[dirname(gate),process.env.PATH??""].join(delimiter)}:{}),
      SEMIO_REPO_PROFILE:"1",SEMIO_BUILD_SERVICE:"off",SEMIO_PRIVATE_REPOSITORY:root,SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(request),SEMIO_NATIVE_TASK_PROOF_TRACE:trace,
      GIT_DIR:affected==="git"?git:undefined,GIT_WORK_TREE:affected==="git"?root:undefined,
      SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest,SEMIO_INPUTS_OWNER_DECLARATIONS:JSON.stringify(declared),SEMIO_RUNTIME_CACHE:runtimeCache};
     const child=Bun.spawn([executable,`--lang=${language}`,...request],{cwd:root,env,stdout:"pipe",stderr:"pipe"}),timer=setTimeout(()=>child.kill("SIGTERM"),60000);
     try{
      const readStdout=async()=>{
       let output="",sent=false;
       const decoder=new TextDecoder();
       for await(const bytes of child.stdout){
        output+=decoder.decode(bytes,{stream:true});
        if(target==="cancel"&&!sent&&output.includes("body ready for cancellation\n")){sent=true;child.kill("SIGINT");}
       }
       if(target==="cancel")expect(sent).toBe(true);
       return output+decoder.decode();
      };
      const [code,stdout,stderr]=await Promise.all([child.exited,readStdout(),new Response(child.stderr).text()]);
      expect(code,`${request.join(" ")}: ${stdout}\n${stderr}`).toBe(target==="execute"||affectedRead?0:target==="cancel"?130:1);
      const marker=stderr.split("\n").filter(line=>line.includes("\tgraph.native-execution-plan.served\t"));
      const combined=marker.length>0;
      if(onlySingle)expect(stderr.includes("run.native-argv.served"),stderr).toBe(rust);
      if(many&&process.env.SEMIO_PROOF_NATIVE_RUN_MANY_ARGV==="1")expect(stderr.includes("run-many.native-argv.served"),stderr).toBe(rust);
      if(executionTable)expect(marker.length,stderr).toBe((executionTable==="candidate"||executionTable==="paired")&&implementation==="rust"?1:0);
      if(combined){
       expect(implementation).toBe("rust");
       expect(marker).toHaveLength(1);
       expect(marker[0]!.endsWith("\t"+command[0]),stderr).toBe(true);
      }
      expect(stderr.split("\n").filter(line=>line.includes('"command":"build:semio:native-affected-projects"')).length,stderr).toBe(!combined&&affected&&rust?1:0);
      if(executionTable){
       const phases=stderr.split("\n").filter(line=>/\tgraph\.native-(?:execution-plan|run-many-selection|affected-projects|task-plan)\t/u.test(line));
       if(combined)expect(phases).toHaveLength(1);
       console.log(JSON.stringify({executionTable,implementation,operation:command[0],target,scope,sample,code,elapsedMs:performance.now()-started,phases}));
      }
      if(affected==="outside"||affectedRead){
       expect(stdout).toBe("[semio] no affected tasks\n");
       expect(await Bun.file(trace).exists()).toBe(false);
       return [];
      }
      expect(stderr.split("\n").filter(line=>line.includes('"command":"build:semio:native-task-plan"')).length,stderr).toBe(rust?1:0);
      if(onlyMany)expect(stderr.includes("graph.native-run-many-selection.served"),stderr).toBe(!combined&&rust);
      const native=stderr.split("\n").filter(line=>line.includes("semio.task.launch")&&line.endsWith("\tnative"));
      expect(native.length,stderr).toBe(rust?(target==="execute"?2:1):0);
      const events=(await readFile(trace,"utf8")).trim().split("\n").map(line=>JSON.parse(line));
      const expected=target==="execute"?[
       {name:"leaf",target,args:["probe","dependency",...(affected||many)?forwarded.slice(1):[]],cwd:"src/leaf",taskEnv:"leaf"},
       {name:"app",target,args:["probe","default",...forwarded.slice(1)],cwd:"src/app",taskEnv:"app"},
      ]:[{name:"app",target,args:[target==="cancel"?"cancel":"fail"],cwd:"src/app",taskEnv:"app"}];
      expect(events).toEqual(expected);
      for(const row of expected){
       expect(stdout).toContain(`body stdout ${row.name}:${target}\n`);
       expect(stdout).toContain(`body stderr ${row.name}:${target}\n`);
      }
      if(target==="failure")expect(stderr).toContain("Build invocation failed (1): app:failure:prototype");
      if(target==="cancel"){
       await Bun.sleep(2000);
       expect(await Bun.file(trace+".late").exists()).toBe(false);
      }
      return events;
     }finally{clearTimeout(timer);}
    };
    if(executionTable==="paired"){
     const prior=process.env.SEMIO_PROOF_BASELINE_REPO;
     expect(prior).toBeTruthy();
     const expected=await run(retained,"de","typescript");
     for(let sample=0;sample<(target==="execute"?3:1);sample++){
      const subjects=sample%2===0?[[prior!,"baseline"],[gate,"rust"]]:[[gate,"rust"],[prior!,"baseline"]];
      for(const [binary,implementation] of subjects)expect(await run(binary!,"en",implementation!,sample)).toEqual(expected);
     }
    }else{
     expect(await run(gate,"en","rust")).toEqual(await run(retained,"de","typescript"));
     if(onlySingle)expect(await run(gate,"de","rust",1)).toEqual(await run(retained,"en","typescript",1));
    }
   });
  },{owner:"public-task-publisher",maximumElapsedMilliseconds:120000,arguments:request});
 }
 if(onlyExec||executionTable||onlyAffected||onlyTaskPlan||onlyMany||onlySingle)return;
 const request=["test","src/app/main.ts","--dry-run","--json"];
 const testRoot=join(root,"test");
 await materialize(testRoot,true);
 const check=async(executable:string,language:string)=>{
  const env={...process.env,SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_BUILD_SERVICE:"off",SEMIO_PRIVATE_REPOSITORY:testRoot,
   SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(request),SEMIO_RUNTIME_CACHE:runtimeCache};
  const child=Bun.spawn([executable,...request,`--lang=${language}`],{cwd:testRoot,env,stdout:"pipe",stderr:"pipe"});
  const timer=setTimeout(()=>child.kill("SIGTERM"),45000);
  try{
   const [code,stdout,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
   expect(code,stderr).toBe(0);
   expect(JSON.parse(stdout).files.map((row:{file:string;suite:string})=>[row.file,row.suite])).toEqual([["src/app/🧪️tests/🟦️.ts","app"]]);
   return stdout;
  }finally{clearTimeout(timer);}
 };
 expect(await check(gate,"en")).toBe(await check(retained,"de"));
},process.env.SEMIO_PROOF_PINNED_RUN==="1"?400000:180000);

test.skipIf(process.env.SEMIO_PROOF_COMPILER_UNIT!=="1")("public selected Rust compiler unit produces an owned library",async()=>{
 const previousMode=process.env.SEMIO_BUILD_MODE,previousOffline=process.env.CARGO_NET_OFFLINE;
 process.env.SEMIO_BUILD_MODE="release";
 process.env.CARGO_NET_OFFLINE="true";
 try{
  const root=repo.root,mode="release";
  const {adoptAuthorizerSourcesForV1}=await from(library+"/🧪️testing/🧫️private-repository/🧰️adoption/🟦️.ts");
  const cargo=library+"/⚡️caching/🦀️cargo",compilerCode=cargo+"/📦️units/🏗️compiler/🔏️code/🔣️policy.json";
  const codeEntry=JSON.parse(await readFile(join(source,compilerCode),"utf8")).entry;
  for(const entry of [codeEntry,cargo+"/🗃️unit-cache/📜️script.ts",cargo+"/🗃️unit-cache/🏁️entry.ts"])await adoptAuthorizerSourcesForV1(root,source,entry);
  await materialize(root);
  const crate="selected-native-probe",project="rust-probe",directory=join(root,crate);
  const projectPath=crate+"/📋️project.json",manifest=crate+"/Cargo.toml",sourcePath=crate+"/lib.rs",lock=crate+"/Cargo.lock";
  await mkdir(directory,{recursive:true});
  await writeFile(join(root,manifest),'cargo-features=["trim-paths"]\n[workspace]\n[package]\nname="selected_native_probe"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n[profile.release]\nopt-level=3\ncodegen-units=16\ndebug=0\ndebug-assertions=false\noverflow-checks=false\nlto=false\nincremental=false\npanic="unwind"\nstrip="none"\nsplit-debuginfo="off"\ntrim-paths=[]\n');
  await writeFile(join(root,sourcePath),"pub fn compiled_probe() -> u32 { 173 }\n");
  const owner=cargo+"/📜️script.ts",definition={name:project,root:crate,targets:{build:{execution:{kind:"command",command:`repo ${JSON.stringify(owner)} native cargo build --manifest ${JSON.stringify(manifest)}`},
   metadata:{semio:{execution:{version:1,kind:"native",scope:"production"},rustBuildIntent:{version:1,manifest,package:"selected_native_probe",scope:"library"}}},cache:false,outputs:[]}}};
  await writeFile(join(root,projectPath),JSON.stringify(definition));
  const registry=readBuildOwnerRegistryV1({version:1,owners:[{name:project,root:crate,manifest:projectPath,packages:[]}],catalogProviders:[]});
  await writeFile(join(root,"📋️build-owners.json"),JSON.stringify(registry));
  const {withRepositoryCompilerStoreV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🟦️.ts");
  const {selectedRustAggregateTargetV1}=await from(library+"/🏗️build/🕸️graph/🦀️rust/🟦️.ts");
  const {withRepositoryRustUnitCodeV1}=await from(cargo+"/📦️units/🏗️compiler/🔏️code/🟦️.ts");
  const {withFixtureRustProjectsV1}=await from(cargo+"/📦️units/📥️descriptor/🎯️selection/🧪️tests/🧫️fixture/🟦️.ts");
  const {scriptInvocationEnvironment}=await from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
  const {captureOwnedCommandV1}=await from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts");
  const request=["--tool=semio","run",project+":build","--configuration="+mode,"--skip-cache","--skip-remote-cache"];
  const args=resolveBuildInvocationV1(root,parseBuildInvocationV1(request).args).args;
  const selection=buildInvocationGraphSelectionV1(args),digest=(value:unknown)=>createHash("sha256").update(JSON.stringify(value)).digest("hex");
  await repo.invoke(async original=>{
   const phase=createIssuedResourceControlV1(original,"graph:public-rust-unit",0);
   await withRepositoryRustUnitCodeV1(root,original,phase,async(_code:unknown,codePhase:unknown)=>withRepositoryCompilerStoreV1(root,mode,codePhase,scriptInvocationEnvironment(original,process.env),async(store:{environment:Record<string,string>},control:unknown)=>{
    await captureOwnedCommandV1("cargo",["generate-lockfile","--offline"],directory,{control,env:store.environment});
    const files=[projectPath,manifest,sourcePath,lock],declared:Record<string,string>={};
    for(const file of files)declared[file]=createHash("sha256").update(await readFile(join(root,file))).digest("hex");
    const closure=await closeBuildOwnerAdmissionV1(selection,registry,async()=>({project:definition,files,observedFiles:files,dependencies:[]}));
    const file=join(root,manifest),selected=[{version:1,manifest:file,cwd:directory,arguments:["build","--locked","--manifest-path",file,"--profile",mode],mode}];
    const observed=JSON.parse(await captureOwnedCommandV1("cargo",[...selected[0]!.arguments,"--unit-graph","-Zunstable-options"],directory,{control,env:store.environment}));
    await withFixtureRustProjectsV1({workspace:root,invocation:original,selected,admission:{store,environment:store.environment,control}},async(prepared:any,actual:unknown)=>{
    expect(prepared.unsupported,JSON.stringify(observed.units.map((unit:any)=>({profile:unit.profile,mode:unit.mode,kind:unit.target.kind,edition:unit.target.edition,platform:unit.platform})))).toEqual([]);
    const units=Object.values(prepared.projects) as {name:string;root:string;targets:{compile:any}}[];
    expect(units).toHaveLength(1);
    const unit=units[0]!,target=neutralBuildTargetV1(unit.targets.compile),environment=Object.fromEntries(Object.entries(target.execution.env)
     .filter(([key])=>key.startsWith("SEMIO_RUST_UNIT_")&&!["SEMIO_RUST_UNIT_DIGEST","SEMIO_RUST_UNIT_OUTPUT"].includes(key)));
    const aggregate={...definition,targets:{build:selectedRustAggregateTargetV1(definition.targets.build,join(root,manifest),mode,[unit.name])}};
    const generated={...unit,targets:{compile:target}};
    const graph=readBuildGraphV1({version:1,projects:{[project]:aggregate,[unit.name]:generated},
     dependencies:[{source:project,target:unit.name,type:"static"}],admission:{selection,registry:digest(registry),closure:digest(closure)}});
    const file=join(root,target.execution.env.SEMIO_RUST_UNIT_OUTPUT,"receipt.json");
    expect(await Bun.file(file).exists()).toBe(false);
    console.error("Compiler fixture expects an original receipt at",file);
    await withRepositoryBuildGraphArtifactV1(root,graph,original,actual,async(pin:{path:string;digest:string})=>{
     const run=async(executable:string,language:string,native:boolean)=>{
      const env={...process.env,...environment,SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_TOOL_REPO:undefined,SEMIO_NATIVE_REPO_TASK_EXECUTABLE:undefined,
       SEMIO_REPO_PROFILE:"1",SEMIO_BUILD_SERVICE:"off",SEMIO_PRIVATE_REPOSITORY:root,SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(request),
       SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest,SEMIO_INPUTS_OWNER_DECLARATIONS:JSON.stringify(declared),SEMIO_RUNTIME_CACHE:runtimeCache};
      const child=Bun.spawn([executable,`--lang=${language}`,...request],{cwd:root,env,stdout:"pipe",stderr:"pipe"}),timer=setTimeout(()=>child.kill("SIGTERM"),100000);
      try{
       const [code,stdout,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
       expect(code,stdout+"\n"+stderr).toBe(0);
       expect(stderr.split("\n").filter(line=>line.includes("semio.task.launch")&&line.endsWith("\tnative-rust-unit"))).toHaveLength(native?1:0);
       expect(stdout).toContain("[semio] executed "+units[0]!.name+":compile");
       const receipt=JSON.parse(await readFile(file,"utf8"));
       expect(receipt.artifacts).toHaveLength(1);
       expect(receipt.artifacts[0].path).toBe("libselected_native_probe.rlib");
       const bytes=await readFile(join(dirname(file),receipt.artifacts[0].path));
       const artifactDigest=createHash("sha256").update(bytes).digest("hex");
       expect(bytes.subarray(0,8).toString()).toBe("!<arch>\n");
       expect(bytes.includes(Buffer.from("compiled_probe"))).toBe(true);
       expect(receipt.artifacts[0]).toEqual({path:"libselected_native_probe.rlib",digest:artifactDigest,bytes:bytes.length});
       return {receipt,bytes:artifactDigest};
      }finally{clearTimeout(timer);}
     };
     const compiled=await run(gate,"en",true);
     expect(await run(retained,"de",false)).toEqual(compiled);
    });
   });
   }));
  },{owner:"public-rust-unit-publisher",maximumElapsedMilliseconds:300000,arguments:request,capabilities:(issued:Readonly<Record<string,unknown>>)=>({...issued,tool:"semio"})});
 }finally{
  if(previousMode===undefined)delete process.env.SEMIO_BUILD_MODE;else process.env.SEMIO_BUILD_MODE=previousMode;
  if(previousOffline===undefined)delete process.env.CARGO_NET_OFFLINE;else process.env.CARGO_NET_OFFLINE=previousOffline;
 }
},330000);

test.skipIf(process.env.SEMIO_PROOF_NATIVE_CACHE!=="1")("public native cache keys restore retained actions and invalidate dependents",async()=>{
 const root=repo.root,declared=await materialize(root);
 const owners=Object.values(sourceFixture.graph.projects).map(value=>{
  const {name,root}=value as {name:string;root:string};
  return {name,root,manifest:join(root,"📋️project.json"),packages:[]};
 });
 const registry=readBuildOwnerRegistryV1({version:1,owners,catalogProviders:[]});
 const registrySource=JSON.stringify(registry);
 await writeFile(join(root,"📋️build-owners.json"),registrySource);
 const request=["--tool=semio","run","app:cache","--skip-remote-cache","--","one with spaces","ä's literal"];
 const selection=buildInvocationGraphSelectionV1(resolveBuildInvocationV1(root,parseBuildInvocationV1(request).args).args);
 const closure=await closeBuildOwnerAdmissionV1(selection,registry,async (owner:{name:string;manifest:string})=>{
  const project=JSON.parse(await readFile(join(root,owner.manifest),"utf8"));
  const files=[owner.manifest,join(project.root,"📜️script.ts")].filter(file=>file in declared);
  const dependencies=[...new Set(sourceFixture.graph.dependencies.filter((edge:{source:string})=>edge.source===owner.name).map((edge:{target:string})=>edge.target))];
  return {project,files,observedFiles:files,dependencies};
 });
 const digest=(value:unknown)=>createHash("sha256").update(JSON.stringify(value)).digest("hex");
 const graph=readBuildGraphV1({...sourceFixture.graph,admission:{selection,registry:digest(registry),closure:digest(closure)}});
 const input=join(root,"src/leaf/observed.txt"),output=join(root,"src/leaf/leaf-result.txt");
 const files=join(root,"src/leaf/cache-inputs");
 await mkdir(files,{recursive:true});
 for(let index=0;index<384;index++)await writeFile(join(files,`${index}-ä.txt`),`source-${index}\n`);
 await repo.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"graph:public-native-cache",0);
  await withRepositoryBuildGraphArtifactV1(root,graph,original,phase,async(pin:{path:string;digest:string})=>{
   const check=async(executable:string,native:boolean,restored:boolean,body:string)=>{
    const trace=join(root,".cache",`cache-${native}-${restored}.jsonl`);
    const env={...process.env,SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_ADMITTED_GRAPH_WORKER:undefined,SEMIO_ADMITTED_ACTION_KEYS:undefined,SEMIO_ADMITTED_SOURCE_DIGESTS_V1:undefined,SEMIO_TOOL_REPO:undefined,
     SEMIO_NATIVE_REPO_TASK_EXECUTABLE:undefined,SEMIO_REPO_PROFILE:"1",SEMIO_BUILD_SERVICE:"off",SEMIO_PRIVATE_REPOSITORY:root,
     SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(request),SEMIO_NATIVE_TASK_PROOF_TRACE:trace,
     SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest,SEMIO_INPUTS_OWNER_DECLARATIONS:JSON.stringify(declared),SEMIO_RUNTIME_CACHE:runtimeCache};
    const child=Bun.spawn([executable,native?"--lang=en":"--lang=de",...request],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
    const timer=setTimeout(()=>child.kill("SIGTERM"),45000);
    try{
     const [status,stdout,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
     expect(status,stdout+stderr).toBe(0);
     expect(stderr.split("\n").filter(line=>line.includes('"command":"build:semio:native-action-key"')).length,stderr).toBe(native?1:0);
     expect(stderr.split("\n").filter(line=>line.includes('"command":"build:semio:native-cache-inputs"')).length,stderr).toBe(native?1:0);
     const disposition=restored?"restored":"executed";
     expect(stdout).toContain(`[semio] ${disposition} leaf:cache:prototype (1/2)`);
     expect(stdout).toContain(`[semio] ${disposition} app:cache:prototype (2/2)`);
     expect(await readFile(output,"utf8")).toBe(body);
     expect(await Bun.file(trace).exists()).toBe(!restored);
     if(!restored){
      const rows=(await readFile(trace,"utf8")).trim().split("\n").map(line=>JSON.parse(line));
      expect(rows.map(row=>[row.name,row.args])).toEqual([["leaf",["cache-input"]],["app",["probe","one with spaces","ä's literal"]]]);
     }
    }finally{clearTimeout(timer);}
   };
   await writeFile(input,"first revision\n");
   await check(gate,true,false,"first revision\n");
   await unlink(output);
   await check(retained,false,true,"first revision\n");
   await writeFile(input,"second revision\n");
   await check(retained,false,false,"second revision\n");
   await unlink(output);
   await check(gate,true,true,"second revision\n");
  });
 },{owner:"public-cache-publisher",maximumElapsedMilliseconds:120000,arguments:request});
},120000);


const catalogue=process.env.SEMIO_PROOF_SHOW_CATALOGUE==="1";
test.skipIf(!projectOnly)(catalogue?"public show project and target catalogues use the admitted worker":"public show project renders the exact admitted selected owner",async()=>{
 const root=repo.root,declared=await materialize(root),projects=sourceFixture.graph.projects;
 const projectComparator=process.env.SEMIO_PROOF_PINNED_PROJECT_COMPARATOR,graphComparator=process.env.SEMIO_PROOF_PINNED_GRAPH_COMPARATOR;
 if(projectComparator||graphComparator||process.env.SEMIO_PROOF_PINNED_CATALOGUE_COMPARATOR)await repo.prepare("tools","dependencies","products","diagnostics","nx","rust");
 if(process.env.SEMIO_PROOF_PINNED_GRAPH_REPORT){
  const {withRepositoryCacheStoreV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts");
  await repo.invoke(async original=>{
   const phase=createIssuedResourceControlV1(original,"test:pin-diagnostics",0);
   await withRepositoryCacheStoreV1(root,"diagnostics",original,phase,async store=>{await store.recheck();});
  },{owner:"pinned-graph-diagnostics-proof",maximumElapsedMilliseconds:20000,arguments:["graph"]});
 }
 const owners=Object.values(projects).map(value=>{
  const {name,root}=value as {name:string;root:string};
  return {name,root,manifest:join(root,"📋️project.json"),packages:[]};
 });
 const registry=readBuildOwnerRegistryV1({version:1,owners,catalogProviders:[]});
 await writeFile(join(root,"📋️build-owners.json"),JSON.stringify(registry));
 const digest=(value:unknown)=>createHash("sha256").update(JSON.stringify(value)).digest("hex");
 const tool="--tool=semio",request=catalogue?[tool,"show","projects","--json"]:[tool,"show","project","app","--json"];
 const selection=buildInvocationGraphSelectionV1(parseBuildInvocationV1(request).args);
 const closure=await closeBuildOwnerAdmissionV1(selection,registry,async (owner:{name:string;manifest:string})=>{
  const project=JSON.parse(await readFile(join(root,owner.manifest),"utf8"));
  const dependencies=[...new Set(sourceFixture.graph.dependencies.filter((edge:{source:string})=>edge.source===owner.name).map((edge:{target:string})=>edge.target))];
  const files=[owner.manifest,join(project.root,"📜️script.ts")].filter(file=>file in declared);
  return {project,files,observedFiles:files,dependencies};
 });
 const withheld={project:"waiting",root:"src/waiting",source:"src/waiting/📋️project.json",sha256:digest("fixture waiting owner"),reason:"fixture parser witness"};
 const externalNodes=graphComparator?Object.fromEntries(Array.from({length:515},(_,index)=>{
  const name=index<2?String(index===0?2:10):"npm:fixture-"+index;
  return [name,{name,type:"npm",data:{packageName:name,version:"0.0.0"}}];
 })):undefined;
 const graph=readBuildGraphV1({...sourceFixture.graph,...externalNodes?{externalNodes}:{},...catalogue||projectComparator||process.env.SEMIO_PROOF_PINNED_SHOW_REPORT?{unavailable:[withheld]}:{},admission:{selection,registry:digest(registry),closure:digest(closure)}});
 await repo.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"graph:public-project-publish",0);
  let checkCancellation:(()=>Promise<void>)|undefined;
  await withRepositoryBuildGraphArtifactV1(root,graph,original,phase,async(pin:{path:string;digest:string})=>{
   expect(createHash("sha256").update(await readFile(pin.path)).digest("hex")).toBe(pin.digest);
   const invoke=async(command:readonly string[],language:string,worker:string|undefined,checksum=pin.digest)=>{
    const child=Bun.spawn([retained,`--lang=${language}`,...command],{cwd:root,env:{...process.env,SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_ADMITTED_GRAPH_WORKER:undefined,SEMIO_TOOL_REPO:undefined,
     SEMIO_LANGUAGE:language,SEMIO_REPO_PROFILE:"1",SEMIO_PRIVATE_REPOSITORY:root,SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(command),SEMIO_PROOF_PROJECT_WORKER:worker,
     SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:checksum,SEMIO_INPUTS_OWNER_DECLARATIONS:JSON.stringify(declared),SEMIO_RUNTIME_CACHE:runtimeCache},stdout:"pipe",stderr:"pipe"});
    const timer=setTimeout(()=>child.kill("SIGTERM"),16000);
    try{const [code,output,errors]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);return {code,output,errors};}finally{clearTimeout(timer);}
   };
   const catalogueComparator=process.env.SEMIO_PROOF_PINNED_CATALOGUE_COMPARATOR;
   if(catalogueComparator||projectComparator||graphComparator){
    const {assertPinnedCatalogues,assertPinnedCatalogueCancellation}=await import("./verify-public-pinned-catalogue.ts");
    const {describeUnavailableProjectV1}=await from(library+"/🏗️build/🕸️graph/🕰️generations/🗣️messages/🟨️.mjs");
    const environment={...process.env,SEMIO_REPO_PROFILE:"1",SEMIO_BUILD_SERVICE:"off",SEMIO_PRIVATE_REPOSITORY:root,SEMIO_INPUTS_PROOF_SOURCE:source,
     SEMIO_INPUTS_REQUEST:JSON.stringify(request),SEMIO_INPUTS_OWNER_DECLARATIONS:JSON.stringify(declared),SEMIO_RUNTIME_CACHE:runtimeCache};
    const notice=(language:string)=>describeUnavailableProjectV1(withheld,language);
    const projectProof=projectComparator?await import("./verify-public-pinned-project.ts"):undefined;
    const graphProof=graphComparator?await import("./verify-public-pinned-graph.ts"):undefined;
    if(graphProof&&graphComparator){
     const custody=process.env.SEMIO_PROOF_PINNED_GRAPH_REPORT?await (async()=>{
      const [{acquireResourceLease},{machinePathV1}]=await Promise.all([
       from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts"),
       from("🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts"),
      ]);
      const directory=machinePathV1(root,".cache/b/l/m/data");
      return {directory,holdWriter:()=>acquireResourceLease({directory,resource:"repository-build-reports",mode:"exclusive",signal:phase.signal,control:phase})};
     })():undefined;
     await graphProof.assertPinnedWholeGraph(root,gate,graphComparator,environment,pin,graph,notice,custody);
    }
    else if(projectProof&&projectComparator)await projectProof.assertPinnedProject(root,gate,projectComparator,environment,pin,graph.projects.app,notice);
    else if(catalogueComparator&&process.env.SEMIO_PROOF_PINNED_CATALOGUE_CANCEL_ONLY!=="1")await assertPinnedCatalogues(root,gate,catalogueComparator,environment,pin,graph,notice);
    if(!process.env.SEMIO_PROOF_PINNED_GRAPH_REPORT&&process.platform!=="win32")checkCancellation=async()=>{
     const [{acquireResourceLease},{machinePathV1}]=await Promise.all([
      from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts"),
      from("🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts"),
     ]);
     const directory=machinePathV1(root,".cache/b/l/m/data"),writer=await acquireResourceLease({directory,resource:"build-graph:"+pin.path,mode:"exclusive",signal:phase.signal,control:phase});
     try{
      const args=graphProof?.pinnedGraphCommand??projectProof?.pinnedProjectCommand,marker=graphProof?.pinnedGraphMarker??projectProof?.pinnedProjectMarker;
      await assertPinnedCatalogueCancellation(root,gate,environment,pin,directory,true,args,marker);
      await assertPinnedCatalogueCancellation(root,graphComparator??projectComparator??catalogueComparator!,environment,pin,directory,false,args,marker);
     }finally{writer.release();}
    };
    return;
   }
   if(process.env.SEMIO_PROOF_PINNED_GRAPH_KERNEL==="1"){
    const {projects,dependencies,...header}=graph,expectedGraph=JSON.stringify({...header,projects,dependencies},null,2)+"\n";
    const cases= catalogue?
     [[request,JSON.stringify(Object.keys(graph.projects).sort(),null,2)+"\n"],
      [[tool,"show","targets","--json"],JSON.stringify([...new Set(Object.values(graph.projects as Record<string,{targets:Record<string,unknown>}>).flatMap(record=>Object.keys(record.targets)))].sort(),null,2)+"\n"],
      [[tool,"graph","--json"],expectedGraph],
      [[tool,"graph","--file=pinned.json"],expectedGraph],
      [request,""]] as const
     :[[request,JSON.stringify(graph.projects.app,null,2)+"\n"]] as const;
    const general=process.env.SEMIO_PROOF_PINNED_GRAPH_GENERAL==="1",cancel=process.env.SEMIO_PROOF_PINNED_GRAPH_CANCEL==="1";
    for(const [command,expected] of cancel?cases.slice(0,1):general?cases.filter(([argv])=>argv[1]==="graph").slice(0,1):process.env.SEMIO_PROOF_KERNEL_SOURCE===undefined?cases:cases.slice(0,1)){
     const corrupt=expected==="",file=command.find(value=>value.startsWith("--file="));
     const started=performance.now();
     const child=Bun.spawn([gate,"--lang=en",...command],{cwd:root,env:{...process.env,PATH:[dirname(gate),process.env.PATH??""].join(delimiter),SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_ADMITTED_GRAPH_WORKER:undefined,SEMIO_TOOL_REPO:undefined,
      SEMIO_BUILD_GRAPH_VERIFY:general?"1":undefined,SEMIO_REPO_PROFILE:"1",SEMIO_BUILD_SERVICE:"off",SEMIO_PRIVATE_REPOSITORY:root,SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(command),
      SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:corrupt?"0".repeat(64):pin.digest,SEMIO_INPUTS_OWNER_DECLARATIONS:JSON.stringify(declared),SEMIO_RUNTIME_CACHE:runtimeCache},stdout:"pipe",stderr:"pipe"});
     const timer=setTimeout(()=>child.kill("SIGTERM"),75000);
     try{
      let interrupted=false;
      const diagnostics=async()=>{
       if(!cancel)return new Response(child.stderr).text();
       const decoder=new TextDecoder();
       let text="";
       for await(const bytes of child.stderr){
        text+=decoder.decode(bytes,{stream:true});
        if(!interrupted&&text.includes('"command":"build:source-admission"')){interrupted=true;child.kill("SIGINT");}
       }
       return text+decoder.decode();
      };
      const [exit,output,errors]=await Promise.all([child.exited,new Response(child.stdout).text(),diagnostics()]);
      if(cancel){
       expect(interrupted,errors).toBe(true);
       expect(exit,errors).toBe(130);
       expect(output).toBe("");
       console.log(JSON.stringify({pinned:command,elapsedMs:performance.now()-started,cancel:true,exit}));
       continue;
      }
      const profile=errors.split("\n").filter(line=>/^\d+\t/u.test(line));
      console.log(JSON.stringify({pinned:command,general,elapsedMs:performance.now()-started,profile,exit,corrupt}));
      if(general){
       if(exit===0)expect(output).toBe(expected);
       else console.log(JSON.stringify({generalTerminal:errors.split("\n").filter(line=>/error:|refused|missing|ENOENT/iu.test(line)).slice(0,8)}));
       continue;
      }
      if(process.env.SEMIO_PROOF_KERNEL_SOURCE!==undefined){
       expect(errors).not.toContain("graph.query.authority");
       if(exit!==0)console.log(JSON.stringify({baselineTerminal:errors.split("\n").filter(line=>/error:|refused|missing/iu.test(line)).slice(0,8)}));
       continue;
      }
      if(corrupt){expect(exit).toBe(1);expect(output).toBe("");expect(errors).toContain("Original retained Graph snapshot identity required");continue;}
      expect(exit,errors).toBe(0);
      expect(file?await readFile(output.trim(),"utf8"):output).toBe(expected);
      expect(errors).toContain("graph.query.authority");
      expect(errors).toContain("\tpinned");
      expect(errors).not.toContain("dependencies.opening");
      expect(errors).not.toContain("graph.regrow");
     }finally{clearTimeout(timer);}
    }
    return;
   }
   const worker=process.env.SEMIO_PROOF_PROJECT_WORKER!;
   expect(worker).toBeTruthy();
   if(catalogue){
    const marker="graph.native-catalogue.served";
    const {describeUnavailableProjectV1}=await from(library+"/🏗️build/🕸️graph/🕰️generations/🔌️load/🟨️.mjs");
    const listed=graph.projects as Record<string,{targets:Record<string,unknown>}>;
    const names={projects:Object.keys(listed).sort(),targets:[...new Set(Object.values(listed).flatMap(record=>Object.keys(record.targets)))].sort()};
    for(const [subject,expected] of Object.entries(names)){
     const plain=[tool,"show",subject],json=[...plain,"--json"];
     const reference=await invoke(json,"en",undefined),native=await invoke(json,"en",worker),text=await invoke(plain,"de",worker);
     expect(reference.code,reference.errors).toBe(0);
     expect(native.code,native.errors).toBe(0);
     expect(text.code,text.errors).toBe(0);
     expect(native.output).toBe(JSON.stringify(expected,null,2)+"\n");
     expect(native.output).toBe(reference.output);
     expect(text.output).toBe(expected.join("\n")+"\n");
     expect(native.errors).toContain(describeUnavailableProjectV1(withheld,"en"));
     expect(text.errors).toContain(describeUnavailableProjectV1(withheld,"de"));
     expect(native.errors).toContain(marker);
     expect(text.errors).toContain(marker);
    }
    const file=await invoke([tool,"show","projects","--file=projects.json"],"de",worker);
    expect(file.code,file.errors).toBe(0);
    expect(JSON.parse(await readFile(file.output.trim(),"utf8"))).toEqual(names.projects);
    expect(file.errors).toContain(marker);
    const corrupted=await invoke(request,"de",worker,"0".repeat(64));
    expect(corrupted.code).toBe(1);
    expect(corrupted.output).toBe("");
    expect(corrupted.errors).not.toContain(marker);
    return;
   }
   const reference=await invoke(request,"de",undefined),native=await invoke(request,"en",worker);
   expect(reference.code,reference.errors).toBe(0);
   expect(native.code,native.errors).toBe(0);
   expect(native.output).toBe(JSON.stringify(graph.projects.app,null,2)+"\n");
   expect(native.output).toBe(reference.output);
   const marker=process.env.SEMIO_PROOF_NATIVE_PROJECT_SELECTION==="1"?"graph.native-project-selection.served":"graph.native-project.served";
   expect(native.errors).toContain(marker);
   const nx=await invoke(["--tool=nx",...request.slice(1)],"de",worker);
   expect(nx.code,nx.errors).toBe(0);
   expect(nx.output).toBe(reference.output);
   expect(nx.errors).toContain(marker);
   const file=await invoke([tool,"show","project","app","--file=project.json"],"de",worker);
   expect(file.code,file.errors).toBe(0);
   expect(JSON.parse(await readFile(file.output.trim(),"utf8"))).toEqual(graph.projects.app);
   expect(file.errors).not.toContain(marker);
   const corrupted=await invoke(request,"de",worker,"0".repeat(64));
   expect(corrupted.code).toBe(1);
   expect(corrupted.output).toBe("");
   expect(corrupted.errors).not.toContain(marker);
   const missing=await invoke([tool,"show","project","absent","--json"],"en",worker);
   expect(missing.code).toBe(1);
   expect(missing.output).toBe("");
   expect(missing.errors).toContain("Unknown build project: absent");
  });
  await checkCancellation?.();
 },{owner:"public-project-publisher",maximumElapsedMilliseconds:240000,arguments:request});
},240000);
}
