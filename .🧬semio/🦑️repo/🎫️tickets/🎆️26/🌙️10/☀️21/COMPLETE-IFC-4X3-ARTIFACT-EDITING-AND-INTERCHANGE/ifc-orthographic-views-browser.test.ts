/** 🧭 Checks six localized fixed camera directions and a byte-exact download. */
import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";
import { reflected } from "./ifc-l-profile-fixture.ts";
import candidates from "./ifc-orthographic-views-cases.json";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw new Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("all six orthographic directions remain available after relabeling",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    const language=page.locator("#language"), selector=page.locator("#view-direction");
    await language.selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const source=Buffer.from(reflected);
    await page.locator("#file").setInputFiles({name:"angle.ifc",mimeType:"application/octet-stream",buffer:source});
    await page.getByText("Ready · 0 diagnostics",{exact:true}).waitFor();
    for(const entry of candidates){
      await selector.selectOption({label:entry.en});
      expect(await selector.inputValue()).toBe(entry.view);
    }
    await language.selectOption("de");
    expect(await selector.inputValue()).toBe("left");
    for(const entry of candidates){
      await selector.selectOption({label:entry.de});
      expect(await selector.inputValue()).toBe(entry.view);
    }
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    expect((await readFile(await download.path())).equals(source)).toBe(true);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
