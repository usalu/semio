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
const examples=JSON.parse(await readFile("formats/tests/structured-text.json","utf8"));
try {
  for (const [locale,width] of [["de-CH",375],["en-GB",1280]]) {
    const page=await browser.newPage({locale,viewport:{width,height:900}});
    page.setDefaultTimeout(4500);
    const click=name=>page.locator('[data-action="'+name+'"]').first().click();
    await page.goto("http://127.0.0.1:"+server.address().port);
    for(const ext of ["x83","onlv","crbx","e1s","layout.json","pdf"]){
      const path=resolve(process.argv[2],"../structured-text/1."+ext);
      await page.locator("#file").setInputFiles(path);
      const note=page.locator("dialog .inspection details").filter({hasText:"Install"}).first();
      await note.locator("summary").click();
      assert.equal(await note.locator("small").last().innerText(),examples[0].text);
      await click("separate");
      await page.locator("dialog").waitFor({state:"hidden"});
      await page.reload();
      await click("tab-page");
      const desc=page.locator(".paper .line small").filter({hasText:"Install"}).first();
      await desc.scrollIntoViewIfNeeded();
      await desc.waitFor({state:"visible"});
      assert.equal(await desc.innerText(),examples[0].text);
      assert.ok(await desc.evaluate(el=>el.scrollWidth<=el.clientWidth+1));
      console.log(locale,ext,"preview passed");
    }
    await page.close();
  }
} finally {await browser.close();server.close()}
