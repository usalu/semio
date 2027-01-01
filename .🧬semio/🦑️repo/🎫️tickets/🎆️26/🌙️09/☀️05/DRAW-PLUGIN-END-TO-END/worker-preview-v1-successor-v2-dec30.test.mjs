/** 🧪️ Replays the installed Pages preview worker against a successor using named CacheStorage maps. */
import assert from "node:assert/strict";
import { createHash, webcrypto } from "node:crypto";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { createContext, Script } from "node:vm";

const preview="/Users/ueli/Documents/draw.semio-tech.com";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution";
const old=await readFile(`${preview}/semio-offline.js`,"utf8");
const manifest=JSON.parse(await readFile(`${preview}/semio-release.json`,"utf8"));
const fill=(await readFile(`${root}/🪣️fill/🟨️.js`,"utf8")).replace("export async function","async function");
const source=await readFile(`${root}/📴️offline/🟨️.js`,"utf8");
const hash=value=>createHash("sha256").update(value).digest("hex");
const oldHash="0e7201787bfd3533da1bda232b30dcc3628cae22c2cb8b6ed6c4b9c8030ffd1d";
const oldVersion="7ab3157cb4d5c4a35cec3f868c097baeac0799fe54b4ff452a0ce70caad09c20";
const base="https://example.test/draw/", body="new verified bytes", sha256=hash(body), key=new URL(`__semio/${sha256}/${Buffer.byteLength(body)}`,base).href;
const file={path:"new.js",bytes:Buffer.byteLength(body),sha256,start:true};

async function run(candidate) {
 assert.equal(hash(old),oldHash,"preview worker changed; re-establish custody");
 assert.equal(manifest.kind,"preview");assert.equal(manifest.version,oldVersion);
 assert(old.includes('const CONTENT = "semio-content-v1";'));
 assert(!manifest.files.some(entry=>entry.sha256===sha256));
 let releaseKeys,enteredKeys;const entered=new Promise(resolve=>enteredKeys=resolve),gate=new Promise(resolve=>releaseKeys=resolve);
 const cachesByName=new Map(),names=[];
 const stores={open:async name=>{
  names.push(name);let entries=cachesByName.get(name);if(!entries)cachesByName.set(name,entries=new Map());
  return {match:async key=>entries.get(key)?.clone(),put:async(key,response)=>entries.set(key,response.clone()),
   keys:async()=>{if(name==="semio-content-v1"){enteredKeys();await gate;}return [...entries.keys()].map(url=>({url}));},
   delete:async request=>entries.delete(request.url)};
 }};
 const listeners=()=>new Map();
 function realm(script,handlers){
  const self={location:{href:new URL("semio-offline.js",base).href},registration:{active:{},update:async()=>{}},clients:{matchAll:async()=>[],claim:async()=>{}},addEventListener:(name,fn)=>handlers.set(name,fn),skipWaiting:async()=>{}};
  const context=createContext({self,caches:stores,fetch:async()=>new Response(body),Blob,Response,URL,crypto:webcrypto,ReadableStream,MessageChannel,setTimeout,clearTimeout,AbortController,AbortSignal,Uint8Array,DOMException,console});
  new Script(script).runInContext(context);
  return name=>{let work;handlers.get(name)({waitUntil:value=>work=value});return work;};
 }
 const previous=realm(old,listeners()),next=realm(`const RELEASE = ${JSON.stringify({files:[file]})};\n${fill}\n${candidate}`,listeners());
 const stale=await stores.open("semio-content-v1"), staleKey=new URL("__semio/stale-test",base).href;await stale.put(staleKey,new Response("stale"));
 const activation=previous("activate");await entered;
 await next("install");
 releaseKeys();await activation;
 assert(!cachesByName.get("semio-content-v1").has(staleKey),"preview prune was not exercised");
 return {cachesByName,names};
}

test("a v1 preview activation cannot delete a staged v2 successor",async()=>{
 const {cachesByName,names}=await run(source);
 assert(names.includes("semio-content-v2"),"successor did not open the isolated cache");
 const stored=cachesByName.get("semio-content-v2")?.get(key);assert(stored,"successor's verified content disappeared");assert.equal(await stored.clone().text(),body);
});

test("the same schedule loses successor bytes without the namespace change",async()=>{
 const original='const CONTENT = "semio-content-v2";';assert(source.includes(original),"expected current v2 source");
 const {cachesByName}=await run(source.replace(original,'const CONTENT = "semio-content-v1";'));
 assert(!cachesByName.get("semio-content-v1").has(key),"negative control must reproduce deletion");
});
