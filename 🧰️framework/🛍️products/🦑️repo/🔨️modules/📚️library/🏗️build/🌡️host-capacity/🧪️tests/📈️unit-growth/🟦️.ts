/** 📈️ Contract: the port that grows a parent memory grant books the difference beside the grant in the fair queue of the host gate (so every run, the warden thresholds and the interactive reserve see it), holds it until it is released, ends a wait that is never answered at its time bound or when its signal aborts, and reads the other machines of the fleet from the group store without ever taking an unknown fleet for a small one.
 * @see ../../🟦️.ts (`createGrantGrowthPortV1`, `readFleetGrowthHostsV1`) */
import {afterAll,expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import diagnostic from "./diagnostic.json" with {type:"json"};
import queuedAge from "./queued-age.json" with {type:"json"};
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readHostCapacityPolicyV1,withHostCapacityV1,newHostCapacityIdV1,requestHostRebuildCapacityV1,type HostSampleV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json" with {type:"json"};
import {createGrantGrowthPortV1,fixedRetainedGrowthParentV1,growthHostV1,readFleetGrowthHostsV1} from "../../🟦️.ts";
import borrow from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🤝️borrow/🧪️tests/borrowable-parent.json" with {type:"json"};
import {storeGateV1} from "../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";

const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(realpathSync(tmpdir()),"unit-growth-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const host=(over:Partial<HostSampleV1>={}):HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:0,...over});
const fast=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,wait:{...buildPolicy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0}});
const grants=(directory:string)=>existsSync(join(directory,"grants"))?readdirSync(join(directory,"grants")).filter(name=>name.endsWith(".json")):[];
const queue=(directory:string)=>existsSync(join(directory,"queue"))?readdirSync(join(directory,"queue")):[];
const eventually=async(check:()=>boolean)=>{const started=Date.now();while(!check()&&Date.now()-started<3000)await new Promise(done=>setTimeout(done,10));return check();};
const ask=(over:Partial<Parameters<ReturnType<typeof createGrantGrowthPortV1>["acquire"]>[0]>={})=>({unit:"big",extraMegabytes:3364,signal:new AbortController().signal,waitMilliseconds:5000,write:()=>{},...over});

test("only an issued ancestral fixed-retained parent skips legacy rebooking",()=>{
 const db=new Database(":memory:");try{for(const entry of borrow.cases){
  const row=Object.fromEntries(Object.entries({...borrow.base,...entry.patch,pid:42}).filter(([,value])=>value!==null));
  const expected=db.query("select coalesce(json_extract(?1,'$.rebuildScopeMode') = 'fixed-retained' and json_extract(?1,'$.rebuildScope') = json_extract(?1,'$.id') and ?2 = 1, 0) as allowed").get(JSON.stringify(row),Number(entry.borrowable)) as {allowed:number};
  expect(fixedRetainedGrowthParentV1(row,JSON.stringify(row.plan),[42]),entry.name).toBe(expected.allowed===1);
  expect(fixedRetainedGrowthParentV1(row,"{}",[42]),entry.name).toBe(false);
  expect(fixedRetainedGrowthParentV1(row,JSON.stringify(row.plan),[43]),entry.name).toBe(false);
 }}finally{db.close();}
});

test("the difference is booked as a supplementary grant of its own size and given back on release",async()=>{
 const directory=fresh(),sample=async()=>({host:host(),swappedOutMegabytes:0}),port=createGrantGrowthPortV1({environment:{LANG:"en_US.UTF-8"},directory,policy:fast,sample});
 const answer=await port.acquire(ask());
 expect(answer.granted).toBe(true);
 expect(await eventually(()=>grants(directory).length===1)).toBe(true);
 const row=JSON.parse(readFileSync(join(directory,"grants",grants(directory)[0]!),"utf8"));expect(row.reservedMegabytes).toBe(3364);
 if(answer.granted)answer.release();
 expect(await eventually(()=>grants(directory).length===0)).toBe(true);
},60000);

test("a gate that is off books nothing and grants at once",async()=>{
 const directory=fresh(),answer=await createGrantGrowthPortV1({environment:{LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY:"off"},directory,policy:fast}).acquire(ask());
 expect(answer.granted).toBe(true);expect(grants(directory)).toEqual([]);
});

