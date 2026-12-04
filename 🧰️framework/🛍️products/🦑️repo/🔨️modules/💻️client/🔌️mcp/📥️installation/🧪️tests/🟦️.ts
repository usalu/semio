import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { posix, win32 } from "node:path";
import { nativeRepoLayoutV1 } from "../✅️verification/🟨️.mjs";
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
 const db=new Database(":memory:"),validate=new Ajv({strict:true}).compile(schema.$defs.ReceiptCase);
 try{for(const compiler of ["typescript","esbuild"]as const){const plan=actual("nativeRepoInstallationPlanV1",{nativeRepoLayoutV1},compiler);
 for(const row of fixture.receiptCases){expect(validate(row)).toBe(true);const path=row.platform==="win32"?win32:posix,result=plan(row.platform,row.home,row.localAppData,"a".repeat(64)),receipt=path.join(result.root,policy.receiptFile),expected=db.query("SELECT CASE WHEN ?1='win32' THEN ?3||'\\Semio\\repo\\installed.json' ELSE ?2||'/.local/share/semio/repo/installed.json' END receipt").get(row.platform,row.home,row.localAppData)as{receipt:string};expect(receipt).toBe(row.expected);expect(receipt).toBe(expected.receipt);const record={version:1,platform:row.platform,digest:"a".repeat(64),backendDigest:"b".repeat(64),executable:result.executable,directory:result.directory,source:path.join(row.home,"source","repo"),mode:"prototype"};expect(new Ajv({strict:true}).validate(schema.$defs.Receipt,record)).toBe(true);expect(compileJsonSchemaSubset(schema.$defs.Receipt).validate(record)).toEqual([]);for(const invalid of [{...record,version:2},{...record,extra:true},{...record,executable:""}]){expect(new Ajv({strict:true}).validate(schema.$defs.Receipt,invalid)).toBe(false);expect(compileJsonSchemaSubset(schema.$defs.Receipt).validate(invalid).length).toBeGreaterThan(0);}}}
 expect(source).not.toContain("native-repo-path");
 const proof=readFileSync(new URL("../../../../📚️library/🧪️testing/📦️installed-frontend/🟦️.ts",import.meta.url),"utf8");expect(proof).not.toContain("native-repo-path");expect(proof).toContain("installation.receiptFile");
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
 const installer=tree.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==="InstallScript")!.getText(tree);expect(installer).toContain("scriptInvocationBudget(this.invocation,compilerAdmissionBudgetV1(control))");expect(installer).toContain("scriptInvocationEnvironment(this.invocation,env)");expect(installer).toContain("signal:control.signal");expect(installer).toContain('await run("repo",["--help"],environment)');expect(installer).toContain("generationPolicy.userPathFlag");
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
   nativeRepoPublicationV1:(root:string,value:unknown,phase:unknown)=>{expect(root).toBe("/workspace");expect(value).toBe(original);expect(phase).toBe(control);return {mode:"prototype",binary:source};},
   repositoryLeaseDirectoryV1:()=>"/workspace/leases",
   withNativeRepoInstallationArtifactV1:async(options:any,probe:(digest:string)=>Promise<unknown>,publish:(digest:string)=>Promise<void>)=>{
    expect(options).toMatchObject({source,mode:"prototype",platform:"darwin",leaseDirectory:"/workspace/leases",control});
    expect(options.expectedRelease).toBeUndefined();
    options.check();
    const digest="a".repeat(64),candidate=await probe(digest);
    await publish(digest);
    return candidate;
   },
   randomBytes:()=>Buffer.alloc(16, 1),generationPolicy,process:{platform:"darwin",env:{PATH:"/bin",SEMIO_BUILD_MODE:"prototype"}},homedir:()=>home,nativeRepoInstallationPlanV1:()=>plan,
   scriptInvocationBudget:(value:unknown,budget:number)=>{expect(value).toBe(original);return budget;},compilerAdmissionBudgetV1:()=>900,
   scriptInvocationEnvironment:(value:unknown,env:object)=>({...env,original:value}),
   scriptResourceProcessEnvironmentV1:(phase:unknown,env:object)=>({...env,phase}),
   captureOwnedCommandResultV1:async(program:string,args:string[],cwd:string,options:any)=>{
    expect(options.control).toBe(control);expect(options.env.phase).toBe(control);
    expect(options.env.original).toBe(original);expect(cwd).toBe("/workspace");calls.push([program,...args]);
    if(program==="repo")expect(options.env.PATH).toBe(directory+":/bin");
    expect(options.control.signal).toBe(control.signal);expect(options).not.toHaveProperty("signal");expect(options.output).toEqual({maximumBytes:4096,maximumLines:16});
    if(row.mode==="cancelled-probe")throw failure;
    return {status:row.mode==="tool-exit"?1:0,signal:row.mode==="tool-signal"?"SIGTERM":null,stdout:row.mode==="wrong-tool-output"?"":args.at(-1),stderr:row.mode==="wrong-tool-output"?args.at(-1):"progress"};
   },
   runOwnedCommand:async(program:string,args:string[],cwd:string,_label:string,budget:number,options:any)=>{
    expect(options.control).toBe(control);expect(options.signal).toBe(control.signal);expect(options.env.phase).toBe(control);
    expect(options.env.original).toBe(original);expect(budget).toBe(900);expect(cwd).toBe("/workspace");calls.push([program,...args]);
    if(args[0]===generationPolicy.publishFlag&&!destination.accepted)throw failure;
    if(program==="repo")expect(options.env.PATH).toBe(directory+":/bin");
   },
   join:posix.join,installationPolicy:policy,Buffer,console:{log:()=>{}},
  };
  const text=declaration.replace(/^export /u,""),code=compiler==="typescript"?ts.transpileModule(text,{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText:transformSync(text,{loader:"ts",target:"es2022"}).code;
  const verifyTool=actual("probeNativeRepoToolDispatchV1",ports,compiler);
  const Command=new Function("probeNativeRepoToolDispatchV1",...Object.keys(ports),code+";return InstallScript;")(verifyTool,...Object.values(ports));
  const command=Object.assign(new Command(),{invocation:original,repoRoot:"/workspace",...(incoming?{incomingControl:control}:{})});
  const ready=row.published&&destination.accepted;
  const probeRefusal={"wrong-tool-output":"produced an incorrect response","tool-exit":"exited with 1","tool-signal":"stopped by SIGTERM"}[row.mode as string];
  if(ready)await command.run([]);else if(probeRefusal)await expect(command.run([])).rejects.toThrow(probeRefusal);else await expect(command.run([])).rejects.toBe(failure);
  const probe=[...policy.toolProbe,"01".repeat(16)];
  const expected=[[source,"--help"],[source,...probe],[source,generationPolicy.publishFlag,"a".repeat(64),"prototype",generationPolicy.userPathFlag],["repo","--help"],["repo",...probe]];
  expect(calls).toEqual(expected.slice(0,row.mode==="ready"&&!destination.accepted?3:row.probes));
 }
});

 test("rendered Git hooks use the installed native boundary without running Git",async()=>{
 const {renderMicroCommitGitHook}=await import("../../../../📚️library/📦️packages/🟦️typescript/📇️inventory/📝️commit/🪝️hooks/🟦️.ts"),db=new Database(":memory:");try{for(const row of fixture.hookCases){expect(new Ajv({strict:true}).validate(schema.$defs.HookCase,row)).toBe(true);const body=renderMicroCommitGitHook(row.name as Parameters<typeof renderMicroCommitGitHook>[0]),expected=db.query("SELECT CASE WHEN ?='prepare-commit-msg' THEN 'prepare-commit-msg' ELSE 'reset' END verb").get(row.name)as{verb:string};expect(expected.verb).toBe(row.verb);expect(body).toContain('"$CLI" micro-commit '+expected.verb);expect(body).not.toContain("native-repo-path");expect(body).not.toContain("compose_resolve_bun");expect(body).not.toContain("$BUN");expect(body.indexOf('"$REPO_CLI_BIN"')).toBeLessThan(body.indexOf("LAUNCHER_CLI="));expect(body.indexOf("NATIVE_PIN=")).toBeLessThan(body.indexOf("command -v repo"));if(row.verb==="prepare-commit-msg")expect(body).toContain('micro-commit prepare-commit-msg "$1" "$2"');}}finally{db.close();}
 });

