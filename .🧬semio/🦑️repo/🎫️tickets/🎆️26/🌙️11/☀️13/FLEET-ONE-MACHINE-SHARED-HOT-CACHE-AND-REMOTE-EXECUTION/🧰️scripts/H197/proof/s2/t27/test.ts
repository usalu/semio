/** 🏦️ Contract of the host cache budget: the plan equals an independent Python model on seeded random machines and on the census of every real origin of the fleet store (host free bytes varied), keeps its invariants (budget, protected bucket, oldest-first by rebuild cost, shard cap, oversize images resharded), and the files the writers consult are closed, fresh and atomic.
 * @see ../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../m28.json"with{type:"json"};
import elasticPolicy from"../m32.json"with{type:"json"};
import{effectiveCapacityV1,pinHostFreeBytesForSizingV1,pinnedCapacityV1,plannedImageCapBytesV1}from"../m30.ts";
import{readyImageFactsV1,readyImageGrowableBytesV1,readyImageReliefV1}from"../m118.ts";
import{casBudgetCapBytesV1,casReserveBytesV1,measureCasPartitionV1}from"../m141.ts";
import{CAS_POLICY_V1}from"../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧬️schema/🟦️.ts";
import{createPartitionCensusMirrorV1}from"../m120.ts";
import{hostBudgetVictimsV1,type HostBudgetCandidateV1}from"../m7.ts";
import{createHostBudgetPortsV1,hostBudgetPartitionOfV1,type HostBudgetOperationsV1}from"../m12.ts";
import{issueNativeStorageRootCapabilityV1,nativeStorageLiveRootsV1}from"../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🛂️root-capability/🟦️.ts";
import{HostBudgetDeferredV1,executeHostBudgetPlanV1,hostBudgetExecutionLinesV1,hostBudgetExecutorStateFileV1,hostBudgetStepsV1,readHostBudgetExecutorStateV1,writeHostBudgetExecutorStateV1,type HostBudgetExecutorPortsV1,type HostBudgetImageStateV1,type HostBudgetStepV1,type HostBudgetStepsInputV1}from"../m6.ts";
import{writeHostBudgetCasQuotaV1,HOST_BUDGET_POLICY_V1 as policy,HOST_BUDGET_PURPOSES_V1 as purposes,allocateHostBudgetV1,hostBudgetBirthBytesV1,hostBudgetBucketOfV1,hostBudgetCasFileV1,hostBudgetImageCapBytesV1,hostBudgetInputFromCensusV1,hostBudgetLimitsV1,hostBudgetLinesV1,hostBudgetPlanFileV1,hostBudgetPurposeOfV1,readHostBudgetCasQuotaV1,readHostBudgetPlanV1,refreshHostBudgetV1,writeHostBudgetPlanV1,type HostBudgetCensusRowV1,type HostBudgetInputV1,type HostBudgetPlanV1}from"../m25.ts";

const GIB=2**30,oracle=fileURLToPath(new URL("file:///Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H197/proof/s2/m26.py")),scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const python=(args:readonly string[],input?:string):string=>{
 const run=spawnSync("python3",["-I",oracle,...args],{input,encoding:"utf8",maxBuffer:2**28});
 expect(run.status,run.stderr).toBe(0);return run.stdout;
};
const directory=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`host-budget-${label}-`));scratch.push(path);return path;};
const cases=JSON.parse(python(["gen","300","113"])) as{input:HostBudgetInputV1;expected:unknown}[];
const json=(value:unknown):unknown=>JSON.parse(JSON.stringify(value));

test("the plan equals the Python model on 300 seeded random machines and validates against its schema",()=>{
 expect(cases.length).toBe(300);
 cases.forEach((row,index)=>{
  expect(validateJsonSchemaSubset(schema.definitions.Input,row.input,schema),`input ${index}`).toEqual([]);
  const plan=allocateHostBudgetV1(row.input);
  expect(json(plan),`case ${index}`).toEqual(row.expected);
  expect(validateJsonSchemaSubset(schema.definitions.Plan,json(plan),schema),`plan ${index}`).toEqual([]);
 });
});

test("invariants: budget holds unless unmet, the bucket in use is never evicted, shards fit the cap, evictions follow age over rebuild cost",()=>{
 let evicting=0,unmet=0;
 const ages=policy.bucketAgesMilliseconds;
 for(const row of cases){
  const plan=allocateHostBudgetV1(row.input),byName=new Map(row.input.purposes.map(entry=>[entry.name,entry]));
  if(!plan.unmet)expect(plan.purposes.reduce((sum,entry)=>sum+entry.targetBytes,0)).toBeLessThanOrEqual(plan.budgetBytes);
  for(const eviction of plan.evictions)expect(eviction.bucket).toBeGreaterThan(0);
  for(const entry of plan.purposes){
   const source=byName.get(entry.name)!;
   expect(entry.usedAfterBytes).toBeGreaterThanOrEqual(source.buckets[0]!);
   expect(entry.shards.reduce((sum,value)=>sum+value,0)).toBe(source.imageless?0:entry.targetBytes);
   for(const shard of entry.shards)expect(shard).toBeLessThanOrEqual(row.input.policy.imageCapBytes);
  }
  if(plan.evictions.length>0)evicting++;if(plan.unmet)unmet++;
  const taken=new Map(plan.evictions.map(entry=>[`${entry.purpose}/${entry.bucket}`,entry.bytes])),last=plan.evictions[plan.evictions.length-1];
  if(last!==undefined&&!plan.unmet){
   const score=ages[last.bucket]!/byName.get(last.purpose)!.costMsPerGiB;
   for(const source of row.input.purposes)source.buckets.forEach((bytes,bucket)=>{if(bucket>0&&bytes>0&&ages[bucket]!/source.costMsPerGiB>score)expect(taken.get(`${source.name}/${bucket}`)??0).toBe(bytes);});
  }
 }
 expect(evicting).toBeGreaterThan(30);expect(unmet).toBeGreaterThan(0);
});

const origins="/Users/Shared/semio-store/v1/origins",censuses=(():{origin:string;platform:string;rows:HostBudgetCensusRowV1[]}[]=>{
 if(!existsSync(origins))return[];
 return readdirSync(origins).sort().flatMap(origin=>{
  try{const record=JSON.parse(readFileSync(join(origins,origin,"partitions.json"),"utf8"));return[{origin,platform:record.platform as string,rows:record.partitions as HostBudgetCensusRowV1[]}];}catch{return[];}
 });
})();

test.if(censuses.length>0)("simulation over the census of every origin of the fleet store: Python model agrees, every image fits its cap, oversize images are resharded, the budget follows the host's free bytes",()=>{
 const inputs=censuses.flatMap(entry=>[12,25,40,80].map(free=>({entry,free,input:hostBudgetInputFromCensusV1(entry.rows,{platform:entry.platform,totalBytes:228*GIB,freeBytes:free*GIB})})));
 const expected=JSON.parse(python(["plan"],JSON.stringify(inputs.map(row=>row.input)))) as unknown[];
 expect(expected.length).toBe(inputs.length);
 expect(inputs.length).toBeGreaterThanOrEqual(4);
 let births=0,oversize=0;const budgets=new Map<string,number[]>();
 inputs.forEach((row,index)=>{
  const plan=allocateHostBudgetV1(row.input);
  expect(json(plan),`${row.entry.origin} @${row.free}`).toEqual(expected[index]);
  for(const entry of plan.purposes)for(const shard of entry.shards)expect(shard).toBeLessThanOrEqual(row.input.policy.imageCapBytes);
  for(const purpose of row.input.purposes)if(purpose.images.some(image=>image.capacityBytes>row.input.policy.imageCapBytes)){
   oversize++;
   const shards=plan.purposes.find(entry=>entry.name===purpose.name)!.shards.length,fit=purpose.images.filter(image=>image.capacityBytes<=row.input.policy.imageCapBytes).length;
   expect(plan.actions.filter(action=>action.purpose===purpose.name&&action.kind==="retire").length).toBe(purpose.images.length-fit+Math.max(0,fit-shards));
   expect(plan.actions.filter(action=>action.purpose===purpose.name&&action.kind==="birth").length).toBe(Math.max(0,shards-fit));
  }
  births+=plan.actions.filter(action=>action.kind==="birth").length;
  const list=budgets.get(row.entry.origin)??[];list.push(plan.budgetBytes);budgets.set(row.entry.origin,list);
 });
 for(const list of budgets.values())for(let index=1;index<list.length;index++)expect(list[index]!).toBeGreaterThanOrEqual(list[index-1]!);
 expect(oversize).toBeGreaterThan(0);expect(births).toBeGreaterThan(0);
});

test("a census becomes an input whose buckets add up to the content and whose oversize image is flagged unmappable false",()=>{
 const rows:HostBudgetCensusRowV1[]=[
  {name:"r",bytes:60*GIB+7,allocatedBytes:0,capacityBytes:96*GIB,partial:false,top:[{path:"fixed.dmg",bytes:10*GIB,allocatedBytes:40*GIB}]},
  {name:"d",bytes:3*GIB,allocatedBytes:0,capacityBytes:36*GIB,partial:true,top:[]},
  {name:"c",bytes:1,allocatedBytes:1,partial:false,top:[]},
 ];
 const input=hostBudgetInputFromCensusV1(rows,{platform:"darwin",totalBytes:228*GIB,freeBytes:25*GIB,cas:{usedBytes:50*GIB}});
 expect(input.purposes.map(entry=>entry.name)).toEqual(["cas","d","r"]);
 const r=input.purposes.find(entry=>entry.name==="r")!;
 expect(r.buckets.reduce((sum,value)=>sum+value,0)).toBe(50*GIB+7);
 expect(r.images).toEqual([{id:"r",capacityBytes:96*GIB,usedBytes:50*GIB+7,physicalBytes:40*GIB,unmappable:false}]);
 expect(input.purposes.find(entry=>entry.name==="d")!.peakBytes).toBe(Math.floor(3*GIB*policy.peakPartialFactorPercent/100));
 expect(input.policy.imageCapBytes).toBe(32*GIB);
 const plan=allocateHostBudgetV1(input),limits=hostBudgetLimitsV1(plan,"r")!;
 expect(limits.imageCapBytes).toBeLessThanOrEqual(28*GIB);
 expect(plan.actions.some(action=>action.purpose==="r"&&action.kind==="retire")).toBe(true);
 expect(plan.actions.find(action=>action.purpose==="cas")?.kind).toBe("quota");
});

test("limits: a purpose name or its partition id resolves, cleanup is a bounded share of the bytes to evict",()=>{
 expect(hostBudgetPurposeOfV1("rust")).toBe("r");expect(hostBudgetPurposeOfV1("r")).toBe("r");expect(hostBudgetPurposeOfV1("cas")).toBe("cas");expect(hostBudgetPurposeOfV1("c")).toBeUndefined();
 for(const[name,row]of Object.entries(purposes)){expect(row.alignBytes).toBeGreaterThan(0);expect(row.floorBytes%row.alignBytes).toBe(0);expect(name.length).toBeGreaterThan(0);}
 const tight=cases.map(row=>allocateHostBudgetV1(row.input)).find(plan=>plan.evictions.length>0&&!plan.unmet)!;
 const purpose=tight.evictions[0]!.purpose,limits=hostBudgetLimitsV1(tight,purpose)!,total=tight.evictions.filter(entry=>entry.purpose===purpose).reduce((sum,entry)=>sum+entry.bytes,0);
 expect(limits.evictBytes).toBe(total);expect(limits.cleanupBytes).toBeGreaterThan(0);expect(limits.cleanupBytes).toBeLessThanOrEqual(total);
 expect(hostBudgetLimitsV1(undefined,"r")).toBeUndefined();expect(hostBudgetLimitsV1(tight,"zz")).toBeUndefined();
});

test("the plan file is atomic, closed, fresh: no plan, a stale plan, a damaged file and a foreign shape all mean no limit",()=>{
 const images=directory("plan"),plan=allocateHostBudgetV1(cases[0]!.input),now=1_800_000_000_000;
 expect(readHostBudgetPlanV1(images,now)).toBeUndefined();expect(hostBudgetImageCapBytesV1(images,"r",now)).toBe(Infinity);
 writeHostBudgetPlanV1(images,plan,"darwin",now);
 expect(readdirSync(join(images,"c"))).toEqual(["host-budget.json"]);
 expect(readHostBudgetPlanV1(images,now+1000)).toEqual(json(plan) as HostBudgetPlanV1);
 expect(readHostBudgetPlanV1(images,now+policy.maximumAgeMilliseconds+1)).toBeUndefined();
 const file=hostBudgetPlanFileV1(images);
 writeFileSync(file,"{not json");utimesSync(file,new Date(),new Date(Date.now()+5));expect(readHostBudgetPlanV1(images,now)).toBeUndefined();
 writeFileSync(file,JSON.stringify({version:1,atMs:now,platform:"darwin",plan:{budgetBytes:-1}}));utimesSync(file,new Date(),new Date(Date.now()+10));expect(readHostBudgetPlanV1(images,now)).toBeUndefined();
});

test("a refresh publishes the plan beside the images and the quota and reserve beside the store; the image cap is the largest planned shard",()=>{
 const images=directory("refresh"),cas=directory("cas"),now=1_800_000_000_000,rows:HostBudgetCensusRowV1[]=[{name:"r",bytes:70*GIB,allocatedBytes:0,capacityBytes:96*GIB,partial:false,top:[]},{name:"g",bytes:2*GIB,allocatedBytes:0,capacityBytes:6*GIB,partial:false,top:[]}];
 const plan=refreshHostBudgetV1({imagesDirectory:images,casRoot:cas,rows,platform:"darwin",totalBytes:228*GIB,freeBytes:60*GIB,casUsedBytes:30*GIB,nowMs:now})!;
 expect(plan.purposes.find(row=>row.name==="cas")).toBeDefined();
 const quota=readHostBudgetCasQuotaV1(cas,now)!;
 expect(quota.reserveBytes).toBe(plan.reserveBytes);expect(quota.quotaBytes).toBe(plan.purposes.find(row=>row.name==="cas")!.targetBytes);
 expect(existsSync(hostBudgetCasFileV1(cas))).toBe(true);
 const cap=hostBudgetImageCapBytesV1(images,"rust",now);
 expect(cap).toBeLessThanOrEqual(28*GIB);expect(cap).toBeGreaterThan(0);expect(hostBudgetImageCapBytesV1(images,"c",now)).toBe(Infinity);
 expect(refreshHostBudgetV1({imagesDirectory:images,rows,platform:"darwin",totalBytes:null,freeBytes:null,nowMs:now})).toBeUndefined();
 expect(readHostBudgetCasQuotaV1(cas,now+policy.maximumAgeMilliseconds+1)).toBeUndefined();
});

test("an unmet budget is told in both languages and a met one only in its plan line",()=>{
 const unmet=cases.map(row=>allocateHostBudgetV1(row.input)).find(plan=>plan.unmet)!,met=cases.map(row=>allocateHostBudgetV1(row.input)).find(plan=>!plan.unmet)!;
 const lines=hostBudgetLinesV1(unmet);
 expect(lines.length).toBe(4);expect(lines[0]).toContain("[repo cache] budget");expect(lines[1]).toContain("Budget");expect(lines[2]).toContain("short by");expect(lines[3]).toContain("zu knapp");
 expect(hostBudgetLinesV1(met).length).toBe(2);
 expect(lines.join("\n")).not.toMatch(/\{\w+\}/u);
});

const rows70:HostBudgetCensusRowV1[]=[{name:"r",bytes:70*GIB,allocatedBytes:0,capacityBytes:96*GIB,partial:false,top:[]}];

test("a new image is born at the planned share of its purpose, never below its need nor above the cap, an existing image keeps its receipt, and no plan means the floor",()=>{
 const images=directory("elastic"),now=Date.now(),rust=join(images,"r"),tools=join(images,"t"),rule=elasticPolicy.elastic.rust,need=8*GIB;
 pinHostFreeBytesForSizingV1(300*GIB);
 try{
  const plain=effectiveCapacityV1(rust,rule),toolsPlain=pinnedCapacityV1(tools,need);
  expect(toolsPlain).toBe(need);expect(hostBudgetBirthBytesV1(images,"t",need,now)).toBe(need);
  refreshHostBudgetV1({imagesDirectory:images,rows:rows70,platform:"darwin",totalBytes:228*GIB,freeBytes:60*GIB,nowMs:now});
  const cap=hostBudgetImageCapBytesV1(images,"r",now);
  expect(cap).toBeLessThan(plain);
  expect(plannedImageCapBytesV1(rust,rule.floorBytes,rule.alignBytes)).toBe(Math.max(rule.floorBytes,Math.floor(cap/rule.alignBytes)*rule.alignBytes));
  expect(effectiveCapacityV1(rust,rule)).toBeLessThanOrEqual(Math.max(rule.floorBytes,cap));expect(effectiveCapacityV1(rust,rule)).toBeGreaterThanOrEqual(rule.floorBytes);
  const planned=hostBudgetLimitsV1(readHostBudgetPlanV1(images,now),"r")!;
  expect(hostBudgetBirthBytesV1(images,"rust",rule.floorBytes,now)).toBe(Math.ceil(Math.max(rule.floorBytes,planned.imageCapBytes)/1048576)*1048576);
  expect(hostBudgetBirthBytesV1(images,"zz",need,now)).toBe(need);
  expect(hostBudgetBirthBytesV1(images,"l",1,now)).toBe(purposes.l!.floorBytes);
  mkdirSync(rust,{recursive:true});writeFileSync(join(rust,"image.json"),JSON.stringify({maximumPhysicalBytes:96*GIB}));
  expect(effectiveCapacityV1(rust,rule)).toBe(96*GIB);
  mkdirSync(tools,{recursive:true});writeFileSync(join(tools,"image.json"),JSON.stringify({maximumPhysicalBytes:3*GIB}));
  expect(pinnedCapacityV1(tools,need)).toBe(3*GIB);
  writeFileSync(join(tools,"image.json"),"{broken");expect(pinnedCapacityV1(tools,need)).toBe(toolsPlain);
 }finally{pinHostFreeBytesForSizingV1(undefined);}
});

test("the image guard reads the plan: growth stops at the planned cap and the planned eviction becomes relief the collectors run",()=>{
 const workspace=directory("guard"),images=join(workspace,".cache","b"),now=Date.now();
 mkdirSync(join(images,"r","m"),{recursive:true});
 const facts=(path:string)=>path.endsWith(join("r","m"))?{freeBytes:10*GIB,totalBytes:40*GIB}:{freeBytes:100*GIB,totalBytes:200*GIB};
 const before=readyImageFactsV1(workspace,"workspace",facts,undefined,()=>true);
 expect(before.length).toBe(1);expect(before[0]!.capBytes).toBeUndefined();expect(before[0]!.cleanupBytes).toBeUndefined();expect(readyImageReliefV1(before)).toBeNull();
 const plan={budgetBytes:30*GIB,reserveBytes:18*GIB,physicalNowBytes:40*GIB,unmet:false,deficitBytes:0,evictions:[{purpose:"r",bucket:4,bytes:8*GIB}],purposes:[{name:"r",usedBeforeBytes:30*GIB,usedAfterBytes:22*GIB,commitBytes:27*GIB,targetBytes:22*GIB,shards:[20*GIB]}],actions:[]};
 writeHostBudgetPlanV1(images,plan,"darwin",now);
 const after=readyImageFactsV1(workspace,"workspace",facts,undefined,()=>true)[0]!;
 expect(after.capBytes).toBe(20*GIB);expect(after.cleanupBytes).toBe(2*GIB);
 const relief=readyImageReliefV1([after])!;
 expect(relief.partition).toBe("r");expect(relief.needed-relief.available).toBe(2048);
 expect(readyImageGrowableBytesV1({totalBytes:10*GIB,hostFreeBytes:100*GIB})).toBeGreaterThan(readyImageGrowableBytesV1({totalBytes:10*GIB,hostFreeBytes:100*GIB,capBytes:20*GIB}));
 expect(readyImageGrowableBytesV1({totalBytes:10*GIB,hostFreeBytes:100*GIB,capBytes:20*GIB})).toBe(10*GIB);
 const done=readyImageFactsV1(workspace,"workspace",path=>path.endsWith(join("r","m"))?{freeBytes:18*GIB,totalBytes:40*GIB}:{freeBytes:100*GIB,totalBytes:200*GIB},undefined,()=>true)[0]!;
 expect(done.cleanupBytes).toBeUndefined();
});

test("the content-addressed store reads quota and reserve where its partition is measured",()=>{
 const root=directory("cas"),now=Date.now(),total=926*GIB,base=casBudgetCapBytesV1(CAS_POLICY_V1,{totalBytes:total}),quota=Math.max(CAS_POLICY_V1.minimumCapBytes,GIB)*2;
 expect(quota).toBeLessThan(base);
 expect(casBudgetCapBytesV1(CAS_POLICY_V1,{totalBytes:total,budget:{quotaBytes:quota,reserveBytes:0}})).toBe(quota);
 expect(casBudgetCapBytesV1(CAS_POLICY_V1,{totalBytes:total,budget:{quotaBytes:0,reserveBytes:0}})).toBe(base);
 expect(casBudgetCapBytesV1(CAS_POLICY_V1,{totalBytes:total,budget:{quotaBytes:1,reserveBytes:0}})).toBe(CAS_POLICY_V1.minimumCapBytes);
 const plain=casReserveBytesV1(CAS_POLICY_V1,{totalBytes:228*GIB}),raised=casReserveBytesV1(CAS_POLICY_V1,{totalBytes:228*GIB,budget:{quotaBytes:1,reserveBytes:100*GIB}});
 expect(plain).toBeLessThan(100*GIB);expect(raised).toBe(100*GIB);
 expect(casReserveBytesV1(CAS_POLICY_V1,{totalBytes:100*GIB,budget:{quotaBytes:1,reserveBytes:900*GIB}})).toBe(50*GIB);
 writeHostBudgetCasQuotaV1(root,quota,30*GIB,now);
 expect(measureCasPartitionV1(root)?.budget).toEqual({quotaBytes:quota,reserveBytes:30*GIB});
});

test("the census mirror publishes the plan beside the images from the census it just took",async()=>{
 const root=directory("mirror"),store=directory("store");let clock=0;
 const record={version:1 as const,origin:"g1-test",platform:"darwin" as const,atMs:1,elapsedMs:1,partitions:[{name:"r",files:1,directories:1,bytes:70*GIB,allocatedBytes:70*GIB,capacityBytes:96*GIB,partial:false,top:[]}],volume:{freeBytes:60*GIB,totalBytes:228*GIB,freeInodes:null,totalInodes:null}};
 const mirror=createPartitionCensusMirrorV1({root,store,origin:"g1-test",now:()=>clock,census:async()=>record});
 clock=10**12;
 expect(await mirror.tick()).toBe(true);
 const plan=readHostBudgetPlanV1(join(root,".cache","b"),clock)!;
 expect(plan.purposes.map(row=>row.name)).toEqual(["r"]);
 expect(plan.purposes[0]!.shards.length).toBeGreaterThanOrEqual(2);
 expect(plan.actions.filter(action=>action.kind==="retire").length).toBe(1);
});


/** ✋️ the lane H122 additions: last-use buckets from the census, victims, the executor */
test("a census with last-use bytes becomes the buckets of the plan input (exact when they add up, scaled when the scan was cut), without them the policy's unknown-age shares remain",()=>{
 const ages=[1*GIB,2*GIB,3*GIB,4*GIB,5*GIB,35*GIB],content=50*GIB,row:HostBudgetCensusRowV1={name:"r",bytes:content+10*GIB,allocatedBytes:0,capacityBytes:30*GIB,ageBytes:ages,partial:false,top:[{path:"fixed.dmg",bytes:10*GIB,allocatedBytes:12*GIB}]};
 const bucketsOf=(value:HostBudgetCensusRowV1)=>hostBudgetInputFromCensusV1([value],{platform:"darwin",totalBytes:228*GIB,freeBytes:60*GIB}).purposes[0]!.buckets;
 expect(bucketsOf(row)).toEqual(ages);
 const scaled=bucketsOf({...row,ageBytes:ages.map(value=>value/2)});
 expect(scaled.reduce((sum,value)=>sum+value,0)).toBe(content);expect(scaled.slice(1)).toEqual(ages.slice(1));
 const unknown=bucketsOf({...row,ageBytes:undefined});
 expect(unknown.reduce((sum,value)=>sum+value,0)).toBe(content);expect(unknown[5]).toBe(Math.floor(content*policy.unknownAgeSharePercents[5]!/100));
 expect(bucketsOf({...row,ageBytes:[0,0,0,0,0,0]})).toEqual(unknown);expect(bucketsOf({...row,ageBytes:[1,2,3]})).toEqual(unknown);
 const old=hostBudgetInputFromCensusV1([{...row,capacityBytes:30*GIB}],{platform:"darwin",totalBytes:228*GIB,freeBytes:14*GIB});
 const plan=allocateHostBudgetV1(old);
 expect(plan.evictions[0]).toEqual({purpose:"r",bucket:5,bytes:35*GIB});
 expect(plan.evictions.map(entry=>entry.bucket)).toEqual([5,4,3,2,1].slice(0,plan.evictions.length));
});