test("a wait the gate never answers ends at its time bound as a timeout and leaves no waiter behind",async()=>{
 const directory=fresh(),lines:string[]=[],sample=async()=>({host:host({availableMegabytes:300,pressure:"critical"}),swappedOutMegabytes:0}),answer=await createGrantGrowthPortV1({environment:{LANG:"en_US.UTF-8"},directory,policy:fast,sample}).acquire(ask({waitMilliseconds:3000,write:line=>lines.push(line)}));
 expect(answer).toEqual({granted:false,reason:"timeout"});expect(lines.some(line=>line.includes("phase authority is disabled"))).toBe(false);
 expect(await eventually(()=>queue(directory).length===0)).toBe(true);expect(grants(directory)).toEqual([]);
},60000);

test("a growth waits for room that appears later and is granted once it does, however long that takes",async()=>{
 const directory=fresh(),started=Date.now(),sample=async()=>({host:host(Date.now()-started<400?{availableMegabytes:300,pressure:"critical"}:{}),swappedOutMegabytes:0}),lines:string[]=[];
 const answer=await createGrantGrowthPortV1({environment:{LANG:"en_US.UTF-8"},directory,policy:fast,sample}).acquire(ask({waitMilliseconds:5000,write:line=>lines.push(line)}));
 expect(answer.granted).toBe(true);expect(Date.now()-started).toBeGreaterThanOrEqual(350);
 expect(lines.some(line=>line.includes("waiting"))).toBe(true);
 if(answer.granted)answer.release();
 expect(await eventually(()=>grants(directory).length===0&&queue(directory).length===0)).toBe(true);
},60000);

test("a gate that fails for a moment is asked again within the declared wait and never reported as cancelled",async()=>{
 const directory=fresh(),lines:string[]=[];let failures=0;
 const flaky=async()=>{if(failures<3){failures++;throw Error("gate sample unavailable");}return{host:host(),swappedOutMegabytes:0};};
 const answer=await createGrantGrowthPortV1({environment:{LANG:"en_US.UTF-8"},directory,policy:fast,sample:flaky}).acquire(ask({waitMilliseconds:5000,write:line=>lines.push(line)}));
 expect(answer,JSON.stringify(lines)).toMatchObject({granted:true});expect(failures).toBe(3);expect(lines.filter(line=>line.includes("gate sample unavailable")).length).toBeGreaterThan(0);
 if(answer.granted)answer.release();
 expect(await eventually(()=>grants(directory).length===0)).toBe(true);
},60000);

test("an aborted signal cancels the wait",async()=>{
 const directory=fresh(),controller=new AbortController(),sample=async()=>({host:host({availableMegabytes:300,pressure:"critical"}),swappedOutMegabytes:0}),waiting=createGrantGrowthPortV1({environment:{LANG:"en_US.UTF-8"},directory,policy:fast,sample}).acquire(ask({signal:controller.signal}));
 expect(await eventually(()=>queue(directory).length===1)).toBe(true);
 controller.abort(new Error("cancelled by law"));
 expect(await waiting).toEqual({granted:false,reason:"cancelled"});
 expect(await eventually(()=>queue(directory).length===0)).toBe(true);
},60000);

test("the fleet is read from the group store: fresh mirrors only, an unknown store is unknown and never small",async()=>{
 const store=fresh(),now=Date.now(),write=(origin:string,total:number,atMs:number)=>{const dir=join(store,"v1","origins",origin);mkdirSync(dir,{recursive:true});writeFileSync(join(dir,"memory.json"),JSON.stringify({version:1,atMs,host:{totalMegabytes:total}}));};
 write("g1-server",32768,now-1000);write("g1-m01",16384,now-2000);write("g1-m06",16384,now-10*86400000);mkdirSync(join(store,"v1","origins","g1-m09"),{recursive:true});
 expect(readFleetGrowthHostsV1(fast,{SEMIO_FLEET_STORE_ROOT:store},now)).toBeUndefined();
 await storeGateV1.settle(store);
 const hosts=readFleetGrowthHostsV1(fast,{SEMIO_FLEET_STORE_ROOT:store},now)!;
 expect(hosts.map(row=>row.origin).sort()).toEqual(["g1-m01","g1-server"]);
 expect(hosts.find(row=>row.origin==="g1-server")).toEqual(growthHostV1(fast,{origin:"g1-server",totalMegabytes:32768}));
 expect(readFleetGrowthHostsV1(fast,{},now)).toBeUndefined();
 await storeGateV1.settle(join(store,"missing"));
 expect(readFleetGrowthHostsV1(fast,{SEMIO_FLEET_STORE_ROOT:join(store,"missing")},now)).toBeUndefined();
});

