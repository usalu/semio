import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { basename,resolve } from "node:path";
import { createServer } from "node:http";
import { chromium, firefox, webkit } from "playwright";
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
  const id=await p.evaluate(async()=>(await (await fetch("./sia-set.schema.json")).json()).$id);
  assert.equal(id,"https://tender.semio-tech.com/sia-set.schema.json");
  const native=process.argv.includes("--native");
  const file=await readFile(new URL(native?"./🗑️generated/profile-output/edited.sia.zip":"./🗑️generated/revised.sia.zip",import.meta.url));
  await p.locator("#file").setInputFiles({name:"revised.sia.zip",mimeType:"application/zip",buffer:file});
  await p.locator("#retain").waitFor();
  assert.match(await p.locator("#importTotals").innerText(),native?/2.?(?:539)[,.]22/:/49[,.]94/);
  await p.locator('[data-action="separate"]').click();
  await p.locator("dialog").waitFor({state:"hidden"});
  await p.locator('[data-action="export"]').first().click();
  await p.locator("#siaParts details").first().waitFor();
  assert.equal(await p.locator("#target").inputValue(),"siaSet");
  assert.equal(await p.locator("#siaParts details").count(),3);
  assert.match(await p.locator("#siaParts h3").innerText(),/MwSt/);
  await p.locator("#siaParts details summary").nth(1).click();
  assert.ok(await p.locator("#siaParts").evaluate(el=>el.scrollWidth<=el.clientWidth+1));
  if(native){
    const {decode}=await import("../../../../../../../✏️s/🔌️plugins/📑️tender/exchange.ts");
    const [expected]=await decode(new Uint8Array(file),"edited.sia.zip");
    for(const format of ["siaSet","pdf","layout","xlsx","csv","tendering","gaeb","x80","x81","onorm","tendering"]){
      if(format!=="siaSet")await p.locator('[data-action="export"]').first().click();
      await p.selectOption("#target",format);
      if(format==="pdf") await p.selectOption("#pdfBill","siaSet");
      const projected=structuredClone(expected);
      if(format==="onorm"){
        await p.locator("#copyRound").waitFor();
        assert.ok(await p.isDisabled("[data-action=download]"));
        await p.check("#copyRound");
        await p.click("#previewCopy");
        projected.items.find(item=>item.id==="reduced").quantity=0.38;
      }
      const [copy]=await Promise.all([p.waitForEvent("download"),p.locator('[data-action="download"]').click()]);
      const data=await readFile(await copy.path());
      const [actual]=await decode(new Uint8Array(data),copy.suggestedFilename());
      assert.deepEqual(actual,projected,format);
      if(format==="siaSet")await copy.saveAs(resolve(process.env.T,"🗑️generated/profile-output/site.sia.zip"));
      await p.locator("dialog").waitFor({state:"hidden"});
      console.log(format,copy.suggestedFilename(),data.length);
    }
  }
  console.log(native?"Native revision":"External revision","passed offline schema, ZIP import, German mobile preview and default export");
}finally{await browser.close();site.close()}
