/** 🧪️ Stored files stand upright and reach a page exactly as `sharp` and `zlib` read them. */
import {describe,expect,test} from "bun:test";
import {inflateSync} from "node:zlib";
import sharp from "sharp";
import {newPicture,pageImage,passes,scenePicture,uprightMatrix} from "../../🟦️.ts";

import {admitPicture,probePicture,JpegInfoJob} from "../../../../🖼️picture-pixels/🟦️.ts";

const stored={width:3,height:2,values:[10,60,110,160,210,250]};
const tagged=async(orientation:number)=>sharp(Buffer.from(stored.values.flatMap(value=>[value,value,value])),{raw:{width:3,height:2,channels:3}}).withMetadata({orientation}).png().toBuffer();
const solid=(channels:3|4)=>sharp(Buffer.alloc(6*channels,128),{raw:{width:3,height:2,channels}});

describe("scene pictures",()=>{
 for(const orientation of [1,2,3,4,5,6,7,8] as const)test(`orientation ${orientation} places every stored pixel where sharp does`,async()=>{
  const {data,info}=await sharp(await tagged(orientation)).rotate().raw().toBuffer({resolveWithObject:true});
  const [a,b,c,d,e,f]=uprightMatrix(orientation)??[1,0,0,1,0,0];
  stored.values.forEach((value,index)=>{
   const u=(index%3+0.5)/3,v=(Math.floor(index/3)+0.5)/2;
   const column=Math.floor((a*u+c*v+e)*info.width),row=Math.floor((b*u+d*v+f)*info.height);
   expect(data[(row*info.width+column)*info.channels]).toBe(value);
  });
 });
 test("only a grey or colour jpeg goes into a page whole",async()=>{
  for(const [file,colors] of [[await solid(3).jpeg().toBuffer(),3],[await solid(3).jpeg({progressive:true}).toBuffer(),3],[await solid(3).grayscale().toColourspace("b-w").jpeg().toBuffer(),1]] as const){
   const page=pageImage("image/jpeg",file)!;
   expect([page.filter,page.width,page.height,page.colors,page.stream().length]).toEqual(["dct",3,2,colors,file.length]);
  }
  expect(pageImage("image/jpeg",await solid(3).toColourspace("cmyk").jpeg().toBuffer())).toBeUndefined();
 });
 test("an opaque png hands a page its own compressed rows",async()=>{
  const file=await solid(3).png({adaptiveFiltering:false,palette:false}).toBuffer(),page=pageImage("image/png",file)!;
  expect([page.filter,page.width,page.height,page.colors]).toEqual(["pngRows",3,2,3]);
  expect(inflateSync(page.stream()).length).toBe(2*(1+9));
  const indexed=pageImage("image/png",await solid(3).png({palette:true,colours:256}).toBuffer());
  if(indexed)expect(indexed.palette.length%3).toBe(0);
 });
 test("deferred PNG page metadata retains export and passthrough semantics",async()=>{
  for(const channels of [3,4] as const){const bytes=await solid(channels).png({adaptiveFiltering:false,palette:false}).toBuffer(),asset=admitPicture(bytes),picture=scenePicture(asset,bytes,probePicture(bytes),true),eager=newPicture(asset.width,asset.height,"image/png",1,bytes);expect(passes("screen",picture)).toBe(false);expect(passes("svgFiles",picture)).toBe(true);expect(passes("pageFiles",picture)).toBe(passes("pageFiles",eager));if(eager.page){expect(picture.page?.filter).toBe(eager.page.filter);expect([...picture.page!.stream()]).toEqual([...eager.page.stream()]);}}
 });
 test("deferred JPEG page metadata preserves encoded passthrough",async()=>{const bytes=await solid(3).jpeg().toBuffer(),asset=admitPicture(bytes),picture=scenePicture(asset,bytes,probePicture(bytes),true);expect(passes("screen",picture)).toBe(false);expect(passes("pageFiles",picture)).toBe(true);expect([...picture.page!.stream()]).toEqual([...bytes]);});
 test("funded JPEG frame metadata avoids a second marker scan",async()=>{const bytes=await solid(3).jpeg().toBuffer(),asset=admitPicture(bytes),job=new JpegInfoJob(bytes);while(!job.advance()){}const picture=scenePicture(asset,bytes,job.result(),true,job.frameInfo()),marker=bytes[2];bytes[2]=0;expect(passes("pageFiles",picture)).toBe(true);expect(picture.page?.filter).toBe("dct");expect(picture.page?.stream()).toBe(bytes);bytes[2]=marker!;expect((await sharp(picture.page!.stream()).metadata()).width).toBe(3);});
 test("alpha, interlace and transparency need decoding",async()=>{
  expect(pageImage("image/png",await solid(4).png().toBuffer())).toBeUndefined();
  expect(pageImage("image/png",await solid(3).png({progressive:true}).toBuffer())).toBeUndefined();
  const jpeg=newPicture(3,2,"image/jpeg",1,await solid(3).jpeg().toBuffer()),alpha=newPicture(3,2,"image/png",1,await solid(4).png().toBuffer());
  expect([passes("svgFiles",alpha),passes("pageFiles",alpha),passes("pageFiles",jpeg),passes("whole",jpeg),passes("screen",jpeg)]).toEqual([true,false,true,false,false]);
 });
});

test("SVG requests decoded samples for WebP and for oriented images",()=>{
 const base={width:3,height:2,mediaType:"image/webp",bytes:new Uint8Array()} as const;
 expect(passes("svgFiles",{...base,orientation:1} as never)).toBe(false);
 expect(passes("svgFiles",{...base,orientation:6} as never)).toBe(false);
 expect(passes("svgFiles",{...base,mediaType:"image/jpeg",orientation:6})).toBe(false);
 expect(passes("svgFiles",{...base,mediaType:"image/jpeg",orientation:1})).toBe(true);
});
