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
  for (const kind of ["pdf","layout.json"]){
    const label="rich-"+kind.split(".")[0]+"."+kind;
    const bytes=await readFile(new URL("./🗑️generated/"+label,import.meta.url));
    const publication=new File([bytes],label);
    for(const stale of [true,false]){
      const packed=await packProject(stale?{...doc,title:"Another bill"}:doc,publication);
      await p.locator("#file").setInputFiles({name:"Project.tender.zip",buffer:Buffer.from(packed),mimeType:"application/zip"});
      await p.locator(stale?"#orderMismatch":"#orderDetails").waitFor();
      if(stale)assert.equal(await p.locator("[data-action=editorder]").count(),0);
      const [download]=await Promise.all([p.waitForEvent("download"),p.locator("[data-action=enclosedorder]").click()]);
      assert.deepEqual(await readFile(await download.path()),Buffer.from(await original.arrayBuffer()));
      if(stale){
        await p.locator("dialog [data-action=close]").first().click();
        continue;
      }
      await p.locator("#retain").check();
      await p.locator("dialog [data-action=separate]").click();
      await p.locator("dialog").waitFor({state:"hidden"});
      await p.reload();
      await p.locator("[data-action=settings]:visible").first().click();
      await p.locator("dialog [data-action=history]").click();
      await p.locator("[data-action^=reopenoriginal-]").first().click();
      await p.locator("#orderDetails").waitFor();
      await p.locator("[data-action=editorder]").click();
      assert.equal(await p.inputValue('[name="contractor.city"]'),"München");
      await p.locator("dialog [data-action=close]").first().click();
    }
    console.log("Published project history passed",kind);
  }
}finally{await browser.close();site.close()}

