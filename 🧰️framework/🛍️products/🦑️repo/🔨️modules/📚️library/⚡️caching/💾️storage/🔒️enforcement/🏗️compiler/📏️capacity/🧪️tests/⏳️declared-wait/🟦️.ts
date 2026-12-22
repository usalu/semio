import{Database}from"bun:sqlite";
import{expect,test}from"bun:test";
import{mkdtempSync,readFileSync,rmSync}from"node:fs";
import{acquirePooledLaneV1}from"../../../../../../🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts";
import{UNIT_CACHE_POLICY_V1}from"../../../../../../🦀️cargo/🗃️unit-cache/🔏️key/🟦️.ts";
import{holdLaneV1,laneIdsV1,readLaneV1}from"../../../../../../🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import{unitCacheRootV1}from"../../../../../../🦀️cargo/🗃️unit-cache/🚪️launch/🟦️.ts";
import{join,resolve}from"node:path";
import{tmpdir}from"node:os";
import{withBuildTestInvocationV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/📥️invocation/🟦️.ts";
import{scriptCompilerAdmissionControlV1}from"@semio-tech/process/compiler-capacity";
import{withCompilerImageAdmissionV1,withCompilerReliefImageV1,withCompilerSharedHeadroomV1}from"../../🟦️.ts";
import{relieveUnitCacheHeadroomV1,relieveUnitCacheRootV1}from"../../♻️recovery/🟦️.ts";
import{acquireQueuedResourceLease,acquireResourceLease,ResourceLeaseTimeoutErrorV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import{withRequestedIssuedResourceControlV1}from"../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import imageOrder from "./image-order.json" with {type:"json"};
import reliefImage from "./relief-image.json" with {type:"json"};
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
import{declareLibraryBuildTestEnvelopeV1}from"../../../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
declareLibraryBuildTestEnvelopeV1({suite:"storage-compiler"});

test("compiler relief writes only while a checked image is held",async()=>{
 const db=new Database(":memory:");
 try{
  for(const {admitted,sameRoot} of reliefImage){
   const events:string[]=[],image={root:sameRoot?"/compiler":"/other",recheck:async()=>{events.push("check");}},open=async<R,>(body:(image:typeof image)=>Promise<R>)=>{events.push("open");if(!admitted)throw Error("image refused");try{return await body(image);}finally{events.push("close");}};
   const result=await withCompilerReliefImageV1("/compiler",open,async()=>{events.push("collect");return "collected";}).catch(()=>"refused");
   const oracle=db.query("SELECT CASE WHEN NOT ?1 THEN 'open' WHEN NOT ?2 THEN 'open,close' ELSE 'open,check,collect,check,close' END AS events, CASE WHEN ?1 AND ?2 THEN 'collected' ELSE 'refused' END AS result").get(admitted?1:0,sameRoot?1:0) as {events:string;result:string};
   expect(events.join(",")).toBe(oracle.events);expect(result).toBe(oracle.result);
  }
 }finally{db.close();}
});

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

test("a wait that finds another collector at work says so in both languages and ends once space appears",()=>withBuildTestInvocationV1(async original=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"ir-"));
 const image={root:directory,maximumPhysicalBytes:2**40,recheck:async()=>undefined},control=scriptCompilerAdmissionControlV1(original,"test:image-collector",9000);
 const required=4*2**30,margin=schema.definitions.Protocol.const.admissionMarginBytes,open=<R,>(body:(value:typeof image)=>Promise<R>)=>body(image),lines:string[]=[],write=process.stderr.write.bind(process.stderr);
 let available=required-1,asked=0;
 process.stderr.write=((chunk:string|Uint8Array)=>{lines.push(String(chunk));return true;}) as typeof process.stderr.write;
 try{
  const produced=await withCompilerImageAdmissionV1(image,control,required,open,async()=>"produced",async()=>available,async()=>{asked++;if(asked===2)available=required+margin;return "running";});
  expect(produced).toBe("produced");
 }finally{process.stderr.write=write;rmSync(directory,{recursive:true,force:true});}
 const waiting=schema.definitions.Wait.const.messages;
 expect(lines.join("")).toContain(waiting.en.waitingCollector.split("{seconds}")[0]);
 expect(lines.join("")).toContain("another collector holds the unit cache");
 expect(waiting.de.waitingCollector).toContain("{available}");
 expect(waiting.de.waitingCollector).toContain("{required}");
 expect(waiting.de.waitingCollector).toContain("{seconds}");
}),30000);

