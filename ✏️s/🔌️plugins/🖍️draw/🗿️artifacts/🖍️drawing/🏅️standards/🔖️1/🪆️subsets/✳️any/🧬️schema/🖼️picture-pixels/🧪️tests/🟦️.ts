/** 🧪️ Stored pictures decode to the pixels `sharp` reads from the same files, and the refusals name their reason. */
import {describe,expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {inflateSync} from "node:zlib";
import sharp from "sharp";
import fixture from "../🧫️fixtures/🔣️.json";
import {ADMISSION_STEP_BYTES,AdmissionJob,EncodeJob,ENCODE_STEP_BYTES,encodePicture,AssetPixelsJob,admitPicture,assetName,PICTURE_FAULTS,PICTURE_FILE_LIMIT,cachedPicture,pictureContentHash,pictureDataUri,pictureKey,pictureOriginal,probePicture} from "../🟦️.ts";
import type {DrawingImageAsset} from "../../🟦️.ts";

const stock={maximumItems:4096,maximumCopyBytes:1<<30,maximumCapacityBytes:1<<30,maximumReleaseBytes:1<<29,maximumDepth:256};
const asset=(data:string,hash=createHash("sha256").update(Buffer.from(data,"base64")).digest("hex")):DrawingImageAsset=>{
 const info=probePicture(Buffer.from(data,"base64"));
 return {width:info.width,height:info.height,mediaType:info.mediaType,source:{kind:"inline",hash,data}} as unknown as DrawingImageAsset;
};
const run=(job:AssetPixelsJob,maximumItems=stock.maximumItems)=>{
 let completed=0;
 for(let turn=0;turn<1_000_000;turn++){
  const {progress,receipt}=job.advance({...stock,maximumItems});
  expect(receipt.copiedItems).toBeLessThanOrEqual(maximumItems);
  expect(progress.completed).toBeGreaterThanOrEqual(completed);
  completed=progress.completed;
  if(progress.done){expect(progress.completed).toBe(progress.total);return job.result()!;}
  expect(receipt.copiedItems).toBeGreaterThan(0);
 }
 throw new Error("the picture job did not finish");
};
const near=(actual:ArrayLike<number>,expected:ArrayLike<number>,tolerance:number)=>{
 expect(actual.length).toBe(expected.length);
 expect(Math.max(...Array.from(actual,(value,at)=>Math.abs(value-expected[at]!)))).toBeLessThanOrEqual(tolerance);
};
const foreign=async(data:Buffer)=>sharp(data).rotate().toColourspace("srgb").ensureAlpha().raw().toBuffer({resolveWithObject:true});

describe("stored picture pixels",()=>{
 for(const row of fixture.pictures)test(row.name,async()=>{
  const bytes=Buffer.from(row.data,"base64"),oracle=await foreign(bytes),metadata=await sharp(bytes).metadata(),info=probePicture(bytes),picture=asset(row.data);
  expect(info).toEqual({mediaType:row.mediaType as "image/png"|"image/jpeg",width:oracle.info.width,height:oracle.info.height,orientation:row.orientation as 1});
  expect(metadata.orientation??1).toBe(row.orientation);
  expect({width:oracle.info.width,height:oracle.info.height,pixels:Array.from(oracle.data)}).toEqual(row.upright);
  const image=run(new AssetPixelsJob(picture));
  expect([image.width,image.height]).toEqual([row.upright.width,row.upright.height]);
  near(image.pixels,oracle.data,row.tolerance);
  if (row.normalized !== undefined) expect(Array.from(image.pixels)).toEqual(row.normalized.pixels);
  expect(cachedPicture(pictureKey(picture))).toBe(image);
  const reduced=run(new AssetPixelsJob(picture,row.averaged.longestSide));
  expect([reduced.width,reduced.height]).toEqual([row.averaged.width,row.averaged.height]);
  near(reduced.pixels,row.averaged.pixels,row.tolerance);
  if (row.normalizedAveraged !== undefined) expect(Array.from(reduced.pixels)).toEqual(row.normalizedAveraged.pixels);
  expect(cachedPicture(pictureKey(picture),row.averaged.longestSide)).toBe(reduced);
  expect(cachedPicture(pictureKey(picture))).toBe(image);
  expect(pictureContentHash(bytes)).toBe(picture.source.hash);
  expect(Buffer.from(pictureKey(picture)).toString("hex")).toBe(picture.source.hash);
  expect(pictureOriginal(picture)).toEqual(pictureOriginal(structuredClone(picture)));
  expect(Buffer.from(pictureOriginal(picture)).equals(bytes)).toBe(true);
  expect(pictureDataUri(picture)).toBe(`data:${row.mediaType};base64,${row.data}`);
 });

 test("the fixtures hold the encodings they name",async()=>{
  const named=(name:string)=>Buffer.from(fixture.pictures.find(row=>row.name===name)!.data,"base64");
  expect((await sharp(named("png-16-bit")).metadata()).depth).toBe("ushort");
  expect(named("png-palette")[25]).toBe(3);
  expect((await sharp(named("jpeg-progressive")).metadata()).isProgressive).toBe(true);
  expect((await sharp(named("jpeg-grey")).metadata()).channels).toBe(1);
  for(const kind of ["png-rgba","jpeg"])expect(new Set(fixture.pictures.filter(row=>row.name.startsWith(`${kind}-orientation-`)).map(row=>row.orientation)).size).toBe(8);
 });

 test("a CMYK JPEG is refused with its code",async()=>{
  for(const row of fixture.refused){
   const bytes=Buffer.from(row.data,"base64");
   expect((await sharp(bytes).metadata()).space).toBe("cmyk");
   expect(()=>probePicture(bytes)).toThrow(new RangeError(row.code));
  }
 });

 test("other files are refused with their reason",()=>{
  const header=Buffer.from(fixture.pictures.find(row=>row.name==="png-palette")!.data,"base64");
  header.writeUInt32BE(65_536,16);header.writeUInt32BE(65_536,20);
  expect(()=>probePicture(Buffer.from("GIF89a"))).toThrow(PICTURE_FAULTS.unreadable);
  expect(()=>probePicture(Uint8Array.of(0xff,0xd8,0xff,0xc0,0,20,8,0,1,0,1,4,1,17,0,2,17,0,3,17,0,4,17,0))).toThrow(PICTURE_FAULTS.variant);
  expect(()=>probePicture(new Uint8Array(PICTURE_FILE_LIMIT+1))).toThrow(PICTURE_FAULTS.fileTooLarge);
  expect(()=>probePicture(header)).toThrow(PICTURE_FAULTS.tooManyPixels);
 });

 test("a truncated file is unreadable while it decodes",()=>{
  const row=fixture.pictures.find(row=>row.name==="jpeg-progressive")!,cut=Buffer.from(row.data,"base64").subarray(0,-20).toString("base64");
  expect(()=>run(new AssetPixelsJob(asset(cut)))).toThrow(PICTURE_FAULTS.unreadable);
 });

 test("small grants reach the same pixels, an empty grant does nothing and a cancelled job refuses",()=>{
  const row=fixture.pictures.find(row=>row.name==="png-rgba-orientation-7")!,picture=asset(row.data,"0".repeat(64));
  near(run(new AssetPixelsJob(picture),1).pixels,row.upright.pixels,row.tolerance);
  const job=new AssetPixelsJob(picture);
  expect(job.advance({...stock,maximumCopyBytes:0}).receipt.copiedItems).toBe(0);
  expect(job.advance({...stock,maximumDepth:0}).receipt.copiedItems).toBe(0);
  expect(job.result()).toBeUndefined();
  job.cancel();
  expect(()=>job.advance(stock)).toThrow(PICTURE_FAULTS.unreadable);
 });
});


const admit=(source:Uint8Array)=>{
 const job=new AdmissionJob(source);
 let completed=0;
 for(let turn=0;turn<1_000_000;turn++){
  const asset=job.advance(),progress=job.progress();
  expect(progress.completed).toBeGreaterThanOrEqual(completed);
  expect(progress.completed-completed).toBeLessThanOrEqual(2*ADMISSION_STEP_BYTES);
  completed=progress.completed;
  if(asset){expect(progress.completed).toBeLessThanOrEqual(progress.total);return {asset,turns:turn+1,file:Buffer.from(asset.source.data,"base64")};}
 }
 throw new Error("the admission did not finish");
};
const camera=(width=48,height=32)=>sharp(Buffer.alloc(width*height*3,0).map((_,at)=>(at*31+(at>>>7))%251),{raw:{width,height,channels:3}})
 .withExif({IFD0:{Make:"PRIVATE-CAMERA-MAKE",Model:"PRIVATE-CAMERA-MODEL",Artist:"PRIVATE-CAMERA-OWNER"},IFD2:{BodySerialNumber:"PRIVATE-CAMERA-SERIAL"},IFD3:{GPSLatitudeRef:"N",GPSLatitude:"47/1 22/1 3612/100"}})
 .withXmp('<x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="PRIVATE-CAMERA-XMP"/></rdf:RDF></x:xmpmeta>');
const traces=(bytes:Buffer)=>["PRIVATE-CAMERA-MAKE","PRIVATE-CAMERA-MODEL","PRIVATE-CAMERA-OWNER","PRIVATE-CAMERA-SERIAL","PRIVATE-CAMERA-XMP"].filter(trace=>bytes.includes(trace));
/** 🛰️ Whether IFD0 of an EXIF block points at position data (tag 0x8825). */
const positioned=(exif:Buffer|undefined)=>{
 if(!exif)return false;
 const tiff=exif.subarray(0,6).toString("latin1")==="Exif\0\0"?exif.subarray(6):exif,little=tiff[0]===0x49;
 const short=(at:number)=>little?tiff.readUInt16LE(at):tiff.readUInt16BE(at),directory=little?tiff.readUInt32LE(4):tiff.readUInt32BE(4);
 return Array.from({length:short(directory)},(_,entry)=>short(directory+2+entry*12)).includes(0x8825);
};

describe("picture admission",()=>{
 for(const format of ["jpeg","png"] as const)test(`a ${format} loses its position and camera data and keeps its orientation and pixels`,async()=>{
  const source=await camera().withMetadata({orientation:6})[format]().toBuffer(),before=await sharp(source).metadata();
  expect(before.orientation).toBe(6);
  expect(positioned(before.exif)).toBe(true);
  expect(traces(source).length).toBeGreaterThan(0);
  const {asset,file}=admit(source),after=await sharp(file).metadata();
  expect({width:asset.width,height:asset.height,mediaType:asset.mediaType}).toEqual({width:32,height:48,mediaType:`image/${format}`});
  expect(after.orientation).toBe(6);
  expect(positioned(after.exif)).toBe(false);
  expect(after.xmp).toBeUndefined();
  expect(traces(file)).toEqual([]);
  expect((await foreign(file)).data.equals((await foreign(source)).data)).toBe(true);
  expect(asset.source.hash).toBe(createHash("sha256").update(file).digest("hex"));
  expect(assetName(asset)).toBe(`image-asset-${asset.source.hash}`);
 });

 test("admission is repeatable and an admitted file admits to itself",async()=>{
  for(const format of ["jpeg","png"] as const){
   const source=await camera()[format]().toBuffer(),first=admit(source);
   expect(admitPicture(source)).toEqual(first.asset);
   expect(admit(first.file).asset).toEqual(first.asset);
  }
 });

 test("a large file is admitted over several turns into the same bytes",async()=>{
  const source=await camera(600,400).png({compressionLevel:0}).toBuffer(),{turns,asset,file}=admit(source);
  expect(turns).toBeGreaterThan(Math.ceil(file.length/ADMISSION_STEP_BYTES));
  expect(asset.source.data).toBe(file.toString("base64"));
  expect((await foreign(file)).data.equals((await foreign(source)).data)).toBe(true);
 });

 test("broken and truncated files are refused",async()=>{
  for(const format of ["jpeg","png"] as const){
   const source=await camera()[format]().toBuffer();
   for(const cut of [source.subarray(0,source.length-1),source.subarray(0,source.length>>1),source.subarray(0,12)])expect(()=>admitPicture(cut)).toThrow(PICTURE_FAULTS.unreadable);
  }
  expect(()=>admitPicture(Buffer.from("GIF89a"))).toThrow(PICTURE_FAULTS.unreadable);
  expect(()=>new AdmissionJob(new Uint8Array(PICTURE_FILE_LIMIT+1))).toThrow(PICTURE_FAULTS.fileTooLarge);
  for(const row of fixture.refused)expect(()=>admitPicture(Buffer.from(row.data,"base64"))).toThrow(new RangeError(row.code));
 });
});

const shade=(rule:string,x:number,y:number)=>{const noise=Math.imul(x*7919+y*104729+1,2654435761)>>>0;return rule==="flat"?[12,200,99,255]:rule==="gradient"?[x&255,y&255,(x+y)&255,255]:rule==="noise"?[noise&255,(noise>>>8)&255,(noise>>>16)&255,255]:[200,x&255,30,y&1?0:128];};
const shaded=(rule:string,width:number,height:number)=>{const pixels=new Uint8Array(width*height*4);for(let y=0;y<height;y++)for(let x=0;x<width;x++)pixels.set(shade(rule,x,y),(y*width+x)*4);return pixels;};

describe("converted pictures are written the same way everywhere",()=>{
 for(const row of fixture.encoded)test(`${row.rule} ${row.width}x${row.height}`,async()=>{
  const pixels=shaded(row.rule,row.width,row.height),file=encodePicture(row.width,row.height,pixels);
  expect([file.length,createHash("sha256").update(file).digest("hex")]).toEqual([row.bytes,row.sha256]);
  expect((await sharp(Buffer.from(file)).ensureAlpha().raw().toBuffer()).equals(Buffer.from(pixels))).toBe(true);
 });
 test("one turn writes at most one run of rows",()=>{
  const job=new EncodeJob(2400,1800,shaded("flat",2400,1800));let turns=0,completed=0;
  while(!job.advance()){expect(job.progress().completed-completed).toBe(ENCODE_STEP_BYTES);completed=job.progress().completed;turns++;}
  expect(turns+1).toBe(Math.ceil((2400*3+1)*1800/ENCODE_STEP_BYTES));
 });
});

test("16-bit PNG normalized fixture follows independent inflated sample words",()=>{
 const row=fixture.pictures.find(row=>row.name==="png-16-bit")!;
 if(row.normalized===undefined)throw Error("normalized fixture required");
 const png=Buffer.from(row.data,"base64"),chunks:Buffer[]=[];
 for(let at=8;at<png.length;){const length=png.readUInt32BE(at),kind=png.toString("ascii",at+4,at+8);if(kind==="IDAT")chunks.push(png.subarray(at+8,at+8+length));at+=length+12;}
 const bytes=inflateSync(Buffer.concat(chunks)),pixels:number[]=[];
 expect(bytes.length).toBe(75);
 for(let y=0;y<3;y++){expect(bytes[y*25]).toBe(0);for(let x=0;x<4;x++){for(let c=0;c<3;c++){const sample=bytes.readUInt16BE(y*25+1+(x*3+c)*2);pixels.push(Math.floor((sample+128)/257));}pixels.push(255);}}
 expect(pixels).toEqual(row.normalized.pixels);
 if(row.normalizedAveraged===undefined)throw Error("normalized reduction required");
 const reduced:number[]=[];
 for(let col=0;col<2;col++){for(let c=0;c<3;c++){let sum=0;for(let y=0;y<3;y++)for(let x=col*2;x<col*2+2;x++)sum+=pixels[(y*4+x)*4+c]!;reduced.push(Math.floor((sum+3)/6));}reduced.push(255);}
 expect(reduced).toEqual(row.normalizedAveraged.pixels);
});
