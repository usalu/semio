/** ✨️ The scope filter agrees with independent blurs: libvips' sampled Gaussian below a deviation of two, where librsvg
 * renders a markedly narrower one, and librsvg's feGaussianBlur and feDropShadow box passes from there on. */
import {test,expect} from "bun:test";
import sharp from "sharp";
import fixture from "./🔣️.json";
import {EffectFilterJob,type CompositeEffect} from "../🟦️.ts";

async function oracleAlpha(kind:string,effect:CompositeEffect):Promise<(at:number)=>number>{
 const{width,height}=fixture,[x,y,w,h]=fixture.rect as [number,number,number,number];
 if(kind==="libvips"){
  const mask=Buffer.alloc(width*height);for(let line=y;line<y+h;line++)mask.fill(255,line*width+x,line*width+x+w);
  const blurred=await sharp(mask,{raw:{width,height,channels:1}}).blur({sigma:effect.blur,precision:"float",minAmplitude:0.001}).extractChannel(0).raw().toBuffer();
  return at=>blurred[at]!;
 }
 const filters=[effect.blur?`<feGaussianBlur stdDeviation="${effect.blur}"/>`:"",effect.shadow?`<feDropShadow dx="${effect.shadow.dx}" dy="${effect.shadow.dy}" stdDeviation="${effect.shadow.blur}" flood-color="black" flood-opacity="${effect.shadow.color[3]}"/>`:""].join("");
 const rendered=await sharp(Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}"><filter id="f" filterUnits="userSpaceOnUse" x="0" y="0" width="${width}" height="${height}" color-interpolation-filters="sRGB">${filters}</filter><g filter="url(#f)"><rect x="${x}" y="${y}" width="${w}" height="${h}" fill="rgb(${fixture.color.slice(0,3).join(",")})"/></g></svg>`)).ensureAlpha().raw().toBuffer();
 return at=>rendered[at*4+3]!;
}

for(const row of fixture.cases)test("effect: "+row.name,async()=>{
 const{width,height}=fixture,[x,y,w,h]=fixture.rect as [number,number,number,number],effect=row.effect as unknown as CompositeEffect;
 const pixels=new Uint8Array(width*height*4);for(let line=y;line<y+h;line++)for(let column=x;column<x+w;column++)pixels.set(fixture.color,(line*width+column)*4);
 const expected=await oracleAlpha(row.oracle,effect);
 for(const grant of [1,97,65536]){
  const job=new EffectFilterJob({width,height,pixels},effect);let covered=0;while(!job.done())covered+=job.advance(grant);expect(covered).toBe(job.total);
  const actual=job.result().pixels;let delta=0;for(let at=0;at<width*height;at++)delta=Math.max(delta,Math.abs(actual[at*4+3]!-expected(at)));expect(delta).toBeLessThanOrEqual(row.tolerance);
  for(const[column,line,alpha]of row.samples){expect(expected(line!*width+column!)).toBe(alpha!);expect(Math.abs(actual[(line!*width+column!)*4+3]!-alpha!)).toBeLessThanOrEqual(row.tolerance);}
 }
});