test("the last-use bucket of an age follows the authored bounds",()=>{
 const[b0,b1,b2,b3,b4]=policy.bucketBoundsMilliseconds as readonly number[];
 expect([0,b0!,b0!+1,b1!,b1!+1,b2!,b2!+1,b3!,b3!+1,b4!,b4!+1,10**12,-5].map(hostBudgetBucketOfV1)).toEqual([0,0,1,1,2,2,3,3,4,4,5,5,0]);
 expect(policy.bucketBoundsMilliseconds.length+1).toBe(policy.bucketAgesMilliseconds.length);
});

test("a partly oversize purpose retires only its oversize images, keeps the fitting ones as shards and births the rest, so the next plan after a birth is quiet",()=>{
 const base=(images:HostBudgetInputV1["purposes"][number]["images"])=>({host:{totalBytes:926*GIB,freeBytes:400*GIB},policy:{reserveFloorBytes:10*GIB,reserveFractionPercent:8,maxSharePercent:60,headroomNum:1,headroomDen:4,imageCapBytes:32*GIB,shardFillNum:7,shardFillDen:8},purposes:[{name:"r",floorBytes:4*GIB,alignBytes:GIB,costMsPerGiB:900000,peakBytes:70*GIB,imageless:false,buckets:[0,0,0,0,0,52*GIB],images}]});
 const monolith=allocateHostBudgetV1(base([{id:"r",capacityBytes:96*GIB,usedBytes:52*GIB,physicalBytes:60*GIB,unmappable:false}]));
 const births=monolith.actions.filter(action=>action.kind==="birth");
 expect(monolith.actions.filter(action=>action.kind==="retire").map(action=>action.image)).toEqual(["r"]);expect(births.length).toBeGreaterThanOrEqual(2);
 const after=allocateHostBudgetV1(base([{id:"r",capacityBytes:96*GIB,usedBytes:0,physicalBytes:60*GIB,unmappable:false},...births.map((action,index)=>({id:`s${index}`,capacityBytes:action.toBytes,usedBytes:action.toBytes/2,physicalBytes:action.toBytes/2,unmappable:true}))]));
 expect(after.actions.filter(action=>action.kind==="birth")).toEqual([]);
 expect(after.actions.filter(action=>action.kind==="retire").map(action=>action.image)).toEqual(["r"]);
 expect(after.actions.filter(action=>action.kind!=="retire"&&action.kind!=="keep"&&action.kind!=="quota").length).toBe(0);
});

