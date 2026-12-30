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
  const id=await p.evaluate(async()=>(await (await fetch("./sia-replies.schema.json")).json()).$id);
  assert.equal(id,"https://tender.semio-tech.com/sia-replies.schema.json");
  const file=await readFile(new URL("./🗑️generated/python.bid.zip",import.meta.url));
  await p.locator("#file").setInputFiles({name:"Andermatt.bid.zip",mimeType:"application/zip",buffer:file});
  await p.locator("#replyFiles").waitFor();
  assert.equal(await p.locator("#replyFiles button").count(),3);
  assert.equal(await p.locator("#heading").innerText(),"Andermatt");
  assert.ok(await p.locator("dialog").evaluate(node=>node.scrollWidth<=node.clientWidth));
  for (const [index,rate] of [0,2.6,8.1].entries()){
    const [download]=await Promise.all([p.waitForEvent("download"),p.locator("#replyFiles button").nth(index).click()]);
    const name=rate===2.6?"Glas.e1s":"Bündner.crbx";
    assert.equal(download.suggestedFilename(),name);
    assert.deepEqual(await readFile(await download.path()),await readFile(new URL("./🗑️generated/"+rate+"-"+name,import.meta.url)));
  }
  console.log("Offline schema, mobile viewer and three original downloads passed");
}finally{await browser.close();site.close()}
