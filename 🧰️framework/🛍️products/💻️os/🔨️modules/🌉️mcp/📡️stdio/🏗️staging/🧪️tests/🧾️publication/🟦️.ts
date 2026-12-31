import Ajv from "ajv";
/** 🧾️ Normal MCP producer and warm-consumer publication identity law. */
import { describe, test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import ts from "typescript";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { createInterface } from "node:readline";
import { serveMcpPreparerV1 } from "../../../🪶️front/🏗️preparer/🟦️.ts";
import { MCP_FRONT_POLICY_V1, readMcpModelHeadStampV1 } from "../../../🪶️front/🤝️protocol/🟦️.ts";
import { createLeaseCustodyV1 } from "../../../../../../../../🔨️modules/🏃️process/🔒️leases/🧭️order/🟦️.ts";
import { createHash } from "node:crypto";
import { AsyncLocalStorage } from "node:async_hooks";
import { PassThrough } from "node:stream";
import { serveWarmMcpGateway } from "../../../🚪️gateway/🟦️.ts";
import { InitializeResultSchema } from "@modelcontextprotocol/sdk/types.js";
import { join, posix, win32 } from "node:path";
import { mcpStagingTargetV1 } from "../../../../📦️binary/🎯️staging/🟦️.ts";
import vectors from "./🧫️fixtures/🔣️.json";
import unswitched from "./🧫️fixtures/unswitched-launch.json";
import componentAdmission from "./🧫️fixtures/component-admission.json";
import componentCustody from "../🧫️fixtures/component-custody.json";
import stagingSchema from "../../🧬️schema/🔣️.json";
import componentSchema from "../../../📦️component-models/🔣️.json";
import componentModels from "../../../📦️component-models/🧪️tests/🔣️.json";
import { mcpComponentModelClosureV1 } from "../../../📦️component-models/🧩️closure/🟦️.ts";
import { createMcpCatalogRefreshV1,createMcpCatalogStageGateV1,McpCatalogStaleV1 } from "../../../📦️component-models/⏳️catalog-stage/🟦️.ts";
import { publicationAdmissionErrorV1 } from "../../../🩺️publication-error/🟦️.ts";
import { evaluateGeneratedSourceV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import { mcpLaunchPathsV1, mcpLaunchV1 } from "../../../🪶️front/🧪️tests/🛤️paths.ts";

const mcp = readFileSync(new URL("../../../../🟦️.ts", import.meta.url), "utf8");
const binary = readFileSync(new URL("../../../../📦️binary/🟦️.ts", import.meta.url), "utf8");
const producer = readFileSync(new URL("../../../../📦️packages/🦀️rust/📜️script.ts", import.meta.url), "utf8");
const projection = readFileSync(new URL("../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📤️published/🟦️.ts", import.meta.url), "utf8");
const ast = ts.createSourceFile("mcp.ts", mcp, ts.ScriptTarget.Latest, true);
const buildAst = ts.createSourceFile("build.ts", producer, ts.ScriptTarget.Latest, true);
const declarations = (names: readonly string[]) => ast.statements.filter(node => ts.isFunctionDeclaration(node) ? names.includes(node.name?.text ?? "") : ts.isVariableStatement(node) && node.declarationList.declarations.some(value => ts.isIdentifier(value.name) && names.includes(value.name.text)));
const compile = (text: string) => ts.transpileModule(text.replace(/^export /gmu, ""), { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None } }).outputText;
const noModels = (_root: string, _invocation: unknown, _phase: unknown, env: NodeJS.ProcessEnv, consume: (env: NodeJS.ProcessEnv) => Promise<unknown>) => consume(env);
const binaryAst = ts.createSourceFile("binary.ts", binary, ts.ScriptTarget.Latest, true);
const binaryCode = compile(binaryAst.statements.filter(node => ts.isFunctionDeclaration(node) ? ["pathApi", "resolveMcpBinaryPath"].includes(node.name?.text ?? "") : ts.isVariableStatement(node) && node.declarationList.declarations.some(value => ts.isIdentifier(value.name) && ["MCP_ARTIFACT_REL", "MCP_BINARY_NAME"].includes(value.name.text))).map(node => node.getText(binaryAst)).join("\n"));
const publicationAst = ts.createSourceFile("published.ts", projection, ts.ScriptTarget.Latest, true);
const publication = publicationAst.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "publishedCargoArtifactDirectoryV1");
if (!publication) throw Error("Actual publication projection required");
const build = buildAst.statements.find(node => ts.isClassDeclaration(node) && node.name?.text === "BuildScript");
if (!build || !ts.isClassDeclaration(build)) throw Error("Actual normal MCP BuildScript required");
const run = build.members.find(node => ts.isMethodDeclaration(node) && node.name.getText(buildAst) === "run");
if (!run) throw Error("Actual MCP build method required");
const nativeProducerAst=ts.createSourceFile("producer.ts",readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
const nativeProducer=nativeProducerAst.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="buildMcpArtifactV1");if(!nativeProducer)throw Error("Actual native producer required");
const calls: ts.CallExpression[] = [];
const collect = (node: ts.Node): void => { if (ts.isCallExpression(node) && node.expression.getText(nativeProducerAst) === "buildAdmittedCargoArtifactsV1") calls.push(node); ts.forEachChild(node, collect); };
collect(nativeProducer);

test("closed publication vectors agree with the independent SQLite path oracle", () => {
  expect(Object.keys(vectors).sort()).toEqual(["cases", "version"]);
  expect(vectors.version).toBe(1);
  expect(vectors.cases.map(row => row.id)).toEqual(["linux-prototype", "linux-release", "darwin-prototype", "darwin-release", "win32-prototype", "win32-release"]);
  for (const row of vectors.cases) {
    expect(Object.keys(row).sort()).toEqual(["arguments", "backingRoot", "binary", "id", "manifest", "manifestKey", "mode", "platform", "publication", "repoRoot", "target"]);
    expect(row.id).toBe(row.platform + "-" + row.mode);
    expect(row.manifestKey).toMatch(/^[a-f0-9]{20}$/u);
  }
  expect(calls).toHaveLength(1);
  const options = calls[0]!.arguments[3];
  expect(options && ts.isObjectLiteralExpression(options)).toBe(true);
  if (!options || !ts.isObjectLiteralExpression(options)) throw Error("Actual producer options required");
  expect(options.properties.some(node => node.name?.getText(nativeProducerAst) === "output")).toBe(false);
  expect(options.properties.some(node => node.name?.getText(nativeProducerAst) === "sourcesRecord")).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const row of vectors.cases) {
      const oracle = db.query("SELECT ?1 || ?2 || 'published' || ?2 || ?3 || ?2 || ?4 publication, json_array('run',?5,'--output=stream') arguments").get(row.backingRoot, row.platform === "win32" ? "\\" : "/", row.manifestKey, row.mode, row.target) as { publication: string; arguments: string };
      expect(row.publication).toBe(oracle.publication);
      expect(row.arguments).toEqual(JSON.parse(oracle.arguments));
      const api = row.platform === "win32" ? win32 : posix;
      const actual = evaluateGeneratedSourceV1(compile(publication.getText(publicationAst)) , "publishedCargoArtifactDirectoryV1", { join: api.join, resolve: api.resolve, isAbsolute: api.isAbsolute, createHash: createHash, readBuildMode: (mode: string) => { if (!["prototype", "release"].includes(mode)) throw Error("Fixture mode required"); return mode; } });
      expect(actual(row.backingRoot, row.manifest, row.mode)).toBe(oracle.publication);
    }
  } finally { db.close(); }
});

for (const row of vectors.cases) test("normal MCP consumer selects its producer publication on " + row.id, () => {
 const selected = binaryAst.statements.filter(node => ts.isFunctionDeclaration(node) ? ["pathApi", "resolvePublishedMcpBinaryPathV1"].includes(node.name?.text ?? "") : ts.isVariableStatement(node) && node.declarationList.declarations.some(value => ts.isIdentifier(value.name) && value.name.text === "MCP_BINARY_NAME"));
 expect(selected).toHaveLength(3);
 const resolveConsumer = evaluateGeneratedSourceV1(compile(selected.map(node => node.getText(binaryAst)).join("\n")) , "resolvePublishedMcpBinaryPathV1", { posix: posix, win32: win32, process: {platform:row.platform} });
 const api = row.platform === "win32" ? win32 : posix;
 expect(resolveConsumer(row.publication, row.platform)).toBe(api.join(row.publication, row.binary));
});

