import {expect,test} from "bun:test";
import {mkdir,readFile,stat,symlink,writeFile} from "node:fs/promises";
import precisionCases from "./public-authored-precision.json" with {type:"json"};
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const source=resolve(process.env.SEMIO_WORKSPACE_ROOT!);
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const from=(path:string)=>import(pathToFileURL(join(source,library,path)).href);
const {privateRepositoryWorkspaceV1}=await from("🧪️testing/🧫️private-repository/🟦️.ts");
const {readBuildOwnerRegistryV1}=await from("🏗️build/🕸️graph/🚪️admission/🟦️.ts");
const gate=process.env.SEMIO_PROOF_NATIVE_REPO!;
const native=process.env.SEMIO_PROOF_AUTHORED_EXPECT==="native";
const direct=process.env.SEMIO_PROOF_AUTHORED_DIRECT==="1";
const projectQuery=process.env.SEMIO_PROOF_AUTHORED_PROJECT==="1";
if(direct&&projectQuery)throw Error("Ordinary project fixture requires the normal public build entry");
const language=process.env.SEMIO_PROOF_AUTHORED_LANGUAGE==="de"?"de":"en";
const warm=process.env.SEMIO_PROOF_WARM_INPUTS;
const asJson=(value:unknown)=>JSON.stringify(value);

