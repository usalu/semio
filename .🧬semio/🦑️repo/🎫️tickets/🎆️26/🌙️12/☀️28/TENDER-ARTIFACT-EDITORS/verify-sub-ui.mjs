import {createServer} from "node:http";
import {readFile} from "node:fs/promises";
import {resolve, basename} from "node:path";
import {pathToFileURL} from "node:url";
import {createRequire} from "node:module";
const {chromium}=createRequire(resolve("test.mjs"))("playwright");
const server=createServer(async(req,res)=>{
  const name=basename(new URL(req.url,"http://localhost").pathname)||"index.html";
  const type={js:"application/javascript",css:"text/css",html:"text/html",json:"application/json",svg:"image/svg+xml"}[name.split(".").pop()];
  try {const bytes=await readFile(resolve(process.argv[2],name));res.writeHead(200,{"content-type":type||"application/octet-stream"}).end(bytes)}
  catch{res.writeHead(404).end()}
});
const browser=await chromium.launch({channel:"chrome"});
await new Promise(r=>server.listen(0,"127.0.0.1",r));

import assert from "node:assert/strict";
const examples=JSON.parse(await readFile("formats/tests/gaeb-subdescriptions.json","utf8"));
try {
  const {decode,encode}=await import(pathToFileURL(resolve("exchange.ts")));
  const {writeFile}=await import("node:fs/promises");
  const file=basename=>resolve(process.argv[2],"../sub",basename);
  const source=await readFile(file("1.x83"),"utf8");
  for(const [offset,example] of examples.entries()) if(offset>=2)
    await writeFile(file((offset+1)+".x83"),source.replace(/<SubDescr>[\s\S]*<\/SubDescr>/u,()=>example.parts));
  for(const index of [1,2]){
    const [opened]=await decode(await readFile(file(index+".x83")),"bill.x83");
    for (const [format,ext] of [["sia","crbx"],["e1s","e1s"],["layout","layout.json"]]) {
      await writeFile(file(index+"."+ext),encode(opened,format,false));
    }
  }
  for (const [locale,width] of [["de-CH",375],["en-GB",1280]]) {
    const page=await browser.newPage({locale,viewport:{width,height:900}});
    page.setDefaultTimeout(4500);
    const click=name=>page.locator('[data-action="'+name+'"]').first().click();
    await page.goto("http://127.0.0.1:"+server.address().port);
    for(const index of [1,2]) for(const ext of ["x83","onlv","crbx","e1s","layout.json","pdf"]){
      const path=file(index+"."+ext);
      await page.locator("#file").setInputFiles(path);
      const note=page.locator("dialog .inspection details").filter({hasText:"Parent work"}).first();
      await note.locator("summary").click();
      if (ext==="x83") assert.match(await page.locator("#metadataNotice").innerText(),locale==="en-GB"?/Subdescriptions/:/Unterbeschreibungen/);
      assert.equal(await note.locator("small").last().innerText(),examples[index-1].expected);
      await click("separate");
      await page.locator("dialog").waitFor({state:"hidden"});
      await page.reload();
      await click("tab-page");
      const desc=page.locator(".paper .line small").filter({hasText:"Parent work"}).first();
      await desc.scrollIntoViewIfNeeded();
      await desc.waitFor({state:"visible"});
      assert.equal(await desc.innerText(),examples[index-1].expected);
      assert.ok(await desc.evaluate(el=>el.scrollWidth<=el.clientWidth+1));
      console.log(locale,index,ext,"preview passed");
    }
    await page.locator("#file").setInputFiles(file("3.x83"));
    await page.locator("#simplify").waitFor();
    assert.match(await page.locator("dialog").innerText(),locale==="en-GB"?/requires a separate response/:/erfordert eine separate Antwort/);
    assert.ok(await page.locator("dialog [data-action=separate]").isDisabled());
    await page.locator("#simplify").check();
    assert.ok(await page.locator("dialog [data-action=separate]").isEnabled());
    await page.keyboard.press("Escape");
    await page.locator("dialog").waitFor({state:"hidden"});
    console.log(locale,"confirmation passed");
    for(const [offset,example] of examples.entries()) {
      if(example.expected) continue;
      await page.locator("#file").setInputFiles(file((offset+1)+".x83"));
      const alert=page.locator("dialog [role=alert]").first();
      assert.ok((await alert.innerText()).length>0);
      await page.keyboard.press("Escape");
      await page.locator("dialog").waitFor({state:"hidden"});
      await page.reload();
      await click("tab-page");
      const desc=page.locator(".paper .line small").filter({hasText:"Parent work"}).first();
      await desc.scrollIntoViewIfNeeded();
      await desc.waitFor({state:"visible"});
      assert.equal(await desc.innerText(),examples[1].expected);
      console.log(locale,example.name,"rejection passed");
    }
    await page.close();
  }
} finally {await browser.close();server.close()}
