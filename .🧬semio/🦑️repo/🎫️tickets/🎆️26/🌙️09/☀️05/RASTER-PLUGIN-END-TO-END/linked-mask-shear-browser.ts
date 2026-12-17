import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const target=join(import.meta.dir,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const anchor='  await page.mouse.click(bucketPoint.x, bucketPoint.y);\n  const filled =';
assert.equal(source.split(anchor).length,2,"Workflow anchor changed");
source=source.replace(anchor,`
  {
    assert.deepEqual([source.info.width,source.info.height],[32,32]);
    await editor.focus();await page.keyboard.press("m");await surface.and(page.locator('[data-scene-utility="selectMarquee"]')).waitFor({timeout:15000});
    for(let i=0;i<6;i++)await page.keyboard.press("Shift+ArrowRight");for(let i=0;i<4;i++)await page.keyboard.press("Shift+ArrowDown");
    await page.keyboard.press("Enter");await surface.getByRole("status").filter({hasText:/^Edit applied$/}).waitFor({timeout:90000});
    const inspect=page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first();await inspect.click();
    await page.getByRole("button",{name:"Mask From Selection",exact:true}).click();
    const mask=()=>surface.evaluate(element=>(JSON.parse(element.getAttribute("data-layers-json")??"[]") as any[]).find(v=>v.name==="Imported Image")?.mask);
    await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((v:any)=>v.name==="Imported Image"&&v.mask?.imageKey),composite,{timeout:90000});
    const initial=await mask();assert.equal(initial.linked,true,"The mask must be linked");
    await page.getByRole("button",{name:"Inspection",exact:true,pressed:true}).click();
    const imageFor=(sheared:boolean)=>{const result=Buffer.alloc(before.data.length);for(let y=0;y<32;y++)for(let x=0;x<32;x++){
      const inside=sheared?y>=16&&y<21&&x>=17+2*(y-16)&&x<24+2*(y-16):x>=16&&x<23&&y>=16&&y<21;
      if(inside)result.set(source.data.subarray((y*32+x)*4,(y*32+x+1)*4),((top+y)*before.info.width+left+x)*4);
    }return result;};
    const base=imageFor(false),sheared=imageFor(true);assert(!base.equals(sheared),"Mask geometry must be asymmetric");
    assert.deepEqual((await png(page)).data,base,"Initial linked mask must show exactly the 7×5 selection");
    await inspect.click();const shear=page.locator('input[id$=".maskShearX.input"]:visible').first();assert(await shear.isEnabled());await shear.fill("2");await shear.press("Tab");
    await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((v:any)=>{const m=v.name==="Imported Image"&&v.mask;return m?.linked&&Math.abs(m.transform.a-1)<1e-8&&Math.abs(m.transform.b)<1e-8&&Math.abs(m.transform.c-2)<1e-8&&Math.abs(m.transform.d-1)<1e-8;}),composite,{timeout:90000});
    await page.getByRole("button",{name:"Inspection",exact:true,pressed:true}).click();
    assert.deepEqual((await png(page)).data,sheared,"Horizontal mask shear 2 must shift each selected row by the independently expected integer offset");
    await action(page,"undo");await page.waitForFunction(({selector,m})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((v:any)=>v.name==="Imported Image"&&JSON.stringify(v.mask?.transform)===JSON.stringify(m)),{selector:composite,m:initial.transform},{timeout:30000});
    assert.deepEqual((await png(page)).data,base,"Undo must restore the exact initial mask");
    await action(page,"redo");await page.waitForFunction(selector=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((v:any)=>v.name==="Imported Image"&&v.mask?.linked&&Math.abs(v.mask.transform.c-2)<1e-8),composite,{timeout:30000});
    assert.deepEqual((await png(page)).data,sheared,"Redo must restore the exact sheared mask");assert.equal((await mask()).imageKey,initial.imageKey);
    console.log("[LINKED MASK SHEAR] exact horizontal mask shear 2 and Undo/Redo passed");await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
`+anchor);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[LINKED MASK SHEAR] workflow anchor and transformed syntax verified");process.exit(0);}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the React server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
await plugin({name:"linked-mask-shear",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