const victimCases=JSON.parse(python(["gen-victims","300","122"])) as{input:Parameters<typeof hostBudgetVictimsV1>[0];expected:unknown}[];
test("victims: the planned evictions become oldest-first victims equal to the Python model on 300 seeded cases and validate against the schema",()=>{
 let chosen=0,short=0;
 victimCases.forEach((row,index)=>{
  expect(validateJsonSchemaSubset(schema.definitions.VictimInput,row.input,schema),`input ${index}`).toEqual([]);
  const result=hostBudgetVictimsV1(row.input);
  expect(json(result),`case ${index}`).toEqual(row.expected);
  expect(validateJsonSchemaSubset(schema.definitions.VictimPlan,json(result),schema),`plan ${index}`).toEqual([]);
  chosen+=result.victims.length;short+=Object.values(result.shortBytes).filter(value=>value>0).length;
 });
 expect(chosen).toBeGreaterThan(300);expect(short).toBeGreaterThan(0);
});

test("victims: a SQLite window query chooses the same victims (third-party oracle), none is younger than the youngest planned bucket, oldest first, overshoot below one candidate",()=>{
 const database=new Database(":memory:");
 try{
  database.run("CREATE TABLE c(purpose TEXT,id TEXT,bytes INTEGER,lastUse INTEGER)");
  for(const[index,row]of victimCases.entries()){
   database.run("DELETE FROM c");
   const insert=database.prepare("INSERT INTO c VALUES(?,?,?,?)");
   for(const candidate of row.input.candidates)insert.run(candidate.purpose,candidate.id,candidate.bytes,candidate.lastUseMs);
   const result=hostBudgetVictimsV1(row.input),sql:string[]=[];
   for(const[purpose,target]of Object.entries(result.plannedBytes)){
    const youngest=Math.min(...row.input.evictions.filter(entry=>entry.purpose===purpose).map(entry=>entry.bucket));
    const rows=database.query(`SELECT id FROM (SELECT id,lastUse,SUM(bytes) OVER (ORDER BY lastUse,id ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING) AS before,CASE WHEN ${row.input.nowMs}-lastUse<=600000 THEN 0 WHEN ${row.input.nowMs}-lastUse<=3600000 THEN 1 WHEN ${row.input.nowMs}-lastUse<=21600000 THEN 2 WHEN ${row.input.nowMs}-lastUse<=86400000 THEN 3 WHEN ${row.input.nowMs}-lastUse<=604800000 THEN 4 ELSE 5 END AS bucket FROM c WHERE purpose=? AND CASE WHEN ${row.input.nowMs}-lastUse<=600000 THEN 0 WHEN ${row.input.nowMs}-lastUse<=3600000 THEN 1 WHEN ${row.input.nowMs}-lastUse<=21600000 THEN 2 WHEN ${row.input.nowMs}-lastUse<=86400000 THEN 3 WHEN ${row.input.nowMs}-lastUse<=604800000 THEN 4 ELSE 5 END>=?) WHERE COALESCE(before,0)<? ORDER BY lastUse,id`).all(purpose,youngest,target) as{id:string}[];
    sql.push(...rows.map(entry=>`${purpose}/${entry.id}`));
   }
   expect(result.victims.map(victim=>`${victim.purpose}/${victim.id}`),`case ${index}`).toEqual(sql);
   for(const purpose of Object.keys(result.plannedBytes)){
    const mine=result.victims.filter(victim=>victim.purpose===purpose),youngest=Math.min(...row.input.evictions.filter(entry=>entry.purpose===purpose).map(entry=>entry.bucket));
    for(const victim of mine)expect(victim.bucket).toBeGreaterThanOrEqual(youngest);
    for(let step=1;step<mine.length;step++)expect(mine[step]!.lastUseMs).toBeGreaterThanOrEqual(mine[step-1]!.lastUseMs);
    const sum=mine.reduce((total,victim)=>total+victim.bytes,0);
    expect(result.freedBytes[purpose]).toBe(sum);
    if(mine.length>0)expect(sum-mine[mine.length-1]!.bytes).toBeLessThan(result.plannedBytes[purpose]!);
   }
  }
 }finally{database.close();}
});