for (const path of mcpLaunchPathsV1) describe(path, () => {
for(const row of vectors.cases)test("actual launcher builds before acquiring its exact reader on "+row.id,async()=>{
 const owner=declarations(["servePublishedMcpStdioV1"])[0];if(!owner)throw Error("Actual publication owner required");
 const source=owner.getText(ast).replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu,""),trace:string[]=[],original={capabilities:{buildMode:row.mode}},control={},controller=new AbortController(),rules=row.platform==="win32"?win32:posix;
 const reader=async(manifest:string,name:string,root:string,mode:string,invocation:unknown,phase:{signal:AbortSignal},consume:(artifact:{path:string})=>Promise<number>)=>{
  expect(trace).toEqual(["build"]);expect(rules.resolve(root,manifest)).toBe(row.manifest);expect(name).toBe(row.binary);expect(mode).toBe(row.mode);expect(invocation).toBe(original);trace.push("reader-enter");try{return await consume({path:rules.join(row.publication,row.binary)});}finally{expect(phase.signal.aborted).toBe(false);trace.push("reader-leave");}
 };
 const gateway=async(launch:{stage:(progress:(line:string)=>void,signal:AbortSignal)=>Promise<number>;command:()=>string;onStop:()=>void})=>{expect(await launch.stage(()=>{},controller.signal)).toBe(0);trace.push("serve");expect(launch.command()).toBe(rules.join(row.publication,row.binary));trace.push("served");launch.onStop();return 0;};
 const actual=mcpLaunchV1(path, { awaitMcpServiceCapacityV1: async () => {}, mcpStagingTargetV1, withAdmittedPublishedCargoExecutableV1: reader, readBuildMode: (mode:string)=>mode, createRequestedIssuedResourceControlV1: (_parent:unknown,_time:number,signal:AbortSignal)=>({signal}), publicationAdmissionErrorV1,serveWarmMcpGateway: gateway, withMcpHostDriverPolicy: (args:string[])=>args, MCP_MANIFEST_REL: "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/Cargo.toml", MCP_BINARY_NAME: "semio-os-mcp", MCP_BINARY_TARGET: row.target, MCP_STDIO_BUILD_MODE_V1: "prototype", process: {platform:row.platform,stdin:undefined,stdout:undefined}, withMcpComponentEnvironmentV1: noModels }, ports => evaluateGeneratedSourceV1(compile(source), "servePublishedMcpStdioV1", ports));
 expect(await actual(row.repoRoot,[],original,control,row.mode==="prototype"?{}:{SEMIO_BUILD_MODE:row.mode},undefined,async(target:string)=>{expect(target).toBe(mcpStagingTargetV1(row.target,row.mode));trace.push("build");return 0;})).toBe(0);expect(trace).toEqual(["build","reader-enter","serve","served","reader-leave"]);
 await expect(actual(row.repoRoot,[],original,control,{SEMIO_BUILD_MODE:row.mode==="prototype"?"release":"prototype"})).rejects.toThrow("MCP launch mode differs from the issued invocation");
});
});

for (const path of mcpLaunchPathsV1) describe(path, () => {
for(const mode of ["prototype","release"] as const)test(`launcher carries an issued ${mode} source root to the published reader and catalog`,async()=>{
 const owner=declarations(["servePublishedMcpStdioV1"])[0]!;
 const source=owner.getText(ast).replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu,"");
 const invocation={capabilities:{buildMode:mode,sourceRoot:"/cut"}},calls:unknown[][]=[],stages:string[]=[],checks:unknown[][]=[];
 const receipt={version:1,digest:"a".repeat(64),bytes:7,permissions:0o755};
 const reader=async(...args:any[])=>{calls.push(args);return args[6]({path:"/held/mcp",receipt});};
 const gateway=async(launch:any)=>{expect(await launch.stage(()=>{},new AbortController().signal)).toBe(0);expect(launch.command()).toBe("/held/mcp");expect(launch.env.SEMIO_PLUGIN_CATALOG).toBe("/cut/generated/catalog");expect(launch.env.SEMIO_REPO_ROOT).toBe("/cut");launch.onStop();return 0;};
 let accepted=true,receiptCurrent=true;
 const actual=mcpLaunchV1(path, {awaitMcpServiceCapacityV1:async()=>{},mcpStagingTargetV1,withAdmittedPublishedCargoExecutableV1:reader,readBuildMode:(mode:string)=>mode,createRequestedIssuedResourceControlV1:(_p:unknown,_t:unknown,signal:AbortSignal)=>({signal}),publicationAdmissionErrorV1,serveWarmMcpGateway:gateway,withMcpHostDriverPolicy:(args:string[])=>args,MCP_MANIFEST_REL:"owner/Cargo.toml",MCP_BINARY_NAME:"semio-os-mcp",MCP_BINARY_TARGET:"mcp:build",MCP_STDIO_BUILD_MODE_V1:"prototype",process:{platform:"linux"},withMcpComponentEnvironmentV1:noModels,resolve:posix.resolve,relative:posix.relative,isAbsolute:posix.isAbsolute,sep:posix.sep,verifyMcpSnapshotCatalogV1:async(root:string,cut:string,catalog:string)=>{checks.push([root,cut,catalog]);if(!receiptCurrent)throw Error("stale catalog");},readNativeCallerAuthorityV1:()=>({sourceRoot:"/cut",original:{buildMode:mode}}),sameCallerCheckoutV1:()=>accepted}, ports => evaluateGeneratedSourceV1(compile(source), "servePublishedMcpStdioV1", ports));
 const catalog={SEMIO_PLUGIN_CATALOG:"/live/generated/catalog",SEMIO_REPO_ROOT:"/ambient"};
 const selected:string[]=[];
 const probe={usable:()=>false,discard:()=>{},select:(path:string)=>selected.push(path),snapshotVerified:async(path:string,received:unknown)=>{expect(path).toBe("/held/mcp");expect(received).toBe(receipt);return path;}};
 expect(await actual("/live",[],invocation,{},catalog,"catalog:generate",async(target:string)=>{stages.push(target);return 0;},undefined,probe)).toBe(0);
 expect(checks).toEqual([["/live","/cut","/cut/generated/catalog"]]);
 expect(stages).toEqual([mcpStagingTargetV1("mcp:build",mode)]);
 expect(selected).toEqual(["/held/mcp"]);
 expect(calls).toHaveLength(1);expect(calls[0]![0]).toBe("/cut/owner/Cargo.toml");expect(calls[0]![3]).toBe(mode);expect(calls[0]![7]).toEqual({sourceRoot:"/cut"});
 await expect(actual("/live",[],invocation,{},{SEMIO_OS_MCP_BIN:"/external/mcp"})).rejects.toThrow("requires its published executable");
 await expect(actual("/live",[],invocation,{},{},"catalog:generate")).rejects.toThrow("requires the configured catalog location");
 await expect(actual("/live",[],invocation,{},{SEMIO_PLUGIN_CATALOG:"/external/catalog"})).rejects.toThrow("catalog must belong");
 receiptCurrent=false;await expect(actual("/live",[],invocation,{},catalog)).rejects.toThrow("stale catalog");
 expect(calls).toHaveLength(1);
 accepted=false;await expect(actual("/live",[],invocation,{},{})).rejects.toThrow("Original MCP source authority required");expect(calls).toHaveLength(1);
});
});

for (const path of mcpLaunchPathsV1) describe(path, () => {
test("configured checkout preparation starts inside the warm gateway and holds one cut through serving",async()=>{
 const owner=declarations(["servePublishedMcpStdioV1"])[0]!;
 const source=owner.getText(ast).replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu,"");
 const checkout={},invocation={capabilities:{buildMode:"release"}},events:string[]=[];
 let capture!:()=>void,started!:()=>void;
 const pending=new Promise<void>(resolve=>{capture=resolve;}),entered=new Promise<void>(resolve=>{started=resolve;});
 const prepare=async(_progress:unknown,_signal:AbortSignal,consume:(checkout:object)=>Promise<void>)=>{
  events.push("capture");started();await pending;events.push("hold");
  try{await consume(checkout);}finally{events.push("release");}
 };
 const gateway=async(launch:any)=>{
  events.push("warm");
  const staged=launch.stage(()=>{},new AbortController().signal);
  await entered;
  expect(events).toEqual(["warm","capture"]);
  capture();
  expect(await staged).toBe(0);
  expect(launch.command()).toBe("/held/mcp");
  events.push("serve");
  launch.onStop();
  return 0;
 };
 const actual=mcpLaunchV1(path, {
  awaitMcpServiceCapacityV1:async()=>{},mcpStagingTargetV1,readBuildMode:(mode:string)=>mode,createRequestedIssuedResourceControlV1:(_p:unknown,_t:unknown,signal:AbortSignal)=>({signal}),publicationAdmissionErrorV1,serveWarmMcpGateway:gateway,withMcpHostDriverPolicy:(args:string[])=>args,MCP_MANIFEST_REL:"owner/Cargo.toml",MCP_BINARY_NAME:"semio-os-mcp",MCP_BINARY_TARGET:"mcp:build",MCP_STDIO_BUILD_MODE_V1:"prototype",process:{platform:"linux"},resolve:posix.resolve,relative:posix.relative,isAbsolute:posix.isAbsolute,sep:posix.sep,
  requireHeldMcpCheckoutV1:(seen:unknown,original:unknown)=>{expect(seen).toBe(checkout);expect(original).toBe(invocation);return {workspace:"/live",mode:"release",sourceRoot:"/cut"};},
  verifyMcpSnapshotCatalogV1:async(_root:string,cut:string,path:string)=>{expect(path).toBe(cut+"/catalog");events.push("catalog");},
  withAdmittedPublishedCargoExecutableV1:async(...args:any[])=>{expect(args[0]).toBe("/cut/owner/Cargo.toml");events.push("read");return args[6]({path:"/held/mcp"});},
  withMcpComponentEnvironmentV1:async(_root:string,_original:unknown,_phase:unknown,env:NodeJS.ProcessEnv,consume:(env:NodeJS.ProcessEnv)=>Promise<void>,held:unknown)=>{
   expect(held).toBe(checkout);expect(env.SEMIO_PLUGIN_CATALOG).toBe("/cut/catalog");events.push("models");await consume(env);
  },
 }, ports => evaluateGeneratedSourceV1(compile(source), "servePublishedMcpStdioV1", ports));
 const stage=async(target:string,_progress:unknown,_signal:AbortSignal,held:unknown)=>{expect(target).toBe("mcp:build:release");expect(held).toBe(checkout);events.push("build");return 0;};
 expect(await actual("/live",[],invocation,{},{SEMIO_PLUGIN_CATALOG:"/live/catalog"},"catalog:generate",stage,undefined,undefined,undefined,undefined,undefined,prepare)).toBe(0);
 expect(events).toEqual(["warm","capture","hold","catalog","build","read","models","serve","release"]);
});
});

