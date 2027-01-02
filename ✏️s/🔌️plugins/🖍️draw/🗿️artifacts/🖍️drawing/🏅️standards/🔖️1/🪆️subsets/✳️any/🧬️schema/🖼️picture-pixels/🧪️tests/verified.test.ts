import {PngDecodeJob} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/📷️png/📥️decode/🟦️.ts";
import {JpegDecodeJob} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/🟦️.ts";
import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import pictures from "../🧫️fixtures/🔣️.json";
import sharp from "sharp";
import rows from "../../✅️validation/🧪️asset-hash.json";
import { PictureIdentityJob, PngInfoJob, JpegInfoJob, AssetPixelsJob, admitPicture, pictureOriginal, probePicture } from "../🟦️.ts";

test("bounded picture identity follows the original source bytes",()=>{
 for(const row of rows.cases){
  let turns=0,accepted=false;
  try{const job=new PictureIdentityJob(row.data,row.hash);while(!job.advance()){expect(++turns).toBeLessThan(10000)}accepted=true}catch{}
  const digest=createHash("sha256").update(Buffer.from(row.data,"base64")).digest("hex");
  expect(accepted).toBe(row.valid);expect(accepted).toBe(digest===row.hash);
  if(row.name==="several funded chunks")expect(turns).toBeGreaterThan(1);
 }
});

test("original bytes come from the requested source even with duplicate claimed identities",()=>{
 const [a,b]=rows.cases;const item=(row:typeof a)=>({width:1,height:1,mediaType:"image/png" as const,source:{kind:"inline" as const,hash:row!.hash,data:row!.data}});
 const first=item(a),second=item(b);const actualA=pictureOriginal(first),actualB=pictureOriginal(second);
 expect(Buffer.from(actualA).toString("base64")).toBe(a!.data);
 expect(Buffer.from(actualB).toString("base64")).toBe(b!.data);
 actualB[0]^=255;expect(Buffer.from(pictureOriginal(second)).toString("base64")).toBe(b!.data);
});

test("bounded PNG metadata agrees with independent orientations and legacy probe",async()=>{
 for(const row of pictures.pictures.filter(row=>row.mediaType==="image/png")){const bytes=Buffer.from(row.data,"base64"),job=new PngInfoJob(bytes);let turns=0;while(!job.advance())expect(++turns).toBeLessThan(100000);expect(job.result()).toEqual(probePicture(bytes));const meta=await sharp(bytes).metadata();expect(job.result().orientation).toBe(meta.orientation??1);}
 const original=Buffer.from(rows.cases[0]!.data,"base64"),chunk=Buffer.from([0,0,0,0,116,69,88,116,0,0,0,0]),bytes=Buffer.concat([original.subarray(0,33),...Array.from({length:4000},()=>chunk),original.subarray(33)]),job=new PngInfoJob(bytes);let turns=0;while(!job.advance())turns++;expect(turns).toBeGreaterThanOrEqual(4000);expect(job.result()).toEqual(probePicture(bytes));
});

 test("bounded JPEG metadata agrees with independent orientations and probe",async()=>{
 for(const row of pictures.pictures.filter(row=>row.mediaType==="image/jpeg")){const bytes=Buffer.from(row.data,"base64"),job=new JpegInfoJob(bytes);let turns=0;while(!job.advance())expect(++turns).toBeLessThan(100000);expect(job.result()).toEqual(probePicture(bytes));const meta=await sharp(bytes).metadata();expect(job.result().orientation).toBe(meta.orientation??1);}
 for(const orientation of [1,2,3,4,5,6,7,8]){const bytes=await sharp(Buffer.from([40,80,120,60,90,130]),{raw:{width:2,height:1,channels:3}}).withMetadata({orientation}).jpeg().toBuffer(),job=new JpegInfoJob(bytes);while(!job.advance()){}const meta=await sharp(bytes).metadata();expect(job.result()).toEqual(probePicture(bytes));expect(job.result().orientation).toBe(meta.orientation??1);}
 const original=await sharp(Buffer.from([40,80,120]),{raw:{width:1,height:1,channels:3}}).jpeg().toBuffer(),segment=Buffer.from([255,254,0,2]),bytes=Buffer.concat([original.subarray(0,2),...Array.from({length:4000},()=>segment),original.subarray(2)]),job=new JpegInfoJob(bytes);let turns=0;while(!job.advance())turns++;expect(turns).toBeGreaterThanOrEqual(8000);expect(job.result()).toEqual(probePicture(bytes));
 });

test("one-pixel image reduction visits each source sample under its grant",async()=>{
 const original=await sharp({create:{width:64,height:64,channels:4,background:{r:70,g:110,b:160,alpha:1}}}).png().toBuffer(),asset=admitPicture(original),job=new AssetPixelsJob(asset,1),grant={maximumItems:1,maximumCopyBytes:1<<20,maximumCapacityBytes:1<<24,maximumReleaseBytes:1<<24,maximumDepth:64};let reductionTurns=0,done=false;for(let i=0;i<1000000;i++){const {progress,receipt}=job.advance(grant);expect(receipt.copiedItems).toBeLessThanOrEqual(1);if(progress.total===1)reductionTurns++;if(progress.done){done=true;break;}}expect(done).toBe(true);expect(reductionTurns).toBeGreaterThanOrEqual(4096);const expected=await sharp(original).resize(1,1).ensureAlpha().raw().toBuffer();expect([...job.result()!.pixels]).toEqual([...expected]);
});

test("funded PNG and JPEG decoder custody balances after transfer and cancellation",async()=>{
 const base=sharp({create:{width:8,height:8,channels:3,background:{r:70,g:110,b:160}}}),grant={maximumItems:1,maximumCopyBytes:1<<20,maximumCapacityBytes:1<<24,maximumReleaseBytes:1<<24,maximumDepth:64};
 for(const format of ["png","jpeg"] as const){const bytes=await base.clone().toFormat(format).toBuffer();for(const target of [100,1000,Number.MAX_SAFE_INTEGER]){const job=format==="png"?new PngDecodeJob({data:bytes,maxPixels:1000,maxBytes:1<<20,maxChunks:100}):new JpegDecodeJob({data:bytes,maxPixels:1000,maxBytes:1<<20,maxSegments:100,maxWorkingBytes:1<<24});let allocated=0,complete=false;for(let i=0;i<target;i++){const step=job.advance(grant);allocated+=step.receipt.retainedCapacityBytes;if(step.progress.done){complete=true;break;}}let transferred=0;if(complete){const taken=job.takeResult(grant)!;transferred=("value" in taken?taken.value:taken.image).pixels.length;}let released=0;for(let i=0;i<100000;i++){const step=job.retire(grant);released+=step.receipt.releasedBytes;if(step.done)break;if(i===99999)throw Error("codec retirement stalled");}expect(released+transferred).toBe(allocated);}}
});
