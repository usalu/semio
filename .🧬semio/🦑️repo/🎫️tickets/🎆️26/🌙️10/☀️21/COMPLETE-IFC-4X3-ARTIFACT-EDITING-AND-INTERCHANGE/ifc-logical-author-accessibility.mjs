/** ♿ Checks IFC4.3 logical property authoring with keyboard and screen-reader labels at 390 px. */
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
  const page=await browser.newPage({viewport:{width:390,height:844},hasTouch:true});
  await page.goto(origin);
  await page.addScriptTag({path:createRequire(import.meta.url).resolve("axe-core")});
  await page.locator("#language").selectOption("en");
  await page.getByRole("button",{name:"Open sample wall",exact:true}).click();
  await page.locator("#entity").selectOption("16");
  await page.locator("#create-property summary").focus();
  await page.locator("#create-property summary").press("Enter");
  await page.locator("#create-property[open]").waitFor({timeout:3000});
  const type=page.locator("#create-property-type"), choice=page.locator("#create-property-boolean");
  await type.selectOption("IFCLOGICAL");
  await type.focus();
  await type.press("Tab");
  assert.equal(await page.evaluate(()=>document.activeElement?.id),"create-property-boolean");
  assert.equal(await choice.inputValue(),"U");
  const audit=async()=>{
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth),390);
    assert.deepEqual(await page.evaluate(async ()=>(await axe.run()).violations.map(({id,nodes})=>[id,nodes.map(node=>node.target)])),[]);
  };
  await audit();
  await page.locator("#language").selectOption("de");
  assert.equal(await choice.inputValue(),"U");
  assert.equal(await choice.locator("option:checked").textContent(),"Unbekannt");
  assert.match(await type.ariaSnapshot(), /combobox "Eigenschaftstyp"/u);
  assert.match(await choice.ariaSnapshot(), /combobox "Eigenschaftswert"/u);
  await audit();
  console.log("The IFC4.3 logical creation type and three-state control passed keyboard, EN/DE and axe checks at 390 px.");
}finally{await browser.close();await closeStaticSite(server);}
