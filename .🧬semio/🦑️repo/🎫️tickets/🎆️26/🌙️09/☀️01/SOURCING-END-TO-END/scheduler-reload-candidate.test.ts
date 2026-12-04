import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {Database} from "bun:sqlite";
import {Script,ScriptRouter,requireIssuedScriptInvocationV1,SCRIPT_PROCESS_INVOCATION_ENV,createScriptProcessEnvelope,withScriptProcessEnvelope,scriptInvocationEnvironment} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {formatStampProtocolV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🟨️.mjs";
import {concurrentEditV1} from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/🔁️churn/🟦️.ts";
import {rootCommandRetriesFreshBuildV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🌱️birth/🟦️.ts";

const source=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts");
const candidate=await import(pathToFileURL(source).href);
const edit=()=>concurrentEditV1("bytes","/fixture.rs","fixture changed","build");

test("drained Original edit escapes to exact managed reexecution while ordinary retries remain",async()=>{
 const db=new Database(":memory:"),oracle=db.query("SELECT CASE WHEN ? THEN 1 ELSE 2 END AS count");
 try{for(const restart of [false,true]){
  let attempts=0,issued:any,launched:any;class Command extends Script{async run(){attempts++;issued=this.invocation;if(attempts===1)throw edit();}}
  const router=new ScriptRouter(process.cwd(),process.cwd()).register("dev",Command);
  const argv=restart?["dev","playground","sourcing","react","prototype"]:["dev","playground","s","react","prototype","--source-cut"];
  const run=()=>candidate.runWorkspaceScriptMain(router,{argv,retryFreshBuild:rootCommandRetriesFreshBuildV1(argv),freshCapabilities:async()=>({})});
  const result=await candidate.runRootCommandWithRestartV1(run,{environment:{},argv:["bun","script.ts",...argv],execPath:"bun",execArgv:["--test-flag"],sleep:async()=>{},write:()=>{},launch:async(input:any)=>{launched=input;expect(()=>requireIssuedScriptInvocationV1(issued)).toThrow();return 0;}});
  expect(attempts).toBe((oracle.get(restart?1:0) as any).count);
  expect(result.status).toBe(restart?"reexecuted":"completed");
  if(restart)expect(launched.args).toEqual(["--test-flag","script.ts","dev","playground","sourcing","react","prototype"]);
 }}finally{db.close();}
});

test("plain failure stays closed and received invocation never restarts",async()=>{
 const failure=Error("invalid schema"),router=new ScriptRouter(process.cwd(),process.cwd());class Command extends Script{async run(){throw failure;}}router.register("dev",Command);
 await expect(candidate.runRootCommandWithRestartV1(()=>candidate.runWorkspaceScriptMain(router,{argv:["dev"],retryFreshBuild:false}),{environment:{},sleep:async()=>{},write:()=>{}})).rejects.toBe(failure);
 let attempts=0;const receivedEdit=edit();class Received extends Script{async run(){attempts++;throw receivedEdit;}}const forwarded=new ScriptRouter(process.cwd(),process.cwd()).register("dev",Received),old=process.env[SCRIPT_PROCESS_INVOCATION_ENV];
 try{await expect(withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"test:forwarded-root",maximumElapsedMilliseconds:10000},{},Date.now()),async invocation=>{
  process.env[SCRIPT_PROCESS_INVOCATION_ENV]=scriptInvocationEnvironment(invocation,{})[SCRIPT_PROCESS_INVOCATION_ENV];
  const result=await candidate.runRootCommandWithRestartV1(()=>candidate.runWorkspaceScriptMain(forwarded,{argv:["dev"],retryFreshBuild:false}),{environment:process.env,write:()=>{},sleep:async()=>{},launch:async()=>{throw Error("unexpected launch");}});
  expect(result.status).toBe("yielded");
 })).rejects.toBe(receivedEdit);expect(attempts).toBe(1);}finally{if(old===undefined)delete process.env[SCRIPT_PROCESS_INVOCATION_ENV];else process.env[SCRIPT_PROCESS_INVOCATION_ENV]=old;}
});


test("cancellation is not classified as an edit and never launches",async()=>{
 const cancellation=Object.assign(new Error("cancelled"),{name:"AbortError"});
 for(const retry of [false,true]){
  const router=new ScriptRouter(process.cwd(),process.cwd());class Command extends Script{async run(){throw cancellation;}}router.register("dev",Command);
  await expect(candidate.runRootCommandWithRestartV1(()=>candidate.runWorkspaceScriptMain(router,{argv:["dev"],retryFreshBuild:retry}),{environment:{},write:()=>{},sleep:async()=>{},launch:async()=>{throw Error("unexpected launch");}})).rejects.toBe(cancellation);
 }
});

test("restart limit stops repeating concurrent edits",async()=>{
 const protocol=formatStampProtocolV1(),environment={[protocol.reexecutionEnvironment]:String(protocol.maximumReexecutions)};
 const result=await candidate.runRootCommandWithRestartV1(async()=>{throw edit();},{environment,ranMilliseconds:0,write:()=>{},sleep:async()=>{},launch:async()=>{throw Error("unexpected launch");}});
 expect(result.status).toBe("exhausted");
});

test("only source-cut and other declared commands retry within the process",async()=>{
 const db=new Database(":memory:"),oracle=db.query("SELECT ? AS expected");try{const rows=JSON.parse(readFileSync(resolve(import.meta.dir,"scheduler-reload-scenarios.json"),"utf8"));for(const row of rows)expect(rootCommandRetriesFreshBuildV1(row.argv),JSON.stringify(row)).toBe(Boolean((oracle.get(row.retry?1:0) as any).expected));}finally{db.close();}
});
