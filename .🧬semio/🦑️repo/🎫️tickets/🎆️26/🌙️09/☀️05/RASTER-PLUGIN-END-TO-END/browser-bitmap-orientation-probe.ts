/** 🧭️ Compare installed Chromium's scaled bitmap orientation to Sharp. */
import { chromium } from "playwright";
import sharp from "sharp";
import assert from "node:assert/strict";
const formats=["png","jpeg","webp"] as const;
const shapes=[[60,40],[40,60],[32,32],[1000,999],[1200,2],[2,1200]] as const;
const browser=await chromium.launch({headless:true});
try{
 const page=await browser.newPage();await page.setContent("<!doctype html><title>Bitmap probe</title>");
 for(const format of formats)for(const [width,height] of shapes)for(const orientation of [2,6]){
  const pixels=Buffer.alloc(width*height*3);for(let y=0;y<height;y++)for(let x=0;x<width;x++){const at=(y*width+x)*3;pixels[at]=x<width/2?230:20;pixels[at+1]=y<height/2?45:190;pixels[at+2]=x<width/2?20:230;}
  const original=sharp(pixels,{raw:{width,height,channels:3}}).withMetadata({orientation});
  const encoded=await original.toFormat(format).toBuffer();
  const reference=await sharp(encoded).autoOrient().ensureAlpha().raw().toBuffer({resolveWithObject:true});
  const longest=Math.max(width,height),shortest=Math.min(width,height);const resizeWidth=Math.min(shortest,Math.floor(1024*shortest/longest));
  const result=await page.evaluate(async({data,type,resizeWidth})=>{const bytes=Uint8Array.from(atob(data),c=>c.charCodeAt(0));const file=new Blob([bytes],{type});const full=await createImageBitmap(file,{imageOrientation:"from-image"});const size=[full.width,full.height];const canvas=new OffscreenCanvas(full.width,full.height);const context=canvas.getContext("2d")!;context.drawImage(full,0,0);const rgba=context.getImageData(0,0,full.width,full.height).data;const corners=[[0,0],[full.width-1,0],[0,full.height-1],[full.width-1,full.height-1]].map(([x,y])=>Array.from(rgba.slice((y!*full.width+x!)*4,(y!*full.width+x!)*4+4)));full.close();if(resizeWidth<1)return {size,corners,scaled:null};const scaled=await createImageBitmap(file,{imageOrientation:"from-image",resizeWidth,resizeQuality:"medium"});const out=[scaled.width,scaled.height];scaled.close();return {size,corners,scaled:out};},{data:encoded.toString("base64"),type:`image/${format}`,resizeWidth});
  const expectedSize=[reference.info.width,reference.info.height];const expectedCorners=[[0,0],[expectedSize[0]!-1,0],[0,expectedSize[1]!-1],[expectedSize[0]!-1,expectedSize[1]!-1]].map(([x,y])=>Array.from(reference.data.subarray((y!*expectedSize[0]!+x!)*4,(y!*expectedSize[0]!+x!)*4+4)));
  console.log(JSON.stringify({format,source:[width,height],orientation,expected:expectedSize,actual:result.size,sizeAgrees:result.size.join()===expectedSize.join(),resizeWidth,scaled:result.scaled,corners:result.corners,expectedCorners}));
 }
}finally{await browser.close();}
