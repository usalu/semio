import { plugin } from "bun";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import assert from "node:assert/strict";

const target=join(import.meta.dir,"🔬️raster-browser-workflow.ts");
let source=await readFile(target,"utf8");
const start=source.indexOf('  if (process.env.RASTER_CHECK_NEW_ADJUSTMENT === "1") {');
const end=source.indexOf('  const importedPoint =',start);
assert(start>=0&&end>start,"Adjustment workflow anchors changed");
let section=source.slice(start,end);
const before='    const white = Buffer.from(expected);\n    for (let i = 0; i < white.length; i += 4) if (white[i + 3]) white.fill(255, i, i + 3);';
assert.equal(section.split(before).length,2,"Brightness oracle anchor changed");
section=section.replace(before,`    const white = Buffer.from(expected);
    for(let i=0;i<white.length;i+=4) if(white[i+3]) for(let channel=0;channel<3;channel++) white[i+channel]=Math.max(0,Math.min(255,Math.round((expected[i+channel]/255-0.5)*2*255+0.5*255)));
    const sample=Buffer.from([60,120,180]);
    const independent=await sharp(sample,{raw:{width:1,height:1,channels:3}}).linear(2,-127.5).raw().toBuffer();
    for(let i=0;i<3;i++)assert(Math.abs(independent[i]-Math.max(0,Math.min(255,Math.round(2*sample[i]-127.5))))<=1,"Sharp contrast oracle disagreement");`);
section=section.replaceAll('brightness','contrast').replaceAll('Brightness','Contrast').replace('await contrast.fill("1")','await contrast.fill("0.25")').replace('Number(await reopenedContrast.inputValue()), 1','Number(await reopenedContrast.inputValue()), 0.25').replace('contrast must remain 1','contrast must remain 0.25').replace('must brighten the complete image','must contrast-adjust the complete image');
const originalAssertion='    assert.deepEqual((await png(page)).data, white, "Created adjustment must contrast-adjust the complete image");';
assert.equal(section.split(originalAssertion).length,2,"Contrast assertion anchor changed");
section=section.replace(originalAssertion,`
    await page.getByRole("button", { name: "Inspection", exact: true }).filter({ visible: true }).first().click();
    const confirmedContrast=page.locator('input[id$=".contrast.input"]:visible').first();
    assert.equal(Number(await confirmedContrast.inputValue()),0.25,"Reopened Inspector must show the requested contrast");
    await page.getByRole("button", { name: "Inspection", exact: true, pressed: true }).click();
    const observedContrast=(await png(page)).data;
    const counts=[0,0,0,0], max=[0,0,0,0], samples: Array<{x:number;y:number;channel:number;input:number;actual:number;ideal:number}> = [];
    let invalid=0;
    for(let i=0;i<observedContrast.length;i++) {
      const channel=i%4, pixel=i-channel, actual=observedContrast[i], prior=expected[i], delta=Math.abs(actual-white[i]);
      if(delta){counts[channel]++;max[channel]=Math.max(max[channel],delta);if(samples.length<16)samples.push({x:(pixel/4)%before.info.width,y:Math.floor(pixel/4/before.info.width),channel,input:prior,actual,ideal:white[i]});}
      if(channel===3 || expected[pixel+3]===0) {if(actual!==expected[i])invalid++;continue;}
      const exact=Math.max(0,Math.min(255,2*prior-127.5));
      if(actual!==Math.floor(exact)&&actual!==Math.ceil(exact))invalid++;
    }
    console.log("[CONTRAST DIFFERENCES]",JSON.stringify({counts,max,samples,invalid}));
    assert.equal(invalid,0,"RGB must match one of the two exact half-tie roundings; alpha and transparent exterior must be exact");
`);
const redoNeedle='assert.deepEqual((await png(page)).data, white, "Redo contrast must restore the result")';
const recreateNeedle='assert.deepEqual((await png(page)).data, white, "Redo contrast after creation must restore the result")';
const reopenNeedle='assert.deepEqual((await png(fresh)).data, white, "Reopened adjustment must preserve all pixels")';
for(const needle of [redoNeedle,recreateNeedle,reopenNeedle])assert.equal(section.split(needle).length,2,"History anchor changed: "+needle);
section=section.replace(redoNeedle,redoNeedle.replace('white','observedContrast')).replace(recreateNeedle,recreateNeedle.replace('white','observedContrast')).replace(reopenNeedle,reopenNeedle.replace('white','observedContrast'));
source=source.slice(0,start)+section+source.slice(end);
new Bun.Transpiler({loader:"tsx"}).transformSync(source);
if(process.argv.includes("--check")){console.log("[CONTRAST] workflow anchors and transformed syntax verified");process.exit(0);}
assert(process.argv[2]&&!process.argv[2].startsWith("--"),"Pass the React server URL");
process.env.RASTER_WORKFLOW_IMPORT_SIZE="32";
process.env.RASTER_RESIZE_ASYMMETRIC="1";
process.env.RASTER_CHECK_NEW_ADJUSTMENT="1";
await plugin({name:"contrast-adjustment-exact",setup(build){build.onLoad({filter:/raster-browser-workflow[.]ts$/},()=>({contents:source,loader:"ts",resolveDir:dirname(target)}));}});
await import(target);
