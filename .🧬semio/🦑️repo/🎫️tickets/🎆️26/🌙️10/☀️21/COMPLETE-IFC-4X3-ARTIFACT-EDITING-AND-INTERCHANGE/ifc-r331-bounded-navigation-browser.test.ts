/** ⏱️ Verifies bounded incomplete-cache navigation and recovery in Chromium. */
import assert from "node:assert/strict";
import {test} from "bun:test";
import {join,resolve} from "node:path";
import {inspectStandaloneIfcPages} from "./ifc-standalone-inventory.ts";
import {readShellTestAssets} from "./ifc-offline-shell-test-assets.ts";
import {createServer} from "node:http";
import {chromium} from "playwright";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

test("bounded incomplete-cache navigation returns a recoverable bilingual error",async()=>{
const input=process.env.IFC_POC_TEST_DIR,expected=process.env.IFC_POC_TEST_MANIFEST;
assert.ok(input&&expected,"Set IFC_POC_TEST_DIR and IFC_POC_TEST_MANIFEST");
const directory=resolve(input);
const assets=await Bun.file(join(directory,".ifc-poc.json")).exists()
  ?await readPinnedStandaloneIfcSite(directory,expected)
  :(assert.equal((await inspectStandaloneIfcPages(directory)).sha256,expected,"Candidate pin"),await readShellTestAssets(directory));
let stalled=false,streams=0,cancelled=0;
const server=createServer((request,response)=>{
  const path=new URL(request.url!,"http://localhost").pathname;
  if(path==="/"&&stalled){
    streams++;
    response.writeHead(200,{"content-type":"text/html; charset=utf-8","cache-control":"no-store"});
    response.write(assets.get("index.html")!.subarray(0,32));
    response.on("close",()=>{cancelled++;});
    return;
  }
  const name=path==="/"?"index.html":path.slice(1),body=assets.get(name);
  if(!body){response.writeHead(404);response.end();return;}
  response.writeHead(200,{"content-type":name.endsWith(".js")?"text/javascript":name.endsWith(".html")?"text/html; charset=utf-8":"application/octet-stream","cache-control":"no-store"});
  response.end(body);
});
await new Promise<void>(resolve=>server.listen(0,"127.0.0.1",resolve));
const address=server.address();assert.ok(address&&typeof address!=="string");
const origin="http://127.0.0.1:"+address.port+"/",browser=await chromium.launch();
try{
  const context=await browser.newContext(),page=await context.newPage();
  await page.goto(origin);
  await page.locator("#language").selectOption("en");
  await page.locator("#editor").waitFor({state:"visible"});
  await page.waitForFunction(()=>!!navigator.serviceWorker.controller,null,{timeout:20000});
  await page.evaluate(async()=>{
    const names=(await caches.keys()).filter(name=>name.startsWith("ifc-editor-shell:"));
    if(names.length!==1)throw Error("Expected one shell cache");
    const cache=await caches.open(names[0]);
    if(!await cache.delete(new URL("loader.js",location.href)))throw Error("Missing cached loader");
    if(!await cache.delete(new URL("index.html",location.href)))throw Error("Missing cached entry");
  });
  stalled=true;
  const start=performance.now();
  const response=await page.reload({waitUntil:"commit",timeout:17500});
  const elapsed=performance.now()-start;
  assert.equal(response?.status(),503,"Expected actionable unavailable response");
  assert.match((await response!.allHeaders())["cache-control"]??"",/no-store/);
  assert.ok(elapsed<=16500,"Navigation exceeded bounded deadline: "+elapsed);
  const notices=await page.locator("body").innerText();
  assert.ok(await page.locator("[lang=en]").count(),"Missing English notice");
  assert.ok(await page.locator("[lang=de]").count(),"Missing German notice");
  assert.match(notices,/The IFC editor did not finish loading/);
  assert.match(notices,/Der IFC-Editor konnte nicht vollständig geladen werden/);
  assert.match(notices,/Reload this page when your connection is available/);
  assert.match(notices,/Laden Sie diese Seite erneut/);
  assert.equal(streams,1);
  await new Promise<void>((resolve,reject)=>{
    const start=Date.now();
    const poll=()=>{if(cancelled===1)resolve();else if(Date.now()-start>2000)reject(Error("Stalled origin stream was not closed"));else setTimeout(poll,25);};
    poll();
  });
  stalled=false;
  const recovered=await page.reload({waitUntil:"domcontentloaded",timeout:20000});
  assert.equal(recovered?.status(),200);
  await page.locator("#editor").waitFor({state:"visible",timeout:20000});
  console.log(JSON.stringify({candidate:expected,elapsedMs:Math.round(elapsed),status:503,streams,cancelled,recovered:true}));
}finally{await browser.close();server.closeAllConnections();server.close();}
},45000);