test("the facts of a machine follow the policy floor, the interactive reserve and the budget share",()=>{
 const facts=growthHostV1(fast,{origin:"a",totalMegabytes:32768,availableMegabytes:1000});
 expect(facts).toMatchObject({origin:"a",totalMegabytes:32768,availableMegabytes:1000,budgetBasisPoints:fast.memory.budgetBasisPoints});
 expect(facts.floorMegabytes).toBeGreaterThan(0);expect(facts.interactiveReserveMegabytes).toBeGreaterThan(0);
});


test("parent custody remains fully booked until the supplemental grant settles",async()=>{
 const directory=fresh(),sample=async()=>({host:host(),swappedOutMegabytes:0}),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
 const request={id:newHostCapacityIdV1(),operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:4096,perJobMegabytes:0,cpuPerJob:1,retainReservation:true};
 await withHostCapacityV1({directory,policy:fast,request,environment,control,sample,observe:async()=>100,write:()=>undefined},async parent=>{
  const port=createGrantGrowthPortV1({environment:{...environment,...parent.environment,SEMIO_HOST_CAPACITY_PHASE_MARKS:"off"},directory,policy:fast,sample});
  const [first,second]=await Promise.all([port.acquire(ask({extraMegabytes:1000,waitMilliseconds:10000})),port.acquire(ask({extraMegabytes:1000,waitMilliseconds:10000}))]);expect(first.granted).toBe(true);expect(second.granted).toBe(true);if(!first.granted||!second.granted){if(first.granted)first.release();if(second.granted)second.release();return;}
  const readParent=()=>JSON.parse(readFileSync(join(directory,"grants",`${parent.id}.json`),"utf8"));
  try {expect(readParent().rebuildBookedAtMs).toBeNumber();expect(grants(directory)).toHaveLength(3);first.release();expect(await eventually(()=>grants(directory).length===2)).toBe(true);expect(readParent().rebuildBookedAtMs).toBeNumber();}
  finally {first.release();second.release();}
  expect(await eventually(()=>grants(directory).length===1 && readParent().rebuildBookedAtMs===undefined)).toBe(true);
 });
},20000);


test("canceling a supplemental waiter releases its parent custody",async()=>{
 const directory=fresh(),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};let parentId="";
 const sample=async()=>{let pinned=false;try{pinned=JSON.parse(readFileSync(join(directory,"grants",`${parentId}.json`),"utf8")).rebuildBookedAtMs!==undefined;}catch{}return {host:host(pinned?{availableMegabytes:300,pressure:"critical"}:{}),swappedOutMegabytes:0};};
 const request={id:newHostCapacityIdV1(),operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:4096,perJobMegabytes:0,cpuPerJob:1,retainReservation:true};
 await withHostCapacityV1({directory,policy:fast,request,environment,control,sample,observe:async()=>100,write:()=>undefined},async parent=>{
  parentId=parent.id;const port=createGrantGrowthPortV1({environment:{...environment,...parent.environment,SEMIO_HOST_CAPACITY_PHASE_MARKS:"off"},directory,policy:fast,sample}),signal=new AbortController();
  const pending=port.acquire(ask({extraMegabytes:1000,signal:signal.signal,waitMilliseconds:10000,recalculate:()=>1000}));
  const readParent=()=>JSON.parse(readFileSync(join(directory,"grants",`${parent.id}.json`),"utf8"));
  expect(await eventually(()=>readParent().rebuildBookedAtMs!==undefined)).toBe(true);expect(await eventually(()=>queue(directory).length>0)).toBe(true);signal.abort();const answer=await pending;
  expect(answer.granted).toBe(false);if(!answer.granted)expect(answer.reason).toBe("cancelled");
  expect(await eventually(()=>grants(directory).length===1&&readParent().rebuildBookedAtMs===undefined)).toBe(true);
 });
},20000);


