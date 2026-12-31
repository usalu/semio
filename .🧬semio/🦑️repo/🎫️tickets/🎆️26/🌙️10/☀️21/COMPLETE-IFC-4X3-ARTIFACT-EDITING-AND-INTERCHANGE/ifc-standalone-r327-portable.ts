/** 🧰 Composes the bounded offline shell integrity release against ordinary IFC source. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const worker=join(directory,"offline-shell-worker.ts");
const before=readFileSync(worker,"utf8");
const digest=(value:string)=>createHash("sha256").update(value).digest("hex");
assert.equal(digest(before),"158ae0481289e08b69e6515e8f5d8aae50cdb01aca45404ee5ea60c65799dabe");
const edits=[
  [`const key=(path:string)=>new URL(path,base).href;

`,
   `const originHeaders=["range","if-range","if-match","if-none-match","if-modified-since","if-unmodified-since"];
const key=(path:string)=>new URL(path,base).href;

`],
  [`async function checkedAsset(asset:OfflineAsset,url:URL,cache:RequestCache){
  const response=await fetch(url,{cache,redirect:"error",credentials:"same-origin"});
  if(!response.ok||response.url!==url.href)return undefined;
  const body=await response.clone().arrayBuffer();
  if(body.byteLength!==asset.bytes)return undefined;
  const digest=new Uint8Array(await crypto.subtle.digest("SHA-256",body));
  const sha256=[...digest].map(byte=>byte.toString(16).padStart(2,"0")).join("");
  return sha256===asset.sha256?response:undefined;
}

async function verified(asset:OfflineAsset){
  const url=new URL(asset.path,base);
  if(asset.version)url.searchParams.set("v",asset.version);
  const response=await checkedAsset(asset,url,"default")??await checkedAsset(asset,url,"reload");
  if(!response)throw Error("ifc.offline.resource");
  return {asset,response};
}

async function prepare(){
  const existing=await caches.has(cacheName)?await caches.open(cacheName):undefined;
  if(existing&&(await Promise.all(IFC_OFFLINE_ASSETS.map(asset=>existing.match(key(asset.path))))).every(Boolean))return;
  const verifiedAssets=await Promise.all(IFC_OFFLINE_ASSETS.map(verified));
  const cache=await caches.open(cacheName);
  for(const {asset,response} of verifiedAssets)await cache.put(key(asset.path),response);
}

`,
   `async function matchesAsset(asset:OfflineAsset,response:Response){
  if(!response.ok)return false;
  const reader=response.clone().body?.getReader();
  if(!reader)return false;
  const body=new Uint8Array(asset.bytes);
  let length=0;
  let complete=false;
  try{
    while(true){
      const {done,value}=await reader.read();
      if(done){complete=true;break;}
      if(value.byteLength>body.length-length)return false;
      body.set(value,length);
      length+=value.byteLength;
    }
  }finally{if(!complete)void reader.cancel().catch(()=>{});}
  if(length!==body.length)return false;
  const digest=new Uint8Array(await crypto.subtle.digest("SHA-256",body));
  const sha256=[...digest].map(byte=>byte.toString(16).padStart(2,"0")).join("");
  return sha256===asset.sha256;
}

async function fromOrigin(asset:OfflineAsset,url:URL,cache:RequestCache,signal?:AbortSignal){
  try{
    const response=await fetch(url,{cache,redirect:"error",credentials:"same-origin",signal});
    if(response.url===url.href&&await matchesAsset(asset,response))return response;
    void response.body?.cancel().catch(()=>{});
  }catch{}
}

async function fromCache(asset:OfflineAsset,cache:Cache|undefined){
  try{
    const response=await cache?.match(key(asset.path));
    if(response&&await matchesAsset(asset,response))return response;
    void response?.body?.cancel().catch(()=>{});
  }catch{}
}

async function verified(asset:OfflineAsset){
  const url=new URL(asset.path,base);
  if(asset.version)url.searchParams.set("v",asset.version);
  const response=await fromOrigin(asset,url,"default")??await fromOrigin(asset,url,"reload");
  if(!response)throw Error("ifc.offline.resource");
  return {asset,response};
}

async function prepare(){
  const existing=await caches.has(cacheName)?await caches.open(cacheName):undefined;
  const missing=(await Promise.all(IFC_OFFLINE_ASSETS.map(async asset=>
    await fromCache(asset,existing)?undefined:asset))).filter(asset=>asset!==undefined);
  if(!missing.length)return;
  const verifiedAssets=await Promise.all(missing.map(verified));
  const cache=existing??await caches.open(cacheName);
  for(const {asset,response} of verifiedAssets)await cache.put(key(asset.path),response);
}

`],
  [`async function cached(path:string){
  return (await caches.match(key(path),{cacheName}))??Response.error();
}

async function navigation(request:Request){
  try{
    const response=await fetch(request);
    if(response.status<500)return response;
    const fallback=await cached("index.html");
    return fallback.type==="error"?response:fallback;
  }catch{return await cached("index.html");}
}

`,
   `async function openCache(){
  try{return await caches.open(cacheName);}catch{}
}

async function assetResponse(asset:OfflineAsset,request:Request){
  const cache=await openCache();
  const retained=await fromCache(asset,cache);
  if(retained)return retained;
  const url=new URL(request.url);
  const response=await fromOrigin(asset,url,"default",request.signal)??await fromOrigin(asset,url,"reload",request.signal);
  if(!response)return Response.error();
  try{await cache?.put(key(asset.path),response.clone());}catch{}
  return response;
}

const navigationDelayMs=2500;

async function navigation(request:Request){
  const origin=new AbortController();
  const cancel=()=>origin.abort(request.signal.reason);
  request.signal.addEventListener("abort",cancel,{once:true});
  if(request.signal.aborted)cancel();
  let timer:ReturnType<typeof setTimeout>|undefined;
  const delayed=Symbol("ifc.offline.navigation.delay");
  try{
    const network=fetch(request,{signal:origin.signal}).catch(()=>undefined);
    const deadline=new Promise<typeof delayed>(resolve=>{timer=setTimeout(()=>resolve(delayed),navigationDelayMs);});
    const response=await Promise.race([network,deadline]);
    if(response!==delayed&&response&&response.status<500)return response;
    if(request.signal.aborted)return Response.error();
    const retained=await fromCache(assets.get("index.html")!,await openCache());
    if(retained){
      origin.abort();
      return retained;
    }
    return (response===delayed?await network:response)??Response.error();
  }finally{
    clearTimeout(timer);
    request.signal.removeEventListener("abort",cancel);
  }
}

`],
  [`  else if(route?.kind==="asset")event.respondWith(cached(route.path).then(response=>response.type==="error"?fetch(event.request):response));
});
`,
   `  else if(route?.kind==="asset"&&!originHeaders.some(header=>event.request.headers.has(header)))
    event.respondWith(assetResponse(assets.get(route.path)!,event.request));
});
`],
] as const;
const after=edits.reduce((source,[old,next])=>{
  assert.equal(source.split(old).length,2);
  return source.replace(old,()=>next);
},before);
assert.equal(digest(after),"07db1c46d055723ea8eff92fbab6ff488aa3add72e3a981a713532e8e9ac6945");
export const updates=new Map([[worker,after]]);
export const plan=[{file:relative(process.cwd(),worker).replaceAll("\\","/"),before:digest(before),after:digest(after),bytes:Buffer.byteLength(after)}];
if(import.meta.main)await standaloneReleaseCommand({
  app:join(directory,"app.ts"),html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-offline-retained-integrity",updates,plan,planFile:"ifc-standalone-r327-plan.json",
});
