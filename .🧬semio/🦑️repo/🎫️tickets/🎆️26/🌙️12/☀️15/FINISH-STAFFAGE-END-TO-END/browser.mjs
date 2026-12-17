import { chromium } from "playwright";
import assert from "node:assert/strict";
const browser = await chromium.launch({channel: "chrome", headless: true});
const errors = [];
try {
  const page = await browser.newPage({locale:"en-US", viewport:{width:1360,height:840}});
  page.setDefaultTimeout(20000);
  page.on("pageerror", e=>errors.push(e.message));
  page.on("response", r=>{if(r.status()>=400) errors.push([r.status(),r.url()])});
  const base = process.argv[2] ?? "http://127.0.0.1:6072/";
  await page.goto(base,{waitUntil:"domcontentloaded"});
  await page.getByText(/390 authored/).first().waitFor();
  const search = page.getByRole("search").locator("input").first();
  await search.fill("hedgehog");
  await search.press("Enter");
  await page.getByText("European Hedgehog",{exact:true}).first().click();
  await page.waitForURL(/animals\/hedgehog/);
  const click = name=>page.getByText(name,{exact:true}).first().click();
  await page.getByRole("button",{name:"Pause",exact:true}).click();
  await click("1:500");
  await page.waitForFunction(()=>document.body.innerText.includes("1:500 ·"));
  for (const style of ["Goofy","Aquarell","Manga","Futuristic","Retro","Realistic"]) {
    await click(style);
    await page.waitForFunction(()=>!document.body.innerText.match(/Loading the .* rendition/i) && document.body.innerText.includes("1:500 ·"));
    console.log(style,page.url());
    assert.doesNotMatch(await page.locator("body").innerText(),/not available at 1:500|failed to load/i);
  }
  for(const name of ["Front elevation","Plan (top view)","Three views","Side elevation"]) await click(name);
  const toggle=page.locator('header').getByRole('button',{name:'Export',exact:true});
  await toggle.click();
  await page.locator('[data-section=export]').waitFor();
  await toggle.click();
  await page.locator('[data-section=export]').waitFor({state:'hidden'});
  await toggle.click();
  for(const kind of ["SVG drawing","PDF","DXF","GLB (glTF binary)","FBX (binary)","Model JSON"]) {
    const download = page.waitForEvent("download");
    await page.getByRole("button",{name:"Export "+kind,exact:true}).click();
    const file = await download;
    const stream = await file.createReadStream();
    const chunks = [];
    for await(const chunk of stream) chunks.push(chunk);
    const bytes = Buffer.concat(chunks);
    console.log(file.suggestedFilename(),bytes.length);
    if (kind.startsWith("SVG")) assert.ok(bytes.includes("<svg"));
    if (kind==="PDF") {
      const pdf = await import("pdfjs-dist/legacy/build/pdf.mjs");
      const doc = await pdf.getDocument({data:new Uint8Array(bytes)}).promise;
      assert.ok(doc.numPages>0);
      assert.ok((await (await doc.getPage(1)).getOperatorList()).fnArray.length);
      await doc.destroy();
    }
    if (kind==="DXF") assert.ok(bytes.includes("ENTITIES") && bytes.includes("EOF"));
    if (kind.startsWith("GLB")) {
      const validator = await import("gltf-validator");
      const result = await validator.validateBytes(new Uint8Array(bytes));
      assert.equal(result.issues.numErrors,0,JSON.stringify(result.issues.messages.slice(0,3)));
    }
    if (kind.startsWith("FBX")) assert.ok(bytes.includes("Kaydara FBX Binary"));
    if (kind==="Model JSON") assert.ok(Object.keys(JSON.parse(bytes.toString())).length);
  }
  await click("3D model");
  await page.locator("canvas").first().waitFor();
  await click("DE");
  await page.getByText("Westeuropäischer Igel",{exact:true}).first().waitFor();
  await click("EN");
  await page.getByRole("button",{name:"Add to playground",exact:true}).click();
  await click("Compare views");
  await page.locator("[data-compare-figure]:visible svg").nth(1).waitFor();
  await page.getByRole("link",{name:"Playground",exact:true}).first().click();
  await page.locator('[data-tab="plan"]').first().click();
  await page.locator('[data-placement]').first().waitFor();
  await page.locator('[data-tab="model"]').first().click();
  await page.locator("[data-placement-list] [data-placement]").first().waitFor();
  await page.reload();
  await page.locator("[data-placement-list] [data-placement]").first().waitFor();
  console.log("Comparison and persisted placement passed");
  assert.deepEqual(errors,[]);
  console.log("Passed");
} finally { console.log(errors); await browser.close(); }

