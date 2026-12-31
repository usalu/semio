import assert from "node:assert/strict";
import sharp from "sharp";
import type {Page} from "playwright";
import {artifactLayer} from "../🔬️raster-check-driver.ts";
import {exportPixels,waitForImport} from "./raster-release-browser.ts";
import {touchRetouchInput,touchRetouchOracle} from "./touch-retouch-oracle.ts";
import fixture from "./touch-retouch.fixture.json" with {type:"json"};

const composite='[data-surface-id$=":raster-composite"]';

/** 📱 Checks an exact one-pixel clone with trusted touch on the live source-picker UI. */
export async function verifyTouchRetouch(page:Page,timeout:number):Promise<void>{
  const surface=page.locator(composite).first();
  const keys=async():Promise<string[]> => (JSON.parse(await surface.getAttribute("data-layers-json")??"[]") as {imageKey?:string}[]).flatMap(row=>row.imageKey?[row.imageKey]:[]);
  const openMenu=async(name:"File"|"Edit")=>{
    const menu=page.getByRole("button",{name:"Menu",exact:true}).filter({visible:true}).first();
    await menu.waitFor({timeout});if(await menu.getAttribute("aria-expanded")!=="true")await menu.tap({timeout});
    const item=page.getByRole("menuitem",{name,exact:true}).filter({visible:true}).first();
    await item.waitFor({timeout});if(await item.getAttribute("aria-expanded")!=="true")await item.tap({timeout});
    await item.and(page.locator('[aria-expanded="true"]')).waitFor({timeout});
  };
  const openFileMenu=()=>openMenu("File");
  const original=await keys(),chooser=page.waitForEvent("filechooser",{timeout});
  await openFileMenu();
  await page.getByRole("menu").getByRole("menuitem",{name:/\bImport Image\b/u}).first().click({timeout});
  await (await chooser).setFiles({name:"touch-clone.png",mimeType:"image/png",buffer:await touchRetouchInput()});
  await waitForImport(page,original);
  const imported=await artifactLayer(page,"Imported Image");await imported.row.press("Enter");
  await imported.row.and(page.getByRole("treeitem",{selected:true})).waitFor({timeout});await imported.panel.press("Enter");
  const before=await exportPixels(page,openFileMenu);
  assert.deepEqual([before.info.width,before.info.height,before.info.channels],[fixture.canvas.width,fixture.canvas.height,4]);
  const extracted=await sharp(before.data,{raw:before.info}).extract({left:(fixture.canvas.width-fixture.image.width)/2,top:(fixture.canvas.height-fixture.image.height)/2,...fixture.image}).raw().toBuffer();
  assert.deepEqual(extracted,await sharp(await touchRetouchInput()).ensureAlpha().raw().toBuffer(),"The published imported pixels must match the source fixture");
  const expected=await touchRetouchOracle(before),editor=surface.getByRole("application",{name:"Image editor",exact:true});
  await editor.focus();if(await surface.getAttribute("data-scene-utility")!=="retouchClone")await page.keyboard.press("s");
  await surface.and(page.locator('[data-scene-utility="retouchClone"]:not([data-tool-transition])')).waitFor({timeout});
  const setSlider=async(name:string,key:string,value:string)=>{const slider=page.getByRole("slider",{name,exact:true}).filter({visible:true}).first();await slider.waitFor({timeout});await slider.press(key);await slider.and(page.locator('[aria-valuenow="'+value+'"]')).waitFor({timeout});};
  await setSlider("Size","Home",String(fixture.brushSize));await setSlider("Strength","End",String(fixture.strength));await setSlider("Hardness","End","1");
  const button=surface.getByRole("button",{name:"Choose source point",exact:true});await button.waitFor({timeout});
  await button.evaluate(node=>node.addEventListener("pointerdown",event=>node.setAttribute("data-touch-test-trusted",String(event.isTrusted&&event.pointerType==="touch")),{once:true}));
  await button.tap();assert.equal(await button.getAttribute("data-touch-test-trusted"),"true","The source control must receive a trusted touch");
  await button.and(page.locator('[aria-pressed="true"]')).waitFor({timeout});
  const group=surface.locator('[data-source-cursor]').locator("..");
  await page.waitForFunction(()=>{const node=document.querySelector('[data-surface-id$=":raster-composite"] [data-source-cursor]')?.parentElement as unknown as SVGGraphicsElement|null;return !!node?.getAttribute("transform")&&!!node.getScreenCTM();},undefined,{timeout});
  const tap=async(point:{x:number;y:number})=>{
    const screen=await group.evaluate((node,p)=>{const matrix=(node as unknown as SVGGraphicsElement).getScreenCTM();if(!matrix)throw Error("No painted layer transform");const at=new DOMPoint(p.x+0.5,p.y+0.5).matrixTransform(matrix);return {x:at.x,y:at.y};},point);
    assert.ok(await editor.evaluate((node,p)=>node===document.elementFromPoint(p.x,p.y),screen),"The mapped touch must reach the image editor");
    const events=await page.evaluateHandle(()=>{const hits:{trusted:boolean;kind:string;x:number;y:number}[]=[];const listener=(event:PointerEvent)=>{if(event.type!=="pointerdown")return;const group=document.querySelector('[data-surface-id$=":raster-composite"] [data-source-cursor]')?.parentElement as unknown as SVGGraphicsElement|null;const inverse=group?.getScreenCTM()?.inverse();if(!inverse)throw Error("No layer transform on touch");const p=new DOMPoint(event.clientX,event.clientY).matrixTransform(inverse);hits.push({trusted:event.isTrusted,kind:event.pointerType,x:p.x,y:p.y});};document.addEventListener("pointerdown",listener,true);return{hits,stop:()=>document.removeEventListener("pointerdown",listener,true)};});
    try{await page.touchscreen.tap(screen.x,screen.y);const found=await events.evaluate(value=>value.hits);assert.equal(found.length,1);assert.equal(found[0]!.trusted,true);assert.equal(found[0]!.kind,"touch");assert.ok(Math.abs(found[0]!.x-point.x-0.5)<0.1&&Math.abs(found[0]!.y-point.y-0.5)<0.1,"Trusted touch must land at the intended layer pixel center");}
    finally{await events.evaluate(value=>value.stop());await events.dispose();}
  };
  await tap(fixture.source);await button.and(page.locator('[aria-pressed="false"]')).waitFor({timeout});
  await surface.getByRole("status").filter({hasText:/^Source point set$/u}).waitFor({state:"attached",timeout});
  const previous=await keys();await tap(fixture.destination);await waitForImport(page,previous);
  const clonedKeys = await keys();
  const after = await exportPixels(page, openFileMenu);
  assert.deepEqual(after.info, before.info);
  assert.deepEqual(after.data, expected, "A single trusted touch clone must copy exactly the selected source pixel");

  const moveHistory = async (name: "Undo" | "Redo", imageKeys: string[], pixels: Buffer) => {
    await openMenu("Edit");
    const action = page.getByRole("menu").getByRole("menuitem", { name: new RegExp(`^${name}\\b`, "u") }).filter({ visible: true }).first();
    await action.tap({ timeout });
    const published = await page.waitForFunction(({ selector, expectedKeys }) => {
      const layers = JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json") ?? "null") as { imageKey?: string }[] | null;
      const actual = layers?.flatMap(layer => layer.imageKey ? [layer.imageKey] : []);
      return actual?.length === expectedKeys.length && actual.every((key, index) => key === expectedKeys[index]);
    }, { selector: composite, expectedKeys: imageKeys }, { timeout });
    await published.dispose();
    const restored = await exportPixels(page, openFileMenu);
    assert.deepEqual(restored.info, before.info);
    assert.deepEqual(restored.data, pixels, `Touch ${name} must restore the exact image`);
  };
  await moveHistory("Undo", previous, before.data);
  await moveHistory("Redo", clonedKeys, expected);
  console.log("Passed trusted touch clone and exact touch-menu Undo/Redo");
}
