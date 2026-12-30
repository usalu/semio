import assert from "node:assert/strict";
import sharp from "sharp";
import type { Page } from "playwright";
import { artifactLayer } from "../🔬️raster-check-driver.ts";
import fixture from "./raster-wand.fixture.json" with { type: "json" };

type Pixels = { data: Buffer; info: { width: number; height: number; channels: number } };
type Gate = { emptyExample(page: Page): Promise<void>; exportPixels(page: Page): Promise<Pixels>; waitForImport(page: Page, existing: string[]): Promise<void> };
const composite = '[data-surface-id$=":raster-composite"]';
const timeout = 180_000 * Number(process.env.RASTER_PROOF_TIME_SCALE ?? 1);

/** 🎨️ Encodes the neutral disconnected islands with an independent PNG encoder. */
export async function wandInput(): Promise<Buffer> {
  const { width, height }=fixture.image, data=Buffer.alloc(width*height*4);
  for(let y=0;y<height;y++)for(let x=0;x<width;x++){
    const inside=fixture.islands.some(rect=>x>=rect.left&&x<rect.left+rect.width&&y>=rect.top&&y<rect.top+rect.height);
    data.set(inside?fixture.match:fixture.background,(y*width+x)*4);
  }
  return sharp(data,{raw:{width,height,channels:4}}).png().toBuffer();
}

/** 🧮️ Uses independent image compositing to remove exactly one or both color islands. */
export async function wandOracle(before: Pixels, contiguous: boolean): Promise<Buffer> {
  const { width,height,channels }=before.info;
  assert.deepEqual([width,height,channels],[fixture.canvas.width,fixture.canvas.height,4]);
  const left=(width-fixture.image.width)/2,top=(height-fixture.image.height)/2;
  const overlays=fixture.islands.slice(0,contiguous?1:2).map(rect=>({
    input:{create:{width:rect.width,height:rect.height,channels:4 as const,background:{r:255,g:255,b:255,alpha:1}}},
    left:left+rect.left,top:top+rect.top,blend:"dest-out" as const
  }));
  return sharp(before.data,{raw:{width,height,channels:4}}).composite(overlays).raw().toBuffer();
}

/** 🪄️ Trusted wand clicks select connected pixels or every matching island, proven by the exported result. */
export async function verifyRasterWand(page: Page, gate: Gate): Promise<void> {
  await gate.emptyExample(page);
  const surface=page.locator(composite).first();
  const keys=async():Promise<string[]> => (JSON.parse(await surface.getAttribute("data-layers-json")??"[]") as {imageKey?:string}[]).flatMap(row=>row.imageKey?[row.imageKey]:[]);
  const initial=await keys(), chooser=page.waitForEvent("filechooser",{timeout});
  await page.locator("[role=menubar] button").filter({hasText:/^File$/}).first().click();
  await page.locator("[role=menu] [role^=menuitem]").filter({hasText:/^\d?Import Image…?$/}).first().click();
  await (await chooser).setFiles({name:"wand-islands.png",mimeType:"image/png",buffer:await wandInput()});
  await gate.waitForImport(page,initial);
  const imported=await artifactLayer(page,"Imported Image");
  await imported.row.press("Enter");await imported.row.and(page.getByRole("treeitem",{selected:true})).waitFor({timeout});await imported.panel.click();
  const before=await gate.exportPixels(page);
  const crop=await sharp(before.data,{raw:before.info}).extract({left:(fixture.canvas.width-fixture.image.width)/2,top:(fixture.canvas.height-fixture.image.height)/2,...fixture.image}).png().toBuffer();
  const decoded=await sharp(crop).ensureAlpha().raw().toBuffer(), original=await sharp(await wandInput()).ensureAlpha().raw().toBuffer();
  assert.deepEqual(decoded,original,"The published imported pixels must match the independent fixture");
  const editor=surface.getByRole("application",{name:"Image editor",exact:true});
  await editor.focus();await page.keyboard.press("w");
  await surface.and(page.locator('[data-scene-utility="selectWand"]:not([data-tool-transition])')).waitFor({timeout});
  const toggle=page.getByRole("button",{name:"Contiguous",exact:true}).filter({visible:true});
  await toggle.waitFor({timeout});
  const sampleAll=page.getByRole("button",{name:"Sample all layers",exact:true}).filter({visible:true});
  await sampleAll.waitFor({timeout});
  if(await sampleAll.getAttribute("aria-pressed")!=="false")await sampleAll.click();
  await sampleAll.and(page.locator('[aria-pressed="false"]')).waitFor({timeout});
  for(const contiguous of [true,false]){
    const wanted=String(contiguous), opposite=String(!contiguous);
    if(await toggle.getAttribute("aria-pressed")===wanted){await toggle.click();await toggle.and(page.locator('[aria-pressed="'+opposite+'"]')).waitFor({timeout});}
    await toggle.evaluate(element=>element.addEventListener("pointerdown",event=>element.setAttribute("data-wand-test-trusted",String(event.isTrusted)),{once:true}));
    await toggle.click();
    assert.equal(await toggle.getAttribute("data-wand-test-trusted"),"true","The wand setting must receive a trusted control click");
    await toggle.and(page.locator('[aria-pressed="'+wanted+'"]')).waitFor({timeout});
    await editor.and(page.locator('[data-pixel-selection="ready"]')).waitFor({state:"hidden",timeout});
    const box=await editor.boundingBox();assert.ok(box&&box.width>0&&box.height>0);
    assert.deepEqual([fixture.seed.x,fixture.seed.y],[fixture.image.width/2,fixture.image.height/2]);
    const point={x:box.x+box.width/2,y:box.y+box.height/2};
    assert.ok(await editor.evaluate((node,p)=>node===document.elementFromPoint(p.x,p.y),point),"The trusted seed must reach the image editor");
    const witness=await page.evaluateHandle(()=>{const hits:boolean[]=[];const listener=(event:PointerEvent)=>hits.push(event.isTrusted);document.addEventListener("pointerdown",listener,true);return{hits,stop:()=>document.removeEventListener("pointerdown",listener,true)};});
    try { await page.mouse.click(point.x,point.y);assert.deepEqual(await witness.evaluate(v=>v.hits),[true]); }
    finally {await witness.evaluate(v=>v.stop());await witness.dispose();}
    await editor.and(page.locator('[data-pixel-selection="ready"]')).waitFor({timeout});
    const oldKeys=await keys();await editor.focus();await page.keyboard.press("Delete");await gate.waitForImport(page,oldKeys);
    const after=await gate.exportPixels(page);assert.deepEqual(after.info,before.info);
    assert.deepEqual(after.data,await wandOracle(before,contiguous),contiguous?"Contiguous wand must clear only the seed island":"Global wand must clear both matching islands");
    if(contiguous){
      const changed=await keys();await editor.focus();await page.keyboard.press("ControlOrMeta+z");await gate.waitForImport(page,changed);
      assert.deepEqual((await gate.exportPixels(page)).data,before.data,"Undo must restore the exact original");
      await editor.focus();await page.keyboard.press("ControlOrMeta+d");
    }
  }
}