test("victims: nothing in use is chosen and a purpose without enough old candidates reports what is short",()=>{
 const now=10**12,candidates:HostBudgetCandidateV1[]=[{purpose:"r",id:"fresh",bytes:5*GIB,lastUseMs:now-60000},{purpose:"r",id:"old",bytes:GIB,lastUseMs:now-30*86400000},{purpose:"r",id:"older",bytes:GIB,lastUseMs:now-60*86400000}];
 const result=hostBudgetVictimsV1({nowMs:now,evictions:[{purpose:"r",bucket:5,bytes:4*GIB}],cycleBytes:{},candidates});
 expect(result.victims.map(victim=>victim.id)).toEqual(["older","old"]);expect(result.shortBytes.r).toBe(2*GIB);
 expect(hostBudgetVictimsV1({nowMs:now,evictions:[{purpose:"r",bucket:5,bytes:4*GIB}],cycleBytes:{r:GIB},candidates}).victims.map(victim=>victim.id)).toEqual(["older"]);
 expect(hostBudgetVictimsV1({nowMs:now,evictions:[],cycleBytes:{},candidates}).victims).toEqual([]);
});

const stepCases=JSON.parse(python(["gen-steps","300","122"])) as{input:HostBudgetStepsInputV1;expected:unknown}[];
test("executor steps: the order of risk and every verdict equal the Python model on 300 seeded snapshots and validate against the schema",()=>{
 const verdicts=new Map<string,number>();
 stepCases.forEach((row,index)=>{
  expect(validateJsonSchemaSubset(schema.definitions.ExecutorInput,row.input,schema),`input ${index}`).toEqual([]);
  const steps=hostBudgetStepsV1(row.input);
  expect(json(steps),`case ${index}`).toEqual(row.expected);
  expect(validateJsonSchemaSubset(schema.definitions.ExecutorSteps,json(steps),schema),`steps ${index}`).toEqual([]);
  for(const step of steps)verdicts.set(`${step.verdict}:${step.reason}`,(verdicts.get(`${step.verdict}:${step.reason}`)??0)+1);
  const rank={grow:0,evict:1,shrink:2,birth:3,retire:4};
  for(let at=1;at<steps.length;at++)expect(rank[steps[at]!.kind]).toBeGreaterThanOrEqual(rank[steps[at-1]!.kind]);
  expect(steps.filter(step=>step.verdict==="run"&&step.kind!=="evict").length).toBeLessThanOrEqual(row.input.maximumActions);
  for(const step of steps)if(step.kind!=="evict"&&step.verdict==="run"){
   expect(row.input.betweenStages).toBe(true);expect(row.input.allowed[step.purpose]).toBe(true);
   const state=row.input.images[step.image];if(step.kind!=="birth")expect(state!.holders).toBe(0);
   if(step.kind==="retire")for(const earlier of step.after)expect(steps[earlier]!.verdict).toBe("run");
  }
 });
 for(const reason of["defer:refused","defer:stage-running","skip:absent","defer:held","defer:linked","defer:cooldown","defer:no-room","defer:births-pending","defer:retire-blocked","defer:cycle-limit"])expect(verdicts.get(reason)??0,reason).toBeGreaterThan(0);
 expect(verdicts.get("run:")).toBeGreaterThan(100);
});

