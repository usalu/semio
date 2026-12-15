import{Database}from"bun:sqlite";
import{expect,test}from"bun:test";
import{mkdtempSync,readFileSync,rmSync}from"node:fs";
import{join,resolve}from"node:path";
import{tmpdir}from"node:os";
import{withBuildTestInvocationV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";
import{scriptCompilerAdmissionControlV1}from"@semio-tech/process/compiler-capacity";
import{withCompilerImageAdmissionV1,withCompilerSharedHeadroomV1}from"../../🟦️.ts";
import{acquireQueuedResourceLease,acquireResourceLease,ResourceLeaseTimeoutErrorV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{withRequestedIssuedResourceControlV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import imageOrder from "./image-order.json" with {type:"json"};
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
import{declareLibraryBuildTestEnvelopeV1}from"../../../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
declareLibraryBuildTestEnvelopeV1({suite:"storage-compiler"});

test("the compiler headroom wait polls until the headroom appears and honours cancellation",()=>withBuildTestInvocationV1(async original=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"dw-")),control=scriptCompilerAdmissionControlV1(original,"test:headroom-declared-wait",60000);
 const image={root:directory,maximumPhysicalBytes:2**40,recheck:async()=>undefined};
 let attempts=0;
 await withCompilerSharedHeadroomV1(image,directory,control,2**20,{version:1,wait:true},async()=>undefined,undefined,async()=>{attempts++;return attempts<3?0:2**30;});
 expect(attempts).toBeGreaterThanOrEqual(3);
}),60000);
test("the compiler capacity module paces its waits only through the declared wait",()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8");
 expect(source).not.toContain('node:timers/promises');
 expect(source).toContain("waitingDelayV1 as sleepV1");
});

test("headroom recovery never queues an exclusive writer request behind a long shared holder",()=>withBuildTestInvocationV1(async original=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"hr-")),control=scriptCompilerAdmissionControlV1(original,"test:headroom-no-queued-exclusive",60000),image={root:directory,maximumPhysicalBytes:2**40,recheck:async()=>undefined};
 let attempts=0;
 const holder=await acquireQueuedResourceLease({directory,resource:schema.definitions.Protocol.const.resource+":"+resolve(directory),mode:"shared",sharedCohort:true,owner:"long-shared-holder",control,signal:control.signal});
 try{
  const started=Date.now();
  await withCompilerSharedHeadroomV1(image,directory,control,2**20,{version:1,wait:true},async()=>undefined,async()=>undefined,async()=>{attempts++;return attempts<3?0:2**30;});
  expect(Date.now()-started).toBeLessThan(10000);
 }finally{holder.release();}
 expect(attempts).toBeGreaterThanOrEqual(3);
}),60000);

test("a producer releases the actual image read before recovery obtains a queued writer",()=>withBuildTestInvocationV1(async original=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"ia-"));
 const image={root:directory,maximumPhysicalBytes:2**40,recheck:async()=>undefined};
 const control=scriptCompilerAdmissionControlV1(original,"test:release-image-admission",6000);
 const resource=JSON.stringify(["test-native-fixed-image",directory]),events:string[]=[];
 let available=imageOrder.beforeBytes;
 let low!:()=>void;
 const firstLow=new Promise<void>(done=>{low=done;});
 const open=async<R>(callback:(value:typeof image)=>Promise<R>):Promise<R>=>{
  const lease=await acquireQueuedResourceLease({directory,resource,mode:"shared",owner:"image-reader",control,signal:control.signal});
  events.push("read-acquired");
  try{return await callback(image);}
  finally{lease.release();events.push("read-released");}
 };
 const compiler=()=>withCompilerImageAdmissionV1(image,control,imageOrder.requiredBytes,open,async opened=>{
  expect(opened).toBe(image);
  events.push("compile");
  return "produced";
 },async()=>{
  if(available<imageOrder.requiredBytes){events.push("low");low();}
  return available;
 });
 const recover=async()=>{
  await firstLow;
  const lease=await acquireQueuedResourceLease({directory,resource,mode:"exclusive",owner:"image-maintainer",control,signal:control.signal});
  events.push("reclaim");
  available=imageOrder.afterBytes;
  lease.release();
 };
 const sqlite=new Database(":memory:");
 try{
  expect((await Promise.all([compiler(),recover()]))[0]).toBe("produced");
  expect(events).toEqual(imageOrder.events);
  const position=(name:string)=>events.indexOf(name);
  expect(sqlite.query("select ? < ? and ? < ? as valid").get(position("read-released"),position("reclaim"),
   position("reclaim"),position("compile"))).toEqual({valid:1});
 }finally{sqlite.close();rmSync(directory,{recursive:true,force:true});}
}),10000);

