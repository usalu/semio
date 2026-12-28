/** 🎭️ Shared mask-blend vectors: a matte group keeps the backdrop only where it covers it, checked against libvips and librsvg through Sharp. */
import {expect,test} from "bun:test";
import sharp from "sharp";
import fixture from "./🔣️.json";
import {compositeImage,type CompositeBlend,type CompositeInput} from "../../🟦️.ts";

const {width,height,content,matte}=fixture;
const layer={opacity:1,visible:true,transform:[1,0,0,1,0,0] as const,mask:null};
const input=(blend:CompositeBlend):CompositeInput=>({width,height,origin:[0,0],images:{content:{width,height,pixels:new Uint8Array(content)},matte:{width,height,pixels:new Uint8Array(matte)}},layers:[{...layer,kind:"group",blend:"normal",children:[{...layer,kind:"pixels",image:"content",blend:"normal"},{...layer,kind:"group",blend,children:[{...layer,kind:"pixels",image:"matte",blend:"normal"}]}]}]});
const raw={raw:{width,height,channels:4 as const}};
const alphas=(pixels:ArrayLike<number>)=>Array.from({length:width*height},(_,at)=>pixels[at*4+3]!);

for(const row of fixture.cases)test(`${row.blend} keeps the covered backdrop`,async()=>{
  const image=await compositeImage(input(row.blend as CompositeBlend));
  expect(alphas(image.pixels)).toEqual(row.alpha);
});
test("alpha matte matches libvips destination-in",async()=>{
  const oracle=await sharp(Buffer.from(content),raw).composite([{input:Buffer.from(matte),...raw,blend:"dest-in"}]).raw().toBuffer();
  alphas(oracle).forEach((alpha,at)=>expect(Math.abs(alpha-fixture.cases[0]!.alpha[at]!)).toBeLessThanOrEqual(1));
});
test("luminance matte matches the librsvg luminance mask",async()=>{
  const pixel=(pixels:readonly number[],at:number)=>`x="${at}" width="1" height="1" fill="rgb(${pixels[at*4]},${pixels[at*4+1]},${pixels[at*4+2]})" fill-opacity="${pixels[at*4+3]!/255}"`;
  const row=(pixels:readonly number[])=>Array.from({length:width},(_,at)=>`<rect ${pixel(pixels,at)}/>`).join("");
  const svg=`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><mask id="m" maskUnits="userSpaceOnUse" x="0" y="0" width="${width}" height="${height}" color-interpolation="sRGB">${row(matte)}</mask><g mask="url(#m)">${row(content)}</g></svg>`;
  const oracle=await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer();
  alphas(oracle).forEach((alpha,at)=>expect(Math.abs(alpha-fixture.cases[1]!.alpha[at]!)).toBeLessThanOrEqual(2));
});
