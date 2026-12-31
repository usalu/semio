import "./🧾️publication/🟦️.ts";
import {CARGO_BUILD_OWNER_PID_ENV} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/🟦️.ts";
import { MCP_STDIO_BUILD_MODE_V1 } from "../../../📦️binary/🎯️staging/🟦️.ts";
import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { EventEmitter } from "node:events";
import { PassThrough } from "node:stream";
import { createInterface } from "node:readline";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";

const schema = JSON.parse(readFileSync(new URL("../🧬️schema/🔣️.json", import.meta.url), "utf8"));
const fixture = JSON.parse(readFileSync(new URL("./🧫️fixtures/🔣️.json", import.meta.url), "utf8"));
const source = readFileSync(new URL("../../../📦️binary/🟦️.ts", import.meta.url), "utf8");
const ast = ts.createSourceFile("mcp.ts", source, ts.ScriptTarget.Latest, true);
const names = ["mcpStagingEnvironment", "runMcpRepoChildV1", "stageMcpBinaryAsync", "nativeMcpBinaryStagingFor"];
const declarations = ast.statements.filter(node => ts.isFunctionDeclaration(node) ? names.includes(node.name?.text ?? "") : ts.isVariableStatement(node) && node.declarationList.declarations.some(declaration => ts.isIdentifier(declaration.name) && names.includes(declaration.name.text)));
const code = ts.transpileModule(declarations.map(node => node.getText(ast).replace(/^export /u, "")).join("\n"), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None } }).outputText;

test("native staging neutral commands agree with Ajv and SQLite", () => {
  const validate = new Ajv({ strict: false }).compile(schema);
  expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const oracle = db.query("SELECT 'repo' command, json_array('run','@semio-tech/framework-os-mcp-rs:build','--output=stream') arguments").get() as { command: string; arguments: string };
      expect(row.command).toBe(oracle.command);
      expect(row.arguments).toEqual(JSON.parse(oracle.arguments));
    }
    expect(validate({ ...fixture, cases: fixture.cases.map((row: object) => ({ ...row, command: "bun" })) })).toBe(false);
  } finally { db.close(); }
});

for (const row of fixture.cases) test(`native staging actual ports retain argv, env, progress and signal on ${row.platform}`, async () => {
  expect(declarations).toHaveLength(names.length);
  const calls: Array<{ command: string; args: string[]; options: Record<string, unknown> }> = [];
  const processPort = { env: { SEMIO_SENTINEL: "opaque", SEMIO_SCRIPT_INVOKE: "original-envelope", CARGO_INCREMENTAL: "1" }, pid: 99 };
  const startToolV1 = (command: string, args: string[], options: Record<string, unknown>) => {
    calls.push({ command, args, options });
    const child = Object.assign(new EventEmitter(), { stdout: new PassThrough(), stderr: new PassThrough() });
    setTimeout(() => { child.stdout.end("child-output\n"); child.stderr.end("child-diagnostic\n"); child.emit("close", 0); }, 0);
    return child;
  };
  const runToolSyncV1 = (command: string, args: string[], options: Record<string, unknown>) => {
    calls.push({ command, args, options });
    return { stdout: "child-output\n", stderr: "child-diagnostic\n", status: 0 };
  };
  const ports = new Function("startToolV1", "runToolSyncV1", "createInterface", "process", "CARGO_BUILD_OWNER_PID_ENV", "MCP_BINARY_TARGET", `${code}; return { stageMcpBinaryAsync, nativeMcpBinaryStagingFor };`)(startToolV1, runToolSyncV1, createInterface, processPort, CARGO_BUILD_OWNER_PID_ENV, row.arguments[1]);
  const controller = new AbortController(), progress: string[] = [];
  expect(await ports.stageMcpBinaryAsync("owned-root", (line: string) => progress.push(line), controller.signal)).toBe(0);
  expect(ports.nativeMcpBinaryStagingFor("owned-root").stage((line: string) => progress.push(line))).toBe(0);
  for (const call of calls) {
    expect(call.command).toBe(row.command);
    expect(call.args).toEqual(row.arguments);
    expect(call.options.cwd).toBe("owned-root");
    expect(call.options.shell).toBe(false);
    expect(call.options.env).toEqual({ ...processPort.env, [CARGO_BUILD_OWNER_PID_ENV]: "99" });
  }
  expect(calls.length).toBe(2);
  expect(calls[0].options.signal).toBe(controller.signal);
  expect(progress.filter(line => line === "child-output").length).toBe(2);
  expect(progress.filter(line => line === "child-diagnostic").length).toBe(2);
  expect(progress.filter(line => line.startsWith("[semio-os-mcp] staging via repo run")).length).toBe(2);
});

