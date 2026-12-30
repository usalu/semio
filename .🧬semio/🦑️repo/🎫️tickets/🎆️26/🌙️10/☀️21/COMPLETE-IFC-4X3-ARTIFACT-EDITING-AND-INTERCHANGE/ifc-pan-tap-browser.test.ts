/** 🖱️ Exercises occurrence selection and camera intent in persistent Pan mode. */
import { expect,test } from "bun:test";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw new Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("persistent Pan supports stationary clicks and touch taps on IFC geometry",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    for (const hasTouch of [false,true]) {
      const page=await browser.newPage({viewport:hasTouch?{width:390,height:844}:{width:1000,height:840},hasTouch});
      page.setDefaultTimeout(10000);
      await page.goto(origin);
      await page.locator("#language").selectOption("en");
      await page.locator("#sample").click();
      const entity=page.locator("#entity"),view=page.locator("#view"),pan=page.locator("#pan");
      await entity.selectOption("8");
      await page.locator("#fit").click();
      await pan.click();
      await view.scrollIntoViewIfNeeded();
      await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
      const box=await view.boundingBox();
      if (!box) throw new Error("IFC canvas has no viewport rectangle");
      const x=box.x+box.width/2,y=box.y+box.height/2;
      if (hasTouch) await page.touchscreen.tap(x,y);
      else {
        await page.keyboard.down("Shift");
        await page.mouse.click(x,y);
        await page.keyboard.up("Shift");
        expect(await entity.inputValue()).toBe("8");
        await page.mouse.click(x,y,{button:"middle"});
        expect(await entity.inputValue()).toBe("8");
        await page.mouse.click(x,y);
      }
      expect(await entity.inputValue()).toBe("16");
      expect(await pan.getAttribute("aria-pressed")).toBe("true");
      await page.close();
    }
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
