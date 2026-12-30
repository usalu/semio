/** ♿ Audits the desktop size slider and the stacked mobile view. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";

const directory=resolve(process.argv[2]);
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);
const {origin,server}=await serveStaticSite(directory);
const browser=await chromium.launch();
try{
  const page=await browser.newPage({viewport:{width:1280,height:900}});
  await page.goto(origin);
  await page.addScriptTag({path:createRequire(import.meta.url).resolve("axe-core")});
  const audit=async()=>{
    assert.deepEqual(await page.evaluate(async ()=>(await axe.run()).violations.map(({id,nodes})=>[id,nodes.map(node=>node.target)])),[]);
  };
  const language=page.locator("#language");
  await language.selectOption("en");
  await page.locator("#sample").click();
  await page.locator("#entity").selectOption("16");
  const width=page.getByRole("slider",{name:"Inspector width"});
  await width.focus();
  await width.press("End");
  assert.equal(await width.getAttribute("aria-valuetext"),"48%");
  await audit();
  await language.selectOption("de");
  assert.equal(await page.getByRole("slider",{name:"Inspektorbreite"}).getAttribute("aria-valuetext"),"48%");
  await audit();
  await page.setViewportSize({width:390,height:844});
  assert.equal(await page.getByRole("slider",{name:"Inspektorbreite"}).count(),0);
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),390);
  await audit();
  console.log("The IFC inspector sizing control passed keyboard, accessible name, percentage and axe checks at 1280 and 390 px.");
}finally{await browser.close();await closeStaticSite(server);}
