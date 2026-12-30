/** 🎨 Checks that shaded edge visibility changes only the IFC preview. */
import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";
import { text } from "./ifc-ellipse-profile-fixture.ts";
import { captureIfcViewport } from "./ifc-viewport-raster.ts";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw new Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("surface edges can be hidden without losing selection, wireframe or native export",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    const language=page.locator("#language");
    await language.selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const input=Buffer.from(text);
    await page.locator("#file").setInputFiles({name:"edges.ifc",mimeType:"application/octet-stream",buffer:input});
    await page.getByText("Ready · 0 diagnostics",{exact:true}).waitFor();
    await page.getByRole("combobox",{name:"View direction"}).selectOption({label:"Top (XY)"});
    await page.getByRole("button",{name:"Fit view"}).click();
    const edges=page.getByRole("button",{name:"Surface edges",exact:true}),view=page.locator("#view"),wire=page.locator("#wireframe");
    const countDark=()=>view.evaluate(async(canvas:HTMLCanvasElement)=>{
      await new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve())));
      const data=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height).data;
      let count=0;
      for(let i=0;i<data.length;i+=4) if(data[i]===33&&data[i+1]===59&&data[i+2]===77&&data[i+3]===255)count++;
      return count;
    });
    expect(await edges.getAttribute("aria-pressed")).toBe("true");
    const strokeCount=await countDark();
    expect(strokeCount).toBeGreaterThan(30);
    await edges.click();
    expect(await edges.getAttribute("aria-pressed")).toBe("false");
    expect(await countDark()).toBe(0);
    const smooth=await captureIfcViewport(view);
    await view.click();
    expect(await page.locator("#entity").inputValue()).toBe("16");
    const selected=await captureIfcViewport(view);
    expect(selected).not.toEqual(smooth);
    await wire.click();
    const wireframe=await captureIfcViewport(view);
    expect(wireframe).not.toEqual(selected);
    await wire.click();
    expect(await captureIfcViewport(view)).toEqual(selected);
    await language.selectOption("de");
    expect(await page.getByRole("button",{name:"Oberflächenkanten",exact:true}).getAttribute("aria-pressed")).toBe("false");
    const exported=page.waitForEvent("download");
    await page.locator("#export").click();
    expect((await readFile(await (await exported).path())).equals(input)).toBe(true);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
