/** ♿ Audits the German native swept disk radius inspector at mobile viewport width. */
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-split-inventory.ts";
import {diskRadiusFixture} from "./ifc-disk-radius-fixture.ts";

const directory=resolve(process.argv[2]),pin=process.argv[3];
assert.equal((await inspectStandaloneIfcPages(directory)).sha256,pin);
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const {origin,server}=await serveStaticSite(directory);
const browser=await chromium.launch();
try{
  const page=await browser.newPage({viewport:{width:390,height:844},locale:"de-CH",hasTouch:true});
  await page.goto(origin);
  await page.addScriptTag({path:createRequire(import.meta.url).resolve("axe-core")});
  assert.equal(await page.locator("#language").inputValue(),"");
  await page.locator("#language").selectOption("de");
  await page.locator("#editor").waitFor();
  await page.locator("#file").setInputFiles({name:"synthetic-pipe.ifc",mimeType:"application/x-ifc",buffer:Buffer.from(await diskRadiusFixture(true))});
  await page.locator("#entity-search:enabled").fill("1000");
  await page.locator('#entity option[value="1000"]').waitFor({state:"attached"});
  await page.locator("#entity").selectOption("1000");
  await page.locator("#inspect-geometry:enabled").focus();
  await page.locator("#inspect-geometry").press("Enter");
  await page.locator("#disk-radius-form").waitFor();
  await page.waitForFunction(()=>document.activeElement?.id==="disk-radius");
  assert.equal(await page.locator("#disk-radius").inputValue(),"500");
  assert.match(await page.locator("#disk-radius-label").textContent(),/Außenradius/u);
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),390);
  const violations=await page.evaluate(async ()=>(await axe.run()).violations.map(({id,nodes})=>[id,nodes.map(node=>node.target)]));
  assert.deepEqual(violations,[]);
  console.log(JSON.stringify({pin,locale:"de",width:390,violations,keyboardFocus:true,synthetic:true}));
}finally{await browser.close();await closeStaticSite(server);}