test("native staging holds the child through close and drains its final output after an error", async () => {
  const rows = JSON.parse(readFileSync(new URL("./🧫️fixtures/child-settlement.json", import.meta.url), "utf8"));
  expect(new Ajv({strict:false}).validate(schema.definitions.ChildSettlement, rows)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const row of rows) {
      const child = Object.assign(new EventEmitter(), {stdout: new PassThrough(), stderr: new PassThrough()});
      const run = new Function("startToolV1", "createInterface", "process", "CARGO_BUILD_OWNER_PID_ENV", code + ";return runMcpRepoChildV1;")(
        () => child, createInterface, {env: {}, pid: 99}, CARGO_BUILD_OWNER_PID_ENV);
      const progress: string[] = [];
      let completed = false;
      const settled = run("root", ["run", "fixture"], (line: string) => progress.push(line)).then((status: number) => {
        completed = true;
        return status;
      });
      if (row.error !== null) child.emit("error", new Error(row.error));
      await Promise.resolve();
      expect(completed, row.name).toBe(false);
      child.stdout.end("last progress\n");
      child.stderr.end();
      child.emit("close", row.closeStatus);
      const oracle = db.query("SELECT CASE WHEN ?1 IS NOT NULL THEN -1 ELSE coalesce(?2, -1) END status").get(row.error, row.closeStatus);
      expect(oracle, row.name).toEqual({status: row.status});
      expect(await settled, row.name).toBe(row.status);
      expect(progress.at(-1), row.name).toBe("last progress");
    }
  } finally { db.close(); }
});

