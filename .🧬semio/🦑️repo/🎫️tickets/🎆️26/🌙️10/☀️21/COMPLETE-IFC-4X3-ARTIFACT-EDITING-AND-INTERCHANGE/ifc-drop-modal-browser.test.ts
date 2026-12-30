/** 📥 Verifies Chromium file drags against the draft chooser and the normal IFC viewport. */
import { expect,test } from "bun:test";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser,type Locator } from "playwright";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw new Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("a real Chromium file drag is refused through a modal and accepted after it closes",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({viewport:{width:1000,height:840}});
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const client=await page.context().newCDPSession(page);
    const overlay=page.locator("#drop-overlay");
    const drag=async(locator:Locator,accepted:boolean)=>{
      await locator.scrollIntoViewIfNeeded();
      const bounds=await locator.boundingBox();
      if(!bounds) throw new Error("Drag target has no viewport rectangle");
      const x=Math.floor(bounds.x+bounds.width/2),y=Math.floor(bounds.y+bounds.height/2);
      const data={items:[],files:[resolve(directory,"wall.ifc")],dragOperationsMask:1};
      await client.send("Input.dispatchDragEvent",{type:"dragEnter",x,y,data});
      await client.send("Input.dispatchDragEvent",{type:"dragOver",x,y,data});
      expect(await overlay.evaluate((element:HTMLElement)=>!element.hidden)).toBe(accepted);
      await client.send("Input.dispatchDragEvent",{type:"drop",x,y,data});
    };
    const dialog=page.locator("#draft-chooser");
    await page.locator("#draft-resume").click();
    await dialog.waitFor();
    await drag(dialog,false);
    expect(await dialog.isVisible()).toBe(true);
    expect(new URL(page.url()).origin).toBe(new URL(origin).origin);
    expect(await page.locator("#export").isDisabled()).toBe(true);
    await page.locator("#draft-close").click();
    await drag(page.locator("#view"),true);
    await page.getByText("Ready · 0 diagnostics",{exact:true}).waitFor();
    await page.locator("#entity").selectOption("16");
    expect(await page.locator("#name").inputValue()).toBe("Demo Wall");
    expect(await overlay.isVisible()).toBe(false);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
