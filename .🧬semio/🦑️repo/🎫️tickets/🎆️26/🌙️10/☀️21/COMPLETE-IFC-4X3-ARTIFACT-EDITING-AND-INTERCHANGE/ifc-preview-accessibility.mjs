/** ♿ Verifies the localized viewport controls at a mobile viewport width with axe. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";

const directory=resolve(process.argv[2]);
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);
const {origin,server}=await serveStaticSite(directory);
let browser;
try {
  browser=await chromium.launch();
  const page=await browser.newPage({viewport:{width:390,height:844},locale:"de-CH",hasTouch:true});
  page.setDefaultTimeout(7500);
  await page.goto(origin);
  await page.addScriptTag({path:createRequire(import.meta.url).resolve("axe-core")});
  const audit=async()=>{
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),390);
    assert.deepEqual(await page.evaluate(async ()=>(await axe.run()).violations.map(({id,nodes})=>[id,nodes.map(node=>node.target)])),[]);
  };
  const language=page.locator("#language"),edges=page.locator("#surface-edges"),snap=page.locator("#measure-snap"),png=page.locator("#download-preview");
  assert.equal(await language.inputValue(),"");
  await audit();
  await language.selectOption("de");
  await page.locator("#sample").click();
  await page.waitForFunction(()=>!document.querySelector("#download-preview")?.disabled);
  await audit();
  await page.getByRole("button",{name:"Abstand messen",exact:true}).click();
  assert.equal(await snap.isDisabled(),true);
  await edges.click();
  assert.equal(await snap.isEnabled(),true);
  await snap.focus();
  await snap.press("Space");
  assert.equal(await snap.getAttribute("aria-pressed"),"true");
  assert.equal(await png.textContent(),"Ansicht als PNG herunterladen");
  await page.waitForFunction(()=>!document.querySelector("#download-preview")?.disabled);
  await audit();
  await language.selectOption("en");
  assert.equal(await snap.getAttribute("aria-pressed"),"true");
  assert.match(await snap.textContent(),/^Snap to visible vertices/);
  assert.equal(await png.textContent(),"Download view as PNG");
  await audit();
  if(process.argv.includes("--reference-axes")){
    await page.locator("#file").setInputFiles(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/beam-parametric-cross-section.ifc"));
    const axis=page.locator("#reference-axes"), description=page.locator("#reference-axes-info");
    await page.waitForFunction(()=>!document.querySelector("#reference-axes")?.disabled);
    assert.equal(await axis.getAttribute("aria-describedby"),"reference-axes-info");
    assert.equal(await axis.getAttribute("aria-pressed"),"false");
    assert.match(await description.textContent(),/Dashed reference axes/);
    await axis.focus();
    await axis.press("Space");
    await page.waitForFunction(()=>document.querySelector("#reference-axes")?.getAttribute("aria-pressed")==="true");
    await audit();
    await language.selectOption("de");
    assert.equal(await axis.getAttribute("aria-pressed"),"true");
    assert.equal(await axis.textContent(),"Referenzachsen anzeigen");
    assert.match(await description.textContent(),/Gestrichelte Referenzachsen/);
    await audit();
    console.log("The keyboard-operated reference axes and its EN/DE description passed axe at 390 px.");
  }
  console.log("The language selector, loaded model and EN/DE measurement, snapping and PNG controls passed axe at 390 px.");
} finally {
  await browser?.close();
  await closeStaticSite(server);
}
