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
    for(let i=0;i<3;i++)await page.keyboard.press("ArrowLeft");
    for(let i=0;i<2;i++)await page.keyboard.press("ArrowUp");
    await page.keyboard.press("Alt+Enter");
    const pending=surface.getByRole("status").filter({hasText:/^Editing image;/});
    await pending.waitFor({timeout:15000});await pending.waitFor({state:"hidden",timeout:90000});
    await surface.getByRole("status").filter({hasText:/^Edit applied$/}).waitFor({timeout:30000});
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("g");await surface.and(page.locator('[data-scene-utility="paintBucket"]')).waitFor({timeout:15000});
    await page.keyboard.press("Enter");
    const changed=await waitForImportedAsset(page,originalAsset,true);
    const clipped=Buffer.from(before.data);
    for(let y=16;y<21;y++)for(let x=16;x<23;x++)if(!(x===19&&y===18))clipped.set([40,120,220,255],((top+y)*before.info.width+left+x)*4);
    assert.deepEqual((await png(page)).data,clipped,"Bucket must fill the 7×5 marquee except the Alt-subtracted center pixel");
    await action(page,"undo");await waitForImportedAsset(page,originalAsset);assert.deepEqual((await png(page)).data,before.data,"Undo fill must restore exact source pixels");
    await action(page,"redo");await waitForImportedAsset(page,changed);assert.deepEqual((await png(page)).data,clipped,"Redo must restore exact subtractive selection fill");
    console.log("[KEYBOARD MARQUEE SUBTRACT] exact 34-pixel fill, Undo and Redo passed");
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
`+anchor);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[KEYBOARD MARQUEE SUBTRACT] workflow anchor and transformed syntax verified");process.exit(0);}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the React server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
await plugin({name:"keyboard-marquee-subtract",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
