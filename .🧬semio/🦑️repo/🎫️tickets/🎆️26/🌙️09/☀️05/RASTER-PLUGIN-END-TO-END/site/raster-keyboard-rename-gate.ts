import assert from "node:assert/strict";
import {setTimeout as delay} from "node:timers/promises";
import type {Locator,Page} from "playwright";
import sharp from "sharp";
import fixture from "./raster-keyboard-rename.fixture.json";
import {renamePixelsV1} from "./raster-keyboard-rename-oracle.ts";

type Pixels={data:Buffer;info:{width:number;height:number;channels:number}};
type Gate={emptyExample(page:Page):Promise<void>;exportPixels(page:Page):Promise<Pixels>;menu(page:Page,group:string,label:string):Promise<void>;waitForImport(page:Page,existing:string[]):Promise<void>};
type Layer={id:string;name:string;imageKey?:string};
const composite='[data-surface-id$=":raster-composite"]', timeout=180_000;

async function tabTo(page:Page,target:Locator):Promise<void>{
 await target.waitFor({state:"visible",timeout});
 for(let n=0;n<250;n++){if(await target.evaluate(node=>document.activeElement===node))return;await page.keyboard.press("Tab");}
 throw new Error("Control is not reachable by keyboard: "+await target.getAttribute("id"));
}

/** ⌨️ Uses F2, Escape and Enter on the real layer tree and checks history. */
export async function verifyRasterKeyboardRenameV1(page:Page,gate:Gate):Promise<void>{
 const expected=await renamePixelsV1();await gate.emptyExample(page);
 const surface=page.locator(composite).first();
 const layers=async():Promise<Layer[]>=>JSON.parse(await surface.getAttribute("data-layers-json")??"[]");
 const prior=(await layers()).flatMap(layer=>layer.imageKey?[layer.imageKey]:[]);
 const [width,height]=fixture.image as [number,number], [r,g,b,a]=fixture.rgba as [number,number,number,number];
 const png=await sharp({create:{width,height,channels:4,background:{r,g,b,alpha:a/255}}}).png().toBuffer();
 const result=await page.evaluate(async({data})=>{const bytes=Uint8Array.from(atob(data),c=>c.charCodeAt(0)),h=(window as any).__h,picked=await h.pick("Import Image");return picked==="ok"?h.give(new Blob([bytes],{type:"image/png"}),"rename-fixture.png"):picked;},{data:png.toString("base64")});
 assert.match(String(result),/^fed rename-fixture\.png /);await gate.waitForImport(page,prior);
 const matches=(await layers()).filter(layer=>layer.imageKey&&!prior.includes(layer.imageKey));assert.equal(matches.length,1);
 const upper=matches[0]!;assert.equal(upper.name,fixture.steps[0]!.name);
 const waitName=async(name:string)=>{const h=await page.waitForFunction(({selector,id,name})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((layer:Layer)=>layer.id===id&&layer.name===name),{selector:composite,id:upper.id,name},{timeout,polling:250});await h.dispose();};
 const checkPixels=async()=>{const deadline=Date.now()+timeout;for(;;){const actual=await gate.exportPixels(page);assert.deepEqual([actual.info.width,actual.info.height,actual.info.channels],[...fixture.canvas,4]);if(actual.data.equals(expected))return;assert.ok(Date.now()<deadline,"Rename must preserve every pixel");await delay(250);}};
 await checkPixels();
 const artifact=page.getByRole("tab",{name:"Artifact",exact:true}).or(page.getByRole("button",{name:"Artifact",exact:true})).filter({visible:true}).first();
 const row=page.getByRole("treeitem").and(page.locator("[id="+JSON.stringify("panel:framework.panel.artifact/"+upper.id)+"]")).filter({visible:true});
 await tabTo(page,artifact);if(!await row.isVisible())await page.keyboard.press("Enter");await row.waitFor({timeout});
 const tree=row.locator('xpath=ancestor::*[@role="tree" and @aria-multiselectable="true"][1]');assert.equal(await tree.count(),1);
 const stop=tree.locator('[role="treeitem"][tabindex="0"]').first();await tabTo(page,stop);await page.keyboard.press("Home");
 for(let n=0;n<100&&!(await row.evaluate(node=>document.activeElement===node));n++)await page.keyboard.press("ArrowDown");
 assert.equal(await row.evaluate(node=>document.activeElement===node),true,"Layer must be reachable through the tree keyboard");
 if(await row.getAttribute("aria-selected")!=="true")await page.keyboard.press("Enter");
 await row.and(page.getByRole("treeitem",{selected:true})).waitFor({timeout});
 const rename=async(text:string,key:"Escape"|"Enter")=>{
  assert.equal(await row.evaluate(node=>document.activeElement===node),true,"Layer row retains keyboard focus");
  await page.keyboard.press("F2");
  const input=page.locator('[data-slot="tree-rename"]:visible');await input.waitFor({timeout});assert.equal(await input.count(),1);
  assert.ok((await input.getAttribute("aria-label"))?.includes(upper.name),"Rename field exposes its layer name");
  assert.equal(await input.evaluate(node=>document.activeElement===node),true,"Rename field receives focus");
  await page.keyboard.press("ControlOrMeta+A");await page.keyboard.type(text);await page.keyboard.press(key);
  await input.waitFor({state:"hidden",timeout});
  try {const focus=await page.waitForFunction(id=>document.activeElement?.id===id,"panel:framework.panel.artifact/"+upper.id,{timeout:15_000});await focus.dispose();}
  catch(error){console.log("Rename focus diagnostic",await page.evaluate(({id,selector})=>({active:document.activeElement?.outerHTML.slice(0,1000),row:document.getElementById(id)?.outerHTML.slice(0,1200),layers:document.querySelector(selector)?.getAttribute("data-layers-json"),trees:[...document.querySelectorAll('[role=tree]')].map(node=>node.outerHTML.slice(0,1200)),alerts:[...document.querySelectorAll('[role=alert]')].map(node=>node.textContent)}),{id:"panel:framework.panel.artifact/"+upper.id,selector:composite}));throw error;}
 };
 await rename(fixture.cancelled,"Escape");await waitName(fixture.steps[0]!.name);
 await rename(fixture.renamed,"Enter");await waitName(fixture.renamed);await checkPixels();
 await gate.menu(page,"Edit","Undo");await waitName(fixture.steps[2]!.name);await checkPixels();
 await gate.menu(page,"Edit","Redo");await waitName(fixture.steps[3]!.name);await checkPixels();
 assert.ok((await layers()).some(layer=>layer.id===upper.id&&layer.name===fixture.renamed&&layer.imageKey===upper.imageKey),"Rename and history preserve the exact layer and asset identities");
 console.log("Keyboard rename, focus, history and pixel checks passed");
}
