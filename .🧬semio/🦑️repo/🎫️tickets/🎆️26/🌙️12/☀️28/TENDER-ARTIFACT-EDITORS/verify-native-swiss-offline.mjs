import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { basename,resolve } from "node:path";
import { createServer } from "node:http";
import { createRequire } from "node:module";
const { chromium,firefox,webkit }=createRequire(resolve("build.mjs"))("playwright");
const root=resolve(process.argv[2]);
const site=createServer(async(req,res)=>{
  try{
    const name=basename(new URL(req.url,"http://localhost").pathname)||"index.html";
    const mime={txt:"text/plain",html:"text/html",js:"text/javascript",css:"text/css",json:"application/json",webmanifest:"application/manifest+json",svg:"image/svg+xml"}[name.split(".").pop()];
    if(!mime)throw Error();
    res.setHeader("Content-Type",mime);
    res.end(await readFile(resolve(root,name)));
  }catch{res.writeHead(404).end()}
});
await new Promise(r=>site.listen(0,"127.0.0.1",r));
const engine={chromium,firefox,webkit}[process.env.TENDER_BROWSER||"chromium"];
const browser=await engine.launch(engine===chromium?{channel:"chrome"}:{});
try{
  const c=await browser.newContext({locale:"de-CH",viewport:{width:390,height:844}});
  const p=await c.newPage();
  p.setDefaultTimeout(7500);
  await p.goto("http://127.0.0.1:"+site.address().port+"/");
  await p.waitForFunction(()=>!!navigator.serviceWorker.controller);
  await c.setOffline(true);
  await p.reload();
  const click=key=>p.locator('[data-action="'+key+'"]').first().click();
  const hidden=()=>p.locator("dialog").waitFor({state:"hidden"});
  const exportBill=async()=>{
    await click("export");
    await p.locator("#target").selectOption("tendering");
    const [file]=await Promise.all([p.waitForEvent("download"),click("download")]);
    await hidden();
    return JSON.parse(await readFile(await file.path(),"utf8"));
  };
  const upload=async(id,key,ext)=>{
    const buffer=await readFile(new URL("./🗑️generated/edited/"+key+"."+ext,import.meta.url));
    await p.locator("#"+id).setInputFiles({name:key+"."+ext,mimeType:ext==="e1s"?"application/octet-stream":"application/zip",buffer});
    return buffer;
  };
  for (const ext of ["e1s","crbx","sia.zip"]) {
    await upload("file","invite",ext);
    await p.locator("#retain").waitFor();
    await click("separate");
    await hidden();
    const original=await exportBill();
    assert.ok(original.items.every(row=>!row.price));
    await click("tab-bids");
    const source=await upload("offers","submit",ext);
    await p.locator("[data-action=choose-0]:enabled").waitFor();
    const [reply]=await Promise.all([p.waitForEvent("download"),click("bidfile-0")]);
    assert.deepEqual(await readFile(await reply.path()),source);
    await click("choose-0");
    await p.locator("#bidchanges").waitFor();
    await click("accept");
    await hidden();
    const updated=await exportBill();
    assert.deepEqual(updated.items.filter(r=>r.kind==="item").map(r=>r.price),ext==="sia.zip"?[0,21.37,-4.5,1.25]:[0,21.37]);
    await click("undo");
    assert.deepEqual(await exportBill(),original);
    await p.evaluate(()=>{
      const add=IDBObjectStore.prototype.add;
      IDBObjectStore.prototype.add=function(...args){
        if(this.name==="events"){
          const status=document.querySelector(".saved");
          const bounds=status.getBoundingClientRect();
          sessionStorage.setItem("mobileSave",JSON.stringify({
            text:status.textContent.trim(),
            visible:bounds.width>0&&bounds.left>=0&&bounds.right<=innerWidth&&bounds.top>=0&&bounds.bottom<=innerHeight,
          }));
        }
        return add.apply(this,args);
      };
    });
    await click("redo");
    await p.reload();
    assert.deepEqual(await exportBill(),updated);
    assert.deepEqual(await p.evaluate(()=>JSON.parse(sessionStorage.getItem("mobileSave"))),{text:"Speichern…",visible:true});
    console.log("Verified native request, bid, exact reply download, acceptance, undo, redo and reload",ext);
  }
}catch(error){console.error(error);process.exitCode=1}finally{await browser.close();site.close()}