const executorPlan=(images:readonly{id:string;capacityBytes:number;unmappable?:boolean}[],purposeBytes:{used:number;peak:number}=({used:52*GIB,peak:70*GIB}))=>allocateHostBudgetV1({host:{totalBytes:926*GIB,freeBytes:400*GIB},policy:{reserveFloorBytes:10*GIB,reserveFractionPercent:8,maxSharePercent:60,headroomNum:1,headroomDen:4,imageCapBytes:32*GIB,shardFillNum:7,shardFillDen:8},purposes:[{name:"r",floorBytes:4*GIB,alignBytes:GIB,costMsPerGiB:900000,peakBytes:purposeBytes.peak,imageless:false,buckets:[0,0,0,0,0,purposeBytes.used],images:images.map(image=>({id:image.id,capacityBytes:image.capacityBytes,usedBytes:purposeBytes.used,physicalBytes:purposeBytes.used,unmappable:image.unmappable??false}))}]});
const fakePorts=(over:Partial<HostBudgetExecutorPortsV1>&{states?:Record<string,HostBudgetImageStateV1>;calls?:string[]}={}):HostBudgetExecutorPortsV1=>{
 const calls=over.calls??[],states=over.states??{};
 return{nowMs:()=>10**12,betweenStages:()=>true,hostFreeBytes:()=>400*GIB,allowed:()=>true,image:(_,image)=>states[image],evict:async(purpose,limits)=>{calls.push(`evict ${purpose} ${limits.plannedBytes}/${limits.cycleBytes}`);return limits.cycleBytes;},apply:async step=>{calls.push(`${step.kind} ${step.image}`);},stamp:(image,at)=>{calls.push(`stamp ${image} ${at}`);},...over};
};

