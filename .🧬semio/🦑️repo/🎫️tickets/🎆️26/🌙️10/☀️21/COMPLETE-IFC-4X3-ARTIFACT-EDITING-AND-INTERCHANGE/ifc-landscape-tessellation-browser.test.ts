/** 🏞️ Verifies the recovered official geographic surface in the compiled viewport. */
import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);
const source="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official-cert/Infra-Landscaping.ifc";

test("the recovered landscape product is visible, diagnosed and exported unchanged",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(11000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const input=await readFile(source);
    expect(createHash("sha256").update(input).digest("hex")).toBe("378f25564c4fc969225370e322e8ec0d16ce52239e68dd5572e4681879e33fca");
    await page.locator("#file").setInputFiles({name:"Infra-Landscaping.ifc",mimeType:"application/x-ifc",buffer:input});
    await page.waitForFunction(()=>!document.querySelector<HTMLSelectElement>("#entity")?.disabled);
    await page.locator("#entity-search").fill("#752");
    await page.locator("#entity").selectOption("752", {timeout:3000});
    const focus=page.locator("#focus-selection");
    expect(await focus.isEnabled()).toBe(true);
    await focus.click();
    await page.locator("#diagnostics summary").click();
    const row=page.locator("#diagnostic-rows li").filter({hasText:"#761"});
    await row.waitFor({state:"visible"});
    expect(await row.textContent()).toMatch(/Warning.*(repair|split|collinear|degenerate)/i);
    expect(await page.locator("#diagnostic-rows").textContent()).not.toContain("geometry.unsupported-product");
    const download=page.waitForEvent("download");
    await page.locator("#export").click();
    expect(await readFile(await (await download).path())).toEqual(input);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
