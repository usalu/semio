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
const originHeaders=["range","if-range","if-match","if-none-match","if-modified-since","if-unmodified-since"];
const key=(path:string)=>new URL(path,base).href;

async function matchesAsset(asset:OfflineAsset,response:Response){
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

async function activate(){
  const obsolete=(await caches.keys()).filter(name=>name.startsWith(prefix)&&name!==cacheName);
  await Promise.all(obsolete.map(name=>caches.delete(name)));
  await worker.clients.claim();
}

async function openCache(){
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
const navigationLimitMs=12000;
const installedEntry=assets.get("index.html")!;

function isOnlineEntry(response:Response){
  const type=response.headers.get("content-type")?.split(";",1)[0]?.trim().toLowerCase();
  return response.status===200&&!response.redirected&&type==="text/html";
}

function discard(response:Response|undefined):void {
  if(response&&!response.bodyUsed)void response.body?.cancel().catch(()=>{});
}

async function usableOfflineEntry(signal:AbortSignal){
  const cache=await openCache();
  if(signal.aborted)return;
  const entry=await fromCache(installedEntry,cache);
  if(!entry)return;
  if(signal.aborted){discard(entry);return;}
  for(const asset of IFC_OFFLINE_ASSETS){
    if(asset.path===installedEntry.path)continue;
    const verified=await fromCache(asset,cache);
    if(!verified||signal.aborted){
      discard(verified);
      discard(entry);
      return;
    }
    discard(verified);
  }
  return entry;
}

async function repairOfflineEntry(response:Response){
  try{
    const cache=await openCache();
    if(!cache)return;
    const retained=await fromCache(installedEntry,cache);
    if(retained)discard(retained);
    else await cache.put(key(installedEntry.path),response);
  }catch{}finally{discard(response);}
}

function checkForUpdate(event:FetchEvent):void {
  if(!worker.registration.installing&&!worker.registration.waiting)
    event.waitUntil(worker.registration.update().catch(()=>{}));
}

function navigationStatus(english:string,german:string){
  const page='<!doctype html><html lang="mul"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>IFC</title><main><h1>IFC</h1><p lang="en">'+english+'</p><p lang="de">'+german+'</p></main>';
  return new Response(page,{status:503,headers:{"content-type":"text/html; charset=utf-8","cache-control":"no-store"}});
}

function switchReleasePage(){
  return navigationStatus(
    "Close all IFC editor tabs, then open the editor again to switch releases.",
    "Zum Versionswechsel alle IFC-Editor-Tabs schließen und den Editor erneut öffnen.",
  );
}

function unavailablePage(){
  return navigationStatus(
    "The IFC editor did not finish loading. Reload this page when your connection is available.",
    "Der IFC-Editor konnte nicht vollständig geladen werden. Laden Sie diese Seite erneut, sobald die Verbindung verfügbar ist.",
  );
}

type OnlineEntry={response:Response|undefined;exact:boolean};

function useOnlineEntry(event:FetchEvent,entry:OnlineEntry){
  const {response,exact}=entry;
  if(!response||response.status>=500){
    discard(response);
    return unavailablePage();
  }
  if(exact)event.waitUntil(repairOfflineEntry(response.clone()));
  else if(isOnlineEntry(response)){
    checkForUpdate(event);
    discard(response);
    return switchReleasePage();
  }
  return response;
}

async function navigation(event:FetchEvent){
  const request=event.request;
  if(request.signal.aborted)return Response.error();
  const origin=new AbortController();
  const signal=AbortSignal.any([request.signal,origin.signal]);
  const stopped=Symbol("ifc.offline.navigation.stopped");
  const delayed=Symbol("ifc.offline.navigation.delay");
  let stop:()=>void=()=>{};
  let delay:ReturnType<typeof setTimeout>|undefined;
  const interruption=new Promise<typeof stopped>(resolve=>{stop=()=>resolve(stopped);});
  signal.addEventListener("abort",stop,{once:true});
  const limit=setTimeout(()=>origin.abort(),navigationLimitMs);
  const network=fetch(request,{signal}).catch(()=>undefined);
  try{
    const checked=network.then(async response=>({
      response,
      exact:!!response&&isOnlineEntry(response)&&await matchesAsset(installedEntry,response).catch(()=>false),
    }));
    const fallback=new Promise<typeof delayed>(resolve=>{delay=setTimeout(()=>resolve(delayed),navigationDelayMs);});
    const result=await Promise.race([checked,fallback,interruption]);
    if(result===stopped)return request.signal.aborted?Response.error():unavailablePage();
    if(result!==delayed&&result.response&&result.response.status<500){
      if(result.exact||!isOnlineEntry(result.response))return useOnlineEntry(event,result);
    }
    const retained=await Promise.race([usableOfflineEntry(signal),interruption]);
    if(retained===stopped)return request.signal.aborted?Response.error():unavailablePage();
    if(retained){
      if(result!==delayed&&result.response&&isOnlineEntry(result.response))checkForUpdate(event);
      origin.abort();
      return retained;
    }
    const available=result===delayed?await Promise.race([checked,interruption]):result;
    if(request.signal.aborted)return Response.error();
    if(available===stopped)return unavailablePage();
    return useOnlineEntry(event,available);
  }finally{
    clearTimeout(delay);
    clearTimeout(limit);
    signal.removeEventListener("abort",stop);
    if(signal.aborted)void network.then(discard);
  }
}

worker.addEventListener("install",event=>event.waitUntil(prepare()));
worker.addEventListener("activate",event=>event.waitUntil(activate()));
worker.addEventListener("fetch",event=>{
  const route=shellRoute(base,event.request,assets);
  if(route?.kind==="index")event.respondWith(navigation(event));
  else if(route?.kind==="asset"&&!originHeaders.some(header=>event.request.headers.has(header)))
    event.respondWith(assetResponse(assets.get(route.path)!,event.request));
});