test("executor: a monolith above the cap is resharded births first and retired last, each step stamped, and a second run inside the cooldown changes nothing",async()=>{
 const plan=executorPlan([{id:"r",capacityBytes:96*GIB}]),calls:string[]=[],states:Record<string,HostBudgetImageStateV1>={r:{holders:0,linked:false,lastActionAtMs:null}};
 const progress:number[]=[];
 const result=await executeHostBudgetPlanV1(plan,fakePorts({calls,states,progress:done=>progress.push(done)}),{maximumActions:10});
 const births=plan.actions.filter(action=>action.kind==="birth").length;
 expect(calls.filter(call=>!call.startsWith("stamp")).map(call=>call.split(" ")[0])).toEqual([...(plan.evictions.length>0?["evict"]:[]),...Array(births).fill("birth"),"retire"]);
 expect(calls.filter(call=>call.startsWith("stamp")).length).toBe(births+1);
 expect(result.failed).toBe(0);expect(result.done).toBe(births+1+(plan.evictions.length>0?1:0));expect(progress[progress.length-1]).toBe(result.steps.length);
 const stamped:Record<string,HostBudgetImageStateV1>={...states};
 for(const call of calls.filter(entry=>entry.startsWith("stamp ")))stamped[call.split(" ")[1]!]={holders:0,linked:false,lastActionAtMs:Number(call.split(" ")[2])};
 const again=await executeHostBudgetPlanV1(plan,fakePorts({calls:[],states:stamped,nowMs:()=>10**12+1000}),{maximumActions:10}),second:string[]=[];
 await executeHostBudgetPlanV1(plan,fakePorts({calls:second,states:stamped,nowMs:()=>10**12+1000}),{maximumActions:10});
 expect(second.filter(call=>!call.startsWith("evict"))).toEqual([]);
 expect(again.steps.filter(row=>row.step.kind!=="evict"&&row.outcome==="deferred").map(row=>row.reason).every(reason=>reason==="cooldown"||reason==="births-pending")).toBe(true);
 expect(again.steps.filter(row=>row.step.kind==="retire"&&row.outcome==="deferred").length).toBe(1);
});

