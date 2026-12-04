import {expect,test} from "bun:test";
import {copyFile,mkdir,readFile,writeFile,symlink,readdir,lstat,unlink} from "node:fs/promises";
import {join,dirname,relative} from "node:path";
import {pathToFileURL, fileURLToPath} from "node:url";
import {createHash} from "node:crypto";
import {deflateSync} from "node:zlib";

const mode=process.env.SEMIO_PROOF_RUN_MANY;
if((mode==="1"||mode==="split-prepare"||mode==="split-plan")&&process.env.SEMIO_NATIVE_STORAGE_BACKEND==="directory-partition"&&process.env.SEMIO_PRIVATE_REPOSITORY_PARENT){
 const {runSplitFixture}=await import("./verify-run-many-receipt.ts");
 test("public native inputs and split run-many producer receipts",()=>runSplitFixture(fileURLToPath(import.meta.url),mode==="1"?"execute":mode==="split-plan"?"plan":"prepare"),260000);
}else{
const source=process.cwd(),library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const from=(path:string)=>import(pathToFileURL(join(source,path)).href);
const {privateRepositoryWorkspaceV1}=await from(library+"/🧪️testing/🧫️private-repository/🟦️.ts");
const {withRepositoryBuildGraphArtifactV1}=await from(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/🟦️.ts");
const {neutralBuildTargetV1,readBuildGraphV1}=await from(library+"/🏗️build/🕸️graph/🟦️.ts");
const {buildInvocationGraphSelectionV1,closeBuildOwnerAdmissionV1,readBuildOwnerRegistryV1}=await from(library+"/🏗️build/🕸️graph/🚪️admission/🟦️.ts");
const {createIssuedResourceControlV1}=await from("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const sourceFixture=JSON.parse(await readFile(join(source,library,"🏗️build/🧮️task-model/📥️declared-inputs/🧪️tests/🔣️.json"),"utf8"));
const {parseBuildInvocationV1,resolveBuildInvocationV1}=await from(library+"/🏗️build/🧭️invocation/🟦️.ts");
sourceFixture.graph.projects.app.targets.build.dependsOn=["lib:build"];
sourceFixture.graph.projects.app.targets.test={execution:{kind:"noop"},dependsOn:["app:build"]};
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
 const paths=[registryRelative,entry,testPolicy].map(path=>path.split("/")),records=new Map<string,Set<string>>();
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
 const door=join(dirname(fileURLToPath(import.meta.url)),"input-fixture-door.ts");
 await writeFile(join(root,entry),`import ${JSON.stringify(pathToFileURL(door).href)};\n`);
 await writeFile(join(root,registryRelative),registry);
 await writeFile(join(root,"package.json"),'{"workspaces":[]}');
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

async function materializeGitFacts(root:string){
 const git=join(root,".cache","fixture-git");
 await Promise.all(["objects","refs/heads","info"].map(directory=>mkdir(join(git,directory),{recursive:true})));
 const object=async(type:string,contents:string)=>{
  const bytes=Buffer.from(`${type} ${Buffer.byteLength(contents)}\0${contents}`),id=createHash("sha1").update(bytes).digest("hex");
  await mkdir(join(git,"objects",id.slice(0,2)),{recursive:true});
  await writeFile(join(git,"objects",id.slice(0,2),id.slice(2)),deflateSync(bytes));
  return id;
 };
 const tree=await object("tree",""),commit=await object("commit",`tree ${tree}\nauthor Fixture <fixture@example.invalid> 1700000000 +0000\ncommitter Fixture <fixture@example.invalid> 1700000000 +0000\n\nEmpty fixture baseline\n`);
 await writeFile(join(git,"HEAD"),"ref: refs/heads/fixture\n");
 await writeFile(join(git,"refs/heads/fixture"),commit+"\n");
 await writeFile(join(git,"config"),"[core]\n\trepositoryformatversion = 0\n\tbare = false\n");
 await writeFile(join(git,"info/exclude"),"/*\n!/src/\n/src/*\n!/src/lib/\n/src/lib/*\n!/src/lib/changed file.ts\n");
 await writeFile(join(root,"src/lib/changed file.ts"),"export const changed=true;\n");
 return git;
}

const projectOnly=process.env.SEMIO_PROOF_PROJECT_ONLY==="1";

test.skipIf(projectOnly)("public native inputs and dry runs consume owned, retained graph publications",async()=>{
 const affectedMode=process.env.SEMIO_PROOF_AFFECTED,affectedRead=affectedMode==="read",onlyAffected=affectedRead||affectedMode==="execute",onlyTaskPlan=process.env.SEMIO_PROOF_TASK_PLAN==="1",runManyMode=process.env.SEMIO_PROOF_RUN_MANY,onlyMany=runManyMode==="1"||runManyMode==="planning"||runManyMode==="execute"||(runManyMode==="publish"||runManyMode==="publish-only"),onlyInputs=process.env.SEMIO_PROOF_TASK_INPUTS==="1",retainedInputs=onlyInputs&&process.env.SEMIO_PROOF_INPUTS_RETAINED_ONLY==="1";
 const root=repo.root,declared=await materialize(root);
 const git=await materializeGitFacts(root);
 const owners=Object.values(sourceFixture.graph.projects).map(value=>{
  const {name,root}=value as {name:string;root:string};
  return {name,root,manifest:join(root,"📋️project.json"),packages:[]};
 });
 const registry=readBuildOwnerRegistryV1({version:1,owners,catalogProviders:[]});
 const registrySource=JSON.stringify(registry);
 await writeFile(join(root,"📋️build-owners.json"),registrySource);
 const digest=(value:unknown)=>createHash("sha256").update(JSON.stringify(value)).digest("hex");
 const manyMcp=onlyMany?(JSON.parse(await readFile(join(source,library,"../🔌️mcp/🧪️tests/🧫️fixtures/🏗️build-surface.json"),"utf8")).vectors as {id:string;tool:string;argv:string[];arguments:Record<string,unknown>}[]).find(row=>row.id==="run-many-semio-plan"):undefined;
 const examples=onlyInputs?[
  ...["app:build","app:empty","app:configured:dev"].map(selected=>({args:["inputs",selected],kind:"inputs",selected,capture:false,error:undefined})),
  ...["app:cycle","app:configured:absent","app:bad-edge"].map(selected=>({args:["inputs",selected],kind:"inputs-refused",selected,capture:false,error:sourceFixture.refusals[selected]??sourceFixture.targetRefusals[selected]})),
 ]:onlyMany?[
  {args:["run-many","-t","build","-p","app,leaf","--dry-run"],kind:"many",selected:["app:build","leaf:build"]},
  {args:manyMcp!.argv,kind:"many-mcp",selected:["app:build","leaf:build"]},
 ]:[
  {args:["inputs","app:build"],kind:"inputs",selected:"app:build"},
  {args:["run","app:build","--dry-run","--json"],kind:"plan",selected:"app:build"},
  {args:["run","app:test","--dry-run","--json"],kind:"plan",selected:"app:test"},
  {args:["affected","--targets=build","--files=src/lib/ä.ts","--dry-run","--json"],kind:"affected",selected:["app:build","leaf:build","lib:build"]},
  {args:["affected","--targets=build","--dry-run","--json"],kind:"affected",selected:["app:build","leaf:build","lib:build"],capture:true},
  {args:["affected","--targets=build","--files=outside.txt","--dry-run","--json"],kind:"affected",selected:[]},
  {args:["affected","--targets=loop-a","--configuration=prototype","--files=src/app/main.ts","--dry-run","--json"],kind:"cycle",error:"Build task dependency cycle: app:loop-a:prototype -> app:loop-b:prototype -> app:loop-a:prototype"},
 ];
 for(const row of onlyAffected||onlyTaskPlan||runManyMode==="execute"||runManyMode==="publish-only"?[]:examples){
  const request=["--tool=semio",...row.args];
  const resolved=resolveBuildInvocationV1(root,parseBuildInvocationV1(request).args);
  const selection=buildInvocationGraphSelectionV1(resolved.args);
  const closure=await closeBuildOwnerAdmissionV1(selection,registry,async (owner:{name:string;manifest:string})=>{
   const project=JSON.parse(await readFile(join(root,owner.manifest),"utf8"));
   const dependencies=[...new Set(sourceFixture.graph.dependencies.filter((edge:{source:string})=>edge.source===owner.name).map((edge:{target:string})=>edge.target))];
   const files=[owner.manifest,join(project.root,"📜️script.ts")].filter(file=>file in declared);
   return {project,files,observedFiles:files,dependencies};
  });
  expect(closure.owners).toContain("app");
  if(!row.kind.startsWith("inputs"))expect(closure.owners.toSorted()).toEqual(["app","leaf","lib"]);
  const graph=readBuildGraphV1({...sourceFixture.graph,admission:{selection,registry:digest(registry),closure:digest(closure)}});
 await repo.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"graph:public-inputs-fixture",0);
  await withRepositoryBuildGraphArtifactV1(root,graph,original,phase,async(pin:{path:string;digest:string})=>{
   expect(createHash("sha256").update(await readFile(pin.path)).digest("hex")).toBe(pin.digest);
   const run=async(executable:string,language:string,implementation:string)=>{
    const env={...process.env,SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_ADMITTED_GRAPH_WORKER:undefined,SEMIO_ADMITTED_TASK_INPUTS:undefined,SEMIO_TOOL_REPO:undefined,
      SEMIO_REPO_PROFILE:"1",SEMIO_BUILD_SERVICE:"off",SEMIO_PRIVATE_REPOSITORY:root,SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(request),
      GIT_DIR:row.capture?git:undefined,GIT_WORK_TREE:row.capture?root:undefined,
      SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest,SEMIO_INPUTS_OWNER_DECLARATIONS:JSON.stringify(declared),SEMIO_RUNTIME_CACHE:join(source,".cache/b/t/m")};
    const child=Bun.spawn([executable,`--lang=${language}`,...request],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
    const timer=setTimeout(()=>child.kill("SIGTERM"),45000);
    try{
     const [code,stdout,stderr]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);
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
      expect(stderr.includes("inputs.native-task.refused"),stderr).toBe(implementation==="rust");
      return row.error;
     }
     expect(code,`${request.join(" ")}: ${stderr}`).toBe(0);
     const result=JSON.parse(stdout);
     if(row.kind==="inputs"){
      expect(stderr.split("\n").some(line=>line.includes("inputs.projection")&&line.endsWith("\t"+implementation)),stderr).toBe(true);
      if(onlyInputs)expect(stderr.includes("inputs.native-task.served"),stderr).toBe(implementation==="rust");
      expect(result).toEqual(sourceFixture.projections[String(row.selected)].map((item:{pattern?:string})=>item.pattern==="declared"?{...item,pattern:"src/leaf/declared"}:item));
     }else{
      expect(stderr.includes("build:semio:native-dry-run"),stderr).toBe(implementation==="rust");
      const task=(id:string)=>id.split(":").slice(0,2).join(":");
      expect(result.selected.map(task)).toEqual(Array.isArray(row.selected)?row.selected:[row.selected]);
      const edges=Object.fromEntries(Object.entries(result.tasks.dependencies).map(([id,dependencies])=>[task(id),(dependencies as string[]).map(task)]));
      const expected={"app:build":["lib:build"],"lib:build":["leaf:build"],"leaf:build":[]};
      expect(edges).toEqual(row.kind==="affected"&&Array.isArray(row.selected)&&!row.selected.length?{}:row.selected==="app:test"?{...expected,"app:test":["app:build"]}:expected);
     }
     return stdout;
    }finally{clearTimeout(timer);}
   };
   const output=await run(retainedInputs?retained:gate,"en",retainedInputs?"typescript":"rust");
   expect(await run(retained,"de","typescript")).toBe(output);
   if(row.kind==="many-mcp"){
    const [{Client},{StdioClientTransport}]=await Promise.all([import("@modelcontextprotocol/sdk/client/index.js"),import("@modelcontextprotocol/sdk/client/stdio.js")]);
    const env=Object.fromEntries(Object.entries({...process.env,SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_ADMITTED_GRAPH_WORKER:undefined,SEMIO_TOOL_REPO:undefined,
     SEMIO_REPO_PROFILE:"1",SEMIO_BUILD_SERVICE:"off",SEMIO_PRIVATE_REPOSITORY:root,SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(row.args),
     SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest,SEMIO_INPUTS_OWNER_DECLARATIONS:JSON.stringify(declared),SEMIO_RUNTIME_CACHE:join(source,".cache/b/t/m"),
    }).flatMap(([key,value])=>value===undefined?[]:[[key,value]]));
    const client=new Client({name:"semio-run-many-fixture",version:"1.0.0"});
    try{
     await client.connect(new StdioClientTransport({command:gate,args:["mcp","--repo",root],cwd:root,env}));
     const result=await client.callTool({name:manyMcp!.tool,arguments:manyMcp!.arguments},undefined,{timeout:45000});
     const details=result.structuredContent;
     expect(result.isError,JSON.stringify(result.content)).not.toBe(true);
     expect(details?.command).toEqual(["repo",...row.args]);
     expect(details?.data).toEqual(JSON.parse(output));
     expect(details?.stderr).toContain("dry-run.native");
    }finally{await client.close();}
   }
  });
 },{owner:"public-inputs-publisher",maximumElapsedMilliseconds:120000,arguments:request});
 }
 if(onlyInputs||runManyMode==="planning")return;
 const taskCases:ReadonlyArray<readonly [string,readonly string[],("explicit"|"git"|"outside"|"many")?]>=affectedRead?[
  ["unpublished",[],"explicit"],["unpublished",[],"git"],["unpublished",[],"outside"],
 ]:[
  ["execute",["--","one with spaces","ä's literal"]],["execute",["--","one with spaces","ä's literal"],"many"],["failure",[]],...(process.platform==="win32"?[]:[["cancel",[]] as const]),
  ["execute",["--","one with spaces","ä's literal"],"explicit"],["execute",[],"git"],["execute",[],"outside"],
 ];
 for(const [target,forwarded,scope] of taskCases){
  const many=scope==="many",affected=many?undefined:scope;
  if(onlyAffected&&!affected||onlyTaskPlan&&affected||onlyMany&&!many)continue;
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
    const run=async(executable:string,language:string,implementation:string)=>{
     const trace=join(root,".cache",`task-${scope??target}-${implementation}.jsonl`);
     const env={...process.env,SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_ADMITTED_GRAPH_WORKER:undefined,SEMIO_TOOL_REPO:undefined,SEMIO_NATIVE_REPO_TASK_EXECUTABLE:undefined,
      SEMIO_REPO_PROFILE:"1",SEMIO_BUILD_SERVICE:"off",SEMIO_PRIVATE_REPOSITORY:root,SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(request),SEMIO_NATIVE_TASK_PROOF_TRACE:trace,
      GIT_DIR:affected==="git"?git:undefined,GIT_WORK_TREE:affected==="git"?root:undefined,
      SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest,SEMIO_INPUTS_OWNER_DECLARATIONS:JSON.stringify(declared),SEMIO_RUNTIME_CACHE:join(source,".cache/b/t/m")};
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
      expect(stderr.split("\n").filter(line=>line.includes('"command":"build:semio:native-affected-projects"')).length,stderr).toBe(affected&&implementation==="rust"?1:0);
      if(affected==="outside"||affectedRead){
       expect(stdout).toBe("[semio] no affected tasks\n");
       expect(await Bun.file(trace).exists()).toBe(false);
       return [];
      }
      expect(stderr.split("\n").filter(line=>line.includes('"command":"build:semio:native-task-plan"')).length,stderr).toBe(implementation==="rust"?1:0);
      if(onlyMany)expect(stderr.includes("graph.native-run-many-selection.served"),stderr).toBe(implementation==="rust");
      const native=stderr.split("\n").filter(line=>line.includes("semio.task.launch")&&line.endsWith("\tnative"));
      expect(native.length,stderr).toBe(implementation==="rust"?(target==="execute"?2:1):0);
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
    expect(await run(gate,"en","rust")).toEqual(await run(retained,"de","typescript"));
   });
  },{owner:"public-task-publisher",maximumElapsedMilliseconds:120000,arguments:request});
 }
 if(onlyAffected||onlyTaskPlan||onlyMany)return;
 const request=["test","src/app/main.ts","--dry-run","--json"];
 const testRoot=join(root,"test");
 await materialize(testRoot,true);
 const check=async(executable:string,language:string)=>{
  const env={...process.env,SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_BUILD_SERVICE:"off",SEMIO_PRIVATE_REPOSITORY:testRoot,
   SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(request),SEMIO_RUNTIME_CACHE:join(source,".cache/b/t/m")};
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
},180000);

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
       SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest,SEMIO_INPUTS_OWNER_DECLARATIONS:JSON.stringify(declared),SEMIO_RUNTIME_CACHE:join(source,".cache/b/t/m")};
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
     SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:pin.digest,SEMIO_INPUTS_OWNER_DECLARATIONS:JSON.stringify(declared),SEMIO_RUNTIME_CACHE:join(source,".cache/b/t/m")};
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
 const graph=readBuildGraphV1({...sourceFixture.graph,...catalogue?{unavailable:[withheld]}:{},admission:{selection,registry:digest(registry),closure:digest(closure)}});
 await repo.invoke(async original=>{
  const phase=createIssuedResourceControlV1(original,"graph:public-project-publish",0);
  await withRepositoryBuildGraphArtifactV1(root,graph,original,phase,async(pin:{path:string;digest:string})=>{
   expect(createHash("sha256").update(await readFile(pin.path)).digest("hex")).toBe(pin.digest);
   const invoke=async(command:readonly string[],language:string,worker:string|undefined,checksum=pin.digest)=>{
    const child=Bun.spawn([retained,`--lang=${language}`,...command],{cwd:root,env:{...process.env,SEMIO_WORKSPACE_ROOT:undefined,REPO_ROOT:undefined,SEMIO_ADMITTED_GRAPH_WORKER:undefined,SEMIO_TOOL_REPO:undefined,
     SEMIO_LANGUAGE:language,SEMIO_REPO_PROFILE:"1",SEMIO_PRIVATE_REPOSITORY:root,SEMIO_INPUTS_PROOF_SOURCE:source,SEMIO_INPUTS_REQUEST:JSON.stringify(command),SEMIO_PROOF_PROJECT_WORKER:worker,
     SEMIO_BUILD_GRAPH_PATH:pin.path,SEMIO_BUILD_GRAPH_DIGEST:checksum,SEMIO_INPUTS_OWNER_DECLARATIONS:JSON.stringify(declared),SEMIO_RUNTIME_CACHE:join(source,".cache/b/t/m")},stdout:"pipe",stderr:"pipe"});
    const timer=setTimeout(()=>child.kill("SIGTERM"),16000);
    try{const [code,output,errors]=await Promise.all([child.exited,new Response(child.stdout).text(),new Response(child.stderr).text()]);return {code,output,errors};}finally{clearTimeout(timer);}
   };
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
   const marker="graph.native-project.served";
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
   expect(corrupted.errors).not.toContain("graph.native-project.served");
   const missing=await invoke([tool,"show","project","absent","--json"],"en",worker);
   expect(missing.code).toBe(1);
   expect(missing.output).toBe("");
   expect(missing.errors).toContain("Unknown build project: absent");
  });
 },{owner:"public-project-publisher",maximumElapsedMilliseconds:240000,arguments:request});
},240000);
}
