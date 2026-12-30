/** 📷 Verifies a native PNG download matches the rendered IFC canvas and leaves source intact. */
import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";
import { PNG } from "pngjs";
import vectors from "./ifc-preview-png-cases.json";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("PNG is the visible IFC raster and the native document download remains exact",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({acceptDownloads:true,viewport:{width:1080,height:800}});
    page.setDefaultTimeout(5000);
    await page.goto(origin);
    await page.locator("#language").selectOption(vectors.locale);
    const action=page.getByRole("button",{name:vectors.name,exact:true});
    await action.waitFor({state:"visible",timeout:1800});
    expect(await action.isDisabled()).toBe(true);
    await page.locator("#sample").click();
    await page.locator("#view-direction").selectOption("top");
    await page.waitForFunction(()=>!document.querySelector<HTMLButtonElement>("#download-preview")?.disabled);
    const painted=await page.locator("#view").evaluate(async (canvas:HTMLCanvasElement)=> {
      const pixels=canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height);
      const bytes=await crypto.subtle.digest("SHA-256",pixels.data);
      const sha256=[...new Uint8Array(bytes)].map(byte=>byte.toString(16).padStart(2,"0")).join("");
      return {width:canvas.width,height:canvas.height,sha256};
    });
    const waiting=page.waitForEvent("download");
    await action.click();
    const image=await waiting;
    expect(image.suggestedFilename()).toBe(vectors.filename);
    const bytes=await readFile(await image.path());
    expect(bytes.subarray(0,8).toString("hex")).toBe(vectors.png);
    const png=PNG.sync.read(bytes);
    expect([png.width,png.height]).toEqual([painted.width,painted.height]);
    expect(png.data.filter((_,index)=>index%4===3&&png.data[index]>0).length).toBeGreaterThan(1000);
    expect(createHash("sha256").update(png.data).digest("hex")).toBe(painted.sha256);
    const cancellations:string[]=[];
    const observe=(file:{suggestedFilename():string})=>cancellations.push(file.suggestedFilename());
    page.on("download",observe);
    await page.evaluate(()=>{
      const encode=HTMLCanvasElement.prototype.toBlob;
      HTMLCanvasElement.prototype.toBlob=function(callback,type,quality){
        encode.call(this,blob=>{
          const release=()=>callback(blob);
          document.addEventListener("ifc-test-release-png",release,{once:true});
          document.documentElement.dataset.pngHeld="true";
        },type,quality);
      };
    });
    await action.click();
    await page.waitForFunction(()=>document.documentElement.dataset.pngHeld==="true");
    await page.locator("#cancel").click();
    await page.getByText("Abgebrochen",{exact:true}).waitFor();
    await page.evaluate(()=>document.dispatchEvent(new Event("ifc-test-release-png")));
    await page.waitForFunction(()=>!document.querySelector<HTMLButtonElement>("#download-preview")?.disabled);
    expect(cancellations).toEqual([]);
    page.off("download",observe);
    const native=page.waitForEvent("download");
    await page.locator("#export").click();
    const original=await readFile(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/📚️examples/🎬️demo/🏗️.ifc"));
    expect(await readFile(await (await native).path())).toEqual(original);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
