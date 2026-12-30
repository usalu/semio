/** 🔐️ Controlled proposal model; uses Node's Web Locks implementation, not a browser service worker. */
import assert from "node:assert/strict";
import { test } from "node:test";
import { Worker } from "node:worker_threads";
import { once } from "node:events";
const gates=()=>{let resolve;const promise=new Promise(done=>resolve=done);return {promise,resolve};};
let serial=0;const name=()=>`semio-prune-model-${process.pid}-${++serial}`;

test("a shared installer makes an ifAvailable exclusive prune skip",async()=>{
 const key=name(),started=gates(),release=gates();
 const install=navigator.locks.request(key,{mode:"shared"},async()=>{started.resolve();await release.promise;});
 await started.promise;
 const result=await navigator.locks.request(key,{mode:"exclusive",ifAvailable:true},lock=>lock?"prune":"skip");
 assert.equal(result,"skip");release.resolve();await install;
});

test("a completed but waiting successor prevents prune even when the lock is free",async()=>{
 const key=name(),registration={installing:null,waiting:{}};let deleted=false;
 await navigator.locks.request(key,{mode:"exclusive",ifAvailable:true},async lock=>{if(lock&&!registration.installing&&!registration.waiting)deleted=true;});
 assert.equal(deleted,false);
});

test("a delayed delete holds the exclusive lock after a deadline and bounds an installer wait",async()=>{
 const key=name(),started=gates(),finishDelete=gates(), controller=new AbortController();
 const prune=navigator.locks.request(key,{mode:"exclusive",signal:controller.signal},async()=>{started.resolve();await finishDelete.promise;});
 await started.promise;controller.abort();
 const timeout=new AbortController(),timer=setTimeout(()=>timeout.abort(),20);
 try { await assert.rejects(navigator.locks.request(key,{mode:"shared",signal:timeout.signal},()=>{}),{name:"AbortError"}); }
 finally {clearTimeout(timer);finishDelete.resolve();await prune;}
 assert.equal(await navigator.locks.request(key,{mode:"shared"},()=>"installed"),"installed");
});


test("the Node lock manager coordinates distinct worker agents",async()=>{
 const key=name();
 const worker=new Worker(`const {parentPort,workerData}=require("node:worker_threads"); navigator.locks.request(workerData,{mode:"shared"},async()=>{parentPort.postMessage("held");await new Promise(resolve=>parentPort.once("message",resolve));});`,{eval:true,workerData:key});
 try {
  const [message]=await once(worker,"message");assert.equal(message,"held");
  const result=await navigator.locks.request(key,{mode:"exclusive",ifAvailable:true},held=>held?"prune":"skip");
  assert.equal(result,"skip");worker.postMessage("release");await once(worker,"exit");
 } finally {await worker.terminate();}
});
