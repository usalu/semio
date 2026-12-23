/** 📤️ Bounded base64 output agrees with the platform encoder and PNG fixture agrees with libvips. */
import {expect,test} from "bun:test";
import sharp from "sharp";
import fixture from "./🧫️fixtures/🔣️.json";
import {base64OutputPage} from "../🟦️.ts";
for(const row of fixture.base64Cases)test("Export base64 "+row.bytes.length,()=>{expect(new TextDecoder().decode(base64OutputPage(Uint8Array.from(row.bytes)))).toBe(row.expected);});
for(const length of fixture.boundaryLengths)test("Export chunk boundary "+length,()=>{
  const input=Uint8Array.from({length},(_,i)=>i%256),chunks:Uint8Array[]=[];
  for(let offset=0;offset<input.length;offset+=fixture.base64InputBytesPerGrant){const chunk=base64OutputPage(input.subarray(offset,offset+fixture.base64InputBytesPerGrant));expect(chunk.length).toBeLessThanOrEqual(fixture.outputChunkBytes);chunks.push(chunk);}
  expect(Buffer.concat(chunks).toString()).toBe(Buffer.from(input).toString("base64"));
});
test("Export refuses a base64 page above its grant",()=>{expect(()=>base64OutputPage(new Uint8Array(fixture.base64InputBytesPerGrant+1))).toThrow();});
test("Export PNG oracle preserves all RGBA channels",async()=>{
  const {width,height,pixels}=fixture.image;
  const png=await sharp(Uint8Array.from(pixels),{raw:{width,height,channels:4}}).png().toBuffer();
  const result=await sharp(png).raw().toBuffer({resolveWithObject:true});
  expect(result.info.width).toBe(width);expect(result.info.height).toBe(height);expect([...result.data]).toEqual(pixels);
});

const oddFile=process.env.RASTER_EXPORT_ODD_ORACLE_OUTPUT;
test.skipIf(!oddFile)("sharp reads the exported odd-sized image with its alpha",async()=>{
  const {width,height}=fixture.oddImage,{data,info}=await sharp(oddFile!).raw().toBuffer({resolveWithObject:true});
  expect([info.width,info.height,info.channels]).toEqual([width,height,4]);
  expect([...data]).toEqual(Array.from({length:width*height*4},(_,i)=>{const value=(i*37+Math.floor(i/5))%256;return i%4===3?Math.max(value,1):value;}));
});

const largeFile=process.env.RASTER_EXPORT_LARGE_ORACLE_OUTPUT;
test.skipIf(!largeFile)("sharp reads every layer of the large exported canvas",async()=>{
  const {columns,rows,layerWidth,layerHeight,translucentLayer,translucentAlpha,probe}=fixture.largeCanvas;
  const {data,info}=await sharp(largeFile!,{limitInputPixels:false}).raw().toBuffer({resolveWithObject:true});
  expect([info.width,info.height,info.channels]).toEqual([columns*layerWidth,rows*layerHeight,4]);
  for(let index=0;index<columns*rows;index++){
    const at=((Math.floor(index/columns)*layerHeight+probe.y)*info.width+(index%columns)*layerWidth+probe.x)*4;
    expect([...data.subarray(at,at+4)]).toEqual([probe.x%256,Math.floor(probe.y/8)%256,index*12,index===translucentLayer?translucentAlpha:255]);
  }
},60_000);

test("Export progress schema admits every localized stage",async()=>{
  const Ajv=(await import("ajv")).default,schema=(await import("../🧬️schema/🔣️.json")).default,validate=new Ajv().compile(schema);
  for(const [stage,labels] of Object.entries(fixture.labels))expect(validate({stage,...labels,completedUnits:1})).toBe(true);
  expect(validate({stage:"prepare",en:"Preparing",completedUnits:1})).toBe(false);
});

test("Export download command accepts no document edits",async()=>{
  const Ajv=(await import("ajv")).default,schema=(await import("../../🎮️commands/📤️export-png/🧬️schema/🔣️.json")).default,validate=new Ajv().compile(schema);
  expect(validate(fixture.download.args)).toBe(true);
  expect(validate({pixels:[]})).toBe(false);
  expect(validate({filename:"../image.png"})).toBe(false);
});

