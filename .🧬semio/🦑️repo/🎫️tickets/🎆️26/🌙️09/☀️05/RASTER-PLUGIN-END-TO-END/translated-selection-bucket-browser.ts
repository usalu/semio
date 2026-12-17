import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const target=join(import.meta.dir,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const anchor='  await page.mouse.click(bucketPoint.x, bucketPoint.y);\n  const filled =';
assert.equal(source.split(anchor).length,2,"Workflow anchor changed");
source=source.replace(anchor,`
  {
    assert.deepEqual([source.info.width,source.info.height],[32,32]);
    await editor.focus();await page.keyboard.press("m");
    await surface.and(page.locator('[data-scene-utility="selectMarquee"]')).waitFor({timeout:15000});
    for(let i=0;i<6;i++)await page.keyboard.press("Shift+ArrowRight");
    for(let i=0;i<4;i++)await page.keyboard.press("Shift+ArrowDown");
    await page.keyboard.press("Enter");
    await surface.getByRole("status").filter({hasText:/^Edit applied$/}).waitFor({timeout:90000});
    const layer=()=>surface.evaluate(element=>(JSON.parse(element.getAttribute("data-layers-json")??"[]") as Array<{name:string;imageKey?:string;transform?:{x?:number}}>).find(v=>v.name==="Imported Image"));
    const original=await layer();assert.equal(original?.imageKey,originalAsset);const initialX=original?.transform?.x??0;
    await page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first().click();
    const x=page.locator('input[id$=".transformX.input"]:visible').first();await x.fill(String(initialX+13));await x.press("Tab");
    await page.waitForFunction(({selector,value})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((v:{name:string;transform?:{x?:number}})=>v.name==="Imported Image"&&Math.abs((v.transform?.x??0)-value)<1e-8),{selector:composite,value:initialX+13},{timeout:90000});
    await page.getByRole("button",{name:"Inspection",exact:true,pressed:true}).click();
    const shifted=Buffer.alloc(before.data.length);
    for(let y=0;y<source.info.height;y++)source.data.copy(shifted,((top+y)*before.info.width+left+13)*4,y*source.info.width*4,(y+1)*source.info.width*4);
    assert.deepEqual((await png(page)).data,shifted,"Translation must retain and place every original pixel");
    await editor.focus();await page.keyboard.press("g");await surface.and(page.locator('[data-scene-utility="paintBucket"]')).waitFor({timeout:15000});await page.keyboard.press("Enter");
    const changed=await waitForImportedAsset(page,originalAsset,true);
    const clipped=Buffer.from(shifted);
    for(let y=top+16;y<top+21;y++)for(let x=left+13+16;x<left+13+23;x++)clipped.set([40,120,220,255],(y*before.info.width+x)*4);
    assert.deepEqual((await png(page)).data,clipped,"Bucket must fill exactly the translated 7×5 layer-local selection");
    await action(page,"undo");await waitForImportedAsset(page,originalAsset);assert.deepEqual((await png(page)).data,shifted,"Undo fill must restore the exact translated image");
    await action(page,"redo");await waitForImportedAsset(page,changed);assert.deepEqual((await png(page)).data,clipped,"Redo fill must restore the exact clipped image");
    console.log("[TRANSLATED SELECTION] full-image local selection, Bucket, Undo/Redo passed");
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
`+anchor);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[TRANSLATED SELECTION] workflow anchor and transformed syntax verified");process.exit(0);}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the React server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
await plugin({name:"translated-selection-bucket",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