test("warm stdio begins serving before compiler storage is ready and stages catalog after binary", async () => {
 const owner=declarations(["serveWarmMcpStdio"])[0];if(!owner)throw Error("Actual warm launch required");
 let entered=false,release!: (binary:string)=>void;const prepared=new Promise<string>(resolve=>{release=resolve;}),controller=new AbortController(),targets:string[]=[];
 const port=async(options:{stage:(progress:(line:string)=>void,signal:AbortSignal)=>Promise<number>;command:()=>string})=>{entered=true;expect(await options.stage(()=>{},controller.signal)).toBe(0);expect(options.command()).toBe("published/semio-os-mcp");return 0;};
 const actual=evaluateGeneratedSourceV1(compile([...declarations(["waitForMcpPublicationV1"]),owner].map(node=>node.getText(ast)).join("\n")), "serveWarmMcpStdio", { serveWarmMcpGateway: port, mcpBinaryFreshness: ()=>({fresh:false}), withMcpHostDriverPolicy: (args:string[])=>args, statSync: ()=>({isFile:()=>true}), accessSync: ()=>{}, fsConstants: {X_OK:1}, MCP_BINARY_TARGET: "@semio-tech/framework-os-mcp-rs:build", process: {platform:"linux",stdin:undefined,stdout:undefined} });
 const result=actual("repo",[],{},"linux",prepared,"@semio-tech/s-dev-composition:generate",async(target:string,_progress:unknown,signal:AbortSignal)=>{expect(signal).toBe(controller.signal);targets.push(target);return 0;});
 expect(entered).toBe(true);expect(targets).toEqual([]);release("published/semio-os-mcp");expect(await result).toBe(0);expect(targets).toEqual(["@semio-tech/framework-os-mcp-rs:build","@semio-tech/s-dev-composition:generate"]);
});

for (const path of mcpLaunchPathsV1) describe(path, () => {
test("catalog component custody stays live through native stdio with either binary source", async () => {
  expect(new Ajv({ strict: false }).validate(stagingSchema.definitions.ComponentCustody, componentCustody)).toBe(true);
  const owner = declarations(["servePublishedMcpStdioV1"])[0];
  if (!owner) throw Error("Actual publication owner required");
  const source = owner.getText(ast).replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu, "");
  const db = new Database(":memory:");
  const modelEnv = componentSchema.definitions.Protocol.const.environment;
  try {
    for (const row of componentCustody) {
      const oracle = db.query("select (select json_group_array(target) from (select 'catalog:generate:prototype' target where ?2 is not null union all select 'mcp:build:prototype' where ?1 is null)) staged, (select json_group_array(reader) from (select 'native' reader where ?1 is null union all select 'models' where ?3)) active").get(row.binaryOverride, row.catalog, Number(row.modelsAvailable)) as { staged: string; active: string };
      expect(row.staged).toEqual(JSON.parse(oracle.staged));
      expect(row.active).toEqual(JSON.parse(oracle.active));
      const original = {}, staged: string[] = [], readers = new Set<string>(), controls = new Set<unknown>();
      const hold = async (name: string, phase: { signal: AbortSignal }, consume: () => Promise<unknown>) => {
        expect(staged).toEqual(row.staged);
        controls.add(phase);
        readers.add(name);
        await consume();
        expect(phase.signal.aborted).toBe(false);
        readers.delete(name);
      };
      const native = (_manifest: string, _name: string, _root: string, _mode: string, invocation: unknown, phase: { signal: AbortSignal }, consume: (artifact: { path: string }) => Promise<unknown>) => {
        expect(invocation).toBe(original);
        return hold("native", phase, () => consume({ path: "published/semio-os-mcp" }));
      };
      const components = (_root: string, invocation: unknown, phase: { signal: AbortSignal }, env: NodeJS.ProcessEnv, consume: (env: NodeJS.ProcessEnv) => Promise<unknown>) => {
        expect(invocation).toBe(original);
        const child = { ...env };
        delete child[modelEnv];
        if (!row.modelsAvailable) return consume(child);
        return hold("models", phase, () => consume({ ...child, [modelEnv]: "held" }));
      };
      const gateway = async (launch: { stage: (progress: () => void, signal: AbortSignal) => Promise<number>; command: () => string; env: NodeJS.ProcessEnv; onStop: () => void }) => {
        expect(await launch.stage(() => {}, new AbortController().signal)).toBe(0);
        expect([...readers]).toEqual(row.active);
        expect(controls.size).toBe(row.active.length);
        expect(launch.env[modelEnv]).toBe(row.modelsAvailable ? "held" : undefined);
        expect(launch.command()).toBe(row.binaryOverride ?? "published/semio-os-mcp");
        launch.onStop();
        return 0;
      };
      const actual = mcpLaunchV1(path, { createMcpCatalogStageGateV1, awaitMcpServiceCapacityV1: async () => {}, mcpStagingTargetV1, withAdmittedPublishedCargoExecutableV1: native, withMcpComponentEnvironmentV1: components, readBuildMode: (mode: string) => mode, createRequestedIssuedResourceControlV1: (_parent: unknown, _time: number, signal: AbortSignal) => ({ signal }), publicationAdmissionErrorV1,serveWarmMcpGateway: gateway, withMcpHostDriverPolicy: (args: string[]) => args, requireMcpBinary: () => row.binaryOverride, MCP_MANIFEST_REL: "owner/Cargo.toml", MCP_BINARY_NAME: "semio-os-mcp", MCP_BINARY_TARGET: "mcp:build", MCP_STDIO_BUILD_MODE_V1: "prototype", process: { platform: "linux" } }, ports => evaluateGeneratedSourceV1(compile(source), "servePublishedMcpStdioV1", ports));
      const env = { SEMIO_OS_MCP_BIN: row.binaryOverride ?? undefined, SEMIO_PLUGIN_CATALOG: row.catalog ?? undefined, [modelEnv]: "ambient" };
      expect(await actual("repo", [], original, {}, env, row.catalog ? "catalog:generate" : undefined, async (target: string) => { staged.push(target); return 0; })).toBe(0);
      expect(readers.size).toBe(0);
      expect(env[modelEnv]).toBe("ambient");
    }
  } finally { db.close(); }
});
});

