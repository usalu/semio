import Ajv from "ajv";
import { describe, test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import ts from "typescript";
import { readFileSync } from "node:fs";
import { PassThrough } from "node:stream";
import { serveWarmMcpGateway } from "../../../🚪️gateway/🟦️.ts";
import { createMcpServingCapacityV1, withMcpPreparationCapacityV1 } from "../../../🎟️capacity/serving.ts";
import { InitializeResultSchema } from "@modelcontextprotocol/sdk/types.js";
import { mcpStagingTargetV1 } from "../../../../📦️binary/🎯️staging/🟦️.ts";
import { publicationAdmissionErrorV1 } from "../../../🩺️publication-error/🟦️.ts";
import { evaluateGeneratedSourceV1 } from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧩️extracted-function/🟦️.ts";
import startup from "./start-settlement.json" with { type: "json" };
import { mcpLaunchPathsV1, mcpLaunchV1 } from "../../../🪶️front/🧪️tests/🛤️paths.ts";
const mcp=readFileSync(new URL("../../../../🟦️.ts",import.meta.url),"utf8");
const ast=ts.createSourceFile("mcp.ts",mcp,ts.ScriptTarget.Latest,true);
const declarations=(names:readonly string[])=>ast.statements.filter(node=>ts.isFunctionDeclaration(node)&&names.includes(node.name?.text??""));
const compile=(text:string)=>ts.transpileModule(text.replace(/^export /gmu,""),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None}}).outputText;
const noModels=(_root:string,_invocation:unknown,_phase:unknown,env:NodeJS.ProcessEnv,consume:(env:NodeJS.ProcessEnv)=>Promise<unknown>)=>consume(env);

