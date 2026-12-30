/** ↔️ Verifies desktop inspector sizing, canvas updates, persistence and mobile layout. */
import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";
import vector from "./ifc-inspector-width-cases.json";

const directory=process.env.IFC_POC_TEST_DIR;
if(!directory) throw Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("desktop inspector width is keyboard adjustable and local across reloads",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  const browser=await chromium.launch();
  try{
    const page=await browser.newPage({viewport:{width:vector.desktop,height:900},acceptDownloads:true});
    page.setDefaultTimeout(5000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.locator("#entity").selectOption("16");
    const width=page.locator("#inspector-width");
    expect(await width.count()).toBe(1);
    expect(await width.inputValue()).toBe(String(vector.initial));
    expect(await page.getByRole("slider",{name:vector.english}).getAttribute("id")).toBe("inspector-width");
    const canvas=page.locator("#view"), inspector=page.locator(".inspector");
    const measured=async()=>{
      await page.waitForFunction(()=>{
        const view=document.querySelector<HTMLCanvasElement>("#view");
        return !!view&&Math.abs(view.width-view.getBoundingClientRect().width*Math.min(2,devicePixelRatio))<1.5;
      });
      return {viewport:(await canvas.boundingBox())!.width,inspector:(await inspector.boundingBox())!.width};
    };
    const before=await measured();
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    const original=await readFile(await download.path());
    await width.focus();
    await width.press("End");
    expect(await width.inputValue()).toBe(String(vector.maximum));
    expect(await width.getAttribute("aria-valuetext")).toBe(vector.maximum+"%");
    const after=await measured();
    expect(after.inspector).toBeGreaterThan(before.inspector+100);
    expect(after.viewport).toBeLessThan(before.viewport-100);
    expect(await page.locator("#entity").inputValue()).toBe("16");
    expect(await page.locator("#undo").isDisabled()).toBe(true);
    const [exported]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    expect(await readFile(await exported.path())).toEqual(original);
    await page.locator("#language").selectOption("de");
    expect(await page.getByRole("slider",{name:vector.german}).getAttribute("id")).toBe("inspector-width");
    await page.reload();
    await width.waitFor({state:"visible"});
    expect(await width.inputValue()).toBe(String(vector.maximum));
    await width.press("Home");
    expect(await width.inputValue()).toBe(String(vector.minimum));
    await page.setViewportSize({width:vector.mobile,height:844});
    expect(await width.isVisible()).toBe(false);
    expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBe(vector.mobile);
  }finally{await browser.close();await closeStaticSite(server);}
},60000);