for (const path of mcpLaunchPathsV1) describe(path, () => {
for (const row of componentAdmission.warmBuilds) test("a warm launch admits " + row.name, async () => {
  const owner = declarations(["servePublishedMcpStdioV1"])[0]!;
  const source = [declarations(["mcpModelCompanionsV1"])[0]!, owner].map(node => node.getText(ast)).join("\n").replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu, "");
  const modelEnv = componentSchema.definitions.Protocol.const.environment;
  const trace: string[] = [];
  let built = false;
  const refresh = Promise.withResolvers<void>();
  const serving = Promise.withResolvers<void>();
  const signal = new AbortController().signal;
  const components = (_root: string, _invocation: unknown, _phase: unknown, _env: NodeJS.ProcessEnv, consume: (env: NodeJS.ProcessEnv) => Promise<unknown>) =>
    consume(built ? { [modelEnv]: row.manifest } : {});
  const probe = { usable: () => true, fingerprint: () => "same", snapshot: (path: string) => path, discard: () => {} };
  const gateway = async (launch: { stage: (progress: () => void, signal: AbortSignal, serving: () => void) => Promise<number>; models: (model: { pluginId: string; cratePath: string }, progress: (line: string) => void, signal: AbortSignal) => Promise<boolean>; env: NodeJS.ProcessEnv }) => {
    const stage = launch.stage(() => {}, signal, () => { trace.push("warm"); serving.resolve(); });
    void stage.catch(serving.reject);
    await serving.promise;
    let model: Promise<boolean> | undefined;
    try {
      model = launch.models({ pluginId: row.pluginId, cratePath: row.cratePath }, (line: string) => { if (row.failedBuild && line.includes(row.failedBuild)) trace.push("companion-failed:" + row.failedBuild); }, signal);
      const checkpoint = async () => {
        for (let turn = 0; turn < 96; turn++) await Promise.resolve();
        return null;
      };
      const result = await Promise.race([model, checkpoint()]);
      expect(result).toBeNull();
      expect(trace.some(value=>value.startsWith("build:"))).toBe(false);
      refresh.resolve();
      expect(await model).toBe(true);
      expect(launch.env[modelEnv]).toBe(row.manifest);
      trace.push("model-published");
    } finally {
      refresh.resolve();
      await stage;
      await model;
    }
    return 0;
  };
  const actual = mcpLaunchV1(path, { createMcpCatalogStageGateV1, awaitMcpServiceCapacityV1: async () => {}, mcpStagingTargetV1, mcpComponentModelClosureV1, join, readFile: async () => JSON.stringify(row.registry), withAdmittedPublishedCargoExecutableV1: undefined, withMcpComponentEnvironmentV1: components, readBuildMode: (mode: string) => mode, createRequestedIssuedResourceControlV1: (_parent: unknown, _time: number, signal: AbortSignal) => ({ signal }), publicationAdmissionErrorV1,serveWarmMcpGateway: gateway, withMcpHostDriverPolicy: (args: string[]) => args, requireMcpBinary: () => "independent/semio-os-mcp", MCP_MANIFEST_REL: "owner/Cargo.toml", MCP_BINARY_NAME: "semio-os-mcp", MCP_BINARY_TARGET: "mcp:build", MCP_STDIO_BUILD_MODE_V1: "prototype", process: { platform: "linux" }, MCP_COMPONENT_MODELS_ENV: modelEnv }, ports => evaluateGeneratedSourceV1(compile(source), "servePublishedMcpStdioV1", ports));
  const env = { SEMIO_OS_MCP_BIN: "independent/semio-os-mcp", SEMIO_PLUGIN_CATALOG: "generated-catalog" };
  expect(await actual("repo", [], {}, {}, env, "catalog:generate", async () => {
    await refresh.promise;
    trace.push("refresh-complete");
    return 0;
  }, undefined, probe, async ({ pluginId }: { pluginId: string }) => {
    trace.push("build:" + pluginId);
    if (pluginId === row.failedBuild) throw Error("failed fixture component");
    if (pluginId === row.pluginId) built = true;
  })).toBe(0);
  const db = new Database(":memory:");
  try {
    const rows = db.query("select value from json_each(?1) order by key").all(JSON.stringify(row.expectedOrder)) as { value: string }[];
    expect(trace).toEqual(rows.map(entry => entry.value));
  } finally { db.close(); }
});
});

test("an explicit MCP executable serves without models when the products store cannot open", async () => {
  const source = readFileSync(new URL("../../../📦️component-models/🟦️.ts", import.meta.url), "utf8");
  const ownerAst = ts.createSourceFile("models.ts", source, ts.ScriptTarget.Latest, true);
  const owner = ownerAst.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "withMcpComponentEnvironmentV1")!;
  const modelEnv = componentSchema.definitions.Protocol.const.environment;
  const oracle = new Database(":memory:");
  try {
    for (const row of componentAdmission.storeAdmissions) {
      const cancellation = new AbortController();
      const control = { signal: cancellation.signal };
      const unavailable = Error("published products backing is missing");
      const childFailure = Error("child failed");
      const faults: string[] = [];
      let childCalls = 0;
      const actual = evaluateGeneratedSourceV1(compile(owner.getText(ownerAst)), "withMcpComponentEnvironmentV1", {
        requireIssuedResourceControlInvocationV1: () => {},
        policy: componentSchema.definitions.Protocol.const,
        readNativeCallerAuthorityV1: () => ({ sourceRoot: "workspace", original: { buildMode: "prototype" } }),
        sameCallerCheckoutV1: () => true,
        join, resolve: posix.resolve, readFile: async () => "[]", readNativeCatalogV1: () => ({ plugins: [] }),
        repositoryCachePartitionDirectoryV1: () => "products",
        lstat: async () => {
          if (row.partitionExists) return { isDirectory: () => true };
          if (row.cancelled) cancellation.abort(unavailable);
          throw Object.assign(Error("products partition is absent"), { code: "ENOENT" });
        },
        withRepositoryCacheStoreV1: async (_root: unknown, _partition: unknown, _invocation: unknown, _phase: unknown, open: Function) => {
          if (row.opened) return open({ root: "products" }, control);
          if (row.cancelled) cancellation.abort(unavailable);
          throw unavailable;
        },
        process: { stderr: { write: (line: string) => faults.push(line) } },
      });
      const result = actual("workspace", {}, control, {
        SEMIO_PLUGIN_CATALOG: "generated-catalog", [modelEnv]: "unverified",
        ...(row.override ? { SEMIO_OS_MCP_BIN: "native/semio-os-mcp" } : {}),
      }, (env: Record<string, unknown>, receivedControl: unknown) => {
        childCalls++;
        expect(env[modelEnv]).toBeUndefined();
        expect(receivedControl).toBe(control);
        if (row.opened) throw childFailure;
        return "started";
      });
      expect(oracle.query<{ serves: number }, [number, number, number, number]>("select (not ?4 and (not ?1 or (?2 and not ?3))) as serves")
        .get(+row.partitionExists, +row.override, +row.opened, +row.cancelled)?.serves).toBe(+row.serves);
      if (row.serves) await expect(result).resolves.toBe("started");
      else await expect(result).rejects.toBe(row.opened ? childFailure : unavailable);
      expect(childCalls).toBe(Number(row.serves || row.opened));
      expect(faults).toHaveLength(Number(row.serves && row.partitionExists));
    }
  } finally { oracle.close(); }
});

test("MCP admits the other plugins when a component head cannot be read", async () => {
  const fixtures = componentAdmission.headAdmissions;
  const source = readFileSync(new URL("../../../📦️component-models/🟦️.ts", import.meta.url), "utf8");
  const ownerAst = ts.createSourceFile("models.ts", source, ts.ScriptTarget.Latest, true);
  const owner = ownerAst.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === "withMcpComponentEnvironmentV1")!;
  const signal = new AbortController().signal;
  const control = { signal, publish: async () => {} };
  const faults: string[] = [];
  const missing = () => Object.assign(Error("mock path missing"), { code: "ENOENT" });
  const result = await evaluateGeneratedSourceV1(compile(owner.getText(ownerAst)), "withMcpComponentEnvironmentV1", {
    requireIssuedResourceControlInvocationV1: () => {},
    policy: componentSchema.definitions.Protocol.const,
    readNativeCallerAuthorityV1: () => ({ sourceRoot: "workspace", original: { buildMode: "prototype" } }),
    sameCallerCheckoutV1: () => true,
    join, resolve: posix.resolve,
    readFile: async () => "[]",
    readNativeCatalogV1: () => ({ plugins: fixtures.map(row => ({ ...row, cratePath: row.pluginId + "/rust" })) }),
    repositoryCachePartitionDirectoryV1: () => "products",
    lstat: async (path: string) => {
      if (path !== "products" && !fixtures.find(row => row.pluginId === path)?.generationExists) throw missing();
      return { isDirectory: () => true };
    },
    withRepositoryCacheStoreV1: (_root: unknown, _partition: unknown, _invocation: unknown, _phase: unknown, open: Function) => open({ root: "products" }, control),
    readComponentModelIntentV1: (input: unknown) => input,
    resolveComponentModelRequestV1: async (_root: unknown, intent: { pluginId: string }) => {
      const row = fixtures.find(candidate => candidate.pluginId === intent.pluginId)!;
      if (row.head === "missing") throw missing();
      return { path: intent.pluginId };
    },
    withRepositoryArtifactGroupV1: (request: unknown, read: Function) => read(request),
    withRepositoryArtifactGroupTaskV1: (group: { requests: { path: string }[] }, _invocation: unknown, read: Function) => read({ artifacts: group.requests, control }),
    readRetainedComponentModelV1: async (_intent: unknown, artifact: { path: string }) => {
      if (!fixtures.find(row => row.pluginId === artifact.path)?.modelValid) throw Error("malformed fixture model");
      return { root: artifact.path };
    },
    mcpModelCopyStoreV1: () => ({ take: async () => undefined }),
    encodeMcpComponentModelManifestV1: ({models}: { models: unknown[] }) => models,
    process: { stderr: { write: (line: string) => faults.push(line) } },
  })("workspace", {}, control, { SEMIO_PLUGIN_CATALOG: "generated-catalog" }, (env: Record<string, unknown>) => env[componentSchema.definitions.Protocol.const.environment]);
  const db = new Database(":memory:");
  try {
    const expected = db.query<{ pluginId: string }, [string]>("select json_extract(value, '$.pluginId') pluginId from json_each(?1) where json_extract(value, '$.head') = 'valid' and json_extract(value, '$.generationExists') and json_extract(value, '$.modelValid')").all(JSON.stringify(fixtures));
    expect((result as { pluginId: string }[]).map(({pluginId}) => ({pluginId}))).toEqual(expected);
  } finally { db.close(); }
  expect(faults).toHaveLength(1);
  expect(faults[0]).toContain("malformed");
});