const jpegFile=process.env.RASTER_EXPORT_JPEG_ORACLE_OUTPUT;
const jpegSource=()=>{
  const {width,height}=fixture.jpegImage,pixels=Buffer.alloc(width*height*4),third=Math.ceil(width/3);
  for(let y=0;y<height;y++)for(let x=0;x<width;x++)pixels.set([Math.floor(x*255/(width-1)),Math.floor(y*255/(height-1)),((x+y)*2)%256,x<third?255:x<2*third?128:1],(y*width+x)*4);
  return pixels;
};
async function jpegError(file:Buffer) {
  const {width,height,backgroundRgb:[r,g,b]}=fixture.jpegImage;
  const flat=await sharp(jpegSource(),{raw:{width,height,channels:4}}).flatten({background:{r:r!,g:g!,b:b!}}).raw().toBuffer();
  const {data,info}=await sharp(file,{failOn:"warning"}).raw().toBuffer({resolveWithObject:true});
  expect([info.width,info.height,info.channels]).toEqual([width,height,3]);
  return data.reduce((sum,value,index)=>sum+Math.abs(value-flat[index]!),0)/data.length;
}
test("sharp's own JPEG of the flattened image meets the export error bound",async()=>{
  const {width,height,quality,background,maximumMeanError}=fixture.jpegImage;
  const file=await sharp(jpegSource(),{raw:{width,height,channels:4}}).flatten({background}).jpeg({quality,chromaSubsampling:"4:4:4"}).toBuffer();
  expect(await jpegError(file)).toBeLessThanOrEqual(maximumMeanError);
});
test.skipIf(!jpegFile)("sharp reads the exported odd-sized JPEG flattened over the background",async()=>{
  expect(await jpegError(Buffer.from(await Bun.file(jpegFile!).arrayBuffer()))).toBeLessThanOrEqual(fixture.jpegImage.maximumMeanError);
});

test("Export JPEG command admits the neutral argument cases",async()=>{
  const Ajv=(await import("ajv")).default,schema=(await import("../../🎮️commands/📤️export-jpeg/🧬️schema/🔣️.json")).default,validate=new Ajv().compile(schema);
  for(const row of fixture.jpegArguments.accepted)expect(validate(row)).toBe(true);
  for(const row of fixture.jpegArguments.refused)expect(validate(row)).toBe(false);
});

const formatsDirectory=process.env.RASTER_EXPORT_FORMATS_ORACLE_OUTPUT;
/** 🧮️ The odd-sized source the Rust format test exports. */
const formatsSource=()=>Array.from({length:fixture.oddImage.width*fixture.oddImage.height*4},(_,i)=>(i*37+Math.floor(i/5))%256);
test.skipIf(!formatsDirectory)("sharp reads the exported TIFF and WebP exactly and the GIF at its size",async()=>{
  const {width,height}=fixture.oddImage,expected=formatsSource();
  for(const name of ["image.tiff","image.webp"]){
    const {data,info}=await sharp(`${formatsDirectory}/${name}`,{failOn:"warning"}).raw().toBuffer({resolveWithObject:true});
    expect([info.width,info.height,info.channels]).toEqual([width,height,4]);
    expect([...data]).toEqual(expected);
  }
  const {data,info}=await sharp(`${formatsDirectory}/image.gif`,{failOn:"warning"}).ensureAlpha().raw().toBuffer({resolveWithObject:true});
  expect([info.width,info.height]).toEqual([width,height]);
  expect(Array.from({length:width*height},(_,i)=>data[i*4+3]===0)).toEqual(Array.from({length:width*height},(_,i)=>expected[i*4+3]!<128));
});

test("Export format commands accept no arguments",async()=>{
  const Ajv=(await import("ajv")).default,schema=(await import("../../🎮️commands/📤️export-formats/🧬️schema/🔣️.json")).default,validate=new Ajv().compile(schema);
  expect(validate({})).toBe(true);
  expect(validate({quality:90})).toBe(false);
});

test("Export progress schema admits every format stage",async()=>{
  const Ajv=(await import("ajv")).default,schema=(await import("../🧬️schema/🔣️.json")).default,validate=new Ajv().compile(schema);
  for(const row of fixture.formats)expect(validate({stage:row.stage,en:row.en,de:row.de,completedUnits:1})).toBe(true);
});
