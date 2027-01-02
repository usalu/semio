import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { test } from "node:test";
import { fillReleaseV1 } from "../../🪣️fill/🟨️.js";
import fixture from "./foreground-priority.json" with { type: "json" };
import schema from "./foreground-priority.schema.json" with { type: "json" };
import Ajv2020 from "ajv/dist/2020.js";
const file={path:fixture.path,bytes:Buffer.byteLength(fixture.body),sha256:createHash("sha256").update(fixture.body).digest("hex")};
const base="https://draw.example/";
const deferred = <T>() => { let resolve!: (value:T)=>void; const promise=new Promise<T>(done=>{resolve=done}); return {promise,resolve}; };
const store={match:async()=>undefined,put:async()=>{}};

test("the neutral fixture meets its schema", () => { assert.equal(new Ajv2020({strict:true}).validate(schema,fixture),true); });

test("foreground takes over an unverified low-priority flight for all subscribers", async () => {
 const flights=new Map(),started=deferred<void>(),release=deferred<void>(),requests:string[]=[],aborted:string[]=[];
 const fetchFile=async (_url:string, options:{priority:string;signal:AbortSignal})=>{
  requests.push(options.priority);
  if(options.priority==="low") { started.resolve(); await Promise.race([release.promise,new Promise<void>((_,reject)=>options.signal.addEventListener("abort",()=>{aborted.push("low");reject(options.signal.reason);},{once:true}))]); }
  return new Response(fixture.body);
 };
 const low=fillReleaseV1({files:[file]},{base,store,flights,priority:"low",fetchFile});
 await started.promise;
 const foreground=fillReleaseV1({files:[file]},{base,store,flights,priority:"auto",fetchFile});
 const reached=await Promise.race([foreground.then(()=>true),new Promise<boolean>(resolve=>setTimeout(()=>resolve(false),fixture.deadlineMs))]);
 release.resolve(); await Promise.all([low,foreground]);
 assert.equal(reached,true);assert.deepEqual(requests,["low","auto"]);assert.deepEqual(aborted,["low"]);
});

test("a verified response awaiting cache publication remains a single transfer", async () => {
 const flights=new Map(),available=deferred<void>(),release=deferred<void>(),requests:string[]=[];
 const heldStore={match:async()=>undefined,put:async()=>{await release.promise;}};
 const fetchFile=async (_url:string, options:{priority:string})=>{requests.push(options.priority);return new Response(fixture.body)};
 const low=fillReleaseV1({files:[file]},{base,store:heldStore,flights,priority:"low",fetchFile,onAvailable:()=>available.resolve()});
 await available.promise;
 let delivered=false;const foreground=fillReleaseV1({files:[file]},{base,store:heldStore,flights,priority:"auto",fetchFile,onAvailable:()=>{delivered=true;}});
 await new Promise(resolve=>setTimeout(resolve,0));release.resolve();await Promise.all([low,foreground]);
 assert.equal(delivered,true);assert.deepEqual(requests,["low"]);
});

test("cancelling the foreground subscriber preserves the background owner", async () => {
 const flights=new Map(),lowStarted=deferred<void>(),highStarted=deferred<void>(),release=deferred<void>(),foregroundAbort=new AbortController();let highAborted=false;
 const fetchFile=async (_url:string, options:{priority:string;signal:AbortSignal})=>{
  if(options.priority==="low"){lowStarted.resolve();await new Promise<void>((_,reject)=>options.signal.addEventListener("abort",()=>reject(options.signal.reason),{once:true}));}
  highStarted.resolve();options.signal.addEventListener("abort",()=>{highAborted=true;},{once:true});await release.promise;return new Response(fixture.body);
 };
 const low=fillReleaseV1({files:[file]},{base,store,flights,priority:"low",fetchFile});await lowStarted.promise;
 const foreground=fillReleaseV1({files:[file]},{base,store,flights,priority:"auto",fetchFile,signal:foregroundAbort.signal});
 const cancelled=assert.rejects(foreground);await highStarted.promise;foregroundAbort.abort();await cancelled;assert.equal(highAborted,false);
 release.resolve();await low;
});

test("takeover never publishes corrupt bytes", async () => {
 const flights=new Map(),started=deferred<void>();let writes=0;
 const checkedStore={match:async()=>undefined,put:async()=>{writes++;}};
 const fetchFile=async (_url:string, options:{priority:string;signal:AbortSignal})=>{
  if(options.priority==="low"){started.resolve();await new Promise<void>((_,reject)=>options.signal.addEventListener("abort",()=>reject(options.signal.reason),{once:true}));}
  return new Response("wrong");
 };
 const low=fillReleaseV1({files:[file]},{base,store:checkedStore,flights,priority:"low",fetchFile});
 const lowFailed=assert.rejects(low,/release.digest-mismatch/);await started.promise;
 const foreground=fillReleaseV1({files:[file]},{base,store:checkedStore,flights,priority:"auto",fetchFile});
 await Promise.all([lowFailed,assert.rejects(foreground,/release.digest-mismatch/)]);assert.equal(writes,0);
});

test("takeover does not wait for an abandoned cache lookup", async () => {
 const flights=new Map(),entered=deferred<void>(),release=deferred<void>();let reads=0;
 const stalledStore={match:async()=>{if(++reads===1){entered.resolve();await release.promise;}return undefined;},put:async()=>{}};
 const fetchFile=async()=>new Response(fixture.body);
 const low=fillReleaseV1({files:[file]},{base,store:stalledStore,flights,priority:"low",fetchFile});await entered.promise;
 const foreground=fillReleaseV1({files:[file]},{base,store:stalledStore,flights,priority:"auto",fetchFile});
 const reached=await Promise.race([foreground.then(()=>true),new Promise<boolean>(resolve=>setTimeout(()=>resolve(false),fixture.deadlineMs))]);
 release.resolve();await Promise.all([low,foreground]);assert.equal(reached,true);assert.equal(reads,2);
});
