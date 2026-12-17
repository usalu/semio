/** 🧪️ Funded PNG custody feeds a private, grant-metered base64 cursor and independent PNG oracle. */
import {test,expect} from "bun:test";
import Ajv from "ajv";
import sharp from "sharp";
import fixture from "./uri.json";
import schema from "./uri.schema.json";
import {PngEncodeJob} from "../🟦️.ts";
import {Base64EncodeWork,PngUriWork} from "../🎟️uri/🟦️.ts";
import {PreparedRasterSourceWork} from "../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/🖼️asset/🟦️.ts";
import {RetainedWorkLedger,type RetainedWorkGrant} from "../../../../🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
import {consumeRetainedProgress,remainingRetainedGrant} from "../../../../🧵️job/⏱️budget/🟨️.js";

test("funded raster PNG bytes feed private base64 before explicit retirement",async()=>{
 expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);
 for(const units of fixture.grants){
  const stock:RetainedWorkGrant={maximumItems:1_000_000,maximumCopyBytes:1<<20,maximumCapacityBytes:1<<20,maximumReleaseBytes:1<<20,maximumDepth:32};
  const used={copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0};
  const turn=<T>(owner:{advance(items:number,work:RetainedWorkLedger):T})=>{const left=remainingRetainedGrant(stock,used),work=new RetainedWorkLedger({...left,maximumItems:Math.min(units,left.maximumItems)});const result=owner.advance(units,work);consumeRetainedProgress(stock,used,work.receipt);return result;};
  const source={width:fixture.width,height:fixture.height,pixels:Uint8Array.from(fixture.rgba)},job=new PngEncodeJob(source,8192);
  while(!turn(job).done){}const moved=job.intoRetirement();expect(moved.output).not.toBeNull();
  const owner=moved.output!,bytes=owner.bytes,cursor=new PngUriWork(owner,8192);expect(()=>cursor.result()).toThrow();
  const before={...used};while(!turn(cursor).done){}const completed=cursor.intoRetirement(),encodedOwner=completed.output!,encoded=encodedOwner.bytes,uri=new TextDecoder().decode(encoded);expect(used.retainedCapacityBytes-before.retainedCapacityBytes).toBe(encoded.length);expect(used.copiedBytes-before.copiedBytes).toBe(encoded.length);
  expect(Buffer.from(uri.slice(uri.indexOf(",")+1),"base64")).toEqual(Buffer.from(bytes));expect(Array.from(await sharp(Buffer.from(bytes)).ensureAlpha().raw().toBuffer())).toEqual(fixture.rgba);
  while(!completed.job.terminalIsEmpty())turn(completed.job);expect(completed.job.nextDemand()).toEqual({copyBytes:0,capacityBytes:0,releaseBytes:0,depth:0});while(!encodedOwner.terminalIsEmpty())turn(encodedOwner);while(!moved.job.terminalIsEmpty())turn(moved.job);expect(owner.terminalIsEmpty()).toBe(true);expect(used.releasedBytes).toBeGreaterThanOrEqual(bytes.length+encoded.length);
 }
});

test("funded base64 refuses unfunded turns and retires cancelled partial output",()=>{
 const stock:RetainedWorkGrant={maximumItems:10000,maximumCopyBytes:10000,maximumCapacityBytes:10000,maximumReleaseBytes:10000,maximumDepth:32};
 const used={copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0};
 const cursor=new Base64EncodeWork(Uint8Array.from(fixture.rgba),8192,"data:image/png;base64,");
 const turn=(owner:{advance(items:number,work:RetainedWorkLedger):unknown},overrides:Partial<RetainedWorkGrant>={})=>{const work=new RetainedWorkLedger({...remainingRetainedGrant(stock,used),maximumItems:1,...overrides});owner.advance(1,work);consumeRetainedProgress(stock,used,work.receipt);return work.receipt;};
 const denied=turn(cursor,{maximumCapacityBytes:0});expect(denied.retainedCapacityBytes).toBe(0);expect(()=>cursor.result()).toThrow();
 turn(cursor);expect(used.retainedCapacityBytes).toBe(cursor.outputLength);
 const deniedCopy=turn(cursor,{maximumCopyBytes:0});expect(deniedCopy.copiedBytes).toBe(0);turn(cursor);expect(used.copiedBytes).toBe(1);
 cursor.cancel();expect(()=>cursor.result()).toThrow();const moved=cursor.intoRetirement();expect(moved.output).toBeNull();
 const deniedRelease=turn(moved.job,{maximumReleaseBytes:0});expect(deniedRelease.releasedBytes).toBe(0);expect(moved.job.terminalIsEmpty()).toBe(false);
 while(!moved.job.terminalIsEmpty())turn(moved.job);expect(used.releasedBytes).toBe(cursor.outputLength);
});

test("funded base64 advances a realistic byte span per turn",()=>{
 const bytes=Uint8Array.from({length:262144},(_,i)=>(i*37)&255),cursor=new Base64EncodeWork(bytes,500000,"data:image/png;base64,");
 const stock:RetainedWorkGrant={maximumItems:1_000_000,maximumCopyBytes:1_000_000,maximumCapacityBytes:1_000_000,maximumReleaseBytes:1_000_000,maximumDepth:32},used={copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0};
 let turns=0;const turn=<T>(owner:{advance(items:number,work:RetainedWorkLedger):T})=>{const work=new RetainedWorkLedger({...remainingRetainedGrant(stock,used),maximumItems:4096});const result=owner.advance(4096,work);consumeRetainedProgress(stock,used,work.receipt);turns++;return result;};
 while(!turn(cursor).done){}expect(turns).toBeLessThan(100);const moved=cursor.intoRetirement(),owner=moved.output!;expect(new TextDecoder().decode(owner.bytes)).toBe("data:image/png;base64,"+Buffer.from(bytes).toString("base64"));while(!moved.job.terminalIsEmpty())turn(moved.job);while(!owner.terminalIsEmpty())turn(owner);expect(used.releasedBytes).toBe(cursor.outputLength);
});