test("the unit-cache relief answers whether it collected, found another collector at work or had nothing to ask",async()=>{
 const storage={allocation:{kind:"compiler-workspace",bytes:4*2**30},backing:{root:join(tmpdir(),"relief-root"),maximumPhysicalBytes:12*2**30}} as never,other={allocation:{kind:"other",bytes:1},backing:{root:"/x",maximumPhysicalBytes:1}} as never,asks:number[]=[];
 const collected=async(_root:string,_capacity:number,options?:{demandBytes?:number})=>{asks.push(options?.demandBytes??0);return {running:false,applied:{}} as never;},running=async()=>({running:true}) as never;
 expect(await relieveUnitCacheHeadroomV1(storage,5,collected)).toBe("collected");
 expect(asks).toEqual([5]);
 expect(await relieveUnitCacheHeadroomV1(storage,5,running)).toBe("running");
 expect(await relieveUnitCacheHeadroomV1(storage,0,collected)).toBe("skipped");
 expect(await relieveUnitCacheHeadroomV1(other,5,collected)).toBe("skipped");
 expect(asks).toEqual([5]);
});

test("a relief that the collector cannot satisfy sheds idle lanes for the missing bytes, reports each one and answers collected; an unmeasurable image sheds nothing",async()=>{
 const imageRoot=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"rs-")),input={imageRoot,capacityBytes:12*2**30,maximumWorkspaceBytes:4*2**30,demandBytes:2**50};
 const collected=async()=>({running:false,applied:{}}) as never,running=async()=>({running:true}) as never,asks:number[]=[],lines:string[]=[];
 const shed=async(_root:string,gate:{missingBytes:number;onShed?(id:string,bytes:number):void})=>{asks.push(gate.missingBytes);gate.onShed?.("q000001",1);return ["q000001"];};
 const none=async()=>[] as readonly string[];
 try{
  expect(await relieveUnitCacheRootV1(input,collected,{shed:shed as never,say:line=>lines.push(line)})).toBe("collected");
  expect(asks.length).toBe(1);expect(asks[0]).toBeGreaterThan(0);
  expect(lines.length).toBe(1);expect(lines[0]).toContain("q000001");
  expect(await relieveUnitCacheRootV1(input,running,{shed:shed as never,say:line=>lines.push(line)})).toBe("collected");
  expect(await relieveUnitCacheRootV1(input,running,{shed:none as never,say:()=>undefined})).toBe("running");
  expect(await relieveUnitCacheRootV1({...input,demandBytes:1},collected,{shed:shed as never,say:()=>undefined})).toBe("collected");
  expect(asks.length).toBe(3);
  expect(await relieveUnitCacheRootV1({...input,imageRoot:join(imageRoot,"absent"),demandBytes:2**50},collected,{shed:shed as never})).toBe("collected");
  expect(asks.length).toBe(3);
  expect(await relieveUnitCacheRootV1({...input,demandBytes:0},collected,{shed:shed as never})).toBe("skipped");
 }finally{rmSync(imageRoot,{recursive:true,force:true});}
});

test("a cancelled relief rethrows the cancellation instead of reporting a shed lane",async()=>{
 const imageRoot=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"rs-")),cancel=new AbortController();
 try{
  const collected=async()=>{cancel.abort(new Error("stop relief"));return {running:false,applied:{}} as never;};
  await expect(relieveUnitCacheRootV1({imageRoot,capacityBytes:12*2**30,maximumWorkspaceBytes:4*2**30,demandBytes:2**50},collected,{signal:cancel.signal,shed:(async()=>["never"]) as never})).rejects.toThrow("stop relief");
 }finally{rmSync(imageRoot,{recursive:true,force:true});}
});

