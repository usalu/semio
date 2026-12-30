/** ♿ Audits the actual German curved-section preview at mobile viewport width. */
import assert from "node:assert/strict";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {chromium} from "playwright";
import {inspectStandaloneIfcPages} from "./ifc-standalone-split-inventory.ts";

const directory=resolve(process.argv[2]),pin=process.argv[3];
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any");
const fixture=resolve(root,"🧪️fixtures/official/sectioned-solid-horizontal.ifc");
assert.equal((await inspectStandaloneIfcPages(directory)).sha256,pin);
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
const {origin,server}=await serveStaticSite(directory);
const browser=await chromium.launch();
try{
  const page=await browser.newPage({viewport:{width:390,height:844},locale:"de-CH",hasTouch:true,acceptDownloads:true});
  await page.goto(origin);
  await page.addScriptTag({path:createRequire(import.meta.url).resolve("axe-core")});
  assert.equal(await page.locator("#language").inputValue(),"");
  await page.locator("#language").selectOption("de");
  await page.locator("#editor").waitFor({state:"visible"});
  await page.locator("#file").setInputFiles(fixture);
  await page.locator("#entity").selectOption("107");
  await page.locator("#focus-selection:enabled").focus();
  await page.locator("#focus-selection").press("Enter");
  await page.locator("#download-preview:enabled").waitFor();
  assert.equal(await page.locator("html").getAttribute("lang"),"de");
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),390);
  const violations=await page.evaluate(async ()=>(await axe.run()).violations.map(({id,nodes})=>[id,nodes.map(node=>node.target)]));
  assert.deepEqual(violations,[]);
  console.log(JSON.stringify({pin,locale:"de",width:390,violations,keyboardFocus:true,entity:107}));
}finally{await browser.close();await closeStaticSite(server);}
