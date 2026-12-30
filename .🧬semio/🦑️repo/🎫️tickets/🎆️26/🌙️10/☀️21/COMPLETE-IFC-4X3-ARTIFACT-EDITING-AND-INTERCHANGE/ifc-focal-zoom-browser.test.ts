/** 🎯 Keeps a visible IFC point under the actual wheel cursor through a rendered zoom. */
import { expect,test } from "bun:test";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { chromium,type Browser } from "playwright";

const directory=process.env.IFC_POC_TEST_DIR;
if (!directory) throw new Error("Set IFC_POC_TEST_DIR to the isolated IFC build");
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const { serveStaticSite,closeStaticSite }=await import(pathToFileURL(host).href);

test("wheel zoom keeps the same model position under an off-center cursor",async()=>{
  const {origin,server}=await serveStaticSite(resolve(directory));
  let browser:Browser|undefined;
  try {
    browser=await chromium.launch();
    const page=await browser.newPage({viewport:{width:1100,height:875}});
    page.setDefaultTimeout(10000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#sample").click();
    await page.getByText("Ready · 0 diagnostics",{exact:true}).waitFor();
    await page.getByRole("button",{name:"Surface edges",exact:true}).click();
    await page.locator("#view-direction").selectOption("front");
    await page.locator("#fit").click();
    const view=page.locator("#view");
    await view.scrollIntoViewIfNeeded();
    const frame=()=>view.evaluate(async(canvas:HTMLCanvasElement)=>{
      await new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve())));
      const {width,height}=canvas,data=canvas.getContext("2d")!.getImageData(0,0,width,height).data;
      let left=width,top=height,right=-1,bottom=-1;
      for(let y=0;y<height;y++)for(let x=0;x<width;x++){
        if(data[(y*width+x)*4+3]!<128)continue;
        left=Math.min(left,x);top=Math.min(top,y);right=Math.max(right,x);bottom=Math.max(bottom,y);
      }
      const {left:x,top:y}=canvas.getBoundingClientRect();
      return {left,top,right,bottom,x:x+canvas.clientLeft,y:y+canvas.clientTop,scaleX:width/canvas.clientWidth,scaleY:height/canvas.clientHeight};
    });
    const before=await frame();
    const fx=.27,fy=.73;
    const x=before.left+(before.right-before.left)*fx,y=before.top+(before.bottom-before.top)*fy;
    await page.mouse.move(before.x+x/before.scaleX,before.y+y/before.scaleY);
    await page.mouse.wheel(0,-110);
    const after=await frame(),afterWidth=after.right-after.left;
    expect(afterWidth).toBeGreaterThan((before.right-before.left)*1.07);
    expect(Math.abs(after.left+afterWidth*fx-x)).toBeLessThan(3);
    expect(Math.abs(after.top+(after.bottom-after.top)*fy-y)).toBeLessThan(3);
  } finally {
    await browser?.close();
    await closeStaticSite(server);
  }
},60000);
