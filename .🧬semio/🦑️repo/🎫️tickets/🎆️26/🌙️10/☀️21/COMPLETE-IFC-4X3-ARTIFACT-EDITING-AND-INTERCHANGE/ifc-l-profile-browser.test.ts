/** 🧭 Checks rendered IFC angle profile footprints and exact export from the mapped-type preview. */
import { expect,test } from "bun:test";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";
import { reflected } from "./ifc-l-profile-fixture.ts";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw new Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("placed and reflected mapped L profiles preserve both legs and export bytes",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor({state:"visible"});
    const input=Buffer.from(reflected);
    await page.locator("#file").setInputFiles({name:"angle-profile.ifc",mimeType:"application/octet-stream",buffer:input});
    await page.getByText("Ready · 0 diagnostics",{exact:true}).waitFor();
    await page.getByRole("button",{name:"Surface edges",exact:true}).click();
    const top=async()=>{
      await page.getByRole("combobox",{name:"View direction"}).selectOption({label:"Top (XY)"});
      await page.getByRole("button",{name:"Fit view"}).click();
      return page.locator("#view").evaluate(async(canvas:HTMLCanvasElement)=>{
        await new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve())));
        const {width,height}=canvas,pixels=canvas.getContext("2d")!.getImageData(0,0,width,height).data;
        let left=width,right=-1,top=height,bottom=-1,count=0;
        for(let y=0;y<height;y++)for(let x=0;x<width;x++){
          if(pixels[(y*width+x)*4+3]!<128)continue;
          left=Math.min(left,x);
          right=Math.max(right,x);
          top=Math.min(top,y);
          bottom=Math.max(bottom,y);
          count++;
        }
        const middleX=Math.floor((left+right)/2),middleY=Math.floor((top+bottom)/2);
        return {count,ratio:(right-left+1)/(bottom-top+1),covered:count/((right-left+1)*(bottom-top+1)),notch:pixels[(middleY*width+middleX)*4+3]};
      });
    };
    const placed=await top();
    expect(placed.count).toBeGreaterThan(1000);
    expect(placed.ratio).toBeCloseTo(.5,1);
    expect(placed.notch).toBe(0);
    expect(placed.covered).toBeCloseTo(.34375,2);
    await page.locator("#entity").selectOption("111");
    await page.getByRole("button",{name:"Preview type geometry"}).click();
    await page.getByText("Type geometry · #111 · 1 diagnostics · Geometry only",{exact:true}).waitFor();
    const type=await top();
    expect(type.count).toBeGreaterThan(1000);
    expect(type.ratio).toBeGreaterThan(1.9);
    expect(type.ratio).toBeLessThan(2.1);
    expect(type.notch).toBe(0);
    expect(type.covered).toBeCloseTo(.34375,1);
    const downloaded=page.waitForEvent("download");
    await page.locator("#export").click();
    expect((await readFile(await (await downloaded).path())).equals(input)).toBe(true);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