test("compiler growth books its live parent while child phase marks remain off",async()=>{
 const vector=JSON.parse(readFileSync(new URL("./🔣️.json",import.meta.url),"utf8")).compilerGrowth,directory=fresh(),sample=async()=>({host:host(),swappedOutMegabytes:0}),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
 const request={id:newHostCapacityIdV1(),operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:4096,perJobMegabytes:0,cpuPerJob:1,retainReservation:true};
 await withHostCapacityV1({directory,policy:fast,request,environment,control,sample,observe:async()=>100,write:()=>undefined},async parent=>{
  const suppressed={...environment,...parent.environment,SEMIO_HOST_CAPACITY_PHASE_MARKS:vector.phaseMarks};
  expect(await requestHostRebuildCapacityV1(suppressed,control)).toBeUndefined();
  const port=createGrantGrowthPortV1({environment:suppressed,directory,policy:fast,sample}),answer=await port.acquire(ask({extraMegabytes:vector.extraMegabytes,waitMilliseconds:10000}));
  expect(answer.granted).toBe(vector.granted);expect(suppressed.SEMIO_HOST_CAPACITY_PHASE_MARKS).toBe("off");
  const row=()=>JSON.parse(readFileSync(join(directory,"grants",`${parent.id}.json`),"utf8"));
  try{expect(row().rebuildBookedAtMs).toBeNumber();expect(grants(directory)).toHaveLength(2);}finally{if(answer.granted)answer.release();}
  expect(await eventually(()=>grants(directory).length===1&&row().rebuildBookedAtMs===undefined)).toBe(true);
  const forged=createGrantGrowthPortV1({environment:{...suppressed,SEMIO_HOST_CAPACITY_PLAN:JSON.stringify({...parent.plan,id:newHostCapacityIdV1()})},directory,policy:fast,sample});
  expect(await forged.acquire(ask({extraMegabytes:1000,waitMilliseconds:500}))).toEqual({granted:false,reason:"authentication"});expect(grants(directory)).toHaveLength(1);
  const missing=createGrantGrowthPortV1({environment:{...suppressed,SEMIO_HOST_CAPACITY_PLAN:undefined},directory,policy:fast,sample});
  expect(await missing.acquire(ask({extraMegabytes:1000,waitMilliseconds:500}))).toEqual({granted:false,reason:"authentication"});expect(grants(directory)).toHaveLength(1);
 });
},20000);

test("a resident server whose root command grant books no rebuild grows through the supplementary reservation alone",async()=>{
 const directory=fresh(),sample=async()=>({host:host(),swappedOutMegabytes:0}),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
 const request={id:newHostCapacityIdV1(),operation:"command",priority:"interactive" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:768,perJobMegabytes:0,cpuPerJob:1,label:"root:dev mcp stdio"};
 await withHostCapacityV1({directory,policy:fast,request,environment,control,sample,observe:async()=>100,write:()=>undefined},async parent=>{
  const row=()=>JSON.parse(readFileSync(join(directory,"grants",`${parent.id}.json`),"utf8"));
  expect(row().rebuildScope).toBeUndefined();
  const port=createGrantGrowthPortV1({environment:{...environment,...parent.environment},directory,policy:fast,sample}),answer=await port.acquire(ask({extraMegabytes:159,waitMilliseconds:10000}));
  expect(answer.granted).toBe(true);
  try{expect(grants(directory)).toHaveLength(2);}finally{if(answer.granted)answer.release();}
  expect(await eventually(()=>grants(directory).length===1)).toBe(true);
 });
},20000);

test("growth identifies the requester before capacity admission",async()=>{
 const db=new Database(":memory:");try{for(const row of diagnostic.cases){
  const lines:string[]=[],directory=fresh(),sample=async()=>({host:host(),swappedOutMegabytes:0});
  const answer=await createGrantGrowthPortV1({environment:{LANG:"en_US.UTF-8"},directory,policy:fast,sample}).acquire(ask({...row,write:line=>lines.push(line)}));
  try{const expected=db.query("select \"[capacity] growth request \" || ?1 || \": \" || ?2 || \" MB / [capacity] Wachstumsanfrage \" || ?1 || \": \" || ?2 || \" MB\" as line").get(row.unit,row.extraMegabytes) as {line:string};expect(lines[0]).toBe(expected.line);}finally{if(answer.granted)answer.release();}
 }}finally{db.close();}
},60000);


test("rebooked parent needs no redundant supplemental reservation",async()=>{
 const directory=fresh(),sample=async()=>({host:host(),swappedOutMegabytes:0}),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
 const request={id:newHostCapacityIdV1(),operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:4096,perJobMegabytes:0,cpuPerJob:1,retainReservation:true};
 await withHostCapacityV1({directory,policy:fast,request,environment,control,sample,observe:async()=>100,write:()=>undefined},async parent=>{
  const port=createGrantGrowthPortV1({environment:{...environment,...parent.environment,SEMIO_HOST_CAPACITY_PHASE_MARKS:"off"},directory,policy:fast,sample});
  let checked=0;const answer=await port.acquire(ask({extraMegabytes:1000,waitMilliseconds:10000,recalculate:()=>{checked++;return 0;}}));
  try{expect(answer.granted).toBe(true);expect(checked).toBe(1);expect(grants(directory)).toHaveLength(1);if(answer.granted)expect(answer.megabytes).toBe(0);}finally{if(answer.granted)answer.release();}
  expect(await eventually(()=>JSON.parse(readFileSync(join(directory,"grants",`${parent.id}.json`),"utf8")).rebuildBookedAtMs===undefined)).toBe(true);
 });
},20000);


