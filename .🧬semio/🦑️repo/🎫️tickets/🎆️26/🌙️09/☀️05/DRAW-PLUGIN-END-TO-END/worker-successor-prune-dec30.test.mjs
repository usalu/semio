/** 🧪️ Runs two real release-worker scripts against one shared cache in a valid staged-successor schedule. */
import assert from "node:assert/strict";
import { createHash, webcrypto } from "node:crypto";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { createContext, Script } from "node:vm";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution";
const fill = (await readFile(`${root}/🪣️fill/🟨️.js`,"utf8")).replace("export async function", "async function");
const source = await readFile(`${root}/📴️offline/🟨️.js`,"utf8");
const currentActivate = 'const activate = () => bounded(() => self.clients.claim(), 5000, new Error("release.client-claim-timeout")).catch(error => console.warn(error));';
const historicalActivate = `const activate = async () => {
  try { await bounded(() => self.clients.claim(), 5000, new Error("release.client-claim-timeout")); }
  catch (error) { console.warn(error); return; }
  let pruning = true;
  try {
    await boundedCache(async () => {
      const store = await caches.open(CONTENT);
      if (!pruning) return;
      const wanted = new Set(RELEASE.files.map(file => releaseBodyKeyV1(BASE, file))), namespace = new URL("__semio/", BASE).href;
      for (const request of await store.keys()) {
        if (!pruning) return;
        if (request.url.startsWith(namespace) && !wanted.has(request.url)) await store.delete(request);
      }
    }, 3000);
  } catch (error) { console.warn(error); }
  finally { pruning = false; }
};`;
assert(source.includes(currentActivate), "current worker activation changed");
const historicalSource = source.replace(currentActivate,historicalActivate);
const deadline = (promise,ms=2000) => new Promise((resolve,reject) => {const timer=setTimeout(()=>reject(Error("test gate timed out")),ms);promise.then(value=>{clearTimeout(timer);resolve(value);},error=>{clearTimeout(timer);reject(error);});});

const base="https://example.test/draw/", digest = text => createHash("sha256").update(text).digest("hex");
const file = (path,text) => ({path,bytes:Buffer.byteLength(text),sha256:digest(text),start:true});
const a=file("a.js","generation A"),b=file("b.js","generation B"),shared=file("shared.js","shared");
let deletionGate;
const entries=new Map(), key=f=>new URL(`__semio/${f.sha256}/${f.bytes}`,base).href;
const store={match:async key=>entries.get(key)?.clone(),put:async(key,response)=>entries.set(key,response.clone()),keys:async()=>[...entries.keys()].map(url=>({url})),delete:async request=>{if(deletionGate)await deletionGate();return entries.delete(request.url);}};
function worker(release, claim, program=source) {
 const listeners=new Map();
 const self={location:{href:new URL("semio-offline.js",base).href},registration:{active:{},update:async()=>{}},clients:{matchAll:async()=>[],claim},addEventListener:(name,fn)=>listeners.set(name,fn),skipWaiting:async()=>{}};
 const fetch=async url=>new Response(url.endsWith("a.js")?"generation A":url.endsWith("b.js")?"generation B":"shared");
 const realm=createContext({self,caches:{open:async()=>store},fetch,Blob,Response,URL,crypto:webcrypto,ReadableStream,MessageChannel,setTimeout,clearTimeout,AbortController,AbortSignal,Uint8Array,DOMException,console});
 new Script(`const RELEASE = ${JSON.stringify(release)};\n${fill}\n${program}`).runInContext(realm);
 return (name)=>{let task;listeners.get(name)({waitUntil:value=>task=value});return task;};
}

test("an activating release must retain a successor's completed install",async()=>{
 let releaseClaim,enteredClaim;const entered=new Promise(resolve=>enteredClaim=resolve),gate=new Promise(resolve=>releaseClaim=resolve);
 const previous=worker({files:[a,shared]},async()=>{enteredClaim();await gate;});
 const next=worker({files:[b,shared]},async()=>{});
 await previous("install");
 const activating=previous("activate");await entered;
 await next("install");
 assert(entries.has(key(b)),"successor install did not stage its verified bytes");
 releaseClaim();await activating;
 assert(entries.has(key(shared)),"shared bytes were removed");
 assert(entries.has(key(b)),"activating predecessor deleted successor's already verified asset");
});


test("cooperative shared install makes a predecessor exclusive prune skip",async()=>{
 entries.clear();const lock=`semio-test-${process.pid}-install`;let release,started;
 const ready=new Promise(resolve=>started=resolve),gate=new Promise(resolve=>release=resolve);
 const previous=worker({files:[a,shared]},async()=>{}),next=worker({files:[b,shared]},async()=>{});
 await previous("install");
 const install=navigator.locks.request(lock,{mode:"shared"},async()=>{started();await gate;await next("install");});
 await ready;
 const prune=await navigator.locks.request(lock,{mode:"exclusive",ifAvailable:true},async held=>{if(!held)return "skipped";await previous("activate");return "pruned";});
 assert.equal(prune,"skipped");release();await install;assert(entries.has(key(b)));
});

test("an in-flight delete keeps exclusive custody and bounds a successor install",async()=>{
 entries.clear();const lock=`semio-test-${process.pid}-delete`;let release,entered;
 const ready=new Promise(resolve=>entered=resolve),gate=new Promise(resolve=>release=resolve);
 const previous=worker({files:[a,shared]},async()=>{},historicalSource),next=worker({files:[b,shared]},async()=>{});
 await previous("install");entries.set(new URL("__semio/stale",base).href,new Response("stale"));
 deletionGate=async()=>{entered();await gate;};
 const prune=navigator.locks.request(lock,{mode:"exclusive",ifAvailable:true},async held=>{assert(held);await previous("activate");});
 try {
  await deadline(ready);const controller=new AbortController(),timer=setTimeout(()=>controller.abort(),20);
  try {await assert.rejects(navigator.locks.request(lock,{mode:"shared",signal:controller.signal},()=>next("install")),{name:"AbortError"});}
  finally {clearTimeout(timer);}
  assert(!entries.has(key(b)),"timed-out installer must not write");
 } finally {release();await prune;deletionGate=undefined;}
 await navigator.locks.request(lock,{mode:"shared"},()=>next("install"));
 assert(entries.has(key(b)),"successor must stage after deletion settles");
});
