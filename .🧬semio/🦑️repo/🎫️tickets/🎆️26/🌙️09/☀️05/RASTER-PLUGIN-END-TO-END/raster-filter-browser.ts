import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";
const target=join(import.meta.dir,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const anchor='  await imported.panel.click();\n  if (process.env.RASTER_CHECK_PICK_LAYERS === "1") {';
assert.equal(source.split(anchor).length,2,"Workflow insertion anchor changed");
source=source.replace(anchor,`
  await imported.panel.click();
  {
    const cases = [
      {kind:"grayscale",label:"Grayscale",amount:null},
      {kind:"contrast",label:"Contrast",amount:0.25},
      {kind:"saturation",label:"Saturation",amount:-0.5},
      {kind:"gamma",label:"Gamma",amount:2},
      {kind:"posterize",label:"Posterize",amount:4},
      {kind:"sharpen",label:"Sharpen",amount:1},
    ];
    const w=source.info.width,h=source.info.height;
    const clamp=(n:number)=>Math.max(0,Math.min(255,Math.round(n)));
    for(const entry of cases){
      await page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first().click();
      const filter=page.getByRole("combobox",{name:"Filter",exact:true}).filter({visible:true}).first();
      if(await filter.evaluate(node=>node.tagName==="SELECT")) await filter.selectOption(entry.kind);
      else {await filter.click();await page.getByRole("option",{name:entry.label,exact:true}).click();}
      if(entry.amount!==null){const input=page.locator('input[id$=".filter-amount.input"]:visible').first();const bounds=entry.kind==="gamma"?[0.01,10]:entry.kind==="posterize"?[2,256]:entry.kind==="sharpen"?[0,5]:[-1,1];await page.waitForFunction(({bounds})=>{const el=document.querySelector<HTMLInputElement>('input[id$=".filter-amount.input"]');return !!el&&Number(el.min)===bounds[0]&&Number(el.max)===bounds[1]}, {bounds});await input.fill(String(entry.amount));await input.press("Tab");await page.waitForFunction(({amount})=>{const el=document.querySelector<HTMLInputElement>('input[id$=".filter-amount.input"]');return !!el&&Number(el.value)===amount&&!document.body.textContent?.includes("This edit could not be applied")},{amount:entry.amount});}
      await page.getByRole("button",{name:"Apply Filter",exact:true}).filter({visible:true}).first().press("Enter");
      await waitForImportedAsset(page,originalAsset,true);
      const changedAsset=await importedAsset(page);
      await page.getByRole("button",{name:"Inspection",exact:true,pressed:true}).click();
      const expected=Buffer.from(before.data);
      for(let y=0;y<h;y++)for(let x=0;x<w;x++){
        const i=(y*w+x)*4, out=((top+y)*before.info.width+left+x)*4;
        const rgb=[source.data[i]!,source.data[i+1]!,source.data[i+2]!];
        const luma=.2126*rgb[0]!+.7152*rgb[1]!+.0722*rgb[2]!;
        for(let c=0;c<3;c++){
          const v=rgb[c]!;
          let result=v;
          if(entry.kind==="grayscale")result=luma;
          if(entry.kind==="contrast")result=(v-127.5)*Math.pow(2,entry.amount!*4)+127.5;
          if(entry.kind==="saturation")result=luma+(v-luma)*(entry.amount!+1);
          if(entry.kind==="gamma")result=255*Math.pow(v/255,1/entry.amount!);
          if(entry.kind==="posterize")result=Math.round(v/255*(entry.amount!-1))*255/(entry.amount!-1);
          if(entry.kind==="sharpen"){
            let alpha=0,sum=0;
            for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++){
              const sx=Math.max(0,Math.min(w-1,x+dx)),sy=Math.max(0,Math.min(h-1,y+dy));
              const n=(sy*w+sx)*4,a=source.data[n+3]!;alpha+=a;sum+=source.data[n+c]!*a;
            }
            result=v+entry.amount!*(v-(alpha?sum/alpha:0));
          }
          expected[out+c]=clamp(result);
        }
      }
      assert(!expected.equals(before.data),entry.label+" fixture must change pixels");
      assert.deepEqual((await png(page)).data,expected,entry.label+" exact full-frame output");
      await action(page,"undo");await waitForImportedAsset(page,originalAsset);
      assert.deepEqual((await png(page)).data,before.data,entry.label+" Undo");
      await action(page,"redo");await waitForImportedAsset(page,changedAsset);
      assert.deepEqual((await png(page)).data,expected,entry.label+" Redo");
      await action(page,"undo");await waitForImportedAsset(page,originalAsset);
      assert.deepEqual((await png(page)).data,before.data,entry.label+" reset");
      console.log("[STAGE] Filter exact frame and Undo/Redo passed",entry);
    }
    assert.deepEqual(errors,[]);
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
  if (process.env.RASTER_CHECK_PICK_LAYERS === "1") {`);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[FILTERS] anchors and syntax verified");process.exit(0)}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the managed React address");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
process.env.RASTER_RESIZE_ASYMMETRIC="1";
await plugin({name:"raster-filter-acceptance",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}))}});
await import(target);
