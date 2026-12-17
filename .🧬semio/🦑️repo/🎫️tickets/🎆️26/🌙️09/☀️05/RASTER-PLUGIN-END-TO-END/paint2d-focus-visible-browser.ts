import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";
import { chromium } from "playwright";
import { dismissIntroduction, seatLocale } from "@semio-tech/framework-os-dev/testing/program-matrix";

const address=process.argv[2], expected=process.argv[3]??"visible";
if(address==="--check"){assert(["visible","absent"].includes(expected));console.log("[FOCUS] fixture parsed");process.exit(0);}
assert(address&&!address.startsWith("--"),"Pass the normal React Raster URL");
assert(["visible","absent"].includes(expected),"Expected visible or absent");
const generated=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated");
mkdirSync(generated,{recursive:true});
const browser=await chromium.launch({headless:false,args:["--enable-unsafe-webgpu","--ignore-gpu-blocklist"]});
try{
 const page=await browser.newPage({viewport:{width:1600,height:1050},deviceScaleFactor:1,locale:"en-US"});
 const response=await page.goto(address,{waitUntil:"domcontentloaded"});assert(response?.ok());
 await page.waitForFunction(()=>document.querySelector("[data-semio-os-ready],[data-semio-os-error]"),null,{timeout:180000});
 assert.equal(await page.locator("[data-semio-os-error]").count(),0);
 await dismissIntroduction(page);await seatLocale(page,"en");
 const surface=page.locator('[data-surface-id$=":raster-composite"]').first();
 const editor=surface.getByRole("application",{name:"Image editor",exact:true});
 await editor.waitFor({state:"visible",timeout:30000});
 await editor.focus();await page.keyboard.press("b");
 await surface.locator("[data-scene-utility=paintBrush]").or(surface.and(page.locator("[data-scene-utility=paintBrush]"))).first().waitFor({timeout:15000});
 const state=()=>editor.evaluate(element=>{const style=getComputedStyle(element);return {active:document.activeElement===element,visible:element.matches(":focus-visible"),outlineStyle:style.outlineStyle,outlineWidth:style.outlineWidth,shadow:style.boxShadow};});
 const settled=async()=>{await page.evaluate(()=>new Promise<void>(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve()))));await page.waitForFunction(()=>!document.querySelector("[data-shared-border-root][data-shared-border-pending]"),null,{timeout:15000});};
 const initial=await state();assert.equal(initial.active,true,"Brush keyboard setup focuses editor");
 await page.keyboard.press("Tab");
 assert.equal((await state()).active,false,"Tab leaves editor");
 await settled();
 const box=await editor.boundingBox();assert(box&&box.width>20&&box.height>20);
 assert(box.x>=0&&box.y>=0&&box.x+box.width<=1600&&box.y+box.height<=1050,"editor fits screenshot viewport");
 const before=await page.screenshot({animations:"disabled",caret:"hide"});
 await page.keyboard.press("Shift+Tab");
 const keyboard=await state();assert.equal(keyboard.active,true,"Shift+Tab returns to editor");assert.equal(keyboard.visible,true,"keyboard focus matches :focus-visible");
 await settled();
 const geometry=await editor.evaluate(element=>{
  const box=element.getBoundingClientRect(), near=(a:number,b:number)=>Math.abs(a-b)<=4;
  return [...document.querySelectorAll<SVGPathElement>('[data-shared-border-segment][data-shared-border-state="focus"]')].map(path=>{
   const rect=path.getBoundingClientRect();
   const overlapX=Math.max(0,Math.min(box.right,rect.right)-Math.max(box.left,rect.left));
   const overlapY=Math.max(0,Math.min(box.bottom,rect.bottom)-Math.max(box.top,rect.top));
   const sides=[near(rect.top,box.top)&&overlapX>5?"top":null,near(rect.top,box.bottom)&&overlapX>5?"bottom":null,near(rect.left,box.left)&&overlapY>5?"left":null,near(rect.left,box.right)&&overlapY>5?"right":null].filter(Boolean);
   return {own:path.closest("svg")?.parentElement===element,d:path.getAttribute("d"),sides,stroke:getComputedStyle(path).stroke,rect:{x:rect.x,y:rect.y,width:rect.width,height:rect.height}};
  }).filter(path=>path.sides.length>0);
 });
 const after=await page.screenshot({animations:"disabled",caret:"hide"});
 writeFileSync(join(generated,"focus-before.png"),before);writeFileSync(join(generated,"focus-after.png"),after);
 const a=await sharp(before).ensureAlpha().raw().toBuffer({resolveWithObject:true}),b=await sharp(after).ensureAlpha().raw().toBuffer({resolveWithObject:true});
 assert.equal(a.info.width,b.info.width);assert.equal(a.info.height,b.info.height);
 let changed=0,maximum=0;
 for(let y=Math.max(0,Math.floor(box.y)-4);y<Math.min(a.info.height,Math.ceil(box.y+box.height)+4);y++)for(let x=Math.max(0,Math.floor(box.x)-4);x<Math.min(a.info.width,Math.ceil(box.x+box.width)+4);x++){
  if(x>box.x+4&&x<box.x+box.width-4&&y>box.y+4&&y<box.y+box.height-4)continue;
  const i=(y*a.info.width+x)*4,delta=Math.max(...[0,1,2].map(c=>Math.abs(a.data[i+c]!-b.data[i+c]!)));
  if(delta>=8)changed++;maximum=Math.max(maximum,delta);
 }
 console.log("[FOCUS]",JSON.stringify({initial,keyboard,box,geometry,rim:{changed,maximum},screenshots:generated}));
 if(expected==="visible"){assert(geometry.length>0,"focus segments must overlap the editor perimeter");assert(changed>0,"Sharp must observe changed pixels on the editor rim");}
 else assert.equal(geometry.length,0,"no focus segments overlap the editor perimeter");
 await page.keyboard.press("Tab");assert.equal((await state()).active,false,"Tab leaves editor");
}finally{await browser.close();}
