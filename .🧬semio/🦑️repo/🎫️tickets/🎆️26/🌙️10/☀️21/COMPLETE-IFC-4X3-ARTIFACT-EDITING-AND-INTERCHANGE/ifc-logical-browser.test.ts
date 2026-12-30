/** 🎚️ Checks three-state native IFC editing and the two-state Boolean boundary in Chromium. */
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

test("logical Unknown stays distinct from a two-state Boolean through editing and native export",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({acceptDownloads:true});
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    const language=page.locator("#language");
    await language.selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const source=text.replace("'Status',$,(#17));","'Status',$,(#17,#20));\n#20=IFCPROPERTYSINGLEVALUE('Flag',$,IFCBOOLEAN(.F.),$);");
    await page.locator("#file").setInputFiles({name:"logical.ifc",mimeType:"application/octet-stream",buffer:Buffer.from(source)});
    await page.getByText("Ready · 0 diagnostics",{exact:true}).waitFor();
    await page.locator("#entity").selectOption("16");
    await page.locator("#inspect-properties").click();
    const properties=page.locator("#property-selector"), value=page.locator("#property-boolean"), option=page.locator("#property-unknown");
    const apply=page.locator("#property-apply"), modal=page.locator("#diagnostic-navigation-confirm");
    await properties.selectOption("17");
    expect(await value.inputValue()).toBe("U");
    expect(await option.textContent()).toBe("Unknown");
    await value.selectOption("T");
    await language.selectOption("de");
    expect(await value.inputValue()).toBe("T");
    expect(await option.textContent()).toBe("Unbekannt");
    await properties.selectOption("20");
    await modal.locator("#diagnostic-navigation-keep").click();
    expect(await properties.inputValue()).toBe("17");
    expect(await value.inputValue()).toBe("T");
    await apply.click();
    const download=async()=>{
      const [item]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
      return readFile(await item.path(),"utf8");
    };
    expect(await download()).toBe(source.replace("IFCLOGICAL(.U.)","IFCLOGICAL(.T.)"));
    await value.selectOption("U");
    await apply.click();
    expect(await download()).toBe(source);
    await page.locator("#undo").click();
    await page.waitForFunction(()=>document.querySelector<HTMLSelectElement>("#property-boolean")?.value==="T");
    await page.locator("#redo").click();
    await page.waitForFunction(()=>document.querySelector<HTMLSelectElement>("#property-boolean")?.value==="U");
    await properties.selectOption("20");
    await page.waitForFunction(()=>document.querySelector<HTMLSelectElement>("#property-selector")?.value==="20");
    expect(await option.evaluate((element:HTMLOptionElement)=>({hidden:element.hidden,disabled:element.disabled}))).toEqual({hidden:true,disabled:true});
    expect(await value.inputValue()).toBe("F");
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