for (const path of mcpLaunchPathsV1) describe(path, () => {
for (const row of componentModels.launches) test("actual launcher admits models built on demand and fingerprints them: " + row.name, async () => {
  const owner = declarations(["servePublishedMcpStdioV1"])[0];
  if (!owner) throw Error("Actual publication owner required");
  const source = [declarations(["mcpModelCompanionsV1"])[0]!, owner].map(node => node.getText(ast)).join("\n").replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu, "");
  const modelEnv = componentSchema.definitions.Protocol.const.environment;
  const db = new Database(":memory:");
  try {
    const oracle = db.query("select ?1 is not ?2 refreshed, ?2 is not ?3 built").get(row.atServe, row.atRefresh, row.afterBuild) as { refreshed: number; built: number };
    expect([Boolean(oracle.refreshed), Boolean(oracle.built)]).toEqual([row.changedAfterRefresh, row.built]);
    const manifests = [row.atServe, row.atRefresh, row.afterBuild], builds: string[] = [], released: boolean[] = [];
    let admissions = 0;
    const components = (_root: string, _invocation: unknown, _phase: unknown, _env: NodeJS.ProcessEnv, consume: (env: NodeJS.ProcessEnv) => Promise<unknown>) => {
      const manifest = manifests[Math.min(admissions++, manifests.length - 1)];
      return consume(manifest === null ? {} : { [modelEnv]: manifest });
    };
    const probe = { usable: () => true, fingerprint: () => "same", snapshot: (path: string) => path, discard: () => {} };
    const gateway = async (launch: { stage: (progress: () => void, signal: AbortSignal, serving: () => void) => Promise<number>; changed: () => boolean; models: (model: { pluginId: string; cratePath: string }, progress: () => void, signal: AbortSignal) => Promise<boolean>; env: NodeJS.ProcessEnv }) => {
      expect(await launch.stage(() => {}, new AbortController().signal, () => {})).toBe(0);
      expect(launch.changed()).toBe(row.changedAfterRefresh);
      expect(launch.env[modelEnv]).toBe(row.atRefresh ?? undefined);
      expect(await launch.models({ pluginId: "note", cratePath: "plugins/note/packages/rust" }, () => {}, new AbortController().signal)).toBe(row.built);
      expect(builds).toEqual(["note"]);
      expect(launch.env[modelEnv]).toBe(row.afterBuild);
      released.push(admissions === 3);
      return 0;
    };
    const actual = mcpLaunchV1(path, { awaitMcpServiceCapacityV1: async () => {}, mcpStagingTargetV1, withAdmittedPublishedCargoExecutableV1: undefined, withMcpComponentEnvironmentV1: components, readBuildMode: (mode: string) => mode, createRequestedIssuedResourceControlV1: (_parent: unknown, _time: number, signal: AbortSignal) => ({ signal }), publicationAdmissionErrorV1,serveWarmMcpGateway: gateway, withMcpHostDriverPolicy: (args: string[]) => args, requireMcpBinary: () => "independent/semio-os-mcp", MCP_MANIFEST_REL: "owner/Cargo.toml", MCP_BINARY_NAME: "semio-os-mcp", MCP_BINARY_TARGET: "mcp:build", MCP_STDIO_BUILD_MODE_V1: "prototype", process: { platform: "linux" }, MCP_COMPONENT_MODELS_ENV: modelEnv }, ports => evaluateGeneratedSourceV1(compile(source), "servePublishedMcpStdioV1", ports));
    const env = { SEMIO_OS_MCP_BIN: "independent/semio-os-mcp" };
    expect(await actual("repo", [], {}, {}, env, undefined, async () => 0, undefined, probe, async (missing: { pluginId: string; cratePath: string }) => { builds.push(missing.pluginId); })).toBe(0);
    expect(released).toEqual([true]);
  } finally { db.close(); }
});
});


for (const path of mcpLaunchPathsV1) describe(path, () => {
test("queued service keeps warm initialize available and drains on EOF", async()=>{
 const fixture=JSON.parse(readFileSync(new URL("../🧫️fixtures/capacity.json",import.meta.url),"utf8"));
 const schema=JSON.parse(readFileSync(new URL("../🧫️fixtures/capacity.schema.json",import.meta.url),"utf8"));
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:");try{expect(db.query("select 0 publication,0 stage").get()).toEqual(fixture.beforeGrant);expect(db.query("select 1 publication,1 stage").get()).toEqual(fixture.afterGrant);}finally{db.close();}
 const owner=declarations(["servePublishedMcpStdioV1"])[0],gate=declarations(["awaitMcpServiceCapacityV1"])[0];if(!owner||!gate)throw Error("Actual admission and publication owners required");
 const source=owner.getText(ast).replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu,"");
 for(const admit of [false,true]){
  const input=new PassThrough(),output=new PassThrough(),frames:any[]=[];let buffer="",publication=0,stages=0,release!:()=>void;
  output.on("data",chunk=>{buffer+=chunk.toString();for(let at=buffer.indexOf("\n");at>=0;at=buffer.indexOf("\n")){frames.push(JSON.parse(buffer.slice(0,at)));buffer=buffer.slice(at+1);}});
  const ready=new Promise<void>(resolve=>{release=resolve;});
  const handled=async(_invocation:unknown,signal:AbortSignal,run:(child:{signal:AbortSignal})=>Promise<void>)=>{
   if(signal.aborted)return {status:"cancelled"};
   return Promise.race([run({signal}).then(()=>({status:"completed"})),new Promise<{status:string}>(resolve=>signal.addEventListener("abort",()=>resolve({status:"cancelled"}),{once:true}))]);
  };
  const capacity=evaluateGeneratedSourceV1(compile(gate.getText(ast)),"awaitMcpServiceCapacityV1",{withHandledScriptInvocationSignalV1:handled,withScriptInvocationCapacityReadyV1:async(child:{signal:AbortSignal},run:()=>Promise<void>)=>{await Promise.race([ready,new Promise((_,reject)=>child.signal.addEventListener("abort",()=>reject(child.signal.reason),{once:true}))]);return run();}});
  const actual=mcpLaunchV1(path, {awaitMcpServiceCapacityV1:capacity,mcpStagingTargetV1,withAdmittedPublishedCargoExecutableV1:async()=>{publication++;throw Error("unavailable fixture publication");},withMcpComponentEnvironmentV1:noModels,readBuildMode:(mode:string)=>mode,createRequestedIssuedResourceControlV1:(_parent:unknown,_time:number,signal:AbortSignal)=>({signal}),publicationAdmissionErrorV1,serveWarmMcpGateway,withMcpHostDriverPolicy:(args:string[])=>args,MCP_MANIFEST_REL:"owner/Cargo.toml",MCP_BINARY_NAME:"semio-os-mcp",MCP_BINARY_TARGET:"mcp:build",MCP_STDIO_BUILD_MODE_V1:"prototype",process:{platform:"linux",stdin:input,stdout:output}}, ports => evaluateGeneratedSourceV1(compile(source), "servePublishedMcpStdioV1", ports));
  const probe={usable:()=>true,discard:()=>{}};
  const served=actual("repo",[],{},{},{},undefined,async()=>{stages++;return 1;},undefined,probe);
  input.write(JSON.stringify({jsonrpc:"2.0",id:1,method:"initialize",params:{protocolVersion:"2025-06-18",capabilities:{},clientInfo:{name:"test",version:"1"}}})+"\n");
  const until=async(predicate:()=>boolean)=>{const end=Date.now()+1500;while(!predicate()){if(Date.now()>end)throw Error("Queued service did not progress");await new Promise(resolve=>setTimeout(resolve,5));}};
  await until(()=>frames.some(frame=>frame.id===1));expect(InitializeResultSchema.safeParse(frames.find(frame=>frame.id===1).result).success).toBe(fixture.warmInitialize);expect({publication,stage:stages}).toEqual(fixture.beforeGrant);
  if(admit){release();await until(()=>stages===1);expect({publication,stage:stages}).toEqual(fixture.afterGrant);}
  input.end();expect(await Promise.race([served,new Promise((_,reject)=>setTimeout(()=>reject(Error("Queued EOF did not drain")),1500))])).toBe(fixture.eofExit);
 }
});
});

