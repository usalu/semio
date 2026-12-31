/** ⏳ Bounds online recovery when a verified offline release is unavailable. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const file=join(directory,"offline-shell-worker.ts");
const digest=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
const before=readFileSync(file,"utf8");
assert.equal(digest(before),"e78fe0a4f32abcb1f79b3fb8ad4e67bc9dd82bfd5cf451da7540ce21edff06ff");
let after=before;
const replace=(old:string,source:string)=>{
  assert.equal(after.split(old).length,2,old);
  after=after.replace(old,()=>source);
};
replace("const navigationDelayMs=2500;","const navigationDelayMs=2500;\nconst navigationLimitMs=12000;");
replace("async function usableOfflineEntry(){","async function usableOfflineEntry(signal:AbortSignal){");
replace("  const entry=await fromCache(installedEntry,cache);\n  if(!entry)return;",`  if(signal.aborted)return;
  const entry=await fromCache(installedEntry,cache);
  if(!entry)return;
  if(signal.aborted){discard(entry);return;}`);
replace("    if(!verified){\n      discard(entry);",`    if(!verified||signal.aborted){
      discard(verified);
      discard(entry);`);
const page=before.slice(before.indexOf("function switchReleasePage(){"),before.indexOf("type OnlineEntry="));
replace(page,`function navigationStatus(english:string,german:string){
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

`);
const previous=before.slice(before.indexOf("async function navigation(event:"),before.indexOf('worker.addEventListener("install"'));
replace(previous,`async function navigation(event:FetchEvent){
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

`);
export const updates=new Map([[file,after]]);
export const plan=[{file:relative(process.cwd(),file).replaceAll("\\","/"),before:digest(before),after:digest(after),bytes:Buffer.byteLength(after)}];
if(import.meta.main)await standaloneReleaseCommand({
  app:join(directory,"app.ts"),html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-bounded-shell-navigation",updates,plan,planFile:"ifc-standalone-r331-plan.json",
});
