/** 🧾 Edits a native logical value while preserving every unrelated STEP source byte. */
import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";
import { text } from "./ifc-logical-fixture.ts";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw new Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("native scalar edit preserves BOM, CRLF, comment and untouched exponent through Undo and Redo",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const body=text.replace("DATA;","DATA;\n/* Bäume 🚧 ; #17 */").replaceAll("\n","\r\n");
    const bom=Buffer.from([239,187,191]);
    const original=Buffer.concat([bom,Buffer.from(body)]);
    const expected=Buffer.concat([bom,Buffer.from(body.replace("IFCLOGICAL(.U.)","IFCLOGICAL(.T.)"))]);
    await page.locator("#file").setInputFiles({name:"retained.ifc",mimeType:"application/octet-stream",buffer:original});
    await page.getByText("Ready · 0 diagnostics",{exact:true}).waitFor();
    await page.locator("#entity").selectOption("16");
    await page.locator("#inspect-properties").click();
    await page.locator("#property-selector").selectOption("17");
    const value=page.locator("#property-boolean");
    const download=async()=>{
      const [item]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      return readFile(await item.path());
    };
    await value.selectOption("T");
    await page.locator("#property-apply").click();
    expect((await download()).equals(expected)).toBe(true);
    await page.locator("#undo").click();
    expect((await download()).equals(original)).toBe(true);
    await page.locator("#redo").click();
    expect((await download()).equals(expected)).toBe(true);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
