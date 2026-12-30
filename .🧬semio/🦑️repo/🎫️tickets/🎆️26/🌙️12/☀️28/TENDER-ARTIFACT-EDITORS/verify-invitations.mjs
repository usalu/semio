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
  const {prepareExport}=await import(resolve("inspection.ts"));
  const doc=JSON.parse(await readFile(resolve("🧪️tests/cases.json"))).document;
  doc.tax=0;
  doc.items.forEach(row=>row.price=0);
  const action=name=>p.locator('[data-action="'+name+'"]:visible').first().click();
  for(const [format,ext] of [["tendering","tendering"],["csv","csv"],["sia","crbx"],["layout","layout.json"],["xlsx","xlsx"],["pdf","pdf"]]){
    for(const hidden of [false,true]){
      const {data}=await prepareExport(doc,format,true,false,undefined,false,format==="pdf"?"xlsx":undefined,hidden);
      await p.locator("#file").setInputFiles({name:"issue."+ext,mimeType:"application/octet-stream",buffer:Buffer.from(data)});
      await p.locator("#importTotals").waitFor();
      assert.equal((await p.innerText("#importTotals")).includes("Ausschreibung"),hidden);
      if(format==="pdf"&&hidden){
        await p.locator("#pdfMembers select").selectOption({label:"tendering.json"});
        await p.click("#openMember");
        await p.locator("#pdfMembers").waitFor({state:"detached"});
        await p.locator("#importTotals").waitFor();
        assert.match(await p.innerText("#importTotals"),/Ausschreibung/);
      }
      await action("separate");
      await p.locator("dialog").first().waitFor({state:"hidden"});
      await action("tab-page");
      await p.locator(".paper").waitFor();
      assert.equal((await p.innerText(".paper")).includes("Ausschreibung"),hidden);
      await p.reload();
      await action("export");
      await p.selectOption("#target","layout");
      assert.equal(await p.isChecked("#zeroPricing"),hidden);
      await action("close");
      if(hidden){
        await action("tab-list");
        if(format==="xlsx"){
          for(let index=0;index<51;index++){
            const qty=p.locator("[data-key=quantity]").first();
            await qty.fill(String(300+index));
            await qty.press("Tab");
            await p.waitForFunction(()=>document.querySelector("[data-key=quantity]").defaultValue===document.querySelector("[data-key=quantity]").value);
          }
          await p.reload();
          await action("tab-list");
          assert.equal(await p.locator("[data-key=quantity]").first().inputValue(),"350");
        }
        await action("startpricing");
        await p.locator(".summary [data-action=vat]").waitFor({state:"attached"});
        await action("undo");
        await p.locator("[data-action=startpricing]").waitFor();
        await action("add");
        await p.locator("[name=title]").fill("Test");
        await p.locator("[name=price]").fill("20");
        await p.locator("form button[type=submit]").click();
        await p.locator(".summary [data-action=vat]").waitFor({state:"attached"});
        await action("export");
        await p.selectOption("#target","xlsx");
        assert.equal(await p.isChecked("#zeroPricing"),false);
        await action("close");
      }
      console.log("Offline invitation status passed",format,hidden);
    }
  }
}finally{await browser.close();site.close()}
