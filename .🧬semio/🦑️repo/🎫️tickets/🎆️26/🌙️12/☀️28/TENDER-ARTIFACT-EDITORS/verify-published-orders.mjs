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
  const {writeFile}=await import("node:fs/promises");
  const cases=process.argv.includes("--native") ? [["native-mixed","editorder"],["native-single","editorder"],["native-revised","editorder"],["edited","editorder"]] : [["direct","editorder"],["header",""],["supplement","reviseorder"],["rich","editorder"]];
  const copies=[];
  for (const [name,mode] of cases){
    const folder=name.startsWith("native-")?"cross-order/":name==="edited"?"edited/":"";
    const buffer=await readFile(new URL("./🗑️generated/"+folder+name+".x86",import.meta.url));
    await p.locator("#file").setInputFiles({name:name+".x86",mimeType:"application/xml",buffer});
    if (mode) await p.locator("[data-action="+mode+"]").click();
    await p.locator("[data-order-editor]").waitFor();
    assert.equal(await p.locator(".orderAmounts").count(),Number(name!=="header"));
    assert.ok(await p.locator("dialog").evaluate(node=>node.scrollWidth<=node.clientWidth+1));
    await p.locator('dialog [name="contractor.city"]').fill("München");
    await p.locator("[data-action=generate-order]").click();
    const [download]=await Promise.all([p.waitForEvent("download"),p.locator("[data-action=download-order]").click()]);
    const result=await readFile(await download.path());
    assert.match(result.toString(),/<City>München<\/City>/);
    if(name==="supplement"||name==="header")assert.equal(result.toString(),buffer.toString().replace("<City>Zürich</City>","<City>München</City>"));
    await writeFile(new URL("./🗑️generated/offline-"+name+".x86",import.meta.url),result);
    const button=action=>p.locator("[data-action="+action+"-order]");
    if (name!=="header"){
      await button("standard").click();
      await p.locator("#orderReadback summary").click();
      assert.ok(await p.locator("dialog").evaluate(node=>node.scrollWidth<=node.clientWidth+1));
      assert.ok((await p.locator("#orderReadback").innerText()).includes("Brutto"));
      for(const action of ["plain","package"]){
        const [file]=await Promise.all([p.waitForEvent("download"),button(action).click()]);
        const bytes=await readFile(await file.path());
        if(action==="plain"){
          assert.ok(!bytes.toString().includes("semio-tender-v2:"));
          assert.ok(bytes.toString().includes("<City>München</City>"));
        }
        await writeFile(new URL("./🗑️generated/"+name+"-"+action+(action==="plain"?".x86":".tender.zip"),import.meta.url),bytes);
      }
      for (const kind of ["layout","pdf"]){
        await button(kind).click();
        await p.locator("#proof .sheet").waitFor();
        assert.ok((await p.textContent("#proof .sheet")).includes("München"));
        assert.ok(await p.locator("dialog").evaluate(node=>node.scrollWidth<=node.clientWidth+1));
        await p.selectOption("#proofZoom","150");
        if(kind==="pdf"){
          await p.locator("#inspectPdf").click();
          await p.locator("#pdfDocument canvas").first().waitFor();
          await p.locator("#pdfDocument [data-dismiss]").click();
        }
        const [file]=await Promise.all([p.waitForEvent("download"),button("publication").click()]);
        const bytes=await readFile(await file.path());
        copies.push({name,kind,result,file:{name:file.suggestedFilename(),buffer:bytes,mimeType:kind==="pdf"?"application/pdf":"application/json"}});
        await writeFile(new URL("./🗑️generated/"+name+"-"+kind+(kind==="pdf"?".pdf":".layout.json"),import.meta.url),bytes);
      }
    }else assert.ok(await button("standard").isHidden());
    await p.locator("dialog [data-action=close]").click();
    console.log("Offline mobile order passed",name);
  }
  for(const {name,kind,result,file} of copies){
    await p.locator("#file").setInputFiles(file);
    await p.locator("#orderDetails").waitFor();
    assert.ok((await p.innerText("#orderDetails")).includes("München"));
    const [download]=await Promise.all([p.waitForEvent("download"),p.locator("[data-action=enclosedorder]").click()]);
    assert.deepEqual(await readFile(await download.path()),result);
    if(name==="supplement"){
      await p.locator("[data-action=reviseorder]").click();
      await p.locator('dialog [name="contractor.city"]').fill("Basel");
      await p.locator("[data-action=generate-order]").click();
      const [revised]=await Promise.all([p.waitForEvent("download"),p.locator("[data-action=download-order]").click()]);
      assert.equal((await readFile(await revised.path())).toString(),result.toString().replace("<City>München</City>","<City>Basel</City>"));
    }
    await p.locator("dialog [data-action=close]").first().click();
    console.log("Published order recovered",name,kind);
  }
}finally{await browser.close();site.close()}