for (const path of mcpLaunchPathsV1) describe(path, () => {
test("client EOF cancels blocked publication admission and drains its owner",async()=>{
 const vector=JSON.parse(readFileSync(new URL("../🧫️fixtures/lifetime.json",import.meta.url),"utf8")),schema=JSON.parse(readFileSync(new URL("../../🧬️schema/🔣️.json",import.meta.url),"utf8"));expect(new Ajv({strict:false}).validate(schema.definitions.Lifetime,vector)).toBe(true);
 const db=new Database(":memory:");try{expect(db.query("select 0 exitCode,0 ready,1 cancelled").get()).toEqual({exitCode:vector.exitCode,ready:Number(vector.ready),cancelled:Number(vector.cancelled)});}finally{db.close();}
 const owner=declarations(["servePublishedMcpStdioV1"])[0];if(!owner)throw Error("Actual publication owner required");const source=owner.getText(ast).replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu,"");
 let cancelled=false,drained=false,entered!:()=>void;const admitted=new Promise<void>(resolve=>{entered=resolve;});
 const reader=async(_manifest:unknown,_name:unknown,_root:unknown,_mode:unknown,_original:unknown,control:{signal:AbortSignal})=>{entered();try{await new Promise((_,reject)=>control.signal.addEventListener("abort",()=>{cancelled=true;reject(control.signal.reason);},{once:true}));}finally{drained=true;}};
 const gateway=async(launch:{stage:(progress:(line:string)=>void,signal:AbortSignal)=>Promise<number>;onStop:()=>void})=>{const pending=launch.stage(()=>{},new AbortController().signal);await admitted;launch.onStop();await pending.catch(()=>{});return vector.exitCode;};
 const actual=mcpLaunchV1(path, { awaitMcpServiceCapacityV1: async () => {}, mcpStagingTargetV1, withAdmittedPublishedCargoExecutableV1: reader, readBuildMode: (mode:string)=>mode, createRequestedIssuedResourceControlV1: (_parent:unknown,_time:number,signal:AbortSignal)=>({signal}), publicationAdmissionErrorV1,serveWarmMcpGateway: gateway, withMcpHostDriverPolicy: (args:string[])=>args, MCP_MANIFEST_REL: "owner/Cargo.toml", MCP_BINARY_NAME: "semio-os-mcp", MCP_BINARY_TARGET: "mcp:build", MCP_STDIO_BUILD_MODE_V1: "prototype", process: {platform:"linux",stdin:undefined,stdout:undefined}, withMcpComponentEnvironmentV1: noModels }, ports => evaluateGeneratedSourceV1(compile(source), "servePublishedMcpStdioV1", ports));
 expect(await actual("repo",[],{},{},{},undefined,async()=>0)).toBe(vector.exitCode);expect(cancelled).toBe(vector.cancelled);expect(drained).toBe(true);
});
});

test("publication wait stops immediately when cancelled before preparation settles", async()=>{
 const owner=declarations(["waitForMcpPublicationV1"])[0];if(!owner)throw Error("Actual cancellable preparation wait required");
 const actual=evaluateGeneratedSourceV1(compile(owner.getText(ast)), "waitForMcpPublicationV1", {}),controller=new AbortController(),reason=Error("client closed");
 const pending=actual(new Promise<string>(()=>{}),controller.signal);controller.abort(reason);await expect(pending).rejects.toBe(reason);
});

test("actual TypeScript test task holds the shared publication reader throughout Vitest",async()=>{
 const text=readFileSync(new URL("../../../../📦️packages/🟦️typescript/📜️script.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("test-task.ts",text,ts.ScriptTarget.Latest,true),owner=tree.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==="TestScript");if(!owner)throw Error("Actual TypeScript test owner required");
 const source=owner.getText(tree).replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu,""),trace:string[]=[],original={},environment:Record<string,string|undefined>={},subject="publication/semio-os-mcp";
 class Bundle{repoRoot="repo";root="package";invocation=original;}
 const reader=async(_manifest:unknown,_name:unknown,_workspace:unknown,_mode:unknown,invocation:unknown,_control:unknown,consume:(artifact:{path:string})=>Promise<void>)=>{expect(invocation).toBe(original);trace.push("reader-enter");await consume({path:subject});expect(environment.SEMIO_OS_MCP_BIN).toBeUndefined();trace.push("reader-leave");};
 const actual=evaluateGeneratedSourceV1(compile(source), "new TestScript()", { BundleScript: Bundle, resolveTestLevel: ()=>({rest:[]}), withAdmittedPublishedCargoExecutableV1: reader, readBuildMode: (mode:string)=>mode, MCP_MANIFEST_REL: "owner/Cargo.toml", MCP_BINARY_NAME: "semio-os-mcp", MCP_STDIO_BUILD_MODE_V1: "prototype", withIssuedResourceControlV1: (_original:unknown,_name:unknown,_time:unknown,consume:(control:unknown)=>Promise<void>)=>consume({}), requireMcpBinary: ()=>environment.SEMIO_OS_MCP_BIN, runVitest: async()=>{expect(environment.SEMIO_OS_MCP_BIN).toBe(subject);expect(trace).toEqual(["reader-enter"]);trace.push("tests");}, process: {env:environment,platform:"linux"}, console: {log:()=>{}} });
 await actual.run([]);expect(trace).toEqual(["reader-enter","tests","reader-leave"]);
});

test("actual native dev transports hold publication custody and inject authored host policy",async()=>{
 const vectors=JSON.parse(readFileSync(new URL("../🧫️fixtures/transports.json",import.meta.url),"utf8")),schema=JSON.parse(readFileSync(new URL("../../🧬️schema/🔣️.json",import.meta.url),"utf8"));expect(new Ajv({strict:false}).validate(schema.definitions.Transports,vectors)).toBe(true);
 const owner=buildAst.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==="DevScript");if(!owner)throw Error("Actual native DevScript required");const helper=buildAst.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==="PublishedMcpScript");if(!helper)throw Error("Shared native publication consumer required");const source=[helper,owner].map(node=>node.getText(buildAst)).join("\n").replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu,"");
 const policy=declarations(["withMcpHostDriverPolicy"])[0];if(!policy)throw Error("Authored policy projection required");const hostPolicy=evaluateGeneratedSourceV1(compile(policy.getText(ast)), "withMcpHostDriverPolicy", { MCP_HOST_DRIVER_POLICY_PATH: "authored-policy", MCP_HOST_OPERATION_POLICY_PATH: "authored-inference-policy" });
 const launchAst=ts.createSourceFile("publication.ts",readFileSync(new URL("../../../🔭️publication/🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),catalog=launchAst.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="takeMcpPluginCatalog");if(!catalog)throw Error("Authored catalog projection required");const takeCatalog=evaluateGeneratedSourceV1(compile(catalog.getText(launchAst)), "takeMcpPluginCatalog", { resolve: posix.join });
 const modelEnv=componentSchema.definitions.Protocol.const.environment;
 for(const row of vectors.cases){
  const trace:string[]=[],original={capabilities:{buildMode:"prototype"}},controller=new AbortController(),environment={SENTINEL:"caller",SEMIO_BUILD_MODE:"prototype"},nativeScope=new AsyncLocalStorage<boolean>();class Bundle{repoRoot="workspace";root="crate";invocation=original;}
  const reader=async(_manifest:unknown,_name:unknown,root:string,_mode:unknown,invocation:unknown,_control:unknown,consume:(artifact:{path:string;environment:object},control:unknown)=>Promise<void>)=>{expect(root).toBe("workspace");expect(invocation).toBe(original);trace.push("reader-enter");await nativeScope.run(true,()=>consume({path:"published/semio-os-mcp",environment:{ARTIFACT:"owned"}},{signal:controller.signal}));trace.push("reader-leave");};
  const models=async(root:string,invocation:unknown,control:unknown,env:NodeJS.ProcessEnv,consume:(env:NodeJS.ProcessEnv,control:unknown)=>Promise<unknown>)=>{
   expect(nativeScope.getStore()).toBeUndefined();expect(root).toBe("workspace");expect(invocation).toBe(original);expect(env.SEMIO_PLUGIN_CATALOG).toBe(row.catalog??undefined);
   trace.push("models-enter");const child={...env};delete child[modelEnv];if(row.catalog)child[modelEnv]="held";await consume(child,control);trace.push("models-leave");
  };
  const run=async(command:string,args:string[],cwd:string,_label:unknown,_budget:unknown,options:{env:object;signal:AbortSignal;stdout:string})=>{expect(command).toBe("published/semio-os-mcp");expect(args).toEqual(row.expected);expect(cwd).toBe("crate");expect(options.env).toEqual({...environment,ARTIFACT:"owned",ORIGINAL:original,...(row.catalog?{SEMIO_PLUGIN_CATALOG:row.catalog,[modelEnv]:"held"}:{})});expect(options.signal).toBe(controller.signal);expect(options.stdout).toBe("inherit");expect(trace).toEqual(["reader-enter","models-enter"]);trace.push("run");};
  const issued=(_inv:unknown,_label:unknown,_time:unknown,consume:(control:unknown)=>Promise<void>,signal?:AbortSignal)=>consume({signal});
  const actual=evaluateGeneratedSourceV1(compile(source), "new DevScript()", { BundleScript: Bundle, withAdmittedPublishedCargoExecutableV1: reader, readBuildMode: (mode:string)=>mode, MCP_MANIFEST_REL: "owner/Cargo.toml", MCP_BINARY_NAME: "semio-os-mcp", MCP_STDIO_BUILD_MODE_V1: "prototype", withIssuedResourceControlV1: issued, withMcpHostDriverPolicy: hostPolicy, runOwnedCommand: run, scriptInvocationBudget: ()=>({maximumElapsedMilliseconds:0}), scriptInvocationEnvironment: (invocation:unknown,env:object)=>({...env,ORIGINAL:invocation}), process: {env:{...environment,[modelEnv]:"ambient"},platform:"linux"}, withMcpComponentEnvironmentV1: models, takeMcpPluginCatalog: takeCatalog, AsyncLocalStorage: AsyncLocalStorage });
  const db=new Database(":memory:");try{const oracle=db.query("with recursive supplied as (select key,value from json_each(?1)), catalog as (select key from supplied where value='--catalog'), flags(n,flag,path) as (select 0,?4,?5 union all select 1,'--operation-policy','authored-inference-policy'), steps(n,args) as (select 0,case when json_array_length(?1)=0 then json_array(?2) else (select json_group_array(value) from supplied where key not in (select key from catalog union all select key+1 from catalog)) end union all select steps.n+1,case when exists(select 1 from json_each(steps.args) where value=flags.flag) then steps.args else json_insert(steps.args,?3,flags.flag,?3,flags.path) end from steps join flags on flags.n=steps.n) select args arguments from steps where n=2").get(JSON.stringify(row.args),"stdio","$[#]","--host-driver-policy","authored-policy")as{arguments:string};expect(row.expected).toEqual(JSON.parse(oracle.arguments));}finally{db.close();}
  await actual.run(row.args);expect(trace).toEqual(["reader-enter","models-enter","run","models-leave","reader-leave"]);
 }
});

test("native audit and schema capture retain full output, exact status and reader custody",async()=>{
 const vectors=JSON.parse(readFileSync(new URL("../🧫️fixtures/captures.json",import.meta.url),"utf8")),schema=JSON.parse(readFileSync(new URL("../../🧬️schema/🔣️.json",import.meta.url),"utf8"));expect(new Ajv({strict:false}).validate(schema.definitions.Captures,vectors)).toBe(true);
 const owner=buildAst.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==="PublishedMcpScript");if(!owner)throw Error("Shared native consumer required");const source=owner.getText(buildAst).replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu,"");
 for(const row of vectors.cases){const trace:string[]=[],original={capabilities:{buildMode:"prototype"}},controller=new AbortController(),expected=row.character.repeat(row.bytes);class Bundle{repoRoot="workspace";root="crate";invocation=original;}class Failure extends Error{outcome={status:row.status,signal:null};}
  const reader=async(_manifest:unknown,_name:unknown,_root:unknown,_mode:unknown,_invocation:unknown,_control:unknown,consume:(artifact:{path:string;environment:object},control:unknown)=>Promise<unknown>)=>{trace.push("reader-enter");const value=await consume({path:"publication",environment:{}},{signal:controller.signal});trace.push("reader-leave");return value;};
  const run=async(_binary:unknown,args:string[],_cwd:unknown,_label:unknown,_budget:unknown,options:{signal:AbortSignal;stdout:string;outputConsumer:(bytes:Uint8Array,stream:string)=>void})=>{expect(args).toEqual(row.arguments);expect(options.stdout).toBe("ignore");expect(options.signal).toBe(controller.signal);const chunk=Buffer.from(expected);options.outputConsumer(chunk,"stdout");chunk.fill(0);options.outputConsumer(Buffer.from("diagnostic"),"stderr");trace.push("run");if(row.status)throw new Failure();};
  const actual=evaluateGeneratedSourceV1(compile(source), "new(class extends PublishedMcpScript{run(args){return this.capturePublished(args,60000);}})()", { BundleScript: Bundle, withAdmittedPublishedCargoExecutableV1: reader, readBuildMode: (mode:string)=>mode, MCP_MANIFEST_REL: "owner/Cargo.toml", MCP_BINARY_NAME: "semio-os-mcp", MCP_STDIO_BUILD_MODE_V1: "prototype", withIssuedResourceControlV1: (_inv:unknown,_label:unknown,_time:unknown,consume:(control:unknown)=>Promise<unknown>)=>consume({}), runOwnedCommand: run, OwnedCommandFailure: Failure, scriptInvocationBudget: ()=>60000, scriptInvocationEnvironment: (_invocation:unknown,env:object)=>env, process: {env:{},platform:"linux"} });
  const result=await actual.run(row.arguments);expect(result).toEqual({stdout:expected,stderr:"diagnostic",status:row.status});expect(trace).toEqual(["reader-enter","run","reader-leave"]);const db=new Database(":memory:");try{expect(db.query("select length(?) bytes").get(result.stdout)).toEqual({bytes:row.bytes});}finally{db.close();}
 }
});

