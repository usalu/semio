import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import sharp from "sharp";

const sample = async (width) => {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="20" viewBox="10 10 ${width} 20"><defs><filter id="fx" filterUnits="userSpaceOnUse" x="-10" y="-10" width="80" height="60"><feOffset in="SourceGraphic" dx="20" dy="0" result="shadow"/><feMerge><feMergeNode in="shadow"/><feMergeNode in="SourceGraphic"/></feMerge></filter></defs><g filter="url(#fx)"><rect x="10" y="10" width="20" height="20" fill="red"/></g></svg>`;
  const {data,info} = await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  let visible=0; for(let i=3;i<data.length;i+=4) if(data[i]>128) visible++;
  return {visible,width:info.width};
};
test("a geometry-only SVG viewport clips an offset effect", async()=>{
  const cropped=await sample(20), expanded=await sample(40);
  assert.equal(cropped.visible,400);
  assert.equal(expanded.visible,800);
});

test("neutral nested effect extents enclose their independent raster spread",async()=>{
 const location=new URL("../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/🧫️fixtures/✨️effect-bounds.json",import.meta.url);
 for(const row of JSON.parse(await readFile(location,"utf8"))){
  let [left,top,right,bottom]=row.bounds;
  for(const effect of [...row.effects].reverse()){
   const blur=3*effect.blur;left-=blur;top-=blur;right+=blur;bottom+=blur;
   if(effect.shadow){const {dx,dy,blur:shadowBlur}=effect.shadow,reach=3*shadowBlur;const shadow=[left+dx-reach,top+dy-reach,right+dx+reach,bottom+dy+reach];left=Math.min(left,shadow[0]);top=Math.min(top,shadow[1]);right=Math.max(right,shadow[2]);bottom=Math.max(bottom,shadow[3]);}
  }
  assert.deepEqual(row.expected,[left,top,right,bottom],row.name);
 }
});
