import assert from "node:assert/strict";
import { readFile, mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { createDriver, launchEditorPage } from "./bim-editor-driver.ts";
import { chooseBim, openFile, openWith } from "./bim-acceptance-gaps.ts";
import { sheetArrangeCropV1, sheetArrangeFixtureV1, sheetArrangeViewportV1 } from "./bim-sheet-cropped-arrange-fixture.ts";
import { sheetCroppedArrangeWitnessV1, sheetPaperMappingV1, sheetPaperPixelsV1, sheetChangedNearV1, sheetHandleArcV1, sheetHeldPointerWitnessV1, sheetPaperStillV1 } from "./bim-sheet-arrange-witness.ts";

const house = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json";
const paper = [594, 420] as const;

async function screenshotData(page: any, bytes: Buffer, target?: {x:number;y:number;pixelRatio:number}) {
  return page.evaluate(async ({ image, detector, handleArc, target }: {image:string;detector:string;handleArc:string;target?:{x:number;y:number;pixelRatio:number}}) => {
    const bitmap = await createImageBitmap(await (await fetch("data:image/png;base64," + image)).blob());
    const canvas = new OffscreenCanvas(bitmap.width, bitmap.height), ctx = canvas.getContext("2d");
    if (!ctx) throw Error("No raster witness context");
    ctx.drawImage(bitmap, 0, 0);
    const pixels = ctx.getImageData(0, 0, bitmap.width, bitmap.height).data;
    if (target) {
      const detectHandle = new Function("return (" + handleArc + ")")();
      return { width:bitmap.width, height:bitmap.height, handle:detectHandle(pixels,bitmap.width,bitmap.height,target,target.pixelRatio) };
    }
    const detect = new Function("return (" + detector + ")")();
    return { width:bitmap.width, height:bitmap.height, corners:detect(pixels,bitmap.width,bitmap.height,[594,420]) };
  }, { image:bytes.toString("base64"), detector:sheetPaperPixelsV1.toString(), handleArc:sheetHandleArcV1.toString(), target });
}


async function changedNear(page:any, before:Buffer, after:Buffer, point:{x:number;y:number}) {
  return page.evaluate(async ({ first, second, point, compare }:{first:string;second:string;point:{x:number;y:number};compare:string})=>{
    const decode=async(value:string)=>{
      const bitmap=await createImageBitmap(await(await fetch("data:image/png;base64,"+value)).blob());
      const canvas=new OffscreenCanvas(bitmap.width,bitmap.height),ctx=canvas.getContext("2d");
      if(!ctx)throw Error("No held raster context");
      ctx.drawImage(bitmap,0,0);
      return {width:bitmap.width,height:bitmap.height,pixels:ctx.getImageData(0,0,bitmap.width,bitmap.height).data};
    };
    const [a,b]=await Promise.all([decode(first),decode(second)]);
    if(a.width!==b.width||a.height!==b.height)throw Error("Sheet dimensions changed during drag");
    const count=new Function("return ("+compare+")")();
    return count(a.pixels,b.pixels,a.width,a.height,point,12);
  },{first:before.toString("base64"),second:after.toString("base64"),point,compare:sheetChangedNearV1.toString()});
}


async function startSheetPointerWitness(surface:any) {
  await surface.evaluate((element:HTMLElement)=>{
    const state:{events:any[];overflow:boolean;stop?:()=>void}={events:[],overflow:false};
    const track=(event:PointerEvent)=>{
      const kind=event.type.slice("pointer".length);
      if (!state.events.length && kind!=="down") return;
      if(state.events.length>=64){state.overflow=true;return}
      state.events.push({kind,pointer:event.pointerId,buttons:event.buttons,trusted:event.isTrusted,onSheet:event.target instanceof Node && element.contains(event.target)});
    };
    for(const name of ["pointerdown","pointermove","pointerup","pointercancel"])document.addEventListener(name,track,true);
    state.stop=()=>{for(const name of ["pointerdown","pointermove","pointerup","pointercancel"])document.removeEventListener(name,track,true)};
    (window as any).__sheetPointerWitness=state;
  });
}
async function readSheetPointerWitness(page:any) {
  return page.evaluate(()=>{
    const state=(window as any).__sheetPointerWitness;
    if(!state || state.overflow)throw Error("Missing bounded Sheet pointer witness");
    return state.events;
  });
}
async function stopSheetPointerWitness(page:any) {
  await page.evaluate(()=>{const state=(window as any).__sheetPointerWitness;state?.stop?.();delete (window as any).__sheetPointerWitness});
}

/** 🖼️ Runs a cropped viewport scale-handle drag against the exact rendered Sheet and persisted model. */
export async function sheetCroppedArrangeBrowserV1(origin: string, output: string, component: string, sourceRoot: string) {
  assert.match(component, /^[a-f0-9]{64}$/u);
  const input = JSON.parse((await readFile(join(sourceRoot, house))).toString("utf8"));
  const fixture = sheetArrangeFixtureV1(input), results = [];
  for (const language of ["en", "de"] as const) {
    const folder=join(output,language); await mkdir(folder);
    const { browser, page, errors }=await launchEditorPage(language);
    try {
      const driver=createDriver(page,origin,folder,language);
      const path=join(folder,"sheet-arrange.json"); await writeFile(path, JSON.stringify(fixture), {flag:"wx"});
      await driver.boot();
      const dialog=openWith(driver);
      await openFile(driver,path);
      if (await dialog.waitFor({state:"visible",timeout:8000}).then(()=>true,()=>false)) {
        await chooseBim(driver,dialog); await dialog.waitFor({state:"hidden",timeout:10000});
      }
      const walls=Object.keys(fixture.walls).length, deadline=Date.now()+120000;
      while ((await driver.counts()).wall !== walls && Date.now()<deadline) await driver.settle(500);
      assert.equal((await driver.counts()).wall,walls,"The fixture did not open");
      const read=async(name:string)=>JSON.parse((await driver.download(name,()=>driver.action("plan","exportModel",{format:"json"}))).toString("utf8"));
      const before=await read("arrange-before.json"), row=before.viewports?.[sheetArrangeViewportV1];
      assert.ok(row && Object.keys(before.viewports).length===1 && row.scale===100, "Unexpected mounted viewport");
      assert.deepEqual(row.crop,sheetArrangeCropV1);
      const expectedPosition=fixture.viewports[sheetArrangeViewportV1].position;
      assert.ok(row.position && Math.abs(row.position.x-expectedPosition.x)<1e-6 && Math.abs(row.position.y-expectedPosition.y)<1e-6 && !row.table,"Mounted viewport placement differs from the fixture");
      assert.equal(row.sheet,"sh-plans"); assert.equal(row.view,"v-plan-st-ground");
      const view=before.views?.["v-plan-st-ground"];
      assert.ok(view && !view.colour_fill && !view.symbol_legend && !view.template && !view.detail_of,"Mounted view gained a legend or inherited view");
      const note=before.text_notes?.["note-g-site"];
      assert.deepEqual(note,fixture.text_notes["note-g-site"],"Mounted annotation differs from the fixture");
      await driver.show("sheet");
      const surface=driver.surface("sheet"), box=await surface.boundingBox();
      assert.ok(box && box.width>0 && box.height>0,"No mounted Sheet surface");
      const reference=await surface.screenshot(), raster=await screenshotData(page,reference);
      assert.ok(raster.corners && raster.width && raster.height,"No observed paper corners");
      const pixelRatio=raster.width/box.width;
      assert.ok(Math.abs(pixelRatio-raster.height/box.height)<0.02,"Nonuniform Sheet raster scaling");
      const corners=raster.corners.map((point:{x:number;y:number})=>({x:box.x+point.x*box.width/raster.width,y:box.y+point.y*box.height/raster.height}));
      const map=sheetPaperMappingV1(corners,paper,{left:box.x,top:box.y,right:box.x+box.width,bottom:box.y+box.height});
      const width=(row.crop.max.x-row.crop.min.x)*1000/row.scale, height=(row.crop.max.y-row.crop.min.y)*1000/row.scale;
      const inside=map.project({x:row.position.x+width*0.5,y:row.position.y+height*0.5});
      await driver.press("v"); await driver.click([inside.x,inside.y]); await driver.settle(1200);
      const selected=surface.locator('[data-outline-target][aria-selected="true"]');
      const ids:string[]=await selected.evaluateAll((nodes:HTMLElement[])=>nodes.map(node=>node.getAttribute("data-outline-target") ?? ""));
      assert.deepEqual(ids,[sheetArrangeViewportV1],"Exact viewport selection is not exposed");
      const handle=map.project({x:row.position.x+width,y:row.position.y+height});
      const painted=await surface.screenshot(), hit=await screenshotData(page,painted,{x:(handle.x-box.x)*raster.width/box.width,y:(handle.y-box.y)*raster.height/box.height,pixelRatio});
      assert.ok(hit.handle,"Expected the outward painted scale-handle arc at the independently mapped crop corner");
      const end=map.project({x:row.position.x+width*0.8,y:row.position.y+height});
      const expectedCorner=map.project({x:row.position.x+width*0.8,y:row.position.y+height*0.8});
      let previewChanged=false;
      await startSheetPointerWitness(surface);
      try {
        await driver.drag([handle.x,handle.y],[end.x,end.y],async()=>{
          await driver.settle(800);
          sheetHeldPointerWitnessV1(await readSheetPointerWitness(page));
          const held=await surface.screenshot(), heldRaster=await screenshotData(page,held);
          assert.ok(heldRaster.corners && heldRaster.width===raster.width && heldRaster.height===raster.height,"Sheet raster changed dimensions");
          sheetPaperStillV1(raster.corners,heldRaster.corners);
          const changed=await changedNear(page,painted,held,{x:(expectedCorner.x-box.x)*raster.width/box.width,y:(expectedCorner.y-box.y)*raster.height/box.height});
          previewChanged=changed>=4;
          assert.ok(previewChanged,"No held preview change at the predicted scaled frame corner");
          await page.screenshot({path:join(folder,"sheet-arrange-held.png")});
        });
      } finally { await stopSheetPointerWitness(page); }
      const after=await read("arrange-after.json");
      await driver.reload();
      const reopened=await read("arrange-reopened.json");
      assert.deepEqual(after.text_notes?.["note-g-site"],note,"Arrange changed the annotation");
      assert.deepEqual(reopened.text_notes?.["note-g-site"],note,"Reopen changed the annotation");
      const witness=sheetCroppedArrangeWitnessV1(before,after,reopened,sheetArrangeViewportV1,ids);
      assert.equal(witness.afterScale,125,"The 20% handle drag did not produce the expected 1:125 scale");
      assert.deepEqual(errors,[],"Sheet Arrange browser reported page errors");
      results.push({language,viewport:sheetArrangeViewportV1,beforeScale:100,afterScale:125,previewChanged:true});
    } finally { await browser.close(); }
  }
  await writeFile(join(output,"sheet-cropped-arrange-result.json"),JSON.stringify({component,results},null,2)+"\n",{flag:"wx"});
}

if (import.meta.main) {
  const { BIM_SMOKE_URL:origin, BIM_SMOKE_OUTPUT_DIR:output, BIM_SMOKE_COMPONENT_SHA256:component, BIM_SOURCE_ROOT:sourceRoot }=process.env;
  assert.ok(origin && output && component && sourceRoot && process.env.BIM_COMPACT_SITE==="1","Expected a sealed candidate and source root");
  await sheetCroppedArrangeBrowserV1(origin,output,component,sourceRoot);
}
