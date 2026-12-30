import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {setImmediate as nextTurn} from "node:timers/promises";
import {test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./core-cache-retirement.json" with {type:"json"};

const candidate=process.env.JACK_CORE_CACHE_RETIRED==="1";
const path=join(import.meta.dirname,"🗑️generated",candidate?"core-cache-retire":"core-short","cache.ts");
assert.equal(createHash("sha256").update(await readFile(path)).digest("hex"),candidate?"d45e62ef2fc8f3d00afb7d94b99d594e0fbea48fc61cfe29abbce658bc931bdb":"cfdac05d1b9ca4d013acfe77fda62436b1ea0dfd51e5b51a0a74440418152be0");
const {ShardCoreModules}=await import(path) as typeof import("./🗑️generated/core-cache-retire/cache.ts");

for(const row of cases)test(row.name,async()=>{
 const settle=Promise.withResolvers<string>();
 const calls:(number|null)[]=[];
 const url="/core.wasm?h=version";
 const cache=new ShardCoreModules<string>(async(_url,grant)=>{
  calls.push(grant);
  return calls.length===1?settle.promise:"replacement";
 });
 const first=cache.acquire("previous",url,undefined,256);
 const retired=assert.rejects(first,{name:"AbortError"});
 cache.release("previous");
 await retired;
 try{
  if(row.parallelGrant){
   assert.equal(await cache.acquire("separate",url,undefined,512),"replacement");
   assert.deepEqual(cache.release("separate"),[url]);
  }
  if(row.seeded){
   assert.equal(await cache.acquire("seed",url,"existing module",256),"existing module");
   assert.deepEqual(cache.release("seed"),[url]);
  }
  if(row.cancelQueued){
   const abandoned=assert.rejects(cache.acquire("abandoned",url,undefined,256),{name:"AbortError"});
   cache.release("abandoned");
   await abandoned;
  }
  const next=cache.acquire("replacement",url,undefined,256);
  await nextTurn();
  const before=calls.length;
  assert.equal(cache.holders(url,256),1);
  settle.resolve("retired value");
  assert.equal(await next,"replacement");
  assert.deepEqual(cache.seeds(256),[[url,"replacement"]]);
  assert.deepEqual(cache.release("replacement"),[url]);
  using oracle=new Database(":memory:");
  const expected=oracle.query("select 1+?1 as callsBefore, 2+?1 as callsAfter")
   .get(Number(row.parallelGrant));
  assert.deepEqual(expected,{callsBefore:row.callsBefore,callsAfter:row.callsAfter});
  assert.deepEqual({callsBefore:before,callsAfter:calls.length},expected);
  assert.equal(cache.compilations,calls.length);
 }finally{settle.resolve("retired value");}
});
