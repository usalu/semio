import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import sharp from 'sharp';
const base=new URL('🗑️generated/series-legend-check/',import.meta.url);
for (const kind of ['line','column']) {
  const {data,info}=await sharp(readFileSync(new URL(`${kind}.svg`,base))).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  assert.equal(info.width,320); assert.equal(info.height,160);
  for(let i=0;i<4;i++) {
    let ink=0, swatch=0;
    for(let y=2;y<15;y++) for(let x=80*i+24;x<80*i+78;x++) {const p=(y*320+x)*4;if(data[p]<200 && data[p+1]<200 && data[p+2]<200) ink++;}
    for(let y=4;y<12;y++) for(let x=80*i+4;x<80*i+18;x++) {const p=(y*320+x)*4;if(Math.max(data[p],data[p+1],data[p+2])-Math.min(data[p],data[p+1],data[p+2])>30) swatch++;}
    assert(ink>0 && swatch>0,`${kind} legend ${i+1} absent`);
  }
}
console.log('Sharp/librsvg rasterized all legend texts and series swatches');
