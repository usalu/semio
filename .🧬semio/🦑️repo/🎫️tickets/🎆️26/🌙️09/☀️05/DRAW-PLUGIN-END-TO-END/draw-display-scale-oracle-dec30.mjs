import assert from "node:assert/strict";
import sharp from "sharp";
import fixture from "./draw-zoom-detail-fixture-dec30.json" with {type:"json"};

/** 🎯️ The four independently coloured reference centres in one CSS-scale capture. */
export async function displayScaleAnchorsV1(png) {
 const {data,info}=await sharp(png).ensureAlpha().raw().toBuffer({resolveWithObject:true});
 assert(info.channels===4 && info.width>0 && info.height>0);
 const found=fixture.fiducials.map(colour=>{
  let x=0,y=0,count=0;
  for(let row=0;row<info.height;row++)for(let column=0;column<info.width;column++){
   const at=(row*info.width+column)*4;
   if(data[at+3]>240 && colour.every((value,c)=>Math.abs(data[at+c]-value)<=fixture.displayScale.colorTolerance)){x+=column;y+=row;count++;}
  }
  assert(count>=4,"Each reference colour must remain visible");
  return [x/count,y/count];
 });
 return {width:info.width,height:info.height,anchors:found};
}

/** 📐️ A fixed-view camera leaves every coloured reference at the same CSS position. */
export function assertDisplayScaleViewV1(before,after) {
 assert.equal(after.width,before.width);assert.equal(after.height,before.height);
 assert.equal(before.anchors.length,4);assert.equal(after.anchors.length,4);
 const shifts=before.anchors.map(([x,y],index)=>Math.hypot(after.anchors[index][0]-x,after.anchors[index][1]-y));
 assert(shifts.every(value=>Number.isFinite(value)&&value<=fixture.displayScale.maxAnchorShiftCssPixels),"CSS reference geometry changed while only display scale was changed");
 return shifts;
}