test("a retained image reader excludes recovery until the compiler releases it",()=>withBuildTestInvocationV1(async original=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"ib-"));
 const control=scriptCompilerAdmissionControlV1(original,"test:previous-image-wait-order",6000);
 const resource=JSON.stringify(["test-native-fixed-image",directory]),options={directory,resource,control,signal:control.signal};
 const reader=await acquireQueuedResourceLease({...options,mode:"shared",owner:"image-reader"});
 const exclusive=()=>acquireResourceLease({...options,mode:"exclusive",timeoutMs:0});
 try{
  try{await expect(exclusive()).rejects.toBeInstanceOf(ResourceLeaseTimeoutErrorV1);}
  finally{reader.release();}
  const recovered=await exclusive();
  recovered.release();
 }finally{rmSync(directory,{recursive:true,force:true});}
}),10000);

test("a cancelled image admission releases its probe and never runs the compiler",()=>withBuildTestInvocationV1(async original=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"ic-"));
 const image={root:directory,maximumPhysicalBytes:2**40,recheck:async()=>undefined};
 const control=scriptCompilerAdmissionControlV1(original,"test:cancel-image-admission",6000);
 const resource=JSON.stringify(["test-native-fixed-image",directory]),cancellation=new AbortController();
 const reason=Error("stop during image wait"),events:string[]=[];
 try{
  const producer=withRequestedIssuedResourceControlV1(control,0,actual=>withCompilerImageAdmissionV1(
   image,actual,imageOrder.requiredBytes,async callback=>{
    const lease=await acquireQueuedResourceLease({directory,resource,mode:"shared",owner:"image-reader",control:actual,signal:actual.signal});
    events.push("read-acquired");
    try{return await callback(image);}
    finally{lease.release();events.push("read-released");}
   },async()=>{events.push("compile");},async()=>{cancellation.abort(reason);return imageOrder.beforeBytes;}),
  cancellation.signal);
  await expect(producer).rejects.toBe(reason);
  const writer=await acquireResourceLease({directory,resource,mode:"exclusive",control,signal:control.signal,timeoutMs:0});
  writer.release();
  events.push("reclaim");
  expect(events).toEqual(imageOrder.cancelledEvents);
 }finally{rmSync(directory,{recursive:true,force:true});}
}),10000);

test("an image admission asks to relieve the missing bytes, admits within the margin and states exact bytes when sizes round alike",()=>withBuildTestInvocationV1(async original=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"ir-"));
 const image={root:directory,maximumPhysicalBytes:2**40,recheck:async()=>undefined},control=scriptCompilerAdmissionControlV1(original,"test:image-relieve",6000);
 const required=4*2**30,margin=schema.definitions.Protocol.const.admissionMarginBytes,open=<R,>(body:(value:typeof image)=>Promise<R>)=>body(image),missing:number[]=[];
 let available=required-1;
 try{
  const produced=await withCompilerImageAdmissionV1(image,control,required,open,async()=>"produced",async()=>available,async bytes=>{missing.push(bytes);available=required+margin;});
  expect(produced).toBe("produced");
  expect(missing).toEqual([margin+1]);
  const refusal=await withCompilerImageAdmissionV1({...image,maximumPhysicalBytes:required},control,required,open,async()=>"never",async()=>required+margin-1).catch(error=>error as Error);
  expect(refusal).toBeInstanceOf(Error);
 }finally{rmSync(directory,{recursive:true,force:true});}
}),20000);