test("executor: a writer that holds the image, a running stage and a refused capability each defer the change and the image is untouched",async()=>{
 const plan=executorPlan([{id:"r",capacityBytes:96*GIB}]);
 for(const[label,ports,reason]of[["held",{states:{r:{holders:1,linked:false,lastActionAtMs:null}}},"held"],["stage",{betweenStages:()=>false,states:{r:{holders:0,linked:false,lastActionAtMs:null}}},"stage-running"],["refused",{allowed:()=>false,states:{r:{holders:0,linked:false,lastActionAtMs:null}}},"refused"]] as const){
  const calls:string[]=[],result=await executeHostBudgetPlanV1(plan,fakePorts({...ports,calls}),{maximumActions:10});
  expect(calls.filter(call=>!call.startsWith("evict")),label).toEqual([]);
  expect(result.steps.filter(row=>row.step.kind!=="evict"&&row.outcome!=="done").every(row=>row.reason===reason||row.reason==="births-pending"||row.reason==="retire-blocked"),label).toBe(true);
  expect(result.steps.some(row=>row.step.kind==="retire"&&row.outcome==="deferred"),label).toBe(true);
 }
});

test("executor: a writer that arrives while an earlier step runs defers the later steps (the image is judged again right before each change)",async()=>{
 const plan=executorPlan([{id:"r",capacityBytes:96*GIB}]),calls:string[]=[],states:Record<string,HostBudgetImageStateV1>={r:{holders:0,linked:false,lastActionAtMs:null}};
 const result=await executeHostBudgetPlanV1(plan,fakePorts({calls,states,apply:async step=>{calls.push(`${step.kind} ${step.image}`);states.r={holders:1,linked:false,lastActionAtMs:null};}}),{maximumActions:10});
 const retire=result.steps.find(row=>row.step.kind==="retire")!;
 expect(retire.outcome).toBe("deferred");expect(calls).not.toContain("retire r");
});

test("executor: a failing birth never retires the old image, other steps go on, and cancellation stops before the next step",async()=>{
 const plan=executorPlan([{id:"r",capacityBytes:96*GIB}]),states={r:{holders:0,linked:false,lastActionAtMs:null}},calls:string[]=[];
 const failed=await executeHostBudgetPlanV1(plan,fakePorts({calls,states,apply:async step=>{calls.push(`${step.kind} ${step.image}`);if(step.kind==="birth")throw Error("disk full\nmore");}}),{maximumActions:10});
 expect(failed.failed).toBeGreaterThan(0);expect(calls).not.toContain("retire r");
 expect(failed.steps.find(row=>row.step.kind==="retire")!.outcome).toBe("blocked");
 expect(failed.steps.find(row=>row.outcome==="failed")!.reason).toBe("disk full");
 const control=new AbortController(),seen:string[]=[];
 const cancelled=await executeHostBudgetPlanV1(plan,fakePorts({states,calls:seen,signal:control.signal,apply:async step=>{seen.push(`${step.kind} ${step.image}`);control.abort();}}),{maximumActions:10});
 expect(seen.filter(call=>call.startsWith("birth")).length).toBe(1);expect(cancelled.steps.filter(row=>row.outcome==="cancelled").length).toBeGreaterThan(0);expect(seen).not.toContain("retire r");
});

test("executor: eviction runs any time through the collectors with the cycle share of the plan; the lines are told in both languages",async()=>{
 const plan=executorPlan([{id:"r0",capacityBytes:24*GIB,unmappable:true}],{used:52*GIB,peak:52*GIB});
 const tight=allocateHostBudgetV1({...({host:{totalBytes:228*GIB,freeBytes:6*GIB},policy:{reserveFloorBytes:10*GIB,reserveFractionPercent:8,maxSharePercent:60,headroomNum:1,headroomDen:4,imageCapBytes:32*GIB,shardFillNum:7,shardFillDen:8},purposes:[{name:"r",floorBytes:4*GIB,alignBytes:GIB,costMsPerGiB:900000,peakBytes:60*GIB,imageless:false,buckets:[0,0,0,0,0,60*GIB],images:[{id:"r0",capacityBytes:30*GIB,usedBytes:60*GIB,physicalBytes:50*GIB,unmappable:true}]}]})});
 expect(tight.evictions.length).toBeGreaterThan(0);expect(plan.purposes.length).toBe(1);
 const calls:string[]=[],result=await executeHostBudgetPlanV1(tight,fakePorts({calls,betweenStages:()=>false,states:{r0:{holders:5,linked:false,lastActionAtMs:null}}}),{maximumActions:10});
 const limits=hostBudgetLimitsV1(tight,"r")!;
 expect(calls).toEqual([`evict r ${limits.evictBytes}/${limits.cleanupBytes}`]);expect(result.freedBytes).toBe(limits.cleanupBytes);
 const lines=hostBudgetExecutionLinesV1(result);
 expect(lines.length).toBe(result.steps.filter(row=>row.outcome!=="skipped").length*2+2);
 expect(lines[0]).toContain("[repo cache] budget step");expect(lines[1]).toContain("Budget-Schritt");expect(lines.join("\n")).not.toMatch(/\{\w+\}/u);
});

test("the executor state file keeps the stamps of the images, atomically, and a damaged or foreign file means none",()=>{
 const images=directory("state");
 expect(readHostBudgetExecutorStateV1(images)).toEqual({});
 writeHostBudgetExecutorStateV1(images,{a:5},10);writeHostBudgetExecutorStateV1(images,{b:7},11);
 expect(readHostBudgetExecutorStateV1(images)).toEqual({a:5,b:7});expect(readdirSync(join(images,"c"))).toEqual([policy.executorStateFile]);
 const file=hostBudgetExecutorStateFileV1(images);
 writeFileSync(file,"{nope");expect(readHostBudgetExecutorStateV1(images)).toEqual({});
 writeFileSync(file,JSON.stringify({version:2,atMs:1,images:{a:1}}));expect(readHostBudgetExecutorStateV1(images)).toEqual({});
});

const operations=(over:Partial<HostBudgetOperationsV1>={},calls:string[]=[]):HostBudgetOperationsV1=>({retire:async(purpose,image)=>{calls.push(`retire ${purpose} ${image}`);return"retired";},grow:async(purpose,image)=>{calls.push(`grow ${purpose} ${image}`);return true;},record:(purpose,image,bytes)=>{calls.push(`record ${purpose} ${image} ${bytes}`);},...over});