for (const path of mcpLaunchPathsV1) describe(path, () => {
test("a cancelled startup keeps its reheated grant until its claimed child settles", async () => {
 const owner = declarations(["servePublishedMcpStdioV1"])[0]!;
 const source = owner.getText(ast).replace(/^\s*const \{[^\n]+await import\([^\n]+$/gmu, "");
 const turn = () => new Promise<void>(resolve => setImmediate(resolve));
 const events: string[] = [];
 const port = {
  serve: async () => { events.push("serve"); return true; },
  rebuild: async () => { events.push("rebuild"); return true; },
 };
 const actual = mcpLaunchV1(path, {
  awaitMcpServiceCapacityV1: async () => {},
  mcpStagingTargetV1,
  createMcpServingCapacityV1, withMcpPreparationCapacityV1,
  withAdmittedPublishedCargoExecutableV1: async (...args: [string, string, string, string, unknown, unknown, (artifact: {path:string}) => Promise<void>]) => args[6]({path:"fixture-executable"}),
  withMcpComponentEnvironmentV1: noModels,
  readBuildMode: (mode: string) => mode,
  createRequestedIssuedResourceControlV1: (_parent: unknown, _time: number, signal: AbortSignal) => ({signal}),
  serveWarmMcpGateway: async (launch: Parameters<typeof serveWarmMcpGateway>[0]) => {
   const stage = new AbortController();
   await launch.stage(() => {}, stage.signal, () => {});
   await turn();
   const preparedWithoutClient = [...events];
   const current = new AbortController();
   const currentClaim = launch.onChildBegin!(await launch.command(current.signal), current.signal);
   const startingNative = [...events];
   launch.onChildProtocolReady!(currentClaim);
   await turn();
   expect(preparedWithoutClient).toEqual(startup.preparedWithoutClient);
   expect(startingNative).toEqual(startup.startingNative);
   expect(events).toEqual(startup.admittedNative);
   using sql = new Database(":memory:");
   const count = (entries: readonly string[]) => sql.query(
    "SELECT COUNT(*) AS served FROM json_each(?1) WHERE value = 'serve'"
   ).get(JSON.stringify(entries));
   expect([preparedWithoutClient, startingNative, events].map(count)).toEqual(
    sql.query("SELECT 1 + sum(1 - active) OVER (ORDER BY phase) AS served FROM (SELECT 0 AS phase, 0 AS active UNION ALL SELECT 1, 1 UNION ALL SELECT 2, 0)").all()
   );
   events.splice(0, 4);
   const queued = new AbortController();
   await launch.command(queued.signal);
   queued.abort();
   await turn();
   expect(events).toEqual(startup.cancelQueued);

   events.splice(0, 2);
   const candidate = new AbortController();
   const claim = launch.onChildBegin!(await launch.command(candidate.signal), candidate.signal);
   candidate.abort();
   await turn();
   expect(events).toEqual(startup.cancelSpawned);
   await launch.onChildSettled!(claim);
   await turn();
   expect(events).toEqual(startup.settleSpawned);
   expect(count(events)).toEqual({served:2});
   launch.onStop!();
   await launch.onChildSettled!(currentClaim);
   return 0;
  },
  withMcpHostDriverPolicy: (args: string[]) => args,
  MCP_MANIFEST_REL: "owner/Cargo.toml",
  MCP_BINARY_NAME: "semio-os-mcp",
  MCP_BINARY_TARGET: "mcp:build",
  MCP_STDIO_BUILD_MODE_V1: "prototype",
  MCP_COMPONENT_MODELS_ENV: "SEMIO_MCP_MODELS",
  process: {platform:"linux", stdin:new PassThrough(), stdout:new PassThrough()},
 }, ports => evaluateGeneratedSourceV1(compile(source), "servePublishedMcpStdioV1", ports));
 expect(await actual("repo", [], {}, {}, {}, undefined, async () => 0, undefined, undefined, undefined, undefined, port)).toBe(0);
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
  const actual=mcpLaunchV1(path, {awaitMcpServiceCapacityV1:capacity,mcpStagingTargetV1,createMcpServingCapacityV1:()=>({begin:async()=>()=>{},ready:()=>{},settled:()=>{},close:async()=>{}}),scriptInvocationServiceCapacityV1:()=>undefined,withAdmittedPublishedCargoExecutableV1:async()=>{publication++;throw Error("unavailable fixture publication");},withMcpComponentEnvironmentV1:noModels,readBuildMode:(mode:string)=>mode,createRequestedIssuedResourceControlV1:(_parent:unknown,_time:number,signal:AbortSignal)=>({signal}),publicationAdmissionErrorV1,serveWarmMcpGateway,withMcpHostDriverPolicy:(args:string[])=>args,MCP_MANIFEST_REL:"owner/Cargo.toml",MCP_BINARY_NAME:"semio-os-mcp",MCP_BINARY_TARGET:"mcp:build",MCP_STDIO_BUILD_MODE_V1:"prototype",process:{platform:"linux",stdin:input,stdout:output}}, ports => evaluateGeneratedSourceV1(compile(source), "servePublishedMcpStdioV1", ports));
  const probe={usable:()=>true,discard:()=>{}};
  const served=actual("repo",[],{},{},{},undefined,async(_target:unknown,_progress:unknown,signal:AbortSignal)=>{stages++;await new Promise<void>(resolve=>signal.addEventListener("abort",()=>resolve(),{once:true}));signal.throwIfAborted();return 0;},undefined,probe);
  input.write(JSON.stringify({jsonrpc:"2.0",id:1,method:"initialize",params:{protocolVersion:"2025-06-18",capabilities:{},clientInfo:{name:"test",version:"1"}}})+"\n");
  const until=async(predicate:()=>boolean)=>{const end=Date.now()+1500;while(!predicate()){if(Date.now()>end)throw Error("Queued service did not progress");await new Promise(resolve=>setTimeout(resolve,5));}};
  await until(()=>frames.some(frame=>frame.id===1));expect(InitializeResultSchema.safeParse(frames.find(frame=>frame.id===1).result).success).toBe(fixture.warmInitialize);expect({publication,stage:stages}).toEqual(fixture.beforeGrant);
  if(admit){release();await until(()=>stages===1);expect({publication,stage:stages}).toEqual(fixture.afterGrant);}
  input.end();expect(await Promise.race([served,new Promise((_,reject)=>setTimeout(()=>reject(Error("Queued EOF did not drain")),1500))])).toBe(fixture.eofExit);
 }
});
});

