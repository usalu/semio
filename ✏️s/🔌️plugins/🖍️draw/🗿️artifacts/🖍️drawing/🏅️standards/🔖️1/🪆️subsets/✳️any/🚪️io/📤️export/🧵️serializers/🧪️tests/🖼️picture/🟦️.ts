/** 🧪️ Exports carry the imported file itself: an independent SVG renderer and PDF.js show what `sharp` shows. */
import {describe,expect,test} from "bun:test";
import sharp from "sharp";
import {SvgWriteJob} from "../../🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/🟦️.ts";
import {PdfWriteJob} from "../../🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🟦️.ts";
import {pdfNodePixels} from "../../🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🧪️tests/🔮️oracle/🟦️.ts";
import {EpsWriteJob} from "../../🗿️artifacts/📜️eps/🔖️3.0/✳️any/🧵️write/🟦️.ts";
import {newPicture} from "../../../../../🧬️schema/🎬️scene/🖼️picture/🟦️.ts";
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
 return {assets:[{id:"photo",image,picture:newPicture(image.width,image.height,"image/jpeg",orientation,bytes)}],nodes:[{id:"layer",sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0] as const,visible:true,opacity:1,blendMode:"normal" as const,content:{kind:"image" as const,asset:"photo",width,height}}]};
}

function written(job:SvgWriteJob|PdfWriteJob|EpsWriteJob):Buffer{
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
 test("PDF takes an opaque png's own rows and never its pixels",async()=>{
  for(const palette of [false,true]){
   const bytes=new Uint8Array(await sharp(Buffer.from(Array.from({length:16*8},(_,at)=>at%16<8?[220,40,60]:[30,200,180]).flat()),{raw:{width:16,height:8,channels:3}}).png({palette}).toBuffer());
   const {data}=await sharp(bytes).ensureAlpha().raw().toBuffer({resolveWithObject:true});
   const scene:ScenePlanRead={assets:[{id:"photo",image:{width:0,height:0,pixels:new Uint8Array()},picture:newPicture(16,8,"image/png",1,bytes)}],nodes:[{id:"layer",sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0] as const,visible:true,opacity:1,blendMode:"normal" as const,content:{kind:"image" as const,asset:"photo",width:16,height:8}}]};
   const pdf=written(new PdfWriteJob(scene,{viewBox:[0,0,16,8],maxOutputBytes:1<<20,maxWork:1_000_000}));
   expect(pdf.toString("latin1")).toContain("/Filter /FlateDecode /DecodeParms << /Predictor 15");
   expect(far(await pdfNodePixels(pdf,16,8),data)).toBeLessThanOrEqual(2);
  }
 });
 test("PDF and EPS preserve bytes across one-byte PNG IDAT segments",async()=>{
  const original=await sharp(Buffer.from(Array.from({length:16*8},(_,at)=>at%16<8?[220,40,60]:[30,200,180]).flat()),{raw:{width:16,height:8,channels:3}}).png({palette:false}).toBuffer(),parts=[original.subarray(0,8)];
  for(let at=8;at<original.length;){const length=original.readUInt32BE(at),end=at+12+length,type=original.subarray(at+4,at+8).toString();if(type==="IDAT"){for(const byte of original.subarray(at+8,at+8+length)){const chunk=Buffer.alloc(13);chunk.writeUInt32BE(1,0);chunk.write("IDAT",4);chunk[8]=byte;chunk.writeUInt32BE(Bun.hash.crc32(chunk.subarray(4,9)),9);parts.push(chunk);}}else parts.push(original.subarray(at,end));at=end;}
  const segmented=Buffer.concat(parts),image={width:0,height:0,pixels:new Uint8Array()},make=(bytes:Uint8Array):ScenePlanRead=>({assets:[{id:"photo",image,picture:newPicture(16,8,"image/png",1,bytes)}],nodes:[{id:"layer",sourcePath:[0],lockedAncestors:0,groups:[],transform:[1,0,0,1,0,0],visible:true,opacity:1,blendMode:"normal",content:{kind:"image",asset:"photo",width:16,height:8}}]}),limits={viewBox:[0,0,16,8] as [number,number,number,number],maxOutputBytes:1<<20,maxWork:1_000_000};
  const segmentedPlan=make(segmented);(segmentedPlan.assets.at(0)!.picture!.page as any).stream=()=>{throw Error("whole stream materialization");};const pdf=written(new PdfWriteJob(segmentedPlan,limits)),pdfOriginal=written(new PdfWriteJob(make(original),limits)),eps=written(new EpsWriteJob(segmentedPlan,limits)),epsOriginal=written(new EpsWriteJob(make(original),limits));expect(pdf).toEqual(pdfOriginal);expect(eps).toEqual(epsOriginal);const pixels=await sharp(original).ensureAlpha().raw().toBuffer();expect(far(await pdfNodePixels(pdf,16,8),pixels)).toBeLessThanOrEqual(2);
  for(const [job,phase] of [[new PdfWriteJob(segmentedPlan,limits),"imageData"],[new EpsWriteJob(segmentedPlan,limits),"image"]] as const){const work=bank();let hit=false;for(let i=0;i<100000;i++){const progress=work.run(job,ledger=>job.advance(1,ledger),1).result;if(progress.phase===phase){hit=true;break;}if(progress.done)break;}expect(hit).toBe(true);job.cancel();expect(()=>job.result()).toThrow();const moved=job.intoRetirement();expect(moved.output).toBeNull();close(moved.job,work);}
 });
 test("EPS keeps the jpeg stream behind its own filter",async()=>{
  const source=await photo(6),eps=written(new EpsWriteJob({...plan(source,source.image.width,source.image.height),assets:[{id:"photo",image:{width:0,height:0,pixels:new Uint8Array()},picture:newPicture(source.image.width,source.image.height,"image/jpeg",6,source.bytes)}]},{viewBox:[0,0,source.image.width,source.image.height],maxOutputBytes:1<<20,maxWork:1_000_000}));
  const text=eps.toString("latin1");
  expect(text).toContain("/DCTDecode filter >> image");
  const body=text.slice(text.indexOf("/ReusableStreamDecode filter\n")+29,text.indexOf("~>"));
  expect(Buffer.from(ascii85(body)).equals(Buffer.from(source.bytes))).toBe(true);
 });
});

function ascii85(text:string):number[]{
 const out:number[]=[],digits=text.replace(/\s+/g,"");
 for(let at=0;at<digits.length;){
  if(digits[at]==="z"){out.push(0,0,0,0);at++;continue;}
  const group=digits.slice(at,at+5);at+=group.length;
  let value=0;for(let index=0;index<5;index++)value=value*85+(index<group.length?group.charCodeAt(index)-33:84);
  out.push(...[value>>>24,value>>>16&255,value>>>8&255,value&255].slice(0,group.length-1));
 }
 return out;
}
