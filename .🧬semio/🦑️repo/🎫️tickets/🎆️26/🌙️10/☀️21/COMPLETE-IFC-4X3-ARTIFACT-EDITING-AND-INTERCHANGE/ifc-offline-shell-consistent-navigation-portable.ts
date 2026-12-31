/** 🔒 Keeps online and offline navigation on the active verified editor release. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const file=join(directory,"offline-shell-worker.ts");
const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
const before=readFileSync(file,"utf8");
assert.equal(digest(before),"3f80d7ef4ab12f03d8240af943fa97df2a1ec381ee7a218799fe979c23fb8350");

const start="const navigationDelayMs=2500;";
const end='worker.addEventListener("install"';
assert.equal(before.split(start).length,2);
assert.equal(before.split(end).length,2);
const after=before.slice(0,before.indexOf(start))+`const navigationDelayMs=2500;
const installedEntry=assets.get("index.html")!;

function isOnlineEntry(response:Response){
  const type=response.headers.get("content-type")?.split(";",1)[0]?.trim().toLowerCase();
  return response.status===200&&!response.redirected&&type==="text/html";
}

function discard(response:Response|undefined):void {
  if(response&&!response.bodyUsed)void response.body?.cancel().catch(()=>{});
}

async function usableOfflineEntry(){
  const cache=await openCache();
  const entry=await fromCache(installedEntry,cache);
  if(!entry)return;
  for(const asset of IFC_OFFLINE_ASSETS){
    if(asset.path===installedEntry.path)continue;
    const verified=await fromCache(asset,cache);
    if(!verified){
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

function switchReleasePage(){
  const notice='<!doctype html><html lang="mul"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>IFC</title><main><h1>IFC</h1><p lang="en">Close all IFC editor tabs, then open the editor again to switch releases.</p><p lang="de">Zum Versionswechsel alle IFC-Editor-Tabs schließen und den Editor erneut öffnen.</p></main>';
  return new Response(notice,{status:503,headers:{"content-type":"text/html; charset=utf-8","cache-control":"no-store"}});
}

type OnlineEntry={response:Response|undefined;exact:boolean};

function useOnlineEntry(event:FetchEvent,entry:OnlineEntry){
  const {response,exact}=entry;
  if(!response)return Response.error();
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
  const origin=new AbortController();
  const signal=AbortSignal.any([request.signal,origin.signal]);
  let timer:ReturnType<typeof setTimeout>|undefined;
  const delayed=Symbol("ifc.offline.navigation.delay");
  try{
    const network=fetch(request,{signal}).catch(()=>undefined);
    const checked=network.then(async response=>({
      response,
      exact:!!response&&isOnlineEntry(response)&&await matchesAsset(installedEntry,response).catch(()=>false),
    }));
    const deadline=new Promise<typeof delayed>(resolve=>{timer=setTimeout(()=>resolve(delayed),navigationDelayMs);});
    const result=await Promise.race([checked,deadline]);
    if(result!==delayed&&result.response&&result.response.status<500){
      if(result.exact||!isOnlineEntry(result.response))return useOnlineEntry(event,result);
    }
    if(request.signal.aborted)return Response.error();
    const retained=await usableOfflineEntry();
    if(retained){
      if(result!==delayed&&result.response&&isOnlineEntry(result.response))checkForUpdate(event);
      origin.abort();
      void network.then(discard);
      return retained;
    }
    const available=result===delayed?await checked:result;
    return request.signal.aborted?Response.error():useOnlineEntry(event,available);
  }finally{clearTimeout(timer);}
}

`+before.slice(before.indexOf(end));
export const updates=new Map([[file,after]]);
export const plan=[{file:relative(process.cwd(),file).replaceAll("\\","/"),before:digest(before),after:digest(after),bytes:Buffer.byteLength(after)}];
if(import.meta.main)await standaloneReleaseCommand({
  app:join(directory,"app.ts"),html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-consistent-shell-navigation-preflight",plan,updates,planFile:"ifc-standalone-r9330-plan.json",
});