test(projectQuery?"public fresh project infers the declared owner":"public fresh selected Inputs infer authored targets and physical dependencies",async()=>{
 const workspace=await privateRepositoryWorkspaceV1("graph"),root=workspace.root;
 const precision=precisionCases.cases.find(row=>row.mode===(process.env.SEMIO_PROOF_AUTHORED_PRECISION??"authored"));
 if(precision===undefined)throw Error("Declared precision fixture required");
 const rules=await stat(join(root,library,"🏗️build/📥️inputs/🎯️precision/🔣️.json")).catch((error:NodeJS.ErrnoException)=>{
  if(error.code!=="ENOENT")throw error;
 });
 expect(rules?.isFile()??false).toBe(precision.rulesExist);
 const toolCheckout=process.env.SEMIO_PROOF_AUTHORED_TOOL_CHECKOUT;
 if(toolCheckout){
  const {adoptInstalledRustToolchainForV1}=await from("🧪️testing/🧫️private-repository/🧰️adoption/🟦️.ts");
  if(!adoptInstalledRustToolchainForV1(root,toolCheckout))throw Error("Prepared pinned Rust toolchain required");
 }
 await workspace.prepare("tools","dependencies","products","diagnostics","nx","rust");
 const names=["fresh-app","fresh-lib","fresh-alt","fresh-aux"],app="src/fresh-app";
 const owners=names.map(name=>({name,root:"src/"+name,manifest:"src/"+name+"/📋️project.json",packages:[name]}));
 const manifest=JSON.parse(await readFile(join(root,"package.json"),"utf8"));
 const appended=owners.map(owner=>owner.root);
 manifest.workspaces=[...manifest.workspaces,...appended];
 await writeFile(join(root,"package.json"),asJson(manifest));
 for(const owner of owners){
  await mkdir(join(root,owner.root),{recursive:true});
  const packageJson={name:owner.name,version:"1.0.0",type:"module",exports:"./index.ts",
   ...(owner.name==="fresh-app"?{dependencies:{"fresh-aux":"workspace:*"}}:{})};
  await writeFile(join(root,owner.root,"package.json"),asJson(packageJson));
  await writeFile(join(root,owner.root,"index.ts"),"export const value = 1;\n");
  await symlink(join(root,owner.root),join(root,"node_modules",owner.name),"dir");
  if(owner.name!=="fresh-app")await writeFile(join(root,owner.manifest),asJson({
   name:owner.name,root:owner.root,namedInputs:{default:["{projectRoot}/index.ts"]},
   targets:{build:{executor:"repo:noop",inputs:["default"],outputs:[]}},
  }));
 }
 await writeFile(join(root,"📋️build-owners.json"),asJson(readBuildOwnerRegistryV1({version:1,owners,catalogProviders:[]})));
 const script=join(root,app,"📜️script.ts"),mutated=process.env.SEMIO_PROOF_AUTHORED_MUTATION==="1";
 const proof=mutated?"alternate":"runtime",imported=mutated?"fresh-alt":"fresh-lib";
 await writeFile(join(root,app,proof+".ts"),"export const local = 2;\n");
 await writeFile(script,'import { value } from "'+imported+'";\nimport { local } from "./'+proof+'.ts";\nexport const run = () => value + local;\n');
 await writeFile(join(root,app,"📋️project.json"),asJson({
  name:"fresh-app",root:app,namedInputs:{default:["{projectRoot}/📜️script.ts"]},
  targets:{build:{executor:"repo:script",options:{cwd:app,command:"repo ./📜️script.ts build"},
   inputs:["default","^default","{projectRoot}/"+proof+".ts"],outputs:[]}},
 }));
 if(direct){
  const registryPath="🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json";
  const launcher=JSON.parse(await readFile(join(root,registryPath),"utf8"));
  const door=new URL("./authored-owner-fixture-door.ts",import.meta.url);
  await writeFile(join(root,launcher.implementation.entries.build.script),`import ${JSON.stringify(door.href)};\n`);
 }
 const started=performance.now();
 const runtime=join(root,".cache","rt");
 await mkdir(runtime,{mode:0o700});
 const environment={...process.env,XDG_RUNTIME_DIR:runtime,SEMIO_WORKSPACE_ROOT:root,REPO_ROOT:root,SEMIO_REPO_BINARY:gate,
  SEMIO_PROOF_AUTHORED_SOURCE:source,
  SEMIO_BUILD_REUSE_GRAPH:undefined,SEMIO_BUILD_GRAPH_PATH:undefined,SEMIO_BUILD_GRAPH_DIGEST:undefined,
  ...projectQuery?{SEMIO_BUILD_GRAPH_POLICY:undefined,SEMIO_BUILD_GENERATION_PIN:undefined}:{},
  SEMIO_SCRIPT_PROCESS_INVOCATION:undefined,SEMIO_SCRIPT_PROCESS_OWNER:undefined,SEMIO_BUILD_SERVICE:"off",SEMIO_FLEET_GRAPH:"off",SEMIO_REPO_PROFILE:"1"};
 if(!direct){
  const lockScope=join(root,".cache","lock-inputs");
  await mkdir(lockScope);
  await writeFile(join(lockScope,"package.json"),asJson({name:"authored-owner-lock-fixture",private:true,workspaces:appended}));
  for(const member of appended){
   await mkdir(join(lockScope,member),{recursive:true});
   const bytes=await readFile(join(root,member,"package.json"));
   await writeFile(join(lockScope,member,"package.json"),bytes);
  }
  const lock=Bun.spawn([gate,"--repo",root,"--lang="+language,"tools","exec","--light","bun","--","install","--lockfile-only","--ignore-scripts"],{
   cwd:lockScope,env:environment,stdout:"pipe",stderr:"pipe",signal:AbortSignal.timeout(10000),
  });
  const [lockCode,lockOutput,lockNotes]=await Promise.all([lock.exited,lock.stdout.text(),lock.stderr.text()]);
  expect(lockCode,lockOutput+lockNotes).toBe(0);
  type Lock={workspaces:Record<string,unknown>;packages:Record<string,unknown>};
  const readLock=async(path:string)=>Bun.JSONC.parse(await readFile(join(path,"bun.lock"),"utf8")) as Lock;
  const [original,authored]=await Promise.all([readLock(root),readLock(lockScope)]);
  delete authored.workspaces[""];
  for(const key of ["workspaces","packages"] as const){
   for(const name of Object.keys(authored[key]))expect(Object.hasOwn(original[key],name),name).toBe(false);
   Object.assign(original[key],authored[key]);
  }
  expect(Object.keys(original.workspaces).sort()).toEqual(["",...manifest.workspaces].sort());
  await writeFile(join(root,"bun.lock"),asJson(original)+"\n");
 }
 const queryStarted=performance.now();
 const request=projectQuery?["show","project","fresh-app","--json"]:["--workers=off","--graph-policy=fresh","inputs","fresh-app:build"];
 const query=Bun.spawn([gate,"--repo",root,"--lang="+language,"--tool=semio",...request],{
  cwd:root,env:environment,stdout:"pipe",stderr:"pipe",
 });
 const timer=setTimeout(()=>query.kill("SIGTERM"),direct?45000:warm!==undefined?175000:115000);
 try{
  const diagnostic=async()=>{let content="";for await(const text of query.stderr.pipeThrough(new TextDecoderStream())){process.stderr.write(text);content+=text;}return content;};
  const [code,stdout,stderr]=await Promise.all([query.exited,query.stdout.text(),diagnostic()]);
  const queryFinished=performance.now();
  if(code!==precision.status){
   const {hostEndpointsV1}=await from("🏗️build/🏡️resident/📨️protocol/📍️endpoint/🏠️host/🟨️.mjs");
   const {directory}=hostEndpointsV1("0".repeat(64),environment,process.platform,undefined,root);
   const {readdir}=await import("node:fs/promises");
   const names:string[]=await readdir(directory).catch(()=>[]);
   for(const name of names.filter(name=>/^host-[0-9a-f]{12}\.log$/u.test(name))){
    const log=Bun.file(join(directory,name)),tail=await log.slice(Math.max(0,log.size-32768)).text();
    console.error(asJson({failedHost:name,tail}));
   }
  }
  expect(code,stderr).toBe(precision.status);
  if(precision.status!==0){
   expect(stdout).toBe("");
   expect(stderr).toContain(precision.error!);
   return;
  }
  const output=JSON.parse(stdout);
  if(direct){
   expect(output.project).toBe("fresh-app");
   expect(output.targets).toContain("build");
   expect(output.files).toContain(app+"/"+proof+".ts");
   expect(output.dependencies).toEqual(["fresh-aux",imported].sort());
   if(native)expect(output.observedScript).toBe(true);
  }else if(projectQuery){
   expect(output.name).toBe("fresh-app");expect(output.root).toBe(app);
   expect(typeof output.targets.build.execution).toBe("object");
  }else{
   expect(output.length).toBeGreaterThan(0);
   expect(stderr).not.toContain("dependencies.ensure-load");
   for(const phase of ["graph.host.connect","graph.host.plan"])expect(stderr).toMatch(new RegExp("\\t"+phase.replaceAll(".","\\.")+"\\t"));
   expect(stdout).toContain(proof+".ts");
   expect(stdout).toContain(imported+"/index.ts");
   expect(stdout).not.toContain((mutated?"fresh-lib":"fresh-alt")+"/index.ts");
  }
  let proofLog=stderr;
  let hostLogPath:string|undefined;
  if(!direct){
   const status=Bun.spawn([gate,"--repo",root,"--lang="+language,"service","host","status","--json"],{
    cwd:root,env:environment,stdout:"pipe",stderr:"pipe",signal:AbortSignal.timeout(10000),
   });
   const [statusCode,report,notes]=await Promise.all([status.exited,status.stdout.text(),status.stderr.text()]);
   expect(statusCode,notes).toBe(0);
   const {identity}=JSON.parse(report);
   expect(identity.root).toBe(root);
   hostLogPath=identity.log;
   const hostLog=await readFile(identity.log,"utf8");
   proofLog+=hostLog;
   console.log(asJson({coldHostPid:identity.pid,hostLogBytes:Buffer.byteLength(hostLog),
    authoredPhases:[...new Set(proofLog.match(/graph[.]native-authored-owner[.][a-z-]+/gu)??[])],
    relatedDiagnostics:hostLog.split("\n").filter(line=>/authored.owner|failed|fallback|refused/iu.test(line)).slice(-20).map(line=>line.slice(0,350))}));
  }
  if(warm!==undefined&&!direct&&!projectQuery){
   const {readdir}=await import("node:fs/promises");
   const snapshots=[];
   for(const relative of await readdir(runtime,{recursive:true})){
    if(!/(?:^|[/\\])plans-[^/\\]+[/\\][a-f0-9]{64}\.json$/u.test(relative))continue;
    const value=JSON.parse(await readFile(join(runtime,relative),"utf8"));
    if(value.graph?.admission?.selection)snapshots.push({name:relative,selected:value.graph.admission.selection,
     generationPin:typeof value.generationPin==="string",projects:Object.keys(value.graph.projects??{}).length});
   }
   console.log(asJson({selectedHandoff:snapshots}));
   const compare=async(binary:string,locale:string,policy:"current"|"default",selected:boolean)=>{
    const args=["inputs","fresh-app:build",...(policy==="current"?["--graph-policy=current"]:[])];
    const logStart=hostLogPath===undefined?0:(await stat(hostLogPath)).size;
    const start=performance.now();
    const child=Bun.spawn([binary,"--repo",root,"--lang="+locale,"--tool=semio",...args],{
     cwd:root,env:{...environment,SEMIO_REPO_BINARY:binary},stdout:"pipe",stderr:"pipe",signal:AbortSignal.timeout(warm==="baseline"?55000:85000),
    });
    const [exit,document,notes]=await Promise.all([child.exited,child.stdout.text(),child.stderr.text()]);
    const elapsedMs=performance.now()-start;
    const phases=notes.split("\n").filter(line=>/^\d+\t/u.test(line));
    const hostDelta=hostLogPath===undefined?"":await Bun.file(hostLogPath).slice(logStart).text();
    const hostTrace=hostDelta.split("\n").filter(Boolean).slice(-80).map(line=>line.slice(0,400));
    const progress=notes.split("\n").filter(line=>line && !/^#|^\d+\t/u.test(line)).slice(-50);
    console.log(asJson({warmInputs:policy,actor:binary,language:locale,selected,exit,elapsedMs,hostTrace,progress,stdoutBytes:Buffer.byteLength(document),
     sha256:new Bun.CryptoHasher("sha256").update(document).digest("hex"),phases}));
    expect(exit,notes).toBe(0);
    expect(document).toBe(stdout);
    expect(notes).toContain("door.runtime");
    expect(notes.includes("inputs.resident-slice.served"),notes).toBe(selected);
    if(selected){
     expect(notes).toContain("graph.native-resident-inputs");
     expect(notes).not.toContain("source.materialize.native");
    }
   };
   if(warm==="paired"){
    const predecessor=process.env.SEMIO_PROOF_WARM_INPUTS_PREDECESSOR;
    if(!predecessor)throw Error("Exact retained Inputs comparator required");
    expect(snapshots.some(row=>row.selected.kind==="tasks"&&row.selected.tasks?.length===1)).toBe(true);
    await compare(predecessor,"en","current",false);
    await compare(gate,"en","current",true);
    await compare(gate,"de","current",true);
    await compare(predecessor,"de","current",false);
   }else if(warm==="candidate"){
    await compare(gate,"en","current",true);
    await compare(gate,"de","current",true);
   }else{
    await compare(gate,language,"current",false);
    await compare(gate,language,"default",false);
   }
   if(warm==="paired"||warm==="candidate"){
    expect(stderr).not.toContain("inputs.resident-slice.served");
    const interrupted=Bun.spawn([gate,"--repo",root,"--lang=en","--tool=semio","inputs","fresh-app:build","--graph-policy=current"],{
     cwd:root,env:environment,stdout:"pipe",stderr:"pipe",signal:AbortSignal.timeout(20000),
    });
    let signalAt:number|undefined;
    const observeInterrupt=async()=>{
     let notes="";
     for await(const text of interrupted.stderr.pipeThrough(new TextDecoderStream())){
      notes+=text;
      if(signalAt===undefined&&(notes.includes("Checking the imports of the command implementation")||notes.includes("Command implementation unchanged since the last complete import check."))){
       signalAt=performance.now();
       interrupted.kill("SIGINT");
      }
     }
     return notes;
    };
    const [exit,document,notes]=await Promise.all([interrupted.exited,interrupted.stdout.text(),observeInterrupt()]);
    expect(signalAt,notes).toBeDefined();
    expect(exit,notes).toBe(130);
    expect(document).toBe("");
    expect(notes).not.toContain("inputs.resident-slice.served");
    console.log(asJson({cancelledInputs:true,exit,durationMs:performance.now()-signalAt!}));

    const sdk=join(process.env.SEMIO_PROOF_AUTHORED_TOOL_CHECKOUT!,"node_modules/@modelcontextprotocol/sdk");
    const [{Client},{StdioClientTransport}]=await Promise.all([
     import(pathToFileURL(join(sdk,"dist/esm/client/index.js")).href),
     import(pathToFileURL(join(sdk,"dist/esm/client/stdio.js")).href),
    ]);
    const client=new Client({name:"resident-selected-inputs-proof",version:"1"});
    let session:string|undefined;
    try{
     await client.connect(new StdioClientTransport({command:gate,args:["mcp","codex","--repo",root],cwd:root,
      env:{...environment,SEMIO_BUILD_GRAPH_POLICY:"current"}}));
     const answer=await client.callTool({name:"inputs",arguments:{target:"fresh-app:build",agent:"resident-selected-inputs",language:"de",tool:"semio"}},undefined,{timeout:65000});
     const body=answer.structuredContent;
     session=body?.agent?.session;
     expect(body?.ok,asJson(body)).toBe(true);
     expect(body?.data).toEqual(output);
     expect(body?.stderr).toContain("inputs.resident-slice.served");
     expect(body?.stderr).not.toContain("source.materialize.native");
     console.log(asJson({mcp:"inputs",language:"de",durationMs:body?.durationMs}));
    }finally{
     await client.close();
     if(session){
      const ended=Bun.spawnSync([gate,"--repo",root,"--lang=en","session","close",session,"--json"],{
       cwd:root,env:environment,stdout:"pipe",stderr:"pipe",timeout:15000,
      });
      expect(ended.exitCode,ended.stderr.toString()).toBe(0);
     }
    }
   }
  }
  expect(proofLog.includes("graph.native-authored-owner.targets")).toBe(native);
  expect(proofLog.includes("graph.native-authored-owner.imports")).toBe(native);
  if(native)expect(proofLog).toContain("fresh-app");
  console.log(asJson({language,native,direct,precision:precision.mode,mutation:proof,elapsedMs:performance.now()-started,fixtureSetupMs:queryStarted-started,queryMs:queryFinished-queryStarted,verificationMs:performance.now()-queryFinished,stdout}));
 }finally{clearTimeout(timer);if(query.exitCode===null){query.kill();await query.exited;}}
},warm==="paired"?480000:warm==="candidate"?340000:warm==="baseline"?295000:130000);
