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
  const id=await p.evaluate(async()=>(await (await fetch("./gaeb-order.schema.json")).json()).$id);
  assert.equal(id,"https://tender.semio-tech.com/gaeb-order.schema.json");
  p.setDefaultTimeout(20000);
  const buffer=await readFile(new URL("./🗑️generated/large.x86",import.meta.url));
  await p.locator("#file").setInputFiles({name:"Large.x86",buffer,mimeType:"application/xml"});
  await p.locator("[data-action=editorder]").click();
  const button=key=>p.locator("[data-action="+key+"-order]");
  await button("generate").click();
  await button("layout").waitFor();
  await button("layout").click();
  await button("cancel").click();
  assert.ok(await button("publication").isHidden());
  await button("pdf").click();
  await button("publication").waitFor();
  assert.ok(Number(await p.getAttribute("#proofPage","max"))>1000);
  await p.fill("#proofPage",await p.getAttribute("#proofPage","max"));
  await p.locator("#proofPage").press("Tab");
  await p.locator("#proof .sheet").getByText("Gesamt",{exact:true}).waitFor();
  await p.locator("dialog [name=number]").fill("Changed");
  assert.ok(await button("publication").isHidden());
  assert.equal(await p.locator("#proof .sheet").count(),0);
  console.log("Large mobile publication cancellation, final page and invalidation passed");
}finally{await browser.close();site.close()}

