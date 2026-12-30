/// <reference lib="webworker" />
/** 📦 Keeps one verified static IFC shell available during a connection interruption. */
import {shellRoute,type OfflineAsset} from "./offline-shell-policy.ts";

declare const IFC_OFFLINE_ASSETS:readonly OfflineAsset[];
declare const IFC_OFFLINE_VERSION:string;
const worker=globalThis as unknown as ServiceWorkerGlobalScope;
const base=new URL(worker.registration.scope);
const assets=new Map(IFC_OFFLINE_ASSETS.map(asset=>[asset.path,asset]));
const prefix="ifc-editor-shell:"+encodeURIComponent(base.pathname)+":";
const cacheName=prefix+"1:"+IFC_OFFLINE_VERSION;
const key=(path:string)=>new URL(path,base).href;

async function checkedAsset(asset:OfflineAsset,url:URL,cache:RequestCache){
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

async function activate(){
  const obsolete=(await caches.keys()).filter(name=>name.startsWith(prefix)&&name!==cacheName);
  await Promise.all(obsolete.map(name=>caches.delete(name)));
  await worker.clients.claim();
}

async function cached(path:string){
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

worker.addEventListener("install",event=>event.waitUntil(prepare()));
worker.addEventListener("activate",event=>event.waitUntil(activate()));
worker.addEventListener("fetch",event=>{
  const route=shellRoute(base,event.request,assets);
  if(route?.kind==="index")event.respondWith(navigation(event.request));
  else if(route?.kind==="asset")event.respondWith(cached(route.path).then(response=>response.type==="error"?fetch(event.request):response));
});