test("rebooked parent books and retires only the recalculated difference",async()=>{
 const directory=fresh(),sample=async()=>({host:host(),swappedOutMegabytes:0}),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
 const request={id:newHostCapacityIdV1(),operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:4096,perJobMegabytes:0,cpuPerJob:1,retainReservation:true};
 await withHostCapacityV1({directory,policy:fast,request,environment,control,sample,observe:async()=>100,write:()=>undefined},async parent=>{
  const port=createGrantGrowthPortV1({environment:{...environment,...parent.environment,SEMIO_HOST_CAPACITY_PHASE_MARKS:"off"},directory,policy:fast,sample});
  const answer=await port.acquire(ask({extraMegabytes:1000,waitMilliseconds:10000,recalculate:()=>300}));
  try{expect(answer.granted).toBe(true);if(answer.granted)expect(answer.megabytes).toBe(300);const rows=grants(directory);expect(rows).toHaveLength(2);const supplemental=rows.find(name=>name!==`${parent.id}.json`)!;expect(JSON.parse(readFileSync(join(directory,"grants",supplemental),"utf8")).reservedMegabytes).toBe(300);}finally{if(answer.granted)answer.release();}
  expect(await eventually(()=>grants(directory).length===1)).toBe(true);
 });
},20000);


test("a real queued supplemental timeout reports the exact queued amount",async()=>{
 const directory=fresh(),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
 let parentId="";
 const sample=async()=>{let pinned=false;try{pinned=JSON.parse(readFileSync(join(directory,"grants",`${parentId}.json`),"utf8")).rebuildBookedAtMs!==undefined;}catch{}return{host:host(pinned?{availableMegabytes:300,pressure:"critical"}:{}),swappedOutMegabytes:0};};
 const request={id:newHostCapacityIdV1(),operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:4096,perJobMegabytes:0,cpuPerJob:1,retainReservation:true};
 await withHostCapacityV1({directory,policy:fast,request,environment,control,sample,observe:async()=>100,write:()=>undefined},async parent=>{
  parentId=parent.id;
  const port=createGrantGrowthPortV1({environment:{...environment,...parent.environment,SEMIO_HOST_CAPACITY_PHASE_MARKS:"off"},directory,policy:fast,sample});
  const result=await port.acquire(ask({extraMegabytes:1000,waitMilliseconds:3000,recalculate:()=>1000}));
  expect(result).toMatchObject({granted:false,reason:"timeout",queuedMegabytes:1000});
  expect(await eventually(()=>queue(directory).length===0)).toBe(true);
 });
},20000);

