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
      const from=(y*source.info.width+(source.info.width-1-x))*4;
      const to=((top+y)*before.info.width+left+x)*4;
      flipped.set(source.data.subarray(from,from+4),to);
    }
    assert(!flipped.equals(before.data),"The fixture must distinguish a horizontal flip");
    const selectImported=async(targetPage:Page)=>{
      const {row,panel}=await artifactLayer(targetPage,"Imported Image");
      await row.click(); await row.and(targetPage.getByRole("treeitem",{selected:true})).waitFor({timeout:30000}); await panel.click();
    };
    const flip=async(targetPage:Page,previous:string)=>{
      await targetPage.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first().click();
      await targetPage.getByRole("button",{name:"Flip Horizontally",exact:true}).filter({visible:true}).first().press("Enter");
      const key=await waitForImportedAsset(targetPage,previous,true);
      await targetPage.getByRole("button",{name:"Inspection",exact:true,pressed:true}).click();
      return key;
    };
    await selectImported(page);
    const flippedAsset=await flip(page,originalAsset);
    assert.deepEqual((await png(page)).data,flipped,"Horizontal flip must match every independently permuted source pixel");
    await action(page,"undo"); await waitForImportedAsset(page,originalAsset);
    assert.deepEqual((await png(page)).data,before.data,"Undo must restore the exact original export");
    await action(page,"redo"); await waitForImportedAsset(page,flippedAsset);
    assert.deepEqual((await png(page)).data,flipped,"Redo must restore the exact flipped export");
    const archive=await downloadAction(page,EXPORT_ARTIFACT_DOCUMENT_ACTION_ID);
    assert.match(archive.name,/\.semio-archive$/); assert(decodeDocumentArchiveBytes(archive.bytes));
    const fresh=await (await browser.newContext(options)).newPage();
    fresh.on("pageerror",error=>errors.push(error.message)); await recordBrowserDiagnostics(fresh); await boot(fresh);
    const [chooser]=await Promise.all([fresh.waitForEvent("filechooser"),action(fresh,IMPORT_ARTIFACT_DOCUMENT_ACTION_ID)]);
    await chooser.setFiles({name:archive.name,mimeType:"application/octet-stream",buffer:archive.bytes});
    await fresh.locator('[data-notice-code="shell.documentTransfer.imported"]').waitFor({timeout:90000,state:"attached"});
    await waitForImportedAsset(fresh,flippedAsset);
    assert.deepEqual((await png(fresh)).data,flipped,"Fresh archive reopen must preserve the exact flipped image");
    await selectImported(fresh); const reflippedAsset=await flip(fresh,flippedAsset);
    assert.deepEqual((await png(fresh)).data,before.data,"The reopened archive must remain editable and flip back exactly");
    await action(fresh,"undo"); await waitForImportedAsset(fresh,flippedAsset);
    assert.deepEqual((await png(fresh)).data,flipped,"Undo in the reopened document must restore the flipped image");
    assert.notEqual(reflippedAsset,flippedAsset);
    console.log("[HORIZONTAL FLIP] exact pixels, undo/redo and editable archive reopen passed");
    await fresh.context().close(); await browser.close(); await rm(downloadsPath,{recursive:true,force:true}); process.exit(0);
  }
`);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[HORIZONTAL FLIP] workflow anchor and transformed syntax verified");process.exit(0);}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the React server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
process.env.RASTER_RESIZE_ASYMMETRIC="1";
await plugin({name:"horizontal-flip-exact",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
