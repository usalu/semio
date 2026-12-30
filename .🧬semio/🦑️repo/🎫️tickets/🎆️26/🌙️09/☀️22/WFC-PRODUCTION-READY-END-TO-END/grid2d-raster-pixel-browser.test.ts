/** 🌐️ Check the raster screenshot oracle in real browser canvas implementations. */
import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {resolve} from 'node:path';
import sharp from 'sharp';
import {ensureRepositoryBrowserPathV1} from '../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🧰️preparation/🟦️.ts';
import {findRaster,type Fixture} from './grid2d-raster-pixel-match.ts';
const workspace=resolve(import.meta.dir,'../../../../../../..');
const path='✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🖼️tile-raster.json';
const fixture=JSON.parse(await readFile(path,'utf8')) as Fixture;
const rgba=Buffer.from(fixture.rows.flatMap(row=>[...row].flatMap(index=>fixture.palette[Number(index)]!)));
const png=await sharp(rgba,{raw:{width:9,height:9,channels:4}}).png().toBuffer();
ensureRepositoryBrowserPathV1(workspace,process.env);
const {chromium,webkit}=await import('playwright');
for(const [name,engine] of [['chromium',chromium],['webkit',webkit]] as const){
  const browser=await engine.launch({headless:true});
  try {
    const page=await browser.newPage({viewport:{width:350,height:350},deviceScaleFactor:1});
    await page.setContent('<style>body{margin:0}</style><canvas width="320" height="320"></canvas>');
    for(const pitch of [10,20,30]) {
    await page.locator('canvas').evaluate(async (canvas,{url,pitch})=>{
      const ctx=(canvas as HTMLCanvasElement).getContext('2d'); if(!ctx)throw Error('Canvas2D unavailable');
      ctx.fillStyle='#1e3a8a';ctx.fillRect(0,0,320,320);ctx.imageSmoothingEnabled=false;
      const image=new Image();image.src=url;await image.decode();ctx.drawImage(image,17,13,9*pitch,9*pitch);
    },{url:'data:image/png;base64,'+png.toString('base64'),pitch});
    const image=await sharp(await page.locator('canvas').screenshot()).ensureAlpha().raw().toBuffer({resolveWithObject:true});
    const result=findRaster(image.data,image.info.width,image.info.height,fixture,[[30,58,138]],4);
    assert.ok(result && result.pitch===pitch,`${name} failed to paint the complete alpha fixture`);
    const opaque=structuredClone(fixture);opaque.palette[3]![3]=255;
    assert.equal(findRaster(image.data,image.info.width,image.info.height,opaque,[[30,58,138]],4),null,`${name} alpha-negative control must fail`);
    console.log(JSON.stringify({browser:name,pitch,result,alphaNegative:'rejected'}));
    }
  } finally {await browser.close()}
}
