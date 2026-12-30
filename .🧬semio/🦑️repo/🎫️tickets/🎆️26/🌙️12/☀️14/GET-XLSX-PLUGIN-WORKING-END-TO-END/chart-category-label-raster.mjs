import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import sharp from 'sharp';
const base = new URL('🗑️generated/category-label-check/', import.meta.url);
for (const [kind, centers] of [['line',[20,160,300]], ['column',[20+280/6,160,300-280/6]], ['numeric',[20+280/6,160,300-280/6]], ['unsafe',[20+280/6,160,300-280/6]], ['dense',Array.from({length:16},(_,i)=>20+280*i/15)], ['long',[20+280/6,160,300-280/6]]]) {
  const svg = readFileSync(new URL(`${kind}.svg`, base));
  const {data,info} = await sharp(svg).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  assert.equal(info.width,320); assert.equal(info.height,160);
  for (const center of centers) {
    let ink=0;
    for (let y=143; y<158; y++) for (let x=Math.max(0,Math.floor(center-7));x<Math.min(320,Math.ceil(center+7));x++) {
      const p=(y*320+x)*4;
      if (data[p]<230 && data[p+1]<230 && data[p+2]<230 && data[p+3]>0) ink++;
    }
    assert(ink > 0, `${kind} label at ${center} rendered no ink`);
  }
}
console.log('Sharp/librsvg rasterized visible label ink at each category');
