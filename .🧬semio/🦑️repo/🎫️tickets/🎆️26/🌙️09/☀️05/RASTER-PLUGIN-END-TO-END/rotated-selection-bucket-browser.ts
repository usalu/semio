import {plugin} from "bun";
import {readFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import assert from "node:assert/strict";
const target=join(import.meta.dir,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const anchor='  await page.mouse.click(bucketPoint.x, bucketPoint.y);\n  const filled =';
assert.equal(source.split(anchor).length,2,"Workflow anchor changed");
source=source.replace(anchor,`
  {
    assert.deepEqual([source.info.width,source.info.height],[32,32]);
    await editor.focus();await page.keyboard.press("m");await surface.and(page.locator('[data-scene-utility="selectMarquee"]')).waitFor({timeout:15000});
    for(let i=0;i<6;i++)await page.keyboard.press("Shift+ArrowRight");
    for(let i=0;i<4;i++)await page.keyboard.press("Shift+ArrowDown");
    await page.keyboard.press("Enter");await surface.getByRole("status").filter({hasText:/^Edit applied$/}).waitFor({timeout:90000});
    const layer=()=>surface.evaluate(element=>(JSON.parse(element.getAttribute("data-layers-json")??"[]") as Array<{name:string;imageKey?:string;transform?:{a:number;b:number;c:number;d:number}}>).find(v=>v.name==="Imported Image"));
    assert.equal((await layer())?.imageKey,originalAsset);
    await page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first().click();
    const rotation=page.locator('input[id$=".transformRotation.input"]:visible').first();await rotation.fill("90");await rotation.press("Tab");
    await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((v:any)=>v.name==="Imported Image"&&Math.abs(v.transform.a)<1e-8&&Math.abs(v.transform.b-1)<1e-8&&Math.abs(v.transform.c+1)<1e-8&&Math.abs(v.transform.d)<1e-8),composite,{timeout:90000});
    await page.getByRole("button",{name:"Inspection",exact:true,pressed:true}).click();
    assert.equal((await layer())?.imageKey,originalAsset,"Rotation must retain the exact source image");
    const rotated=Buffer.from(before.data);
    for(let y=0;y<32;y++)for(let x=0;x<32;x++){const from=((31-x)*32+y)*4,to=((top+y)*before.info.width+left+x)*4;rotated.set(source.data.subarray(from,from+4),to);}
    assert(!rotated.equals(before.data),"Source must expose the rotation");
    assert.deepEqual((await png(page)).data,rotated,"Rotated document must match every independent source pixel");
    for(let v=16;v<21;v++)for(let u=16;u<23;u++)assert.deepEqual([...source.data.subarray((v*32+u)*4,(v*32+u)*4+4)],[32,120,80,255],"The selected source must be uniformly connected");
    await editor.focus();await page.keyboard.press("g");await surface.and(page.locator('[data-scene-utility="paintBucket"]')).waitFor({timeout:15000});await page.keyboard.press("Enter");
    const changed=await waitForImportedAsset(page,originalAsset,true);const clipped=Buffer.from(rotated);
    for(let v=16;v<21;v++)for(let u=16;u<23;u++){const x=31-v,y=u;clipped.set([40,120,220,255],((top+y)*before.info.width+left+x)*4);}
    assert.deepEqual((await png(page)).data,clipped,"Bucket must fill exactly the 35 selected layer-local pixels at rotated document positions");
    await action(page,"undo");await waitForImportedAsset(page,originalAsset);assert.deepEqual((await png(page)).data,rotated,"Undo must restore every rotated source pixel");
    await action(page,"redo");await waitForImportedAsset(page,changed);assert.deepEqual((await png(page)).data,clipped,"Redo must restore every clipped rotated pixel");
    assert.deepEqual(errors,[]);console.log("[ROTATED SELECTION] exact rotated selection, Bucket and Undo/Redo passed");
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
`+anchor);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[ROTATED SELECTION] source anchor and syntax verified");process.exit(0)}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the React server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
process.env.RASTER_CHECK_BUCKET_REGIONS="1";
await plugin({name:"rotated-selection-bucket",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
