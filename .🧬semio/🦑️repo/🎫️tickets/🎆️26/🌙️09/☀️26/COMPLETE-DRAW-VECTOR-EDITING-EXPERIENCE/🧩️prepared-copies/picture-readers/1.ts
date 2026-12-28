/** 🧪️ Exports carry the imported file itself: an independent SVG renderer and PDF.js show what `sharp` shows. */
import {describe,expect,test} from "bun:test";
import sharp from "sharp";
import {SvgWriteJob} from "../../🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/🟦️.ts";
import {PdfWriteJob} from "../../🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🟦️.ts";
import {pdfNodePixels} from "../../🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🧪️tests/🔮️oracle/🟦️.ts";
import {bank,close} from "../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🧪️tests/owned.test.ts";
import type {ScenePlanRead} from "../../../../../🧬️schema/🎬️scene/🗺️plan-model/🎟️owned/🟦️.ts";

const WIDTH=16,HEIGHT=32;

async function photo(orientation:number){
 const stored=Buffer.alloc(32*16*3);
 for(let y=0;y<16;y++)for(let x=0;x<32;x++)stored.set([x<16?220:30,y<8?200:40,x<16===y<8?60:180],(y*32+x)*3);
 const bytes=await sharp(stored,{raw:{width:32,height:16,channels:3}}).jpeg({quality:100,chromaSubsampling:"4:4:4"}).withMetadata({orientation}).toBuffer();
 const {data,info}=await sharp(bytes).rotate().ensureAlpha().raw().toBuffer({resolveWithObject:true});
 return {bytes:new Uint8Array(bytes),image:{width:info.width,height:info.height,pixels:new Uint8Array(data)},orientation:orientation as 1|2|3|4|5|6|7|8};
}

function plan({bytes,image,orientation}:Awaited<ReturnType<typeof photo>>,width:number,height:number):ScenePlanRead{
 return {assets:[{id:"photo",image,picture:{width:image.width,height:image.height,mediaType:"image/jpeg",orientation,bytes}}],nodes:[{id:"layer",sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"image",asset:"photo",width,height}}]};
}

function written(job:SvgWriteJob|PdfWriteJob):Buffer{
 const work=bank();
 for(let turn=0;turn<2_000_000;turn++)if(work.run(job,ledger=>job.advance(4096,ledger),4096).result.done){
  const moved=job.intoRetirement();close(moved.job,work);
  const output=Buffer.concat(Array.from({length:moved.output!.length},(_,at)=>moved.output!.at(at)!));
  close(moved.output!,work);
  return output;
 }
 throw Error("The writer did not finish");
}

const far=(actual:ArrayLike<number>,expected:ArrayLike<number>)=>{let worst=0;for(let at=0;at<expected.length;at++)if(at%4!==3)worst=Math.max(worst,Math.abs(actual[at]!-expected[at]!));return worst;};

describe("exported pictures",()=>{
 for(const orientation of [1,2,3,4,5,6,7,8]){
  const [width,height]=orientation<5?[HEIGHT,WIDTH]:[WIDTH,HEIGHT];
  test(`SVG embeds a jpeg of orientation ${orientation} unchanged and upright`,async()=>{
   const source=await photo(orientation),svg=written(new SvgWriteJob(plan(source,width,height),{viewBox:[0,0,width,height],maxOutputBytes:1<<20,maxWork:1_000_000}));
   expect(svg.toString()).toContain(`data:image/jpeg;base64,${Buffer.from(source.bytes).toString("base64")}`);
   const shown=await sharp(svg,{density:72}).ensureAlpha().raw().toBuffer();
   expect(shown.length).toBe(source.image.pixels.length);
   expect(far(shown,source.image.pixels)).toBeLessThanOrEqual(8);
  });
 }
 test("PDF takes the jpeg stream as it is and turns it by the matrix",async()=>{
  for(const orientation of [1,6]){
   const source=await photo(orientation),width=source.image.width,height=source.image.height;
   const pdf=written(new PdfWriteJob(plan(source,width,height),{viewBox:[0,0,width,height],maxOutputBytes:1<<20,maxWork:1_000_000}));
   expect(pdf.includes(Buffer.from(source.bytes))).toBe(true);
   expect(pdf.toString("latin1")).toContain("/Filter /DCTDecode");
   expect(far(await pdfNodePixels(pdf,width,height),source.image.pixels)).toBeLessThanOrEqual(8);
  }
 });
});
