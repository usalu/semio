/** ⌨️ Exercises real viewport points and focus through keyboard measurement. */
import { expect,test } from "bun:test";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw new Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("keyboard measurement selects the viewport center and Escape returns focus",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({viewport:{width:390,height:844}});
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.getByText("Ready · 0 diagnostics",{exact:true}).waitFor();
    const button=page.locator("#measure"), view=page.locator("#view"), result=page.locator("#measure-status");
    await button.click();
    expect(await view.getAttribute("aria-keyshortcuts")).toBe("Enter Escape");
    await view.press("Enter");
    await page.getByText("Choose the second point",{exact:true}).waitFor();
    await page.locator("#language").selectOption("de");
    expect(await page.locator("#measure-keyboard").textContent()).toContain("Eingabetaste");
    expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBe(390);
    await view.press("Escape");
    expect(await button.getAttribute("aria-pressed")).toBe("false");
    expect(await view.getAttribute("aria-keyshortcuts")).toBeNull();
    expect(await button.evaluate(el=>el===document.activeElement)).toBe(true);
    expect(await result.isVisible()).toBe(false);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
