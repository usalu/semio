import { expect, test } from "bun:test";
import { chromium, type Locator } from "playwright";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import contract from "./ifc-r129-fit-frame-contract.json";
import fixture from "./ifc-camera-presets.json";

const directory = resolve(process.env.IFC_POC_TEST_DIR ?? join(import.meta.dirname, "🗑️generated/ifc-prototype"));
const { closeStaticSite, serveStaticSite } = await import(pathToFileURL(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts")).href);
type Frame = { data: string; width: number; height: number; bounds: [number,number,number,number]; count: number };
async function readFrame(view: Locator): Promise<Frame> {
 return view.evaluate((canvas: HTMLCanvasElement) => {
  const {width,height}=canvas, pixels=canvas.getContext("2d")!.getImageData(0,0,width,height).data;
  let left=width,top=height,right=-1,bottom=-1,count=0;
  for(let y=0;y<height;y++) for(let x=0;x<width;x++) if(pixels[(y*width+x)*4+3]!>=128) {left=Math.min(left,x);top=Math.min(top,y);right=Math.max(right,x);bottom=Math.max(bottom,y);count++;}
  return {data:canvas.toDataURL(),width,height,bounds:[left,top,right,bottom] as [number,number,number,number],count};
 });
}
async function until(view: Locator, predicate: (frame: Frame)=>boolean): Promise<Frame> {
 const deadline=Date.now()+15000; let current: Frame;
 do {current=await readFrame(view); if(predicate(current)) return current; await new Promise(resolve=>setTimeout(resolve,30));} while(Date.now()<deadline);
 throw new Error("The expected completed frame was not painted");
}
function inside(frame: Frame) {
 expect(frame.count).toBeGreaterThan(100);
 const [left,top,right,bottom]=frame.bounds;
 expect(left).toBeGreaterThan(1); expect(top).toBeGreaterThan(1);
 expect(right).toBeLessThan(frame.width-2); expect(bottom).toBeLessThan(frame.height-2);
}
test("Fit and Home preserve a custom orbit through a completed frame", async () => {
 const {server,origin}=await serveStaticSite(directory); const browser=await chromium.launch();
 try {
  for(const viewport of [{width:1400,height:700},{width:700,height:1100}]) {
   const page=await browser.newPage({viewport});
   try {
    await page.goto(origin); await page.locator("#language").selectOption("en"); await page.locator("#sample").click();
    const entity=page.locator("#entity"), view=page.locator("#view"), direction=page.locator("#view-direction");
    await entity.selectOption(fixture.wall);
    const initial=await until(view,f=>f.count>100); await direction.selectOption("front");
    const front=await until(view,f=>f.count>100 && f.data!==initial.data); await page.locator("#left").click();
    const orbit=await until(view,f=>f.count>100 && f.data!==front.data); inside(orbit);
    expect(await direction.inputValue()).toBe("orbit");
    for(const trigger of ["fit","Home"]) {
     await page.locator("#plus").click(); await view.focus(); await page.keyboard.press("Shift+ArrowLeft");
     await until(view,f=>f.data!==orbit.data && f.count>100);
     if(trigger==="fit") await page.locator("#fit").click(); else {await view.focus(); await page.keyboard.press("Home");}
     const fitted=await until(view,f=>f.data===orbit.data); inside(fitted);
     expect(await direction.inputValue()).toBe("orbit"); expect(await entity.inputValue()).toBe(fixture.wall);
    }
    for(const preset of contract.fixedPresets) {
     const previous=await readFrame(view); await direction.selectOption(preset);
     const target=await until(view,f=>f.count>100 && f.data!==orbit.data && (preset==="front" ? f.data===front.data : f.data!==previous.data));
     inside(target); await page.locator("#plus").click(); await until(view,f=>f.data!==target.data);
     await page.locator("#fit").click(); await until(view,f=>f.data===target.data);
     expect(await direction.inputValue()).toBe(preset); expect(await entity.inputValue()).toBe(fixture.wall);
    }
   } finally {await page.close();}
  }
 } finally {await browser.close(); await closeStaticSite(server);}
},120000);
