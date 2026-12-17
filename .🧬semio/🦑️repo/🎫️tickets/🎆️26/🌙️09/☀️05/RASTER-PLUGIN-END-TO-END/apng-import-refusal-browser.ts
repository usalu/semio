import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";
import { apng } from "./apng-two-frame.ts";

const target=join(import.meta.dir,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const initialPanel = "    await row.and(page.getByRole(\"treeitem\", { selected: true })).waitFor({ state: \"visible\", timeout: 30_000 });\n    await panel.click();\n  }\n  const canvasWitness";
assert.equal(source.split(initialPanel).length,2,"Mounted initial Artifact panel anchor changed");
source = source.replace(initialPanel,"    await row.and(page.getByRole(\"treeitem\", { selected: true })).waitFor({ state: \"visible\", timeout: 30_000 });\n    if (await panel.getAttribute(\"aria-pressed\") !== \"true\" && await panel.getAttribute(\"aria-selected\") !== \"true\") await panel.click();\n  }\n  const canvasWitness");
const browserArguments = "args: [\"--enable-unsafe-webgpu\", \"--ignore-gpu-blocklist\"]";
assert.equal(source.split(browserArguments).length,2,"Mounted browser arguments anchor changed");
source = source.replace(browserArguments,"args: process.env.RASTER_APNG_SOFTWARE_COMPOSITOR === \"1\" ? [\"--disable-gpu\"] : [\"--enable-unsafe-webgpu\", \"--ignore-gpu-blocklist\"]");
const anchor='  console.log("[STAGE] independent PNG pixel oracle passed");';
assert.equal(source.split(anchor).length,2,"Workflow anchor changed");
source=source.replace(anchor,anchor+`
  {
    const beforeLayers=await surface.getAttribute("data-layers-json");assert(beforeLayers);
    const ids=JSON.parse(beforeLayers).map((layer:{id:string})=>layer.id);
    const [chooser]=await Promise.all([page.waitForEvent("filechooser"),action(page,"importPng")]);
    const noticeLanguage=process.env.RASTER_APNG_NOTICE_LANGUAGE??"en";
    assert(["en","de"].includes(noticeLanguage),"Test APNG notice with en or de");
    if(noticeLanguage==="de")await seatLocale(page,"de");
    await chooser.setFiles({name:"two-frame.png",mimeType:"image/png",buffer:Buffer.from(${JSON.stringify([...apng])})});
    const verdict=await page.waitForFunction(({selector,ids})=>{
      const layers=JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]");
      const added=layers.find((v:{id:string})=>!ids.includes(v.id));
      const notice=document.querySelector('[data-notice-code="raster.import.animated-png"]');
      return added?{kind:"accepted",layer:added}:notice?{kind:"refused",message:notice.textContent}:false;
    },{selector:composite,ids},{timeout:90000});
    const outcome=await verdict.jsonValue();await verdict.dispose();
    console.log("[APNG IMPORT]",JSON.stringify(outcome));
    if(outcome.kind==="accepted"){const exported=await png(page);const red=[];let blue=0;for(let i=0;i<exported.data.length;i+=4){const [r,g,b,a]=exported.data.subarray(i,i+4);if(r===255&&g===0&&b===0&&a===255)red.push(i/4);if(r===0&&g===0&&b===255&&a===255)blue++;}console.log("[APNG DEFAULT FRAME]",JSON.stringify({red,blue}));}
    assert.equal(outcome.kind,"refused","Animated PNG must be explicitly refused until animation-preserving import exists");
    assert.match(outcome.message??"",noticeLanguage==="de"?/Animierte PNG-Dateien werden nicht unterstützt[.]/:/Animated PNG files are not supported[.]/);
    if(noticeLanguage==="de")await seatLocale(page,"en");
    assert.deepEqual(JSON.parse((await surface.getAttribute("data-layers-json"))??"[]"),JSON.parse(beforeLayers),"Refusal must not change layers");
    assert.deepEqual((await png(page)).data,before.data,"Refusal must preserve every original pixel");
    await action(page,"undo");
    await page.waitForFunction(({selector,ids})=>JSON.parse(document.querySelector(selector)?.getAttribute("data-layers-json")??"[]").every((v:{id:string})=>v.id!==ids.at(-1)),{selector:composite,ids},{timeout:30000});
    assert.deepEqual((await png(page)).data,Buffer.alloc(before.data.length),"Undo after refusal must undo the previous import, leaving transparent pixels");
    await action(page,"redo");await waitForImportedAsset(page,originalAsset);assert.deepEqual((await png(page)).data,before.data,"Redo must restore the exact previous image");
    console.log("[APNG IMPORT] explicit refusal, unchanged pixels and history passed");await browser.close();await rm(downloadsPath,{recursive:true,force:true});process.exit(0);
  }
`);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[APNG IMPORT] workflow anchor and transformed syntax verified");process.exit(0);}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the React server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
await plugin({name:"apng-import-refusal",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