test("an authenticated outer retry preserves its queued age, while a fresh growth starts anew",async()=>{
 const directory=fresh(),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
 let parentId="";
 const sample=async()=>{let pinned=false;try{pinned=JSON.parse(readFileSync(join(directory,"grants",`${parentId}.json`),"utf8")).rebuildBookedAtMs!==undefined;}catch{}return{host:host(pinned?{availableMegabytes:300,pressure:"critical"}:{}),swappedOutMegabytes:0};};
 const request={id:newHostCapacityIdV1(),operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:4096,perJobMegabytes:0,cpuPerJob:1,retainReservation:true};
 await withHostCapacityV1({directory,policy:fast,request,environment,control,sample,observe:async()=>100,write:()=>undefined},async parent=>{
  parentId=parent.id;const port=createGrantGrowthPortV1({environment:{...environment,...parent.environment,SEMIO_HOST_CAPACITY_PHASE_MARKS:"off"},directory,policy:fast,sample});
  const first=await port.acquire(ask({extraMegabytes:queuedAge.megabytes,waitMilliseconds:queuedAge.firstWaitMilliseconds,recalculate:()=>queuedAge.megabytes}));
  expect(first).toMatchObject({granted:false,reason:"timeout",queuedMegabytes:queuedAge.megabytes});
  if(first.granted||first.reason!=="timeout")throw Error("expected queued timeout");
  const since=(first as {queuedSinceMs?:number}).queuedSinceMs;expect(since).toBeNumber();
  const retry=port.acquire(ask({extraMegabytes:queuedAge.megabytes,waitMilliseconds:1000,recalculate:()=>queuedAge.megabytes,retry:{waitMilliseconds:queuedAge.retryWaitMilliseconds,queuedMegabytes:queuedAge.megabytes,queuedSinceMs:since!,valid:()=>true}} as any));
  expect(await eventually(()=>queue(directory).length===1)).toBe(true);
  const pending=JSON.parse(readFileSync(join(directory,"queue",queue(directory)[0]!),"utf8"));
  expect(pending.request.queuedSinceMs).toBe(since);expect(pending.arrivedAtMs).toBe(since);
  const second=await retry;expect(second).toMatchObject({granted:false,reason:"timeout",queuedSinceMs:since});
  const abort=new AbortController(),fresh=port.acquire(ask({extraMegabytes:queuedAge.megabytes,waitMilliseconds:1000,recalculate:()=>queuedAge.megabytes,signal:abort.signal}));
  expect(await eventually(()=>queue(directory).length===1)).toBe(true);
  const next=JSON.parse(readFileSync(join(directory,"queue",queue(directory)[0]!),"utf8"));
  expect(next.request.queuedSinceMs).toBeGreaterThan(since!);abort.abort();expect(await fresh).toMatchObject({granted:false,reason:"cancelled"});
  expect(await eventually(()=>queue(directory).length===0)).toBe(true);
  const maximum=JSON.parse(readFileSync(join(process.cwd(),"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json"),"utf8")).definitions.Protocol.const.queuedSinceMaximumMilliseconds as number;
  for(const [prior,valid,amount,expected] of [[1,true,queuedAge.megabytes,"bounded"],[Date.now()+100000,true,queuedAge.megabytes,"fresh"],[1,false,queuedAge.megabytes,"fresh"],[1,true,queuedAge.megabytes+1,"fresh"]] as const){
   const stop=new AbortController(),before=Date.now(),waiting=port.acquire(ask({extraMegabytes:queuedAge.megabytes,waitMilliseconds:1000,recalculate:()=>queuedAge.megabytes,signal:stop.signal,retry:{waitMilliseconds:700,queuedMegabytes:amount,queuedSinceMs:prior,valid:()=>valid}} as any));
   expect(await eventually(()=>queue(directory).length===1)).toBe(true);
   const queued=JSON.parse(readFileSync(join(directory,"queue",queue(directory)[0]!),"utf8")),age=queued.request.queuedSinceMs as number;
   if(expected==="bounded"){expect(age).toBeGreaterThanOrEqual(before-maximum);expect(age).toBeLessThan(before-maximum+1000);}else{expect(age).toBeGreaterThanOrEqual(before);expect(age).toBeLessThanOrEqual(Date.now());}
   stop.abort();expect(await waiting).toMatchObject({granted:false,reason:"cancelled"});expect(await eventually(()=>queue(directory).length===0)).toBe(true);
  }
 });
},20000);


test("a changed parent after rebooking receives the full growth wait",async()=>{
 const directory=fresh(),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},control={signal:new AbortController().signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
 let parentId="";
 const sample=async()=>{let pinned=false;try{pinned=JSON.parse(readFileSync(join(directory,"grants",`${parentId}.json`),"utf8")).rebuildBookedAtMs!==undefined;}catch{}return{host:host(pinned?{availableMegabytes:300,pressure:"critical"}:{}),swappedOutMegabytes:0};};
 const request={id:newHostCapacityIdV1(),operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:4096,perJobMegabytes:0,cpuPerJob:1,retainReservation:true};
 await withHostCapacityV1({directory,policy:fast,request,environment,control,sample,observe:async()=>100,write:()=>undefined},async parent=>{
  parentId=parent.id;const port=createGrantGrowthPortV1({environment:{...environment,...parent.environment,SEMIO_HOST_CAPACITY_PHASE_MARKS:"off"},directory,policy:fast,sample});
  for(const [actual,valid,lower] of [[1000,false,250],[800,true,250],[1000,true,25]] as const){
   const start=Date.now();
   const result=await port.acquire({...ask({extraMegabytes:1000,waitMilliseconds:400,recalculate:()=>actual}),retry:{waitMilliseconds:50,queuedMegabytes:1000,valid:()=>valid}} as any);
   expect(result).toMatchObject({granted:false,reason:"timeout",queuedMegabytes:actual});
   expect(Date.now()-start).toBeGreaterThanOrEqual(lower);
   if(actual===1000&&valid)expect(Date.now()-start).toBeLessThan(350);
  }
 });
},20000);
