/** 🔄️ Tests for the rotation rules of fixed images: the verdict and the split of a wanted capacity against an independent oracle, hand-checked laws and the invariants of a split. */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdtempSync,realpathSync,rmSync}from"node:fs";
import{join}from"node:path";
import{testScratchRootV1}from"../../../../../../🧪️testing/🏖️sandbox/🟦️.ts";
import{acquireQueuedResourceLease,acquireResourceLease}from"../../../../../../🔒️leases/🟦️.ts";
import{testPythonV1}from"../../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{nativeImageShardCapBytesV1}from"../../🧩️shard/🟦️.ts";
import orderPolicy from"../../../../../../🔒️leases/🧭️order/🔣️policy.json"with{type:"json"};
import{queueMayProceedV1,writerPreferenceForResourceV1}from"../../../../../../🔒️leases/⚖️fairness/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import corpus from"./🔣️.json"with{type:"json"};
import{NATIVE_IMAGE_ROTATION_V1,nativeImageGrowCeilingBytesV1,nativeImageRotatableV1,nativeImageRotationBlockerV1,nativeImageRotationDrainMillisecondsV1,nativeImageRotationFloorBytesV1,nativeImageRotationPlanV1,nativeImageRotationSplitV1,nativeImageRotationV1}from"../🟦️.ts";
const GiB=1073741824;
const oracle=(()=>{
 const python=testPythonV1();if(python===null)throw Error("Python required by the rotation oracle");
 const result=spawnSync(python,["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});
 if(result.status!==0)throw result.error??Error(result.stderr);return JSON.parse(result.stdout) as{verdicts:string[];splits:number[][];ceilings:(number|null)[];plans:{action:string;blocker:string}[]};
})();
const factsOf=(row:typeof corpus.cases[number])=>({capacityBytes:row.capacityBytes,allocatedBytes:row.allocatedBytes,hostFreeBytes:row.hostFreeBytes,hostReserveBytes:row.hostReserveBytes,...("usedBytes"in row?{usedBytes:row.usedBytes as number}:{})});
test("the corpus is schema-valid",()=>{expect(validateJsonSchemaSubset(schema.definitions.Corpus,corpus,schema)).toEqual([]);});
test("the verdict of every case equals the independent oracle and the recorded answer",()=>{
 const ours:string[]=corpus.cases.map(row=>nativeImageRotationV1(row.platform,factsOf(row)));
 expect(ours).toEqual(oracle.verdicts);expect(ours).toEqual(corpus.cases.map(row=>row.verdict));
});
test("the split of every wanted capacity equals the independent oracle and the recorded answer",()=>{
 const ours=corpus.splits.map(row=>[...nativeImageRotationSplitV1(row.platform,row.wantBytes)]);
 expect(ours).toEqual(oracle.splits);expect(ours).toEqual(corpus.splits.map(row=>row.capacities));
});
test("law: the host of this incident rotates by draining, and only while it is below its reserve",()=>{
 const image={capacityBytes:96*GiB,allocatedBytes:47*GiB,usedBytes:12*GiB,hostReserveBytes:24*GiB};
 expect(nativeImageRotationV1("darwin",{...image,hostFreeBytes:20*GiB})).toBe("drain");
 expect(nativeImageRotationV1("darwin",{...image,hostFreeBytes:24*GiB})).toBe("rotate");
 expect(nativeImageRotationDrainMillisecondsV1("drain")).toBe(NATIVE_IMAGE_ROTATION_V1.drainMilliseconds);
 for(const verdict of["keep","kick","rotate"]as const)expect(nativeImageRotationDrainMillisecondsV1(verdict)).toBe(0);
});
test("law: an image within the cap is never rotated, whatever the host says",()=>{
 for(const platform of["darwin","linux","win32"]){
  const cap=nativeImageShardCapBytesV1(platform);
  for(const hostFreeBytes of[0,GiB,100*GiB])expect(nativeImageRotationV1(platform,{capacityBytes:cap,allocatedBytes:cap,usedBytes:0,hostFreeBytes,hostReserveBytes:24*GiB})).toBe("kick");
 }
});
test("law: an unmeasured image or a platform without images is always kept",()=>{
 expect(nativeImageRotationV1("darwin",{capacityBytes:96*GiB,allocatedBytes:47*GiB,hostFreeBytes:0,hostReserveBytes:24*GiB})).toBe("keep");
 expect(nativeImageRotationV1("freebsd",{capacityBytes:96*GiB,allocatedBytes:47*GiB,usedBytes:0,hostFreeBytes:0,hostReserveBytes:24*GiB})).toBe("keep");
});
test("law: more slack never turns an acting verdict into a keep (monotone in the used bytes)",()=>{
 for(const platform of["darwin","linux"])for(const capacityBytes of[16*GiB,96*GiB,300*GiB]){
  let acted=false;
  for(let used=60*GiB;used>=0;used-=GiB){
   const verdict=nativeImageRotationV1(platform,{capacityBytes,allocatedBytes:60*GiB,usedBytes:used,hostFreeBytes:GiB,hostReserveBytes:24*GiB});
   if(verdict!=="keep")acted=true;else expect(acted).toBe(false);
  }
 }
});
test("law: the slack floor is the larger of the bytes floor and its percentage",()=>{
 expect(nativeImageRotationFloorBytesV1(0)).toBe(NATIVE_IMAGE_ROTATION_V1.minimumSlackBytes);
 expect(nativeImageRotationFloorBytesV1(100*GiB)).toBe(10*GiB);
});
test("law: a split is the fewest aligned images within the cap that together hold the wanted bytes",()=>{
 for(const platform of["darwin","linux","win32"]){
  const cap=nativeImageShardCapBytesV1(platform);
  for(const want of[1,GiB,cap,cap+1,2*cap,2*cap+1,5*cap-7]){
   const split=nativeImageRotationSplitV1(platform,want);
   expect(split.length).toBe(Math.ceil(want/cap));
   for(const share of split){expect(share).toBeLessThanOrEqual(cap);expect(share%GiB).toBe(0);}
   expect(split.reduce((sum,share)=>sum+share,0)).toBeGreaterThanOrEqual(want);
  }
 }
 expect(nativeImageRotationSplitV1("darwin",0)).toEqual([]);expect(nativeImageRotationSplitV1("freebsd",GiB)).toEqual([]);
});
test("law: a drain is a queued exclusive turn that outranks later shared requests of an image without an expiry",()=>{
 expect(writerPreferenceForResourceV1(orderPolicy.fairness,"native-fixed-image:/cache/b/r")).toBe(Infinity);
 expect(NATIVE_IMAGE_ROTATION_V1.drainMilliseconds).toBeGreaterThan(0);
});
test("law: a waiting drain closes the queue to later builds of other processes and never to the descendants of a holder",()=>{
 const drain={pid:1,mode:"exclusive"as const,sharedCohort:false,yielding:false,arrivedAtMs:0},preference=writerPreferenceForResourceV1(orderPolicy.fairness,"native-fixed-image:/cache/b/r");
 for(const elapsed of[0,60000,NATIVE_IMAGE_ROTATION_V1.drainMilliseconds,24*3600000]){
  expect(queueMayProceedV1({pid:2,mode:"shared",sharedCohort:false,yielding:false,holdsShared:false},[drain],elapsed,preference)).toBe(false);
  expect(queueMayProceedV1({pid:3,mode:"shared",sharedCohort:false,yielding:false,holdsShared:true},[drain],elapsed,preference)).toBe(true);
 }
});
test("integration: a drain waits for the running holder and takes its turn the moment the holder is gone",async()=>{
 const directory=realpathSync(mkdtempSync(join(testScratchRootV1("rotation"),"drain-"))),resource="native-fixed-image:"+directory,signal=new AbortController().signal;
 try{
  const holder=await acquireResourceLease({directory,resource,mode:"shared",signal,timeoutMs:0});
  const started=Date.now(),drain=acquireQueuedResourceLease({directory,resource,mode:"exclusive",owner:"drain-"+process.pid,signal,timeoutMs:20000,yielding:false});
  let granted=false;void drain.then(()=>{granted=true;});
  await new Promise(done=>setTimeout(done,400));
  expect(granted).toBe(false);
  holder.release();
  const lease=await drain;expect(Date.now()-started).toBeLessThan(15000);lease.release();
  await expect(acquireQueuedResourceLease({directory,resource,mode:"exclusive",owner:"drain2-"+process.pid,signal,timeoutMs:10000,yielding:false}).then(next=>{next.release();return"free";})).resolves.toBe("free");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
test("the growth ceiling of every case equals the independent oracle and the recorded answer",()=>{
 const ours=corpus.growth.map(row=>{const bytes=nativeImageGrowCeilingBytesV1(row.platform,row.verdict as never,"volumeBytes"in row?row.volumeBytes as number:undefined);return Number.isFinite(bytes)?bytes:null;});
 expect(ours).toEqual(oracle.ceilings);expect(ours).toEqual(corpus.growth.map(row=>row.ceilingBytes));
});
test("the plan of every oversize image equals the independent oracle and the recorded answer: the fixture of the oversize to rotate path",()=>{
 const ours=corpus.plans.map(row=>nativeImageRotationPlanV1(row.platform,factsOf(row as never),row.journal as never));
 expect(ours.map(row=>({action:row.action,blocker:row.blocker}))).toEqual(oracle.plans as never);
 expect(ours.map(row=>({action:row.action,blocker:row.blocker}))).toEqual(corpus.plans.map(row=>({action:row.action,blocker:row.blocker})) as never);
});
test("law: only a journal that admits whole retirement is rotatable, and every other verdict names the step that unblocks it",()=>{
 for(const verdict of["admitted","lane-charges","empty","persistent-state","foreign-charge","incomplete-charge","unreadable"]as const){
  expect(nativeImageRotatableV1(verdict)).toBe(verdict==="admitted"||verdict==="lane-charges");
  expect(nativeImageRotationBlockerV1(verdict)==="none").toBe(verdict==="admitted"||verdict==="lane-charges"||verdict==="empty");
 }
});
test("law: an image that cannot be rotated never grows above the cap of its platform, whatever the volume",()=>{
 for(const platform of["darwin","linux","win32"])for(const volumeBytes of[undefined,64*GiB,244813135872,2*1024*GiB]){
  const cap=nativeImageShardCapBytesV1(platform,volumeBytes===undefined?undefined:{volumeBytes});
  for(const verdict of["empty","persistent-state","foreign-charge","incomplete-charge","unreadable"]as const)expect(nativeImageGrowCeilingBytesV1(platform,verdict,volumeBytes)).toBe(cap);
  for(const verdict of["admitted","lane-charges"]as const)expect(nativeImageGrowCeilingBytesV1(platform,verdict,volumeBytes)).toBeGreaterThanOrEqual(cap);
 }
 expect(nativeImageGrowCeilingBytesV1("freebsd","persistent-state")).toBe(Infinity);
});
test("law: a blocked plan never waits for a quiet moment: rotate and drain are reserved for rotatable journals",()=>{
 for(const verdict of["empty","persistent-state","foreign-charge","incomplete-charge","unreadable"]as const)for(const hostFreeBytes of[0,100*GiB]){
  const plan=nativeImageRotationPlanV1("darwin",{capacityBytes:96*GiB,allocatedBytes:47*GiB,usedBytes:12*GiB,hostFreeBytes,hostReserveBytes:24*GiB},verdict);
  expect(plan.action).toBe("blocked");expect(nativeImageRotationDrainMillisecondsV1(plan.action==="blocked"?"keep":plan.action)).toBe(0);
 }
});