test("recovery publishes only the verified Rust command",async()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8")
  .replace(/await import\("[^"]+\/🦀️cargo\/🟦️.ts"\)/u,"await loadCargo()")
  .replace('await import("./🔨️build/🎚️ui-inputs/🟦️.ts")',"await loadUiInputs()")
  .replace('await import("./🔨️build/📦️release/🟦️.ts")',"await loadFrozenRelease()");
 const program=ts.createSourceFile("native-publication.ts",source,ts.ScriptTarget.Latest,true),db=new Database(":memory:");
 try {
  for(const compiler of ["typescript","esbuild"] as const)for(const row of fixture.buildPublicationCases){
   const path=row.platform==="win32"?win32:posix,root=path.parse(row.binary).root,invocation={},control={},reader={},events:string[]=[];
   const failure=new Error("compiler refused");
   const uiInputs=Object.freeze([{path:"generated.rs",content:""}]);
   let checkpoints=0;
   const build=actual("runBuildScript",{
    process:{platform:row.platform},join:path.join,basename:path.basename,dirname:path.dirname,MODULE_DIR:"module",readNativeCallerAuthorityV1:()=>({original:{buildMode:row.mode}}),
    resolveMcpBin:()=>row.binary,scriptCompilerAdmissionControlV1:()=>control,
    checkResourceLeaseControl:(phase:unknown)=>{expect(phase).toBe(control);checkpoints++;},
    loadUiInputs:async()=>({
     projectRepoUiRustInputsV1:(workspace:string)=>{expect(workspace).toBe(root);expect(checkpoints).toBe(2);return uiInputs;},
     publishRepoUiRustInputsV1:(workspace:string,inputs:unknown,check:()=>void)=>{
      expect(workspace).toBe(root);expect(inputs).toBe(uiInputs);
      check();expect(checkpoints).toBe(3);events.push("ui-inputs");
     },
    }),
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
     expect(destination).toBe(path.dirname(row.binary));expect(owner).toBe("module:go:"+row.mode);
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

