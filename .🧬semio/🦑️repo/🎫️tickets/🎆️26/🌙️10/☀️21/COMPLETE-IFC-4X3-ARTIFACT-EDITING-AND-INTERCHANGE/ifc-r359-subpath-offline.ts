/** 🏠 Verifies that scoped offline IFC shells cannot borrow another mounted release's assets. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {chromium,type Page} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";
import {exactExport} from "./ifc-selected-body-browser-helpers.ts";

const [oldPath,oldPin,nextPath,nextPin]=process.argv.slice(2);
const [old,next]=await Promise.all([readPinnedStandaloneIfcSite(oldPath!,oldPin!),readPinnedStandaloneIfcSite(nextPath!,nextPin!)]);
const paths=["/archived/ifc/","/live/ifc/"];
const sites=[old,next];
const outage=new Set<string>();
const failed=[0,0];
const host=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){
  const path=new URL(request.url).pathname;
  const index=paths.findIndex(prefix=>path.startsWith(prefix));
  if(index<0)return new Response(null,{status:404});
  const prefix=paths[index]!;
  if(outage.has(prefix)){
    failed[index]=(failed[index]??0)+1;
    return new Response(null,{status:503,headers:{"cache-control":"no-store"}});
  }
  const name=path.slice(prefix.length)||"index.html",bytes=sites[index]!.get(name);
  if(!bytes)return new Response(null,{status:404});
  const type=name.endsWith(".js")?"text/javascript":name.endsWith(".html")?"text/html":"application/octet-stream";
  return new Response(bytes,{headers:{"content-type":type,"cache-control":"no-store"}});
}});
const browser=await chromium.launch();
const context=await browser.newContext({acceptDownloads:true});
const open=async(index:number)=>{
  const page=await context.newPage(),path=paths[index]!,url=new URL(path,host.url);
  page.setDefaultTimeout(7500);
  assert.equal((await page.goto(url.href))?.status(),200);
  await page.locator("#language").selectOption("en");
  await page.locator("#editor").waitFor();
  await page.waitForFunction(path=>navigator.serviceWorker.controller&&new URL(navigator.serviceWorker.controller.scriptURL).pathname===path+"offline.js",path);
  return page;
};
const version=async(page:Page)=>page.locator('script[src*="loader.js?v="]').getAttribute("src");
const expectedVersion=(index:number)=>{
  const entry=sites[index]!.get("index.html")!.toString(),match=entry.match(/loader[.]js[?]v=([a-f0-9]+)/u);
  assert.ok(match);
  return "./loader.js?v="+match[1];
};
const loaded=async(page:Page,index:number)=>{
  assert.equal(await version(page),expectedVersion(index));
  await page.locator("#sample:enabled").click();
  await page.locator("#download-preview:enabled").waitFor();
  assert.deepEqual(await exactExport(page),sites[index]!.get("wall.ifc"));
};
try{
  assert.notEqual(expectedVersion(0),expectedVersion(1));
  const oldPage=await open(0),nextPage=await open(1);
  await loaded(oldPage,0);
  await loaded(nextPage,1);
  for(const [index,page] of [oldPage,nextPage].entries()){
    const data=await page.evaluate(async path=>{
      const prefix="ifc-editor-shell:"+encodeURIComponent(path)+":1:";
      const key=(await caches.keys()).find(k=>k.startsWith(prefix));
      if(!key)return undefined;
      const cache=await caches.open(key);
      return {key,urls:(await cache.keys()).map(request=>new URL(request.url).pathname)};
    },paths[index]!);
    assert.ok(data);
    assert.ok(data.urls.length>=6);
    assert.ok(data.urls.every(path=>path.startsWith(paths[index]!)));
  }
  outage.add(paths[0]!);
  outage.add(paths[1]!);
  for(const [index,page] of [oldPage,nextPage].entries()){
    assert.equal((await page.reload())?.status(),200);
    await page.locator("#editor").waitFor();
    await loaded(page,index);
  }
  assert.ok(failed.every(n=>n>0));
  await Promise.all([readPinnedStandaloneIfcSite(resolve(oldPath!),oldPin!),readPinnedStandaloneIfcSite(resolve(nextPath!),nextPin!)]);
  console.log(JSON.stringify({oldPin,nextPin,paths,failed,separateCachedAssets:true,exactNativeDownloads:true}));
}finally{await browser.close();host.stop(true);}