for (const path of mcpLaunchPathsV1) describe(path, () => {
test("a missing model in a held checkout uses only the bound model launcher", async () => {
 const node=declarations(["servePublishedMcpStdioV1"])[0]!;
 const source=node.getText(ast).replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu,"")
  .replace(/\(\{inspectMcpPublisherV1:inspect\}=await import\([^\n]+\)\);/u,"inspect=inspectMcpPublisherV1;");
 const modelEnv=componentSchema.definitions.Protocol.const.environment,signal=new AbortController().signal;
 const checkout={},invocation={capabilities:{buildMode:"release"}},row={pluginId:"note",cratePath:"plugins/note"},catalog={root:"/cut",catalogRoot:"/cut/catalog",digest:"a".repeat(64),...row,packageName:"semio-note"};
 const selection={request:{version:1,sourceDigest:"b".repeat(64),catalogDigest:catalog.digest,...row,packageName:catalog.packageName,mode:"release",target:"semio-note:component-model:release"},args:[],catalog};
 const prepare=async(_progress:unknown,_signal:AbortSignal,consume:(checkout:object)=>Promise<void>)=>consume(checkout);
 for(const configured of [true,false]){
  let built=false,launches=0;
  const launch=async(held:unknown,observed:unknown,_progress:unknown,active:AbortSignal)=>{
   expect(held).toBe(checkout);expect(observed).toBe(selection);expect(active).toBe(signal);launches++;built=true;
  };
  const actual=mcpLaunchV1(path, {
   awaitMcpServiceCapacityV1:async()=>{},mcpStagingTargetV1,readBuildMode:(mode:string)=>mode,createRequestedIssuedResourceControlV1:(_p:unknown,_t:unknown,active:AbortSignal)=>({signal:active}),withMcpHostDriverPolicy:(args:string[])=>args,MCP_MANIFEST_REL:"owner/Cargo.toml",MCP_BINARY_NAME:"semio-os-mcp",MCP_BINARY_TARGET:"mcp:build",MCP_STDIO_BUILD_MODE_V1:"prototype",MCP_COMPONENT_MODELS_ENV:modelEnv,process:{platform:"linux",env:{}},resolve:posix.resolve,relative:posix.relative,isAbsolute:posix.isAbsolute,sep:posix.sep,
   requireHeldMcpCheckoutV1:()=>({workspace:"/live",mode:"release",sourceRoot:"/cut"}),
   verifyMcpSnapshotCatalogV1:async()=>({sourceDigest:selection.request.sourceDigest,catalogRoot:catalog.catalogRoot}),
   withAdmittedPublishedCargoExecutableV1:async(...args:any[])=>args[6]({path:"/held/mcp"}),
   withMcpComponentEnvironmentV1:async(_root:unknown,_invocation:unknown,_control:unknown,env:NodeJS.ProcessEnv,consume:(value:NodeJS.ProcessEnv)=>Promise<void>)=>consume(built?{...env,[modelEnv]:JSON.stringify({models:[row]})}:env),
   readNativeCallerAuthorityV1:()=>({original:{},network:{offline:true}}),sameCallerCheckoutV1:()=>true,
   inspectMcpPublisherV1:async()=>catalog,mcpModelCompanionsV1:async()=>[],
   resolveHeldMcpModelRequestV1:async(held:unknown,issued:unknown,control:{signal:AbortSignal},root:string,missing:unknown)=>{expect(held).toBe(checkout);expect(issued).toBe(invocation);expect(control.signal).toBe(signal);expect(root).toBe(catalog.catalogRoot);expect(missing).toBe(row);return selection;},
   buildMcpComponentModelV1:async()=>{throw Error("Live model launch is not authorized by the held checkout");},
   serveWarmMcpGateway:async(port:any)=>{
    expect(await port.stage(()=>{},signal)).toBe(0);
    if(configured)expect(await port.models(row,()=>{},signal)).toBe(true);
    else await expect(port.models(row,()=>{},signal)).rejects.toThrow("Held MCP component build owner required");
    port.onStop();return 0;
   },
  }, ports => evaluateGeneratedSourceV1(compile(source), "servePublishedMcpStdioV1", ports));
  expect(await actual("/live",[],invocation,{},{SEMIO_PLUGIN_CATALOG:"/live/catalog"},"catalog:generate",async()=>0,undefined,undefined,undefined,undefined,undefined,prepare,configured?launch:undefined,async()=>{throw Error("Live model launcher cannot run for a held checkout");})).toBe(0);
  using db=new Database(":memory:");
  expect(db.query("select case when ?1 then 1 else 0 end as launches").get(Number(configured))).toEqual({launches});
 }
});
});

