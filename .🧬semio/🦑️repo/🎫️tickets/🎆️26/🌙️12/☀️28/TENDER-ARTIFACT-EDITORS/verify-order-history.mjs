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
  const {packProject,unpackProject}=await import(resolve("formats/project.ts"));
  const file=await readFile(new URL("./🗑️generated/rich-package.tender.zip",import.meta.url));
  const {doc,original}=await unpackProject(file);
  const old=await packProject({...doc,title:"Other project"},original);
  const open=async bytes=>{
    await p.locator("#file").setInputFiles({name:"Project.tender.zip",buffer:Buffer.from(bytes),mimeType:"application/zip"});
    await p.locator("#retain").waitFor();
  };
  await open(old);
  assert.equal(await p.locator("#orderDetails").count(),0);
  await p.locator("dialog [data-action=close]").first().click();
  await open(file);
  await p.locator("#orderDetails").waitFor();
  await p.locator("#retain").check();
  await p.locator("dialog [data-action=separate]").click();
  await p.locator("dialog").waitFor({state:"hidden"});
  await p.reload();
  await p.locator("[data-action=settings]:visible").first().click();
  await p.locator("dialog [data-action=history]").click();
  const [download]=await Promise.all([p.waitForEvent("download"),p.locator("[data-action^=original-]").first().click()]);
  assert.deepEqual(await readFile(await download.path()),Buffer.from(await original.arrayBuffer()));
  await p.locator("[data-action=settings]:visible").first().click();
  await p.locator("dialog [data-action=history]").click();
  await p.locator("[data-action^=refreshorder-]").first().click();
  await p.locator("[data-order-editor]").waitFor();
  assert.equal(await p.inputValue('[name="contractor.city"]'),"München");
  await p.locator("[data-action=generate-order]").click();
  await p.locator("[data-action=standard-order]").waitFor();
  await p.evaluate(()=>{document.querySelector("[data-action=standard-order]").click();document.querySelector("[data-action=cancel-order]").click()});
  assert.equal(await p.locator("#orderReadback").count(),0);
  await p.locator("[data-action=standard-order]").click();
  await p.locator("#orderReadback summary").click();
  const filter=p.locator("#orderReadback select");
  if(await filter.count())await filter.selectOption({index:1});
  assert.ok(await p.locator("[data-action=plain-order]").isVisible());
  console.log("Historical mismatch, exact recovery, refresh and cancellation passed");
}finally{await browser.close();site.close()}
