import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const target=join(import.meta.dir,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const anchor='  console.log("[STAGE] independent PNG pixel oracle passed");';
assert.equal(source.split(anchor).length,2,"Workflow anchor changed");
source=source.replace(anchor,anchor+`
  {
    assert.deepEqual([source.info.width,source.info.height],[32,32]);
    const cleared=Buffer.alloc(before.data.length);
    assert(!cleared.equals(before.data),"The fixture must contain visible pixels");
    const {row,panel}=await artifactLayer(page,"Imported Image");
    await row.click();
    await row.and(page.getByRole("treeitem",{selected:true})).waitFor({timeout:30000});
    await panel.click();
    await page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first().click();
    await page.getByRole("button",{name:"Clear Pixels",exact:true}).filter({visible:true}).first().press("Enter");
    const clearedAsset=await waitForImportedAsset(page,originalAsset,true);
    await page.getByRole("button",{name:"Inspection",exact:true,pressed:true}).click();
    assert.deepEqual((await png(page)).data,cleared,"Clear Pixels must clear the full selected image when no pixel selection is active");
    await action(page,"undo"); await waitForImportedAsset(page,originalAsset);
    assert.deepEqual((await png(page)).data,before.data,"Undo must restore the exact original image");
    await action(page,"redo"); await waitForImportedAsset(page,clearedAsset);
    assert.deepEqual((await png(page)).data,cleared,"Redo must restore the exact transparent image");
    console.log("[CLEAR PIXELS] exact full-layer clear and Undo/Redo passed");
    await browser.close(); await rm(downloadsPath,{recursive:true,force:true}); process.exit(0);
  }
`);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[CLEAR PIXELS] workflow anchor and transformed syntax verified");process.exit(0);}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the React server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
process.env.RASTER_RESIZE_ASYMMETRIC="1";
await plugin({name:"clear-pixels-exact",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