test("the ports turn plan steps into machine operations: a birth records the size of the successor, a retire retires, a grow that cannot run in place records and retires, and every refusal of the machine defers instead of failing",async()=>{
 const images=directory("ports"),home=join(images,"r");mkdirSync(home,{recursive:true});
 const plan=executorPlan([{id:"r",capacityBytes:96*GIB}]),calls:string[]=[],ports=(over:Partial<HostBudgetOperationsV1>={})=>createHostBudgetPortsV1({imagesDirectory:images,operations:operations(over,calls),stageRunning:()=>false,hostFreeBytes:()=>400*GIB,allowed:()=>true,nowMs:()=>1_800_000_000_000});
 const first=await executeHostBudgetPlanV1(plan,ports(),{maximumActions:10}),births=plan.actions.filter(action=>action.kind==="birth");
 expect(first.failed).toBe(0);expect(calls.filter(call=>call.startsWith("record")).length).toBe(births.length);expect(calls[calls.length-1]).toBe("retire r r");
 expect(readHostBudgetExecutorStateV1(images).r).toBe(1_800_000_000_000);
 for(const birth of births)expect(readHostBudgetExecutorStateV1(images)[birth.image]).toBe(1_800_000_000_000);
 calls.length=0;
 const again=await executeHostBudgetPlanV1(plan,ports(),{maximumActions:10});
 expect(calls).toEqual([]);expect(again.steps.filter(row=>row.step.kind!=="evict").every(row=>row.outcome==="deferred"&&(row.reason==="cooldown"||row.reason==="births-pending"||row.reason==="retire-blocked"))).toBe(true);
 for(const[outcome,expected,reason]of[["held","deferred","held"],["skipped","deferred","not-due"],["journal","failed","journal"]] as const){
  rmSync(join(images,"c"),{recursive:true,force:true});calls.length=0;
  const result=await executeHostBudgetPlanV1(plan,ports({retire:async()=>outcome}),{maximumActions:10}),retire=result.steps.find(row=>row.step.kind==="retire")!;
  expect(retire.outcome,outcome).toBe(expected);expect(retire.reason,outcome).toContain(reason);
 }
 const small=executorPlan([{id:"r",capacityBytes:10*GIB,unmappable:true}],{used:6*GIB,peak:20*GIB}),grow=small.actions.find(action=>action.kind==="grow")!;
 expect(grow).toBeDefined();
 {
  rmSync(join(images,"c"),{recursive:true,force:true});calls.length=0;
  await executeHostBudgetPlanV1(small,ports({grow:async(purpose,image)=>{calls.push(`grow ${purpose} ${image}`);return true;}}),{maximumActions:10});expect(calls).toEqual([`grow r r`]);
  rmSync(join(images,"c"),{recursive:true,force:true});calls.length=0;
  await executeHostBudgetPlanV1(small,ports({grow:async(purpose,image)=>{calls.push(`grow ${purpose} ${image}`);return false;}}),{maximumActions:10});expect(calls).toEqual([`grow r r`,`record r r ${grow.toBytes}`,`retire r r`]);
  rmSync(join(images,"c"),{recursive:true,force:true});calls.length=0;
  const held=await executeHostBudgetPlanV1(small,ports({grow:async(purpose,image)=>{calls.push(`grow ${purpose} ${image}`);return "held";}}),{maximumActions:10});expect(calls).toEqual([`grow r r`]);expect(held.steps.find(row=>row.step.kind==="grow")!.reason).toBe("held");
 }
});

test("the ports defer the eviction of a purpose without a collector, run the one that has it, count the writers the machine reports and keep a missing image out of the plan",async()=>{
 const images=directory("ports-evict"),home=join(images,"r");mkdirSync(home,{recursive:true});
 const tight=allocateHostBudgetV1({host:{totalBytes:228*GIB,freeBytes:6*GIB},policy:{reserveFloorBytes:10*GIB,reserveFractionPercent:8,maxSharePercent:60,headroomNum:1,headroomDen:4,imageCapBytes:32*GIB,shardFillNum:7,shardFillDen:8},purposes:[{name:"r",floorBytes:4*GIB,alignBytes:GIB,costMsPerGiB:900000,peakBytes:60*GIB,imageless:false,buckets:[0,0,0,0,0,60*GIB],images:[{id:"r",capacityBytes:30*GIB,usedBytes:60*GIB,physicalBytes:50*GIB,unmappable:true}]}]});
 expect(tight.evictions.length).toBeGreaterThan(0);
 const make=(over:Partial<HostBudgetOperationsV1>={},extra:{holders?:number}={})=>createHostBudgetPortsV1({imagesDirectory:images,operations:operations(over),stageRunning:()=>false,hostFreeBytes:()=>400*GIB,allowed:()=>true,holders:()=>extra.holders??0});
 const missing=await executeHostBudgetPlanV1(tight,make(),{maximumActions:10});
 expect(missing.steps.find(row=>row.step.kind==="evict")).toMatchObject({outcome:"deferred",reason:"collector-missing"});
 const seen:string[]=[],limits=hostBudgetLimitsV1(tight,"r")!,run=await executeHostBudgetPlanV1(tight,make({evict:(purpose,asked)=>{seen.push(`${purpose} ${asked.plannedBytes}/${asked.cycleBytes}`);return Promise.resolve(asked.cycleBytes);}}),{maximumActions:10});
 expect(seen).toEqual([`r ${limits.evictBytes}/${limits.cleanupBytes}`]);expect(run.freedBytes).toBe(limits.cleanupBytes);
 const port=make({},{holders:2}),ghost=make();
 expect(port.image("r","r")).toMatchObject({holders:2,linked:false});expect(ghost.image("r","r#0")).toBeUndefined();expect(ghost.image("r","nowhere")).toBeUndefined();
 expect(hostBudgetPartitionOfV1("r")).toBe("rust");expect(hostBudgetPartitionOfV1("cas")).toBeUndefined();expect(hostBudgetPartitionOfV1("zz")).toBeUndefined();
 expect(new HostBudgetDeferredV1("x").reason).toBe("x");
});

test("the root capability gates every change: a sandbox or temporary directory is admitted under the test runner, the live store of a checkout never is",()=>{
 const sandbox=directory("capability");
 expect(()=>issueNativeStorageRootCapabilityV1(join(sandbox,".cache","b","r"),"host-budget:retire")).not.toThrow();
 for(const root of nativeStorageLiveRootsV1())if(root.startsWith("/Users/")&&existsSync(join(root,".cache","b")))expect(()=>issueNativeStorageRootCapabilityV1(join(root,".cache","b","r"),"host-budget:retire"),root).toThrow();
 const allowed=(path:string)=>{try{issueNativeStorageRootCapabilityV1(path,"host-budget:retire");return true;}catch{return false;}};
 expect(allowed(join(sandbox,".cache","b","r"))).toBe(true);
 const live=nativeStorageLiveRootsV1().find(root=>existsSync(join(root,".cache","b")));
 if(live!==undefined)expect(allowed(join(live,".cache","b","r"))).toBe(false);
});