for (const path of mcpLaunchPathsV1) describe(path, () => {
test("a live model launcher refreshes a stale catalog and binds the selected publisher", async () => {
 const node=declarations(["servePublishedMcpStdioV1"])[0]!;
 const source=node.getText(ast).replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu,"").replace(/\(\{inspectMcpPublisherV1:inspect\}=await import\([^\n]+\)\);/u,"inspect=inspectMcpPublisherV1;");
 const modelEnv=componentSchema.definitions.Protocol.const.environment,signal=new AbortController().signal,row={pluginId:"note",cratePath:"plugins/note"},selection={...row,digest:"a".repeat(64)},trace:string[]=[];
 let built=false,checks=0,stages=0;
 const actual=mcpLaunchV1(path, {
  awaitMcpServiceCapacityV1:async()=>{},mcpStagingTargetV1,createMcpCatalogRefreshV1,createMcpCatalogStageGateV1,readBuildMode:(mode:string)=>mode,createRequestedIssuedResourceControlV1:(_p:unknown,_t:unknown,active:AbortSignal)=>({signal:active}),withMcpHostDriverPolicy:(args:string[])=>args,MCP_MANIFEST_REL:"owner/Cargo.toml",MCP_BINARY_NAME:"semio-os-mcp",MCP_BINARY_TARGET:"mcp:build",MCP_STDIO_BUILD_MODE_V1:"prototype",MCP_COMPONENT_MODELS_ENV:modelEnv,process:{platform:"linux",env:{}},
  withAdmittedPublishedCargoExecutableV1:async(...args:any[])=>args[6]({path:"/live/mcp"}),
  withMcpComponentEnvironmentV1:async(_root:unknown,_invocation:unknown,_control:unknown,env:NodeJS.ProcessEnv,consume:(value:NodeJS.ProcessEnv)=>Promise<void>)=>consume(built?{...env,[modelEnv]:JSON.stringify({models:[row]})}:env),
  readNativeCallerAuthorityV1:()=>({original:{},network:{offline:true}}),sameCallerCheckoutV1:()=>true,
  inspectMcpPublisherV1:async(_root:unknown,_catalog:unknown,requested:unknown,active:AbortSignal,previous:unknown)=>{expect(requested).toBe(row);expect(active).toBe(signal);expect(previous).toBe(built?selection:undefined);trace.push("inspect");if(++checks===1)throw new McpCatalogStaleV1();return selection;},mcpModelCompanionsV1:async()=>[],
  buildMcpComponentModelV1:async()=>{throw Error("Unexpected graph model launcher");},
  serveWarmMcpGateway:async(port:any)=>{expect(await port.stage(()=>{},signal)).toBe(0);expect(await port.models(row,()=>{},signal)).toBe(true);port.onStop();return 0;},
 }, ports => evaluateGeneratedSourceV1(compile(source), "servePublishedMcpStdioV1", ports));
 const launch=async(selected:unknown,_progress:unknown,active:AbortSignal)=>{expect(selected).toBe(selection);expect(active).toBe(signal);trace.push("launch");built=true;};
 expect(await actual("/live",[],{capabilities:{buildMode:"prototype"}},{},{SEMIO_PLUGIN_CATALOG:"/live/catalog"},"catalog:generate",async(target:string)=>{if(target.startsWith("catalog:generate")){if(++stages===2)trace.push("refresh");}return 0;},undefined,undefined,undefined,undefined,undefined,undefined,undefined,launch)).toBe(0);
 using db=new Database(":memory:");
 expect(trace).toEqual((db.query("select value from json_each(?1) order by key").all('["inspect","refresh","inspect","launch","inspect"]') as {value:string}[]).map(row=>row.value));
});
});

test.skipIf(process.platform==="win32")("only the preparer the front started speaks the preparer protocol; every other launch, also one with a stray preparer mark while the light front is off, serves MCP to its client",async()=>{
 const owner=declarations(["servePublishedMcpStdioV1"])[0]!,source=owner.getText(ast).replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu,"");
 const directory=mkdtempSync(join(tmpdir(),"mcp-serves-")),server=join(directory,"server.ts");
 writeFileSync(server,`#!${process.execPath}\n`+readFileSync(new URL("../../../🪶️front/🧪️tests/👶️server.ts",import.meta.url),"utf8"),{mode:0o755});
 try{for(const [preparer,marks] of [[false,{}],[false,{[MCP_FRONT_POLICY_V1.environment]:"1"}],[false,{[MCP_FRONT_POLICY_V1.environment]:"1",[MCP_FRONT_POLICY_V1.switch.environment]:""}],[true,{[MCP_FRONT_POLICY_V1.environment]:"1",[MCP_FRONT_POLICY_V1.switch.environment]:MCP_FRONT_POLICY_V1.switch.value}]] as const){
  const input=new PassThrough(),output=new PassThrough(),frames:any[]=[];
  createInterface({input:output}).on("line",line=>frames.push(JSON.parse(line)));
  const actual=evaluateGeneratedSourceV1(compile(source),"servePublishedMcpStdioV1",{serveWarmMcpGateway,serveMcpPreparerV1,MCP_FRONT_POLICY_V1,createLeaseCustodyV1,readMcpModelHeadStampV1,awaitMcpServiceCapacityV1:async()=>{},mcpStagingTargetV1,withMcpComponentEnvironmentV1:noModels,readBuildMode:(mode:string)=>mode,createRequestedIssuedResourceControlV1:(_p:unknown,_t:unknown,signal:AbortSignal)=>({signal}),publicationAdmissionErrorV1,requireMcpBinary:()=>server,withMcpHostDriverPolicy:(args:string[])=>args,MCP_MANIFEST_REL:"owner/Cargo.toml",MCP_BINARY_NAME:"semio-os-mcp",MCP_BINARY_TARGET:"mcp:build",MCP_STDIO_BUILD_MODE_V1:"prototype",process:{platform:process.platform,stdin:input,stdout:output}});
  const environment:NodeJS.ProcessEnv={...process.env,SEMIO_OS_MCP_BIN:server};
  delete environment[MCP_FRONT_POLICY_V1.environment];delete environment[MCP_FRONT_POLICY_V1.switch.environment];Object.assign(environment,marks);
  const done=actual(directory,[],{},{},environment,undefined,async()=>0);
  const answer=async(found:(frame:any)=>boolean)=>{const end=Date.now()+10000;while(!frames.some(found)){if(Date.now()>end)throw Error("No answer: "+JSON.stringify(frames).slice(0,300));await Bun.sleep(20);}return frames.find(found);};
  const send=(frame:object)=>void input.write(JSON.stringify(frame)+"\n");
  try{
   if(preparer){
    send({type:"prepare"});
    expect((await answer(frame=>frame.type==="ready")).payload.command).toBe(server);
    send({type:"retire"});
   }else{
    send({jsonrpc:"2.0",id:1,method:"initialize",params:{protocolVersion:"2025-06-18",capabilities:{},clientInfo:{name:"t",version:"0"}}});
    expect((await answer(frame=>frame.id===1)).result.protocolVersion).toBe("2025-06-18");
    send({jsonrpc:"2.0",method:"notifications/initialized",params:{}});
    await answer(frame=>frame.method==="notifications/tools/list_changed");
    send({jsonrpc:"2.0",id:2,method:"tools/list",params:{}});
    expect((await answer(frame=>frame.id===2)).result.tools.map((tool:{name:string})=>tool.name)).toEqual(["fake"]);
    expect(frames.every(frame=>frame.jsonrpc==="2.0")).toBe(true);
    input.end();
   }
   expect(await done).toBe(0);
  }finally{input.end();}
 }}finally{rmSync(directory,{recursive:true,force:true});}
},30000);

test.skipIf(process.platform==="win32")("a launch that is not the front's preparer answers its client with the bytes recorded from the launch before the light front",async()=>{
 const owner=declarations(["servePublishedMcpStdioV1"])[0]!,source=owner.getText(ast).replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu,"");
 const directory=mkdtempSync(join(tmpdir(),"mcp-recorded-")),server=join(directory,"server.ts"),input=new PassThrough(),output=new PassThrough();
 writeFileSync(server,`#!${process.execPath}\n`+readFileSync(new URL("../../../🪶️front/🧪️tests/👶️server.ts",import.meta.url),"utf8"),{mode:0o755});
 let received="";output.on("data",chunk=>{received+=chunk;});
 try{
  const actual=evaluateGeneratedSourceV1(compile(source),"servePublishedMcpStdioV1",{serveWarmMcpGateway,MCP_FRONT_POLICY_V1,readMcpModelHeadStampV1,awaitMcpServiceCapacityV1:async()=>{},mcpStagingTargetV1,withMcpComponentEnvironmentV1:noModels,readBuildMode:(mode:string)=>mode,createRequestedIssuedResourceControlV1:(_p:unknown,_t:unknown,signal:AbortSignal)=>({signal}),publicationAdmissionErrorV1,requireMcpBinary:()=>server,withMcpHostDriverPolicy:(args:string[])=>args,MCP_MANIFEST_REL:"owner/Cargo.toml",MCP_BINARY_NAME:"semio-os-mcp",MCP_BINARY_TARGET:"mcp:build",MCP_STDIO_BUILD_MODE_V1:"prototype",process:{platform:process.platform,stdin:input,stdout:output}});
  const environment:NodeJS.ProcessEnv={...process.env,SEMIO_OS_MCP_BIN:server};
  delete environment[MCP_FRONT_POLICY_V1.environment];
  const done=actual(directory,[],{},{},environment,undefined,async()=>0);
  input.write(unswitched.sent.join(""));
  const end=Date.now()+10000;while(received.length<unswitched.received.length&&Date.now()<end)await Bun.sleep(20);
  await Bun.sleep(300);
  input.end();
  expect(await done).toBe(unswitched.status);
  expect(received).toBe(unswitched.received);
 }finally{input.end();rmSync(directory,{recursive:true,force:true});}
},30000);
