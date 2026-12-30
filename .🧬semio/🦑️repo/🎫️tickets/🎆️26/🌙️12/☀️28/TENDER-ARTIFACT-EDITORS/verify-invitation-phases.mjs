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
  const {decode}=await import(resolve("exchange.ts"));
  const {invitations}=await import(resolve("model.ts"));
  for (const [phase,ext,estimate] of [["x83","x83","gaeb"],["onormRequest","onlv","onorm"]]) {
    const {data}=await prepareExport(doc,phase,true,false);
    await p.locator("#file").setInputFiles({name:"request."+ext,mimeType:"application/xml",buffer:Buffer.from(data)});
    await p.check("#retain");
    await action("separate");
    await p.locator("[data-action=startpricing]").waitFor();
    assert.equal(await p.inputValue("#format"),phase);
    for(const f of ["csv","tendering"]){
      await action("export");
      await p.selectOption("#target",f);
      assert.ok(await p.isChecked("#zeroPricing"));
      const [copy]=await Promise.all([p.waitForEvent("download"),action("download")]);
      const [request]=await decode(await readFile(await copy.path()),copy.suggestedFilename());
      assert.ok(invitations.has(request));
    }
    await action("startpricing");
    await p.locator("[data-key=price]").first().waitFor();
    assert.equal(await p.inputValue("#format"),estimate);
    if(!await p.locator("[data-action=history]:visible").count())await action("settings");
    await action("history");
    await action("preserve-1");
    await p.locator("dialog [role=alert]").filter({hasText:"Bepreisung"}).waitFor();
    await action("close");
    await action("export");
    await p.selectOption("#target","tendering");
    assert.equal(await p.isChecked("#zeroPricing"),false);
    const [copy]=await Promise.all([p.waitForEvent("download"),action("download")]);
    const [returned]=await decode(await readFile(await copy.path()),copy.suggestedFilename());
    assert.equal(invitations.has(returned),false);
    console.log("Offline phase round trip passed",phase);
  }
}finally{await browser.close();site.close()}
