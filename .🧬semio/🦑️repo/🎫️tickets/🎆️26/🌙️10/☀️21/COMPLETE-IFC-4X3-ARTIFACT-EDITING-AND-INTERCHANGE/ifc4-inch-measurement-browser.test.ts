/** 📏 Measures the unchanged official IFC4 inch source by snapping two visible end vertices. */
import {expect, test} from "bun:test";
import {createHash} from "node:crypto";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {chromium, type Page} from "playwright";
import {candidate,closeStaticSite,exactExport,inventory,selectProduct,serveStaticSite} from "./ifc-selected-body-browser-helpers.ts";
import spec from "./IFC4-INCH-MEASUREMENT-CASE.json";

async function snapVerticalEdge(page:Page){
  const view=page.locator("#view");
  await view.scrollIntoViewIfNeeded();
  const box=await view.evaluate(async(canvas:HTMLCanvasElement)=>{
    await new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve())));
    const {width,height}=canvas,data=canvas.getContext("2d")!.getImageData(0,0,width,height).data;
    let left=width,right=0,top=height,bottom=0;
    for(let y=0;y<height;y++)for(let x=0;x<width;x++){
      if(data[4*(y*width+x)+3]<128)continue;
      left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y);
    }
    const rect=canvas.getBoundingClientRect();
    return {left:rect.left+left*rect.width/width,right:rect.left+right*rect.width/width,
      top:rect.top+top*rect.height/height,bottom:rect.top+bottom*rect.height/height};
  });
  expect(box.bottom-box.top).toBeGreaterThan(100);
  expect(box.right-box.left).toBeGreaterThan(8);
  await page.mouse.click(box.left+2,box.top+2);
  await page.waitForFunction(()=>/second|zweiten/i.test(document.querySelector("#measure-status")?.textContent??""));
  await page.mouse.click(box.left+2,box.bottom-2);
}

test("official IFC4 inch tessellation snaps to one exact 3.048 metre height",async()=>{
  const manifest=process.env.IFC_POC_TEST_MANIFEST;
  if(manifest)expect((await inventory()).sha256).toBe(manifest);
  const source=await readFile(resolve(spec.fixture));
  expect(createHash("sha256").update(source).digest("hex")).toBe(spec.sha256);
  const {origin,server}=await serveStaticSite(candidate),browser=await chromium.launch();
  try{
    const page=await browser.newPage({viewport:{width:1100,height:875},acceptDownloads:true});
    page.setDefaultTimeout(15000);
    await page.goto(origin);
    await page.locator("#language").selectOption("en");
    await page.locator("#editor").waitFor();
    await page.locator("#file").setInputFiles({name:"column-straight-rectangle-tessellation.ifc",mimeType:"application/x-ifc",buffer:source});
    await selectProduct(page,spec.product);
    await page.locator("#isolate:enabled").click();
    await page.waitForFunction(()=>document.querySelector("#status")?.textContent?.includes("Isolated"));
    await page.locator("#view-direction").selectOption("front");
    await page.locator("#fit:enabled").click();
    await page.locator("#download-preview:enabled").waitFor();
    await page.locator("#measure:enabled").click();
    await page.locator("#surface-edges").click();
    await page.locator("#measure-snap:enabled").click();
    expect(await page.locator("#measure-snap").getAttribute("aria-pressed")).toBe("true");
    await snapVerticalEdge(page);
    const status=page.locator("#measure-status");
    await page.waitForFunction(expected=>document.querySelector("#measure-status")?.textContent?.includes(expected),spec.localized.en);
    expect(await status.textContent()).not.toContain("free measurement");
    await page.locator("#language").selectOption("de");
    await page.waitForFunction(expected=>document.querySelector("#measure-status")?.textContent?.includes(expected),spec.localized.de);
    await page.locator("#measure-clear").click();
    expect(await status.textContent()).toMatch(/ersten/i);
    await page.locator("#measure").click();
    expect(await page.locator("#measure").getAttribute("aria-pressed")).toBe("false");
    expect(await exactExport(page)).toEqual(source);
  }finally{await browser.close();await closeStaticSite(server);}
},90000);
