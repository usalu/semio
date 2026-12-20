import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { createHash } from "node:crypto";
import { join } from "node:path";
import { nativeRepoActiveFrontendV1 } from "../🟦️.ts";
import { posix, win32 } from "node:path";
import { nativeRepoLayoutV1, registryHandoffRefusedV1 } from "../✅️verification/🟨️.mjs";
import launcherSchema from "../../../../🚀️launcher/📥️install/🧬️schema/🔣️.json" with { type: "json" };
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import { transformSync } from "esbuild";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import generationSchema from "../🧬️schema/🧬️generation.json" with { type: "json" };
import fixture from "../🧫️fixtures/🔣️.json" with { type: "json" };
import { compileJsonSchemaSubset } from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("actual-native-installer.ts",source,ts.ScriptTarget.Latest,true),policy=schema.$defs.Protocol.const,generationPolicy=generationSchema.$defs.Protocol.const;
test("native discovery stays per-user across a shared checkout",()=>{
 const db=new Database(":memory:"),validate=new Ajv({strict:true}).compile(schema.$defs.LayoutCase);
 try{for(const compiler of ["typescript","esbuild"]as const){const plan=actual("nativeRepoInstallationPlanV1",{nativeRepoLayoutV1},compiler);
 for(const row of fixture.layoutCases){expect(validate(row)).toBe(true);const path=row.platform==="win32"?win32:posix,result=plan(row.platform,row.home,row.localAppData,"a".repeat(64)),expected=db.query("SELECT CASE WHEN ?1='win32' THEN ?3||'\\Semio\\repo' ELSE ?2||'/.local/share/semio/repo' END root").get(row.platform,row.home,row.localAppData)as{root:string};expect(result.root).toBe(row.expected);expect(result.root).toBe(expected.root);const record={version:1,platform:row.platform,digest:"a".repeat(64),executable:result.executable,directory:result.directory,source:path.join(row.home,"source","repo"),mode:"prototype"};expect(new Ajv({strict:true}).validate(schema.$defs.Receipt,record)).toBe(true);expect(compileJsonSchemaSubset(schema.$defs.Receipt).validate(record)).toEqual([]);for(const invalid of [{...record,version:2},{...record,extra:true},{...record,backendDigest:"b".repeat(64)},{...record,executable:""}]){expect(new Ajv({strict:true}).validate(schema.$defs.Receipt,invalid)).toBe(false);expect(compileJsonSchemaSubset(schema.$defs.Receipt).validate(invalid).length).toBeGreaterThan(0);}}}
 expect(source).not.toContain("native-repo-path");
 const proof=readFileSync(new URL("../../../../📚️library/🧪️testing/📦️installed-frontend/🟦️.ts",import.meta.url),"utf8");expect(proof).not.toContain("native-repo-path");expect(proof).not.toContain("receiptFile");
 }finally{db.close();}
});
function actual(name:string,ports:Record<string,unknown>,compiler:"typescript"|"esbuild",program:ts.SourceFile=tree):any{
 const nodes=program.statements.filter((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text===name);expect(nodes).toHaveLength(1);const text=nodes[0]!.getText(program).replace(/^export\s/u,""),code=compiler==="typescript"?ts.transpileModule(text,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText:transformSync(text,{loader:"ts",target:"es2022"}).code;
 return new Function(...Object.keys(ports),code+";return "+name+";")(...Object.values(ports));
}
test("native user installation paths agree with neutral schema and SQLite",()=>{
 const oracle=new Database(":memory:"),validate=new Ajv({strict:false}).compile(schema),own=compileJsonSchemaSubset(schema);try{for(const compiler of ["typescript","esbuild"]as const){const plan=actual("nativeRepoInstallationPlanV1",{nativeRepoLayoutV1},compiler);
 for(const row of fixture.cases){const result=plan(row.platform,row.home,row.localAppData,"a".repeat(64)),{root,...document}=result;expect(validate(document),JSON.stringify(validate.errors)).toBe(true);expect(own.validate(document)).toEqual([]);expect(result.directory).toBe(row.directory);expect(result.executable).toBe(row.executable);const expected=oracle.query("SELECT CASE WHEN ?1='win32' THEN ?3||'\\Semio\\repo\\bin' ELSE ?2||'/.local/bin' END directory").get(row.platform,row.home,row.localAppData)as{directory:string};expect(result.directory).toBe(expected.directory);expect(root.length).toBeLessThanOrEqual(256);}
 for(const args of [["aix","/home/dev","","a".repeat(64)],["linux","relative","","a".repeat(64)],["win32","C:\\Users\\dev","","a".repeat(64)],["linux","/home/"+"a".repeat(240),"","a".repeat(64)],["linux","/home/dev","","invalid"],["linux","/home/a:b","","a".repeat(64)]])expect(()=>plan(...args)).toThrow();
 }
 }finally{oracle.close();}
});
test("the declared installer owns build dependency, Original probes and persistent host setup",()=>{
 const project=JSON.parse(readFileSync(new URL("../../📋️project.json",import.meta.url),"utf8"));expect(project.targets.install.dependsOn).toEqual(["build"]);expect(project.targets.install.cache).toBe(false);expect(project.targets.install.options.command).toBe("repo ./📜️script.ts install");expect(project.targets["test-install"].metadata.semio.execution.kind).toBe("source");
 const installer=tree.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==="InstallScript")!.getText(tree);expect(installer).toContain("scriptInvocationBudget(this.invocation,compilerAdmissionBudgetV1(control))");expect(installer).toContain("scriptInvocationEnvironment(this.invocation,env)");expect(installer).toContain("signal:control.signal");expect(installer).toContain('await run("repo",["--help"],environment,true)');expect(installer).toContain('await run(source,["--help"],process.env,true)');expect(installer).toContain("generationPolicy.userPathFlag");
 const root=process.cwd(),read=(path:string)=>readFileSync(root+"/"+path,"utf8"),bootstrap="🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/";expect(read(bootstrap+"🐚️.sh")).toContain('"$BOOTSTRAP_REPO" run repo-mcp:install || return $?');expect(read(bootstrap+"🔵️.ps1")).toContain('@("run", "repo-mcp:install")');expect(read(bootstrap+"🔵️.ps1")).toContain("$publicDirectory");expect(read(".devcontainer/Dockerfile")).toContain("ENV PATH=/home/vscode/.local/bin:");expect(read(".devcontainer/Dockerfile")).not.toContain("/usr/local/bin/semio");expect(JSON.parse(read("📋️project.json")).targets.setup.dependsOn).toContain("repo-mcp:install");
});

test("the installer retains Original authority through probes and publishes the owned native command",async()=>{
 const declaration=tree.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==="InstallScript")!.getText(tree);
 for(const compiler of["typescript","esbuild"]as const)for(const incoming of[false,true])for(const row of fixture.invocationCases)for(const destination of row.mode==="ready"?fixture.destinationCases:[fixture.destinationCases[0]!]){
  expect(new Ajv({strict:true}).validate(schema.$defs.InvocationCase,row)).toBe(true);
  const control={signal:new AbortController().signal},failure=Error(row.mode),original={},source="/workspace/repo",calls:string[][]=[];
  const home="/Users/test",directory=home+"/.local/bin",plan={platform:"darwin",home,directory,executable:directory+"/repo",root:home+"/.local/share/semio/repo"};
  const ports={
   BundleScript:class{},createIssuedResourceControlV1:(value:unknown)=>{expect(value).toBe(original);expect(incoming).toBe(false);return control;},
   requireIssuedResourceControlInvocationV1:(phase:unknown,value:unknown)=>{expect(phase).toBe(control);expect(value).toBe(original);},
   checkResourceLeaseControl:(phase:unknown)=>expect(phase).toBe(control),
   checkScriptInvocation:(value:unknown)=>{expect(value).toBe(original);if(row.mode==="expired")throw failure;},
   nativeRepoPublicationV1:(root:string,value:unknown,phase:unknown)=>{expect(root).toBe("/workspace");expect(value).toBe(original);expect(phase).toBe(control);return {mode:"release",binary:source};},
   repositoryLeaseDirectoryV1:()=>"/workspace/leases",
   withNativeRepoInstallationArtifactV1:async(options:any,probe:(digest:string)=>Promise<unknown>,publish:(digest:string)=>Promise<void>)=>{
    expect(options).toMatchObject({source,mode:"release",platform:"darwin",leaseDirectory:"/workspace/leases",control});
    expect(options.expectedRelease).toBeUndefined();
    options.check();
    const digest="a".repeat(64),candidate=await probe(digest);
    await publish(digest);
    return candidate;
   },
   randomBytes:()=>Buffer.alloc(16, 1),generationPolicy,process:{platform:"darwin",env:{PATH:"/bin",SEMIO_BUILD_MODE:"release"}},homedir:()=>home,nativeRepoInstallationPlanV1:()=>plan,
   scriptInvocationBudget:(value:unknown,budget:number)=>{expect(value).toBe(original);return budget;},compilerAdmissionBudgetV1:()=>900,
   replacementEnvironmentV1:(env:object)=>env,
   scriptInvocationEnvironment:(value:unknown,env:object)=>({...env,original:value}),
   scriptResourceProcessEnvironmentV1:(phase:unknown,env:object)=>({...env,phase}),
   captureOwnedCommandResultV1:async(program:string,args:string[],cwd:string,options:any)=>{
    expect(options.control).toBe(control);expect(options.env.phase).toBe(control);
    expect(options.env.original).toBe(original);expect(cwd).toBe("/workspace");calls.push([program,...args]);
    if(program==="repo")expect(options.env.PATH).toBe(directory+":/bin");
    expect(options.control.signal).toBe(control.signal);expect(options).not.toHaveProperty("signal");expect(options.output).toEqual({maximumBytes:4096,maximumLines:16,overflow:"elide"});
    if(row.mode==="cancelled-probe")throw failure;
    return {status:row.mode==="tool-exit"?1:0,signal:row.mode==="tool-signal"?"SIGTERM":null,stdout:row.mode==="wrong-tool-output"?"":args.at(-1),stderr:row.mode==="wrong-tool-output"?args.at(-1):"progress"};
   },
   runOwnedCommand:async(program:string,args:string[],cwd:string,_label:string,budget:number,options:any)=>{
    expect(options.control).toBe(control);expect(options.signal).toBe(control.signal);expect(options.env.phase).toBe(control);
    expect(options.env.original).toBe(original);expect(budget).toBe(900);expect(cwd).toBe("/workspace");calls.push([program,...args]);
    if(args[0]==="--language=en"&&row.mode==="native-help-failure")throw failure;
    if(args[0]===generationPolicy.publishFlag&&!destination.accepted)throw failure;
    if(program==="repo")expect(options.env.PATH).toBe(directory+":/bin");
   },
   join:posix.join,installationPolicy:policy,Buffer,console:{log:()=>{}},startGraphServiceAfterInstallV1:async()=>{},stageNativeDaemonAfterInstallV1:async()=>true,publishNativeAfterInstallV1:async()=>true,nativeRepoActiveFrontendV1:()=>({generation:"g".repeat(64),frontend:"a".repeat(64),path:"/active/repo"}),
  };
  const text=declaration.replace(/^export /u,"").replace(/await Promise\.all\(\[import\(.*?\)\]\)/u,"[{requireGreenPublicationV1:async()=>{}},{fleetFetchContextV1:()=>({})}]"),code=compiler==="typescript"?ts.transpileModule(text,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText:transformSync(text,{loader:"ts",target:"es2022"}).code;
  const verifyTool=actual("probeNativeRepoToolDispatchV1",ports,compiler);
  const Command=new Function("probeNativeRepoToolDispatchV1",...Object.keys(ports),code+";return InstallScript;")(verifyTool,...Object.values(ports));
  const command=Object.assign(new Command(),{invocation:original,repoRoot:"/workspace",...(incoming?{incomingControl:control}:{})});
  const ready=row.published&&destination.accepted;
  const probeRefusal={"wrong-tool-output":"produced an incorrect response","tool-exit":"exited with 1 / Repo-Werkzeugaufruf endete mit 1: progress","tool-signal":"stopped by SIGTERM"}[row.mode as string];
  if(ready)await command.run([]);else if(probeRefusal)await expect(command.run([])).rejects.toThrow(probeRefusal);else await expect(command.run([])).rejects.toBe(failure);
  const probe=[...policy.toolProbe,"01".repeat(16)];
  const expected=[[source,"--help"],[source,...probe],[source,...policy.nativeProbe],[source,generationPolicy.publishFlag,"a".repeat(64),"release",generationPolicy.userPathFlag],["repo","--help"],["repo",...probe]];
  expect(calls).toEqual(expected.slice(0,row.mode==="ready"&&!destination.accepted?4:row.probes));
 }
});

 test("rendered Git hooks use the installed native boundary without running Git",async()=>{
 const {renderMicroCommitGitHook}=await import("../../../../📚️library/📦️packages/🟦️typescript/📇️inventory/📝️commit/🪝️hooks/🟦️.ts"),db=new Database(":memory:");try{for(const row of fixture.hookCases){expect(new Ajv({strict:true}).validate(schema.$defs.HookCase,row)).toBe(true);const body=renderMicroCommitGitHook(row.name as Parameters<typeof renderMicroCommitGitHook>[0]),expected=db.query("SELECT CASE WHEN ?='prepare-commit-msg' THEN 'prepare-commit-msg' ELSE 'reset' END verb").get(row.name)as{verb:string};expect(expected.verb).toBe(row.verb);expect(body).toContain('"$CLI" micro-commit '+expected.verb);expect(body).not.toContain("native-repo-path");expect(body).not.toContain("compose_resolve_bun");expect(body).not.toContain("$BUN");expect(body.indexOf('"$REPO_CLI_BIN"')).toBeLessThan(body.indexOf("LAUNCHER_CLI="));expect(body.indexOf("NATIVE_PIN=")).toBeLessThan(body.indexOf("command -v repo"));if(row.verb==="prepare-commit-msg")expect(body).toContain('micro-commit prepare-commit-msg "$1" "$2"');}}finally{db.close();}
 });

test("recovery publishes only the verified Rust command",async()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8")
  .replace(/await import\("[^"]+\/🦀️cargo\/🟦️.ts"\)/u,"await loadCargo()")
  .replace('await import("./🔨️build/🎚️ui-inputs/🟦️.ts")',"await loadUiInputs()")
  .replace('await import("./🔨️build/📦️release/🟦️.ts")',"await loadFrozenRelease()")
  .replace(/await Promise\.all\(\[import\(.*?\)\]\)/u,"await loadShare()");
 const program=ts.createSourceFile("native-publication.ts",source,ts.ScriptTarget.Latest,true),db=new Database(":memory:");
 try {
  for(const compiler of ["typescript","esbuild"] as const)for(const row of fixture.buildPublicationCases){
   const path=row.platform==="win32"?win32:posix,root=path.parse(row.binary).root,invocation={},control={},reader={},events:string[]=[];
   const failure=new Error("compiler refused");
   const uiInputs=Object.freeze([{path:"generated.rs",content:""}]);
   let checkpoints=0;
   const build=actual("runBuildScript",{
    process:{platform:row.platform},join:path.join,basename:path.basename,dirname:path.dirname,relative:path.relative,MODULE_DIR:"module",readNativeCallerAuthorityV1:()=>({original:{buildMode:row.mode}}),
    resolveMcpBin:()=>row.binary,scriptCompilerAdmissionControlV1:()=>control,
    checkResourceLeaseControl:(phase:unknown)=>{expect(phase).toBe(control);checkpoints++;},
    loadUiInputs:async()=>({
     projectRepoUiRustInputsV1:(workspace:string)=>{expect(workspace).toBe(root);expect(checkpoints).toBe(2);return uiInputs;},
     publishRepoUiRustInputsV1:(workspace:string,inputs:unknown,check:()=>void)=>{
      expect(workspace).toBe(root);expect(inputs).toBe(uiInputs);
      check();expect(checkpoints).toBe(3);events.push("ui-inputs");
     },
    }),
    loadShare:async()=>[{sourceClosureDigestV1:()=>({digest:"s".repeat(64)})},{shareBuiltArtifactsV1:async(_options:unknown,body:()=>Promise<void>)=>body(),builtArtifactsIdentityV1:()=>"identity"},{fleetFetchContextV1:()=>({})}],
    loadFrozenRelease:async()=>({
     buildFrozenRepoReleaseV1:async (options:any)=>{
      expect(options).toEqual({workspace:root,invocation,control});
      expect(checkpoints).toBe(1);
      events.push("ui-inputs","rust");if(row.rejected)throw failure;events.push("verified","publish");
     },
    }),
    loadCargo:async()=>({
     repositoryCargoNetworkV1:()=>({offline:true}),
     buildRepositoryCargoArtifacts:async (_manifest:string,argv:string[],workspace:string,options:any)=>{expect(workspace).toBe(root);expect(argv).toEqual(fixture.buildArtifactSelection);const locked=db.query("SELECT count(*) AS n FROM json_each(json_insert(?1, '$[#]', '--locked')) WHERE value='--locked'").get(JSON.stringify(argv)) as {n:number};expect(locked.n).toBe(1);expect(options.control).toBe(control);expect(options.invocation).toBe(invocation);events.push("rust");if(row.rejected)throw failure;},
     withRepositoryPublishedCargoExecutableV1:async (_manifest:string,name:string,workspace:string,mode:string,parent:unknown,phase:unknown,consume:Function)=>{expect(name).toBe(path.basename(row.binary));expect(workspace).toBe(root);expect(mode).toBe(row.mode);expect(parent).toBe(invocation);expect(phase).toBe(control);events.push("verified");return consume({path:"verified",receipt:{digest:"c".repeat(64)}},reader);},
    }),
    verifyCapturedCargoArtifactsV1:()=>{},repositoryLeaseDirectoryV1:()=>path.join(root,"leases"),
    stageVerifiedArtifactsV1:async(destination:string,owner:string,files:Map<string,string>,digests:Map<string,string>,options:any)=>{
     expect(destination).toBe(path.dirname(row.binary));expect(owner).toBe("module:native:"+row.mode);
     expect(files).toEqual(new Map([[path.basename(row.binary),"verified"]]));
     expect(digests).toEqual(new Map([[path.basename(row.binary),"c".repeat(64)]]));expect(options.control).toBe(reader);expect(options.leaseDirectory).toBe(path.join(root,"leases"));events.push("publish");
    },
   },compiler,program);
   let caught:unknown;try{await build({root,repoRoot:root,invocation,control});}catch(error){caught=error;}
   const expected=db.query("SELECT CASE WHEN ?1 THEN json_array('ui-inputs','rust') ELSE json_array('ui-inputs','rust','verified','publish') END events").get(Number(row.rejected)) as {events:string};
   expect(caught,row.id).toBe(row.rejected?failure:undefined);expect(events,row.id).toEqual(JSON.parse(expected.events));
  }
 } finally { db.close(); }
});


test("the installer verifies the active executable with cancellable bounded reads",()=>{
 const root=mkdtempSync(join(tmpdir(),"native-active-"));
 try{
  const [first,second]=fixture.activeFrontend.map((row,index)=>{
   const header=Buffer.from(row.header,"hex"),body=Buffer.alloc(row.bytes,row.fill),id=String(index+1).repeat(64),directory=join(root,generationPolicy.directory,id);
   header.copy(body);
   expect(createHash("sha256").update(body).digest("hex")).toBe(row.sha256);
   mkdirSync(directory,{recursive:true});
   const executable=join(directory,"repo");
   writeFileSync(executable,body);
   writeFileSync(join(directory,generationPolicy.receipt),JSON.stringify({frontend:row.sha256}));
   return {id,executable,digest:row.sha256};
  });
  const point=(generation:string)=>writeFileSync(join(root,generationPolicy.pointer),JSON.stringify({generation}));
  point(first.id);
  expect(()=>nativeRepoActiveFrontendV1("linux",root,second.digest)).toThrow("not the built");
  point(second.id);
  let checks=0;
  expect(nativeRepoActiveFrontendV1("linux",root,second.digest,()=>{checks++;})).toMatchObject({generation:second.id,frontend:second.digest});
  expect(checks).toBeGreaterThan(1);
  const stopped=Error("cancelled");
  expect(()=>nativeRepoActiveFrontendV1("linux",root,second.digest,()=>{throw stopped;})).toThrow(stopped);
  writeFileSync(second.executable,"tampered");
  expect(()=>nativeRepoActiveFrontendV1("linux",root,second.digest)).toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the install target is fixed to release and no launcher or publication path can install a prototype build",async()=>{
 const project=JSON.parse(readFileSync(new URL("../../📋️project.json",import.meta.url),"utf8")),root=process.cwd(),read=(path:string)=>readFileSync(root+"/"+path,"utf8"),library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
 expect(project.targets.install.metadata.semio.buildMode).toEqual({fixed:"release"});expect(project.targets.install.dependsOn).toEqual(["build"]);
 const setup=JSON.parse(read("📋️project.json")).targets.setup;expect(setup.dependsOn).toContain("repo-mcp:install");expect(setup.metadata.semio.buildMode).toEqual({fixed:"release"});
 expect(project.targets.build.outputs.some((output:string)=>output.includes("{options.env.SEMIO_BUILD_MODE}"))).toBe(true);
 const launches=[JSON.parse(read(library+"⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json")).install,JSON.parse(read(library+"🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json")).definitions.Stages.const.find((row:{name:string})=>row.name==="repo-mcp").arguments];
 for(const words of launches){expect(words).toEqual(["run","repo-mcp:install"]);expect(words.join(" ")).not.toContain("prototype");}
 const dispatch=read("🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch/🦀️.rs");expect(dispatch).not.toContain('mode == "prototype"');
 const declaration=tree.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==="InstallScript")!.getText(tree).replace(/^export /u,""),control={signal:new AbortController().signal},original={};
 const Command=new Function("BundleScript","createIssuedResourceControlV1","requireIssuedResourceControlInvocationV1","checkScriptInvocation","checkResourceLeaseControl","nativeRepoPublicationV1",transformSync(declaration,{loader:"ts",target:"es2022"}).code+";return InstallScript;")(class{},()=>control,()=>{},()=>{},()=>{},()=>({mode:"prototype",binary:"/workspace/.cache/bin/prototype/repo"}));
 await expect(Object.assign(new Command(),{invocation:original,repoRoot:"/workspace"}).run([])).rejects.toThrow("always the optimized release build");
});

test("the stale-repo install wait is bounded by its declared policy and its scenarios hold in an independent implementation",()=>{
 const admission="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🛂️admission/",read=(path:string)=>JSON.parse(readFileSync(process.cwd()+"/"+admission+path,"utf8"));
 const policy=read("🧬️schema/🔁️reinstall.json"),vector=read("🧪️tests/🔁️reinstall/🔣️.json");
 const source=["🔁️reinstall/🦀️.rs","🔁️reinstall/✈️flight/🦀️.rs"].map(path=>readFileSync(process.cwd()+"/"+admission+path,"utf8")).join("\n");
 const read_=(kind:"text"|"number")=>[...new Set([...source.matchAll(new RegExp(`\\b${kind}\\("([^"]+)"\\)`,"g"))].map(match=>match[1]!))];
 const text=read_("text"),number=read_("number");
 expect(text.length+number.length).toBeGreaterThan(0);
 const properties=Object.fromEntries([...text.map(key=>[key,{type:"string",minLength:1}]),...number.map(key=>[key,{type:"integer",minimum:1}])]);
 const validate=new Ajv().compile({type:"object",required:[...text,...number],properties});
 expect(validate(policy)).toBe(true);
 for(const key of [...text,...number]){const missing={...policy};delete missing[key];expect(validate(missing)).toBe(false);}
 expect(typeof policy.argvEnvironment==="string"&&policy.argvEnvironment.length>0).toBe(true);
 for(const key of ["maximumWaitSeconds","maximumHandoffs","timedOutExitCode","pollMilliseconds","progressSeconds","tempfailExitCode","terminatedExitCode","retryMaximum","retryPauseSeconds","retryPauseMaximumSeconds"])expect(Number.isInteger(policy[key])&&policy[key]>0).toBe(true);
 using db=new Database(":memory:");
 const recovery=db.query<{decision:string},[number,number,number]>("SELECT CASE WHEN NOT ?1 THEN 'refuse' WHEN ?2 THEN 'follow' WHEN ?3 THEN 'refuse' ELSE 'inspect' END AS decision");
 for(const row of vector.initialRecovery)expect(recovery.get(Number(row.enabled),Number(row.moved),Number(row.light))?.decision,row.name).toBe(row.decision);
 for(const row of vector.transientCases){
  const transient=row.code===policy.tempfailExitCode||row.code===policy.terminatedExitCode&&!row.cancelled;
  const pause=transient&&row.repeated<policy.retryMaximum?Math.min(policy.retryPauseSeconds*2**row.repeated,policy.retryPauseMaximumSeconds):null;
  expect(pause,row.name).toBe(row.pause);
 }
 type Look={elapsed:number;active:string|null;cancelled?:boolean};
 const step=(baseline:string|null,maximum:number,look:Look):string=>{
  if(look.cancelled)return "cancelled";
  if(look.active!==null&&look.active!==baseline)return "handoff";
  return look.elapsed>=maximum?"timed-out":"wait";
 };
 for(const row of vector.cases){
  const ended=(row.observations as Look[]).findIndex(look=>step(row.baseline,row.maximum,look)!=="wait");
  expect([row.name,step(row.baseline,row.maximum,row.observations[ended]),ended]).toEqual([row.name,row.step,row.at]);
 }
 expect(new Set(vector.cases.map((row:{step:string})=>row.step))).toEqual(new Set(["handoff","timed-out","cancelled"]));
});

test.skipIf(process.platform==="win32")("a command whose launcher refuses the registry handoff is not reused",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-handoff-")),registry=join(root,launcherSchema.const.registry),registryBytes='{"registry":1}\n';
 const command=(name:string,body:string)=>{const file=join(root,name);writeFileSync(file,"#!/bin/sh\n"+body+"\n",{mode:0o755});return file;};
 try{
  mkdirSync(join(registry,".."),{recursive:true});writeFileSync(registry,registryBytes);
  const proof=createHash("sha256").update(registryBytes).digest("hex");
  const accepting=command("accepting",`case "$1" in --semio-repo-registry-handoff=*) printf '%s' "$1" > "${root}/flag";exit 0;; esac;exit 3`);
  expect(registryHandoffRefusedV1(accepting,root)).toBe(false);
  expect(readFileSync(join(root,"flag"),"utf8")).toBe("--semio-repo-registry-handoff="+JSON.stringify({root,sha256:proof}));
  expect(registryHandoffRefusedV1(command("stale","echo 'Repository runtime registry handoff refused. / x' >&2;exit 2"),root)).toBe(true);
  expect(registryHandoffRefusedV1(command("stale-de","echo 'Übergabe der Repo-Laufzeitregistratur verweigert.' >&2;exit 2"),root)).toBe(true);
  expect(registryHandoffRefusedV1(command("other","echo 'boom' >&2;exit 1"),root)).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a refused tool dispatch names the first stderr line of the installed command",async()=>{
 const seen:Record<string,string>[]=[];
 for(const compiler of ["typescript","esbuild"] as const){
  const run=(stderr:string,status:number)=>actual("probeNativeRepoToolDispatchV1",{
   requireIssuedResourceControlInvocationV1:()=>{},checkScriptInvocation:()=>{},checkResourceLeaseControl:()=>{},randomBytes:()=>Buffer.alloc(16,1),
   installationPolicy:policy,scriptInvocationEnvironment:(_:unknown,env:object)=>env,scriptResourceProcessEnvironmentV1:(_:unknown,env:object)=>env,
   replacementEnvironmentV1:(env:Record<string,string>)=>Object.fromEntries(Object.entries(env).filter(([name])=>!name.startsWith("SEMIO_SEALED_"))),
   captureOwnedCommandResultV1:async(_:string,__:string[],___:string,options:{env:Record<string,string>})=>{seen.push(options.env);return{status,signal:null,stdout:"",stderr};},
  },compiler)("repo","/workspace",{SEMIO_SEALED_PARTITION_PIN:"pin",SEMIO_SEALED_DOOR_DIGEST:"door",KEEP:"1"},{},{});
  await expect(run("\n  Usage: repo tools exec <tool>\nmore",1)).rejects.toThrow("exited with 1 / Repo-Werkzeugaufruf endete mit 1: Usage: repo tools exec <tool>");
  await expect(run("",2)).rejects.toThrow(/endete mit 2$/u);
  expect(seen.every(env=>env.SEMIO_SEALED_PARTITION_PIN===undefined&&env.SEMIO_SEALED_DOOR_DIGEST===undefined&&env.KEEP==="1"),"the probed command never inherits the pin of the door that runs the install").toBe(true);
 }
});
