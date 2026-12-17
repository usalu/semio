import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const target=join(import.meta.dir,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const lower=': [23, 120, 80, 255];';
assert.equal(source.split(lower).length,2,"Source color anchor changed");
source=source.replace(lower,': [0, 255, 0, 153];');
const anchor='  console.log("[STAGE] independent PNG pixel oracle passed");';
assert.equal(source.split(anchor).length,2,"Workflow anchor changed");
source=source.replace(anchor,anchor+`
  {
    assert.deepEqual([source.info.width,source.info.height],[32,32]);
    const lower=[0,255,0,153], upper=[255,0,0,204], alpha=0.5;
    for(let i=0;i<source.data.length;i+=4) assert.deepEqual([...source.data.subarray(i,i+4)],lower);
    type OpacityLayer={id:string;imageKey?:string;opacity?:number};
    const stack=():Promise<OpacityLayer[]>=>surface.evaluate(element=>JSON.parse(element.getAttribute("data-layers-json")??"[]"));
    const prior=await stack();
    const pixels=Buffer.alloc(32*32*4);for(let i=0;i<pixels.length;i+=4)pixels.set(upper,i);
    const upperPng=await sharp(pixels,{raw:{width:32,height:32,channels:4}}).png().toBuffer();
    const [chooser]=await Promise.all([page.waitForEvent("filechooser"),action(page,"importPng")]);
    await chooser.setFiles({name:"opacity-upper.png",mimeType:"image/png",buffer:upperPng});
    await page.waitForFunction(({selector,ids})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((item:OpacityLayer)=>!ids.includes(item.id)&&item.imageKey),{selector:composite,ids:prior.map(item=>item.id)},{timeout:90000});
    const upperLayer=(await stack()).find(item=>!prior.some(old=>old.id===item.id));assert(upperLayer?.imageKey);
    const artifact=page.getByRole("tab",{name:"Artifact",exact:true}).or(page.getByRole("button",{name:"Artifact",exact:true})).filter({visible:true}).first();
    const row=page.getByRole("treeitem").and(page.locator("[id="+JSON.stringify("panel:framework.panel.artifact/"+upperLayer.id)+"]"));
    if(!(await row.isVisible()))await artifact.click();await row.click();await row.and(page.getByRole("treeitem",{selected:true})).waitFor({timeout:30000});await artifact.click();
    const waitOpacity=(value:number)=>page.waitForFunction(({selector,id,value})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").some((item:OpacityLayer)=>item.id===id&&item.opacity===value),{selector:composite,id:upperLayer.id,value},{timeout:30000});
    const beforeOpacity=(await png(page)).data;
    await page.getByRole("button",{name:"Inspection",exact:true}).filter({visible:true}).first().click();
    const opacity=page.locator('input[id$=".opacity.input"]:visible').first();await opacity.fill("0.5");await opacity.press("Tab");await waitOpacity(alpha);
    await page.getByRole("button",{name:"Inspection",exact:true,pressed:true}).click();
    const ab=lower[3]/255, as=upper[3]/255*alpha, ao=as+ab*(1-as);
    const rgba=[...lower.slice(0,3).map((v,i)=>Math.round((upper[i]*as+v*ab*(1-as))/ao)),Math.round(ao*255)];
    const third=await sharp(Buffer.from(lower),{raw:{width:1,height:1,channels:4}}).composite([{input:Buffer.from([...upper.slice(0,3),Math.round(upper[3]*alpha)]),raw:{width:1,height:1,channels:4},blend:"over"}]).raw().toBuffer();
    for(let i=0;i<4;i++)assert(Math.abs(third[i]-rgba[i])<=2,"Sharp and the independent source-over equation must agree within quantization");
    const expected=Buffer.from(before.data);
    for(let y=0;y<32;y++)for(let x=0;x<32;x++)expected.set(rgba,((top+y)*before.info.width+left+x)*4);
    const result=(await png(page)).data;let mismatches=0,maxDelta=0;let sample:number[]=[];
    for(let i=0;i<expected.length;i++){const delta=Math.abs(result[i]-expected[i]);maxDelta=Math.max(maxDelta,delta);const inside=(Math.floor(i/4)%before.info.width>=left&&Math.floor(i/4)%before.info.width<left+32&&Math.floor(i/4/before.info.width)>=top&&Math.floor(i/4/before.info.width)<top+32);if(delta>(inside?1:0)){if(!sample.length){const j=i-i%4;sample=[...result.subarray(j,j+4),...expected.subarray(j,j+4)];}mismatches++;}}
    assert.equal(mismatches,0,JSON.stringify({rgba,third:[...third],maxDelta,sample}));
    await action(page,"undo");await waitOpacity(1);assert.deepEqual((await png(page)).data,beforeOpacity,"Undo opacity must exactly restore previous composite");
    await action(page,"redo");await waitOpacity(alpha);assert.deepEqual((await png(page)).data,result,"Redo opacity must exactly restore composited pixels");
    console.log("[TRANSLUCENT OPACITY] full RGBA source-over, exact Undo/Redo passed",JSON.stringify({rgba,third:[...third],maxDelta}));
    await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
`);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[TRANSLUCENT OPACITY] workflow anchors and syntax verified");process.exit(0);}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the React server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
await plugin({name:"translucent-opacity-exact",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
