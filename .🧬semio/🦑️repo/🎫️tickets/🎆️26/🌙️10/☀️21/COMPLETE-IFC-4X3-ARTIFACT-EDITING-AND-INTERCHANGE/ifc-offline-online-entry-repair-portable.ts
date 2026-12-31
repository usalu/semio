/** 🛟 Restores an evicted offline entry from the same exact online release. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const file=join(directory,"offline-shell-worker.ts");
const digest=(body:string)=>createHash("sha256").update(body).digest("hex");
const replace=(body:string,before:string,after:string)=>{
  assert.equal(body.split(before).length,2,before);
  return body.replace(before,()=>after);
};

const before=readFileSync(file,"utf8");
assert.equal(digest(before),"07db1c46d055723ea8eff92fbab6ff488aa3add72e3a981a713532e8e9ac6945");
const source=replace(before,`async function navigation(request:Request){`,`async function repairOfflineEntry(response:Response){
  try{
    const cache=await openCache();
    if(!cache)return;
    const entry=assets.get("index.html")!;
    if(await fromCache(entry,cache))return;
    if(await matchesAsset(entry,response))await cache.put(key(entry.path),response);
  }catch{}finally{
    if(!response.bodyUsed)void response.body?.cancel().catch(()=>{});
  }
}

function onlineNavigation(event:FetchEvent,response:Response){
  if(response.status===200&&!response.redirected)
    event.waitUntil(repairOfflineEntry(response.clone()));
  return response;
}

async function navigation(event:FetchEvent){
  const request=event.request;`);
const after=replace(replace(source,`    if(response!==delayed&&response&&response.status<500)return response;`,`    if(response!==delayed&&response&&response.status<500)return onlineNavigation(event,response);`),`if(route?.kind==="index")event.respondWith(navigation(event.request));`,`if(route?.kind==="index")event.respondWith(navigation(event));`);
const final=replace(after,`    return (response===delayed?await network:response)??Response.error();`,`    const eventual=response===delayed?await network:response;
    return eventual?onlineNavigation(event,eventual):Response.error();`);
export const updates=new Map([[file,final]]);
export const plan=[{file:relative(process.cwd(),file).replaceAll("\\","/"),before:digest(before),after:digest(final),bytes:Buffer.byteLength(final)}];
if(import.meta.main)await standaloneReleaseCommand({
  app:join(directory,"app.ts"),html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-online-entry-repair-preflight",plan,updates,planFile:"ifc-standalone-r9329-plan.json",
});