test("cancelled PNG URI owns and retires its exact PNG source",()=>{
 const stock:RetainedWorkGrant={maximumItems:100000,maximumCopyBytes:100000,maximumCapacityBytes:100000,maximumReleaseBytes:100000,maximumDepth:32},used={copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0};
 const turn=<T>(owner:{advance(items:number,work:RetainedWorkLedger):T})=>{const ledger=new RetainedWorkLedger({...remainingRetainedGrant(stock,used),maximumItems:1});const result=owner.advance(1,ledger);consumeRetainedProgress(stock,used,ledger.receipt);return result;};
 const png=new PngEncodeJob({width:fixture.width,height:fixture.height,pixels:Uint8Array.from(fixture.rgba)},8192);while(!turn(png).done){}const encoded=png.intoRetirement(),source=encoded.output!,work=new PngUriWork(source,8192);turn(work);turn(work);work.cancel();expect(()=>work.result()).toThrow();const cancelled=work.intoRetirement();expect(cancelled.output).toBeNull();while(!cancelled.job.terminalIsEmpty())turn(cancelled.job);expect(source.terminalIsEmpty()).toBe(true);while(!encoded.job.terminalIsEmpty())turn(encoded.job);expect(used.releasedBytes).toBe(used.retainedCapacityBytes);
});

test("prepared URI remains paired with its captured raster across replacement",async()=>{
 const stock:RetainedWorkGrant={maximumItems:100000,maximumCopyBytes:100000,maximumCapacityBytes:100000,maximumReleaseBytes:100000,maximumDepth:32},used={copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0};
 const turn=<T>(owner:{advance(items:number,work:RetainedWorkLedger):T})=>{const ledger=new RetainedWorkLedger({...remainingRetainedGrant(stock,used),maximumItems:7});const result=owner.advance(7,ledger);consumeRetainedProgress(stock,used,ledger.receipt);return result;};
 const original={id:"same",image:{width:fixture.width,height:fixture.height,pixels:Uint8Array.from(fixture.rgba)}},replacement={id:"same",image:{...original.image,pixels:new Uint8Array(original.image.pixels.length)}};
 const work=new PreparedRasterSourceWork(original,8192,8192);expect(()=>work.result()).toThrow();while(!turn(work).done){}const completed=work.intoRetirement(),visual=completed.output!;expect(visual.asset).toBe(original);expect(visual.asset).not.toBe(replacement);
 const text=new TextDecoder().decode(visual.uri.bytes),png=Buffer.from(text.slice(text.indexOf(",")+1),"base64");expect(Array.from(await sharp(png).ensureAlpha().raw().toBuffer())).toEqual(fixture.rgba);
 while(!completed.job.terminalIsEmpty())turn(completed.job);while(!visual.uri.terminalIsEmpty())turn(visual.uri);expect(used.releasedBytes).toBe(used.retainedCapacityBytes);
});

test("prepared raster cancellation closes private stages without publishing",()=>{
 for(const steps of [1,100]){
  const stock:RetainedWorkGrant={maximumItems:100000,maximumCopyBytes:100000,maximumCapacityBytes:100000,maximumReleaseBytes:100000,maximumDepth:32},used={copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0};
  const turn=<T>(owner:{advance(items:number,work:RetainedWorkLedger):T})=>{const ledger=new RetainedWorkLedger({...remainingRetainedGrant(stock,used),maximumItems:1});const result=owner.advance(1,ledger);consumeRetainedProgress(stock,used,ledger.receipt);return result;};
  const work=new PreparedRasterSourceWork({id:"same",image:{width:fixture.width,height:fixture.height,pixels:Uint8Array.from(fixture.rgba)}},8192,8192);for(let n=0;n<steps;n++)if(turn(work).done)break;work.cancel();const moved=work.intoRetirement();expect(moved.output).toBeNull();while(!moved.job.terminalIsEmpty())turn(moved.job);expect(used.releasedBytes).toBe(used.retainedCapacityBytes);
 }
});

test("URI admission refusal retains the completed PNG until funded close",()=>{
 const stock:RetainedWorkGrant={maximumItems:100000,maximumCopyBytes:100000,maximumCapacityBytes:100000,maximumReleaseBytes:100000,maximumDepth:32},used={copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0};
 const turn=<T>(owner:{advance(items:number,work:RetainedWorkLedger):T})=>{const ledger=new RetainedWorkLedger({...remainingRetainedGrant(stock,used),maximumItems:7});try{return owner.advance(7,ledger);}finally{consumeRetainedProgress(stock,used,ledger.receipt);}};
 const work=new PreparedRasterSourceWork({id:"same",image:{width:fixture.width,height:fixture.height,pixels:Uint8Array.from(fixture.rgba)}},8192,1);let refused=false;while(!refused){try{turn(work);}catch{refused=true;}}expect(()=>work.result()).toThrow();const moved=work.intoRetirement();expect(moved.output).toBeNull();while(!moved.job.terminalIsEmpty())turn(moved.job);expect(used.releasedBytes).toBe(used.retainedCapacityBytes);
});
