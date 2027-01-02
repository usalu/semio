import assert from "node:assert/strict";
import { performance } from "node:perf_hooks";
import sharp from "sharp";
import { fixture } from "./draw-zoom-detail-oracle-dec30.mjs";
import { countFiducialsV1 } from "./draw-fiducial-count-jan01.mjs";
const colours=[...fixture.fiducials,fixture.fiducials[0]];
const tolerance=fixture.displayScale.colorTolerance;
const width=1600,height=1000,bytes=Buffer.alloc(width*height*4);
for(let i=0;i<bytes.length;i+=4){const p=i/4,c=colours[p%colours.length];bytes[i]=c[0];bytes[i+1]=c[1];bytes[i+2]=c[2];bytes[i+3]=p%7?255:240;}
const png=await sharp(bytes,{raw:{width,height,channels:4}}).png().toBuffer();
const decoded=await sharp(png).ensureAlpha().raw().toBuffer();
const previous=(data)=>colours.map(colour=>{let count=0;for(let i=0;i<data.length;i+=4)if(data[i+3]>240&&colour.every((value,c)=>Math.abs(data[i+c]-value)<=tolerance))count++;return count;});
assert.deepEqual(countFiducialsV1(decoded,colours,tolerance),previous(decoded));
let seed=1234567;
for(let run=0;run<50;run++){const sample=Buffer.alloc(4096);for(let i=0;i<sample.length;i++){seed=(Math.imul(seed,1664525)+1013904223)>>>0;sample[i]=seed>>>24;}assert.deepEqual(countFiducialsV1(sample,colours,tolerance),previous(sample));}
assert.deepEqual(countFiducialsV1(Buffer.from([0,0,0,240]),colours,tolerance),colours.map(()=>0));
for(let i=0;i<3;i++){previous(decoded);countFiducialsV1(decoded,colours,tolerance);}
const time=fn=>{const start=performance.now();for(let i=0;i<5;i++)fn(decoded);return performance.now()-start;};
console.log(JSON.stringify({oldMs:time(previous),newMs:time(data=>countFiducialsV1(data,colours,tolerance)),pixels:width*height,passes:5}));
