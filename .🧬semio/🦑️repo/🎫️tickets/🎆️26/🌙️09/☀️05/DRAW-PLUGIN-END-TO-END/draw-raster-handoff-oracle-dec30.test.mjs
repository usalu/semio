import assert from "node:assert/strict";
import test from "node:test";
import sharp from "sharp";
import {detailSizes,fixture,installRasterHandoffProbe,locateRasterHandoff,makeRasterHandoff,rasterHandoffControls,rasterHandoffPan,scene} from "./draw-raster-handoff-oracle-dec30.mjs";

test("two authored images survive independent SVG rendering at the expected positions",async()=>{
 const {svg,pngs,refs,stageHeight}=await makeRasterHandoff();
 assert.deepEqual(detailSizes,[[3072,96],[3072,120]]);
 assert.notDeepEqual(pngs[0],pngs[1]);
 for(const [index,png] of pngs.entries()){
  const data=await sharp(png).extract({left:0,top:index*scene.secondImagePadding,width:fixture.width,height:fixture.height}).raw().toBuffer();
  assert.deepEqual(data,refs[index].source);
 }
 const rendered=await sharp(svg).resize({width:1024}).png().toBuffer(),positions=await locateRasterHandoff(rendered);
 assert.deepEqual(positions.map(position=>position?.x),[512,512]);
 assert.equal(positions[1].y-positions[0].y,scene.separation/4);
 assert.equal(positions[0].scale,.25);
 assert.equal((await sharp(rendered).metadata()).height,stageHeight/4);
 for(const check of await rasterHandoffControls(refs)){assert.equal(check.preview.accepted,false);assert.equal(check.detail.accepted,true);}
});

test("camera handoff drags preserve the total translation and stay inside the pane",()=>{
 const box={x:100,y:160,width:700,height:560},drags=rasterHandoffPan(box,80,-1450);
 const total=[0,0];
 for(const {from,to} of drags){
  assert(to[0]>=box.x+scene.canvasInset&&to[0]<=box.x+box.width-scene.canvasInset);
  assert(to[1]>=box.y+scene.canvasInset&&to[1]<=box.y+box.height-scene.canvasInset);
  for(let axis=0;axis<2;axis++)total[axis]+=to[axis]-from[axis];
 }
 assert(Math.abs(total[0]-80)<1e-8);
 assert(Math.abs(total[1]+1450)<1e-8);
});

test("the browser probe holds a late source while the newly visible image decodes",async()=>{
 const decodeCalls=[];
 class BrowserImage {
  constructor(src){this.src=src;}
  async decode(){decodeCalls.push(this.src);}
 }
 const original=globalThis.HTMLImageElement;
 function imageUrl(index){
  const [width,height]=detailSizes[index];
  return sharp({create:{width,height,channels:3,background:"#151515"}}).png().toBuffer().then(bytes=>"data:image/png;base64,"+bytes.toString("base64"));
 }
 const [oldSource,newSource]=await Promise.all([imageUrl(0),imageUrl(1)]);
 globalThis.HTMLImageElement=BrowserImage;
 let pending;
 try{
  installRasterHandoffProbe(detailSizes);
  pending=new BrowserImage(oldSource).decode();
  await new BrowserImage(newSource).decode();
  await new BrowserImage("data:image/png;base64,invalid").decode();
  assert.deepEqual(decodeCalls,[newSource,"data:image/png;base64,invalid"]);
  assert.deepEqual(globalThis.__drawRasterHandoff.requests,[1,1]);
  assert.equal(globalThis.__drawRasterHandoff.released,false);
  globalThis.__drawRasterHandoff.release();
  await pending;
  assert.deepEqual(decodeCalls,[newSource,"data:image/png;base64,invalid",oldSource]);
 }finally{
  globalThis.__drawRasterHandoff?.release();
  await pending;
  delete globalThis.__drawRasterHandoff;
  if(original===undefined)delete globalThis.HTMLImageElement;
  else globalThis.HTMLImageElement=original;
 }
});
