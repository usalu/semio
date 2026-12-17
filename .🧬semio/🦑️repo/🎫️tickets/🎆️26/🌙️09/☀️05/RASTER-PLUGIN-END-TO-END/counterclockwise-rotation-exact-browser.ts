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
    const flipped=Buffer.from(before.data);
    for(let y=0;y<source.info.height;y++) for(let x=0;x<source.info.width;x++){
      const from=(x*source.info.width+(source.info.width-1-y))*4;
      const to=((top+y)*before.info.width+left+x)*4;
      flipped.set(source.data.subarray(from,from+4),to);
    }
    assert(!flipped.equals(before.data),"The fixture must distinguish a counterclockwise rotation");
    const selectImported=async(targetPage:Page)=>{
      const {row,panel}=await artifactLayer(targetPage,"Imported Image");
      await row.click(); await row.and(targetPage.getByRole("treeitem",{selected:true})).waitFor({timeout:30000}); await panel.click();
    };
    const flip=async(targetPage:Page,previous:string)=>{
      await targetPage.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first().click();
      await targetPage.getByRole("button",{name:"Rotate 90° Counterclockwise",exact:true}).filter({visible:true}).first().press("Enter");
      const key=await waitForImportedAsset(targetPage,previous,true);
      await targetPage.getByRole("button",{name:"Inspection",exact:true,pressed:true}).click();
      return key;
    };
    await selectImported(page);
    const flippedAsset=await flip(page,originalAsset);
    assert.deepEqual((await png(page)).data,flipped,"Counterclockwise rotation must match every independently permuted source pixel");
    await action(page,"undo"); await waitForImportedAsset(page,originalAsset);
    assert.deepEqual((await png(page)).data,before.data,"Undo must restore the exact original export");
    await action(page,"redo"); await waitForImportedAsset(page,flippedAsset);
    assert.deepEqual((await png(page)).data,flipped,"Redo must restore the exact flipped export");
    console.log("[COUNTERCLOCKWISE ROTATION] exact pixels and undo/redo passed");
    await browser.close(); await rm(downloadsPath,{recursive:true,force:true}); process.exit(0);
  }
`);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[COUNTERCLOCKWISE ROTATION] workflow anchor and transformed syntax verified");process.exit(0);}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the React server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
process.env.RASTER_RESIZE_ASYMMETRIC="1";
await plugin({name:"counterclockwise-rotation-exact",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
