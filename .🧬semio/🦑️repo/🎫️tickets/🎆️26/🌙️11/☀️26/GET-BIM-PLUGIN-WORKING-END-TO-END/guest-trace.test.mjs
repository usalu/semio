import {test} from "node:test";
import assert from "node:assert/strict";
import {instrumentGuestWorker,summarizeGuestTrace} from "./guest-trace.mjs";

test("diagnostics preserve the worker and identify failed poll",()=>{
 const poll="const raw: unknown = await api.poll(event ? [event] : [], phase === \"read\" && !commandAdmitted ? page : undefined, undefined, budget);";
 const input="}, loadCore);\n"+poll;
 const result=instrumentGuestWorker(input);
 assert.match(result,/loadCore, null, true/);
 assert.match(result,/appId,phase,turn/);
 assert.match(result,/throw error/);
 assert.throws(()=>instrumentGuestWorker(input+poll));
 assert.throws(()=>instrumentGuestWorker("unexpected"));
});

test("exact retained worker accepts both diagnostic insertions",async()=>{
 const {readFile}=await import("node:fs/promises");
 const source=await readFile("/Users/ueli/.lv/o/3f08/c/2c410b0e7e21/🌎️hub/🧩️compositions/🏙️bim/🧪️tests/🌐️guest/👷️worker/🟦️.ts","utf8");
 const output=instrumentGuestWorker(source);
 assert.notEqual(output,source);
 assert.match(output,/bim-guest-poll-failure/);
});

test("explicit import instruments the exact retained source ingress",async()=>{
 const {spawnSync}=await import("node:child_process");
 const {fileURLToPath}=await import("node:url");
 const hook=new URL("./guest-trace.mjs",import.meta.url);
 const entry=new URL("./guest-trace-ingress.mjs",import.meta.url);
 const result=spawnSync(process.execPath,["--experimental-transform-types","--import",fileURLToPath(hook),fileURLToPath(entry),"/Users/ueli/.lv/o/3f08/c/2c410b0e7e21"],{encoding:"utf8",env:{...process.env,SEMIO_BIM_TRACE_WORKER:"",NODE_OPTIONS:""}});
 assert.equal(result.status,0,result.stderr);
 assert.match(result.stderr,/bim-guest-trace-loaded/);
});

test("summary keeps final relevant calls within line limit",()=>{
 const calls=Array.from({length:60},(_,seq)=>({seq,function:seq%2?"poll":"operationClockUs",outcome:{ok:"x".repeat(5000)}}));
 calls.push({seq:60,function:"poll",outcome:{err:{failure:{tag:"semantic"}}}});
 const result=summarizeGuestTrace({calls,truncated:false});
 assert.equal(result.calls.at(-1).seq,60);
 assert.deepEqual(result.calls.at(-1).outcome,{err:{failure:{tag:"semantic"}}});
 assert.ok(result.calls.every(call=>call.function!=="operationClockUs"));
 assert.ok(JSON.stringify(result).length<50000);
});