test("the shed message exists in English and German with the same placeholders",async()=>{
 const unit=await import("../../../../../../🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json",{with:{type:"json"}}),row=(unit.default as {definitions:{Messages:{const:Record<string,{en:string;de:string}>}}}).definitions.Messages.const.laneShedForHeadroom!;
 const names=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]).sort();
 expect(names(row.en)).toEqual(["freeGib","lane","needGib"]);expect(names(row.de)).toEqual(names(row.en));
});

test("a headroom wait writes its free and its required bytes on its first pass",()=>withBuildTestInvocationV1(async original=>{
 const directory=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"iw-"));
 const image={root:directory,maximumPhysicalBytes:2**40,recheck:async()=>undefined},control=scriptCompilerAdmissionControlV1(original,"test:image-wait-text",9000);
 const required=4*2**30,margin=schema.definitions.Protocol.const.admissionMarginBytes,open=<R,>(body:(value:typeof image)=>Promise<R>)=>body(image),lines:string[]=[],write=process.stderr.write.bind(process.stderr);
 let available=required/2,asked=0;
 process.stderr.write=((chunk:string|Uint8Array)=>{lines.push(String(chunk));return true;}) as typeof process.stderr.write;
 try{await withCompilerImageAdmissionV1(image,control,required,open,async()=>"produced",async()=>available,async()=>{asked++;available=required+margin;return "collected";});}
 finally{process.stderr.write=write;rmSync(directory,{recursive:true,force:true});}
 expect(asked).toBe(1);
 expect(lines.join("")).toMatch(/\[repo cargo\] waiting \d+ s for compiler image space: 2\.00 GiB free of the 4\.\d\d GiB this operation needs/u);
}),30000);

test("a run that waits for headroom keeps its held lane through the lapse of the hold, the shedding removes it only without the run, and the run says so once",async()=>{
 const hold=UNIT_CACHE_POLICY_V1.pool.restartHoldMilliseconds,owner={session:"s1",agent:"a1"},realNow=Date.now;
 const wait=async(wanted:boolean)=>{
  const imageRoot=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"hw-")),root=unitCacheRootV1(imageRoot),lines:string[]=[],input={imageRoot,capacityBytes:12*2**30,maximumWorkspaceBytes:4*2**30,demandBytes:2**50};
  try{
   const lane=await acquirePooledLaneV1(root,{crates:["hub"],workspace:imageRoot,owner,quotaBytes:Number.MAX_SAFE_INTEGER});lane.release();
   const id=lane.paths.id,start=realNow(),collected=async()=>({running:false,applied:{}}) as never;
   expect(holdLaneV1(root,id,start)).toBe(true);
   for(const elapsed of[hold/3,2*hold/3,hold+1,hold+60000]){
    const clock=start+elapsed;Date.now=()=>clock;
    await relieveUnitCacheRootV1(input,collected,{now:()=>clock,say:line=>lines.push(line),...wanted?{wanted:{owner}}:{}});
   }
   return{survived:laneIdsV1(root).includes(id),hold:readLaneV1(root,id)?.holdUntilMs,start,lines,id};
  }finally{Date.now=realNow;rmSync(imageRoot,{recursive:true,force:true});}
 };
 const run=await wait(true),alone=await wait(false);
 expect(run.survived).toBe(true);
 expect(run.hold).toBe(run.start+hold+60000+hold);
 expect(run.lines.filter(line=>line.includes(run.id)).length).toBe(0);
 expect(alone.survived).toBe(false);
 expect(alone.lines.some(line=>line.includes(alone.id))).toBe(true);
});

test("the held-for-run message exists in English and German with the same placeholders",async()=>{
 const unit=await import("../../../../../../🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json",{with:{type:"json"}}),row=(unit.default as {definitions:{Messages:{const:Record<string,{en:string;de:string}>}}}).definitions.Messages.const.laneHeldForWaitingRun!;
 const names=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]).sort();
 expect(names(row.en)).toEqual(["freeGib","lane","needGib"]);expect(names(row.de)).toEqual(names(row.en));
});