test("catalog launch names its producer and consumes only native server arguments", () => {
 const row=JSON.parse(readFileSync(new URL("./🧫️fixtures/catalog.json",import.meta.url),"utf8"));
 expect(new Ajv({strict:false}).validate(schema.definitions.CatalogLaunch,row)).toBe(true);
 const gatewayAst=ts.createSourceFile("mcp.ts",readFileSync(new URL("../../🔭️publication/🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const selected=gatewayAst.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="takeMcpPluginCatalog");
 if(!selected)throw Error("Actual catalog launch parser required");
 const source=ts.transpileModule(selected.getText(gatewayAst).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
 const parser=new Function("resolve",source+";return takeMcpPluginCatalog;")((root:string,path:string)=>root+"/"+path);
 const actual=parser(row.arguments,"workspace");
 expect(actual).toEqual({args:row.forwarded,env:{SEMIO_PLUGIN_CATALOG:"workspace/"+row.catalog},target:row.target});
 for(const invalid of [["--catalog-target",row.target],["--catalog",row.catalog,"--catalog-target","invalid"],[...row.arguments,"--catalog-target",row.target]])expect(()=>parser(invalid,"workspace")).toThrow();
 const db=new Database(":memory:");
 try{expect(db.query("select json_array(?1,?2) arguments").get(...row.forwarded)).toEqual({arguments:JSON.stringify(actual.args)});}finally{db.close();}
});

test("interactive MCP compiler intent is authored without a shell environment prerequisite", () => {
 const mode=MCP_STDIO_BUILD_MODE_V1;
 expect(new Ajv({strict:false}).validate(schema.definitions.LaunchMode,mode)).toBe(true);
 const db=new Database(":memory:");try{expect(db.query("select coalesce(null, ?1) mode").get(mode)).toEqual({mode:"prototype"});}finally{db.close();}
});

test("catalog staging retains the projected Original environment and abort signal", async () => {
 const row=JSON.parse(readFileSync(new URL("./🧫️fixtures/catalog.json",import.meta.url),"utf8")),controller=new AbortController(),environment={SEMIO_SCRIPT_PROCESS_ENVELOPE:"projected-original",SEMIO_SCRIPT_PROVIDERS:"original-provider-designation",SEMIO_BUILD_MODE:"prototype"};
 let captured:any;const startToolV1=(command:string,args:string[],options:any)=>{captured={command,args,options};const child=Object.assign(new EventEmitter(),{stdout:new PassThrough(),stderr:new PassThrough()});queueMicrotask(()=>{child.stdout.end();child.stderr.end();child.emit("close",0);});return child;};
 const actual=new Function("startToolV1","runToolSyncV1","createInterface","process","CARGO_BUILD_OWNER_PID_ENV","MCP_BINARY_TARGET",code+";return stageMcpBinaryAsync;")(startToolV1,()=>{},createInterface,{env:{},pid:99},CARGO_BUILD_OWNER_PID_ENV,"@semio-tech/framework-os-mcp-rs:build");
 expect(await actual("root",()=>{},controller.signal,row.target,environment)).toBe(0);expect(captured.command).toBe("repo");expect(captured.args).toEqual(["run",row.target,"--output=stream"]);expect(captured.options.signal).toBe(controller.signal);expect(captured.options.env).toEqual({...environment,CARGO_INCREMENTAL:"0",[CARGO_BUILD_OWNER_PID_ENV]:"99"});
});

test("normal and interactive staging call one owned artifact producer", async () => {
 const producerSource=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),producerAst=ts.createSourceFile("producer.ts",producerSource,ts.ScriptTarget.Latest,true);
 const owner=producerAst.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="buildMcpArtifactV1");if(!owner)throw Error("Shared MCP artifact producer required");
 const build=readFileSync(new URL("../../../📦️packages/🦀️rust/📜️script.ts",import.meta.url),"utf8");expect(build.includes("await buildMcpArtifactV1(this.repoRoot, this.invocation")).toBe(true);
 const dev=readFileSync(new URL("../../../../../../🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/mcp-native-preparation.ts",import.meta.url),"utf8");expect(dev).toMatch(/withContainedScriptInvocationV1\(invocation,\s*(\w+)\s*=>\s*buildMcpArtifactV1\(workspace,\s*\1,\s*scriptCompilerAdmissionControlV1\(\1,\s*"dev:mcp:build",\s*0,\s*active\)/u);
 const generated=producerAst.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="prepareMcpGeneratedSourcesV1");if(!generated)throw Error("MCP generated source owner required");
 const compiled=ts.transpileModule([owner,generated].map(node=>node.getText(producerAst).replace(/^export /u,"")).join("\n"),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText,calls:unknown[][]=[];
 const order:string[]=[],children:unknown[][]=[],producer=new Function("resolve","producer","mcpGeneratedPrerequisiteRequestsV1","runOwnedBuildChildInvocationV1","buildAdmittedCargoArtifactsV1","verifyCapturedCargoArtifactsV1","scriptInvocationEnvironment",compiled+";return buildMcpArtifactV1;")((root:string,path:string)=>root+"/"+path,schema.definitions.Producer.const,()=>[["run","@t/owner:build","--output=stream"]],(...args:unknown[])=>{order.push("child");children.push(args);return Promise.resolve();},(...args:unknown[])=>{order.push("cargo");calls.push(args);return Promise.resolve();},()=>Promise.resolve(),(original:unknown)=>({original}));
 const original={},control={},diagnostics:string[]=[],diagnostic=(line:string)=>{diagnostics.push(line);};await producer("workspace",original,control,diagnostic);expect(order).toEqual(["child","cargo"]);expect(children).toEqual([["workspace",["run","@t/owner:build","--output=stream"],original,control]]);expect(calls).toHaveLength(1);const[manifest,args,root,request]=calls[0] as[string,string[],string,Record<string,unknown>];
 expect(manifest).toBe("workspace/"+schema.definitions.Producer.const.manifest);expect(root).toBe("workspace");expect(args).toEqual(["--package",schema.definitions.Producer.const.package,"--bin",schema.definitions.Producer.const.binary]);expect(request.invocation).toBe(original);expect(request.control).toBe(control);expect(request.sourcesRecord).toBe(schema.definitions.Producer.const.sourcesRecord);expect(request.output).toBeUndefined();expect(request.environment).toEqual({original});expect(request.diagnostic).toBe(diagnostic);(request.diagnostic as(line:string)=>void)("compiler diagnostic");expect(diagnostics).toEqual(["compiler diagnostic"]);
 const db=new Database(":memory:");try{const row=db.query("select json_array(?, ?, ?, ?) arguments").get("--package","semio-os-mcp","--bin","semio-os-mcp")as{arguments:string};expect(args).toEqual(JSON.parse(row.arguments));}finally{db.close();}
});

test("native artifact diagnostics use the explicit owned sink without touching protocol stdout",()=>{
 const row=JSON.parse(readFileSync(new URL("./🧫️fixtures/diagnostics.json",import.meta.url),"utf8"));expect(new Ajv({strict:false}).validate(schema.definitions.Diagnostics,row)).toBe(true);
 const text=readFileSync(new URL("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("native.ts",text,ts.ScriptTarget.Latest,true),owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="writeCargoArtifactDiagnosticV1");if(!owner)throw Error("Owned diagnostic output port required");
 const code=ts.transpileModule(owner.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText,out:string[]=[],err:string[]=[],write=new Function("process",code+";return writeCargoArtifactDiagnosticV1;")({stdout:{write:(line:string)=>out.push(line)}});
 for(const line of row.lines)write({diagnostic:(value:string)=>err.push(value)},line);expect(out).toEqual(row.stdout);expect(err).toEqual(row.stderr);
 const db=new Database(":memory:");try{expect(db.query("select json_group_array(value) output from json_each(?)").get(JSON.stringify(row.lines))).toEqual({output:JSON.stringify(err)});}finally{db.close();}
});

test("generated-module owners declared by the producer are requested exactly while their products are missing",async()=>{
 const {mcpGeneratedPrerequisiteRequestsV1}=await import("../🟦️.ts"),{resolve}=await import("node:path"),fixture=JSON.parse(readFileSync(new URL("./🧫️fixtures/prerequisites.json",import.meta.url),"utf8")),root="/workspace";
 expect(new Ajv({strict:false}).validate({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:3,items:{type:"object",required:["id","present","requests"],additionalProperties:false,properties:{id:{type:"string"},present:{type:"array",items:{type:"string"}},requests:{type:"array",items:{type:"array",items:{type:"string"}}}}}}}},fixture)).toBe(true);
 const db=new Database(":memory:");try{
  for(const row of fixture.cases){
   const present=new Set(row.present.map((file:string)=>resolve(root,file)));
   const actual=mcpGeneratedPrerequisiteRequestsV1(root,path=>present.has(path));
   expect(actual,row.id).toEqual(row.requests);
   const oracle=db.query("select coalesce(json_group_array(json_array('run',json_extract(p.value,'$.target'),'--output=stream')),'[]') requests from json_each(?1) p where exists(select 1 from json_each(json_extract(p.value,'$.produces')) f where f.value not in (select value from json_each(?2)))").get(JSON.stringify(schema.definitions.Producer.const.prerequisites),JSON.stringify(row.present))as{requests:string};
   expect(JSON.parse(oracle.requests),row.id).toEqual(row.requests);
  }
 }finally{db.close();}
});

test("the declared owners cover the generated mounts of the workspace graph and gate every Rust-compiling MCP target",async()=>{
 const {generatedModuleOwnersV1}=await import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🏭️generated-owner/🟦️.ts"),{resolve}=await import("node:path"),root=resolve(import.meta.dirname,"../../../../../../../.."),project=JSON.parse(readFileSync(new URL("../../../📦️packages/🦀️rust/📋️project.json",import.meta.url),"utf8"));
 for(const row of schema.definitions.Producer.const.prerequisites){
  for(const file of row.produces)expect(await generatedModuleOwnersV1(root,resolve(root,file))).toContain(row.target);
  for(const target of ["build","build-release","check","test"])expect(project.targets[target].dependsOn,target).toContain(row.target);
 }
});


test("MCP snapshot production distinguishes a held checkout from a live-origin build",async()=>{
 const rows=JSON.parse(readFileSync(new URL("./🧫️fixtures/snapshot.json",import.meta.url),"utf8")).cases,source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("producer.ts",source,ts.ScriptTarget.Latest,true),owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="buildMcpArtifactV1");if(!owner)throw Error("MCP producer required");const preparations=tree.statements.filter(node=>ts.isFunctionDeclaration(node)&&["prepareMcpGeneratedSourcesV1","withPreparedMcpArtifactSourcesV1"].includes(node.name?.text??""));if(preparations.length!==2)throw Error("MCP source preparation required");const compiled=ts.transpileModule([owner,...preparations].map(node=>node.getText(tree).replace(/^export /u,"")).join("\n"),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
 for(const row of rows){
  const events:string[]=[],calls:any[]=[],invocation=row.issued?{capabilities:{sourceRoot:row.sourceRoot}}:{},control={signal:new AbortController().signal},authority={repositoryRoot:"/workspace",sourceRoot:row.sourceRoot,codeRoot:"/workspace",original:{buildMode:row.mode??"release"}},ports={sameCallerCheckoutV1:(original:unknown,root:string)=>original===authority.original&&root===authority.repositoryRoot,resolve:(...parts:string[])=>parts.join("/"),producer:schema.definitions.Producer.const,mcpGeneratedPrerequisiteRequestsV1:(root:string)=>root==="/workspace"||row.missing?[["run","owner:generate"]]:[],runOwnedBuildChildInvocationV1:async()=>{events.push("child");},buildAdmittedCargoArtifactsV1:async(...args:any[])=>{events.push("cargo");calls.push(args);},verifyCapturedCargoArtifactsV1:()=>{},scriptInvocationEnvironment:()=>({original:true}),readNativeCallerAuthorityV1:()=>authority,repositoryCargoPreparationStorageV1:()=>({}),withRepositoryCargoPreparationV1:async(_a:any,_b:any,_c:any,_d:any,_e:any,body:any)=>body({}, {leaseControl:control}),cargoWorkspaceForManifest:()=>({manifest:"Cargo.toml"}),withPreparedNativeCargoBatchV1:async(_root:any,selections:any,_invocation:any,_storage:any,_phase:any,body:any)=>{expect(selections).toEqual([{manifest:"Cargo.toml",packages:[schema.definitions.Producer.const.package]}]);events.push("prepare");try{return await body([],{});}finally{events.push("preparation-release");}},recheckPendingCargoPreparationBatchV1:async()=>{events.push("recheck");},captureCheckoutSnapshotV1:async()=>{events.push("capture");return {root:row.snapshotRoot};},withExistingCheckoutSnapshotV1:async(workspace:string,sourceRoot:string,signal:AbortSignal,body:(cut:{root:string;origin:string;digest:string})=>Promise<void>)=>{expect(workspace).toBe("/workspace");expect(sourceRoot).toBe(row.sourceRoot);expect(signal).toBe(control.signal);events.push("hold");try{await body({root:sourceRoot,origin:workspace,digest:"a".repeat(64)});}finally{events.push("release");}},withOrdinaryDescriptorLaneV1:async(workspace:string,source:string,digest:string,owner:any,phase:any,body:any)=>{expect([workspace,source,digest,owner,phase]).toEqual(["/workspace",row.sourceRoot,"a".repeat(64),invocation,control]);events.push("lane-hold");try{return await body("held-lane");}finally{events.push("lane-release");}},checkoutSnapshotPathV1:({root}:any,manifest:string)=>root+manifest.slice("/workspace".length),retryOnConcurrentEditV1:async(_profile:any,body:any)=>body(),concurrentEditErrorOfV1:()=>undefined,concurrentEditV1:()=>{},checkResourceLeaseControl:()=>{}};
  const build=new Function(...Object.keys(ports),compiled+";return buildMcpArtifactV1;")(...Object.values(ports)),result=build("/workspace",invocation,control,()=>{},row.issued?undefined:{snapshotSources:true});
  if(row.missing){await expect(result).rejects.toThrow("generated prerequisites");expect(calls).toHaveLength(0);}else{await result;expect(calls).toHaveLength(1);const [manifest,_args,root,request]=calls[0];expect(manifest).toBe(row.snapshotRoot+"/"+schema.definitions.Producer.const.manifest);expect(root).toBe("/workspace");expect(request.sourceRoot).toBe(row.snapshotRoot==="/workspace"?undefined:row.snapshotRoot);expect(request.liveSourceOrigin).toEqual(row.liveOrigin?{workspace:"/workspace",control}:undefined);expect(request.artifactLaneOrdinary).toBe(row.issued&&row.sourceRoot!=="/workspace"?"held-lane":undefined);expect(request.invocation).toBe(invocation);expect(request.control).toBe(control);}
  expect(events,row.id).toEqual(row.expected);
  const db=new Database(":memory:");try{expect(db.query("select json_group_array(value) events from json_each(?)").get(JSON.stringify(row.expected))).toEqual({events:JSON.stringify(events)});}finally{db.close();}
 }
});

