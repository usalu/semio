import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import cases from "./compiler-runway.json" with {type:"json"};
import schema from "./compiler-runway.schema.json" with {type:"json"};
const base="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/";

test("runway source and owner custody follows the independent SQLite decision",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);const db=new Database(":memory:");try{for(const r of cases){const o=db.query("select ?1 and ?2 and ?3 and ?4 and ?5 and ?6 and ?7 and ?8 and not ?9 and not ?10 ok").get(...[r.typed,r.observed,r.settled,r.sameSource,r.samePass,r.sameTool,r.parentValid,r.bookingLive,r.cancelled,r.revoked].map(Number)) as {ok:number};expect(Boolean(o.ok),r.name).toBe(r.expected)}}finally{db.close()}
});

test("observed failed admission is reserved only after settlement, then held once for the next attempt",async()=>{
 const {createCompilerRunwayV1}=await import(resolve(base,"🛣️runway/🟦️.ts")),{AdmissionTempfailErrorV1}=await import(resolve(base,"🟦️.ts"));
 let releases=0,acquisitions=0;const controller=new AbortController(),events:string[]=[],port={local:()=>undefined,fleet:()=>undefined,acquire:async(a:any)=>{acquisitions++;if(acquisitions===1){expect(a.signal.aborted).toBe(true);events.push("unit-claim");return {granted:false,reason:"cancelled"}}events.push("book");return {granted:true,megabytes:a.extraMegabytes,release:()=>{events.push("release");releases++}}}};
 const runway=createCompilerRunwayV1({owner:{} as never,port,signal:controller.signal,check:()=>controller.signal.throwIfAborted(),waitMilliseconds:1000,report:()=>{}}),aborted=new AbortController();aborted.abort();
 await expect(runway.attempt(async()=>{await runway.growth.acquire({unit:"demo",extraMegabytes:128,signal:aborted.signal,waitMilliseconds:10,write:()=>{}});events.push("settled");throw new AdmissionTempfailErrorV1("waited")})).rejects.toThrow();
 expect(events).toEqual(["unit-claim","settled","book"]);expect(await runway.attempt(async()=>{const allowance=runway.allowance();expect(allowance?.megabytes).toBe(128);events.push("retry");return 9})).toBe(9);expect(releases).toBe(1);expect(events.at(-1)).toBe("release");
});


test("real capacity port holds and releases a paid parent-scoped runway",async()=>{
 const {createCompilerRunwayV1}=await import(resolve(base,"🛣️runway/🟦️.ts")),{AdmissionTempfailErrorV1}=await import(resolve(base,"🟦️.ts"));
 const hostBase="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/",h=await import(resolve(hostBase,"🌡️host-capacity/🟦️.ts")),core=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts")),policy=(await import(resolve(hostBase,"🔣️policy.json"))).default;
 const {mkdtemp,mkdir,readdir,rm}=await import("node:fs/promises"),{join}=await import("node:path"),generated=resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/🗑️generated");await mkdir(generated,{recursive:true});const directory=await mkdtemp(join(generated,"runway-")),controller=new AbortController(),control={signal:controller.signal,remainingMilliseconds:()=>null,publish:async()=>{},yieldContinuation:async()=>{}};
 const fast=core.readHostCapacityPolicyV1({...policy.hostCapacity,wait:{...policy.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0}}),sample=async()=>({host:{version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:32768,availableMegabytes:20000,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:8000,openFilesMaximum:245760,attachedImages:0},swappedOutMegabytes:0}),environment={LANG:"en_US.UTF-8",SEMIO_HOST_CAPACITY_DIRECTORY:directory},request={id:core.newHostCapacityIdV1(),operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:1024,perJobMegabytes:0,cpuPerJob:1,retainReservation:true};
 try{await core.withHostCapacityV1({directory,policy:fast,request,environment,control,sample,observe:async()=>100,write:()=>{}},async(parent:any)=>{const port=h.createGrantGrowthPortV1({environment:{...environment,...parent.environment,SEMIO_HOST_CAPACITY_PHASE_MARKS:"off"},directory,policy:fast,sample}),runway=createCompilerRunwayV1({owner:{} as never,port,signal:controller.signal,check:()=>controller.signal.throwIfAborted(),waitMilliseconds:10000,report:()=>{}}),aborted=new AbortController();aborted.abort();
  await expect(runway.attempt(async()=>{await runway.growth.acquire({unit:"demo",extraMegabytes:128,signal:aborted.signal,waitMilliseconds:10,write:()=>{}});throw new AdmissionTempfailErrorV1("waited")})).rejects.toThrow();
  expect((await readdir(join(directory,"grants"))).filter((x:string)=>x.endsWith(".json"))).toHaveLength(2);await runway.attempt(async()=>{expect(runway.allowance()?.megabytes).toBe(128)});
  for(let n=0;n<100;n++){if((await readdir(join(directory,"grants"))).filter((x:string)=>x.endsWith(".json")).length===1)break;await new Promise(r=>setTimeout(r,10))}expect((await readdir(join(directory,"grants"))).filter((x:string)=>x.endsWith(".json"))).toHaveLength(1);
 });}finally{await rm(directory,{recursive:true,force:true})}
},20000);


test("mixed failures, missing observations and cancellation never book a runway",async()=>{
 const {createCompilerRunwayV1}=await import(resolve(base,"🛣️runway/🟦️.ts")),{AdmissionTempfailErrorV1}=await import(resolve(base,"🟦️.ts"));
 for(const mode of ["mixed","unquoted","cancelled"]){const owner=new AbortController(),unit=new AbortController();unit.abort();let asks=0;
  const port={local:()=>undefined,fleet:()=>undefined,acquire:async()=>{asks++;return {granted:false,reason:"cancelled"}}},runway=createCompilerRunwayV1({owner:{} as never,port,signal:owner.signal,check:()=>owner.signal.throwIfAborted(),waitMilliseconds:100,report:()=>{}});
  await expect(runway.attempt(async()=>{if(mode!=="unquoted")await runway.growth.acquire({unit:"demo",extraMegabytes:128,signal:unit.signal,waitMilliseconds:10,write:()=>{}});if(mode==="cancelled")owner.abort();throw mode==="mixed"?Error("compiler"):new AdmissionTempfailErrorV1("waited")})).rejects.toThrow();expect(asks).toBe(mode==="unquoted"?0:1);runway.close();
 }
});

test("unused and revoked reservations retire exactly once without running a consumer",async()=>{
 const {createCompilerRunwayV1}=await import(resolve(base,"🛣️runway/🟦️.ts")),{AdmissionTempfailErrorV1}=await import(resolve(base,"🟦️.ts"));
 for(const mode of ["unused","revoked"]){const owner=new AbortController(),unit=new AbortController(),revoke=new AbortController();unit.abort();let asks=0,releases=0,ran=false;
  const port={local:()=>undefined,fleet:()=>undefined,acquire:async()=>++asks===1?{granted:false,reason:"cancelled"}:{granted:true,megabytes:128,revoked:revoke.signal,release:()=>{releases++}}},runway=createCompilerRunwayV1({owner:{} as never,port,signal:owner.signal,check:()=>owner.signal.throwIfAborted(),waitMilliseconds:100,report:()=>{}});
  await expect(runway.attempt(async()=>{await runway.growth.acquire({unit:"demo",extraMegabytes:128,signal:unit.signal,waitMilliseconds:10,write:()=>{}});throw new AdmissionTempfailErrorV1("waited")})).rejects.toThrow();
  if(mode==="unused")runway.close();else{revoke.abort();await expect(runway.attempt(async()=>{ran=true})).rejects.toThrow()};runway.close();expect(ran).toBe(false);expect(releases).toBe(1);
 }
});


test("closing while queued interrupts the paid wait and cannot start another attempt",async()=>{
 const {createCompilerRunwayV1}=await import(resolve(base,"🛣️runway/🟦️.ts")),{AdmissionTempfailErrorV1}=await import(resolve(base,"🟦️.ts")),owner=new AbortController(),unit=new AbortController();unit.abort();let asks=0,release=0,notify!:()=>void;const queued=new Promise<void>(r=>notify=r);
 const port={local:()=>undefined,fleet:()=>undefined,acquire:async(a:any)=>{if(++asks===1)return {granted:false,reason:"cancelled"};notify();return new Promise<any>(r=>a.signal.addEventListener("abort",()=>r({granted:false,reason:"cancelled"}),{once:true}))}},runway=createCompilerRunwayV1({owner:{} as never,port,signal:owner.signal,check:()=>owner.signal.throwIfAborted(),waitMilliseconds:10000,report:()=>{}});
 const pending=runway.attempt(async()=>{await runway.growth.acquire({unit:"demo",extraMegabytes:128,signal:unit.signal,waitMilliseconds:10,write:()=>{}});throw new AdmissionTempfailErrorV1("waited")});await queued;await expect(runway.attempt(async()=>{release++})).rejects.toThrow();expect(release).toBe(0);runway.close();await expect(pending).rejects.toThrow();await expect(runway.attempt(async()=>{release++})).rejects.toThrow();expect(release).toBe(0);
});


test("allowance requires a live issued Original control lineage",async()=>{
 const {createCompilerRunwayV1,requireCompilerRunwayV1}=await import(resolve(base,"🛣️runway/🟦️.ts")),runtime=await import(resolve("🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
 await runtime.withScriptProcessEnvelope(runtime.createScriptProcessEnvelope({version:1,owner:"runway-law",maximumElapsedMilliseconds:5000},{},Date.now()),async(original:any)=>{const owner=runtime.createIssuedResourceControlV1(original,"runway",0),port={local:()=>undefined,fleet:()=>undefined,acquire:async()=>({granted:false,reason:"cancelled"})},runway=createCompilerRunwayV1({owner,port,signal:owner.signal,check:()=>owner.signal.throwIfAborted(),waitMilliseconds:100,report:()=>{}});
  expect(()=>requireCompilerRunwayV1({allowance:()=>({megabytes:1})},owner)).toThrow();expect(()=>requireCompilerRunwayV1(runway,{})).toThrow();await runway.attempt(async()=>expect(requireCompilerRunwayV1(runway,owner)).toBeUndefined());runway.close();
 });
});


test("the real broker exposes a cancelled growth quote and spends the paid owner allowance on retry",async()=>{
 const {createCompilerRunwayV1}=await import(resolve(base,"🛣️runway/🟦️.ts")),{AdmissionTempfailErrorV1}=await import(resolve(base,"🟦️.ts")),{startAdmissionBrokerV1,unitKeyV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts")),{createConnection}=await import("node:net"),fixture=JSON.parse(await readFile(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧫️fixtures/🔣️.json"),"utf8"));
 const MiB=1048576,pass={id:"wasm-release-00",profile:"release",target:"host"},request={...fixture.requests.valid[0],crate:"big",package:"big",crateTypes:["lib"],target:"host",externs:[],pid:1,emitsLink:true},key=unitKeyV1(request,pass.profile),history=new Map([[key,[{v:1,key,peakRssBytes:4894*MiB,peakChargedBytes:4894*MiB,pressured:false,outputBytes:0,wallMs:1000,cpuMs:1000,remainingMs:0,atMs:1,lines:0}]]]),owner=new AbortController();let calls=0,releases=0,ended!:()=>void;const cancelled=new Promise<void>(r=>ended=r);
 const port={local:()=>({origin:"local",totalMegabytes:32768,floorMegabytes:2048,interactiveReserveMegabytes:4096,budgetBasisPoints:9000,availableMegabytes:20000}),fleet:()=>[],acquire:async(a:any)=>{if(++calls===1)return new Promise<any>(r=>a.signal.addEventListener("abort",()=>{ended();r({granted:false,reason:"cancelled"})},{once:true}));return {granted:true,megabytes:a.extraMegabytes,release:()=>{releases++}}}},runway=createCompilerRunwayV1({owner:{} as never,port,signal:owner.signal,check:()=>owner.signal.throwIfAborted(),waitMilliseconds:1000,report:()=>{}});
 const connect=(endpoint:string)=>new Promise<any>((accept,reject)=>{const socket=createConnection(endpoint);socket.setTimeout(3000);socket.once("timeout",()=>reject(Error("broker timeout")));socket.once("error",reject);socket.once("connect",()=>{socket.write(JSON.stringify(request)+"\n");socket.once("data",data=>accept({socket,reply:JSON.parse(String(data).split("\n")[0]!)}))})});
 await expect(runway.attempt(async()=>{const broker=await startAdmissionBrokerV1({physicalBytes:32768*MiB,history,parentMemoryAllowanceBytes:1536*MiB,growth:runway.growth,available:()=>32768*MiB,warden:()=>"calm",cancels:()=>[]});broker.registerPass(pass);try{const client=await connect(broker.endpoint);expect(client.reply).toMatchObject({op:"verdict",admitted:false});client.socket.destroy();await cancelled;}finally{await broker.close()}throw new AdmissionTempfailErrorV1("waited")})).rejects.toThrow();
 expect(calls).toBe(2);await runway.attempt(async()=>{const amount=runway.allowance()!.megabytes,broker=await startAdmissionBrokerV1({physicalBytes:32768*MiB,history,parentMemoryAllowanceBytes:(1536+amount)*MiB,growth:runway.growth,available:()=>32768*MiB,warden:()=>"calm",cancels:()=>[]});broker.registerPass(pass);try{const client=await connect(broker.endpoint);expect(client.reply).toMatchObject({op:"verdict",admitted:true});client.socket.destroy()}finally{await broker.close()}});expect(calls).toBe(2);expect(releases).toBe(1);runway.close();
},10000);


test("revoked or cancelled active runway remains booked until consumer settlement",async()=>{
 const {createCompilerRunwayV1}=await import(resolve(base,"🛣️runway/🟦️.ts")),{AdmissionTempfailErrorV1}=await import(resolve(base,"🟦️.ts"));
 for(const reason of ["revoked","cancelled"]){const owner=new AbortController(),unit=new AbortController(),revoked=new AbortController();unit.abort();let asks=0,releases=0,settle!:()=>void,started!:()=>void;const pending=new Promise<void>(r=>settle=r),entered=new Promise<void>(r=>started=r);
  const port={local:()=>undefined,fleet:()=>undefined,acquire:async()=>++asks===1?{granted:false,reason:"cancelled"}:{granted:true,megabytes:128,revoked:revoked.signal,release:()=>{releases++}}},runway=createCompilerRunwayV1({owner:{} as never,port,signal:owner.signal,check:()=>owner.signal.throwIfAborted(),waitMilliseconds:100,report:()=>{}});
  await expect(runway.attempt(async()=>{await runway.growth.acquire({unit:"demo",extraMegabytes:128,signal:unit.signal,waitMilliseconds:10,write:()=>{}});throw new AdmissionTempfailErrorV1("waited")})).rejects.toThrow();
  const attempt=runway.attempt(async()=>{expect(runway.allowance()?.megabytes).toBe(128);started();await pending});await entered;if(reason==="revoked")revoked.abort();else owner.abort();runway.close();expect(releases).toBe(0);settle();await expect(attempt).rejects.toThrow();expect(releases).toBe(1);runway.close();expect(releases).toBe(1);
 }
});


test("a partial or unmeasured booking is retired and never treated as runway",async()=>{
 const {createCompilerRunwayV1}=await import(resolve(base,"🛣️runway/🟦️.ts")),{AdmissionTempfailErrorV1}=await import(resolve(base,"🟦️.ts"));
 for(const amount of [undefined,64,129]){const owner=new AbortController(),unit=new AbortController();unit.abort();let asks=0,releases=0;const port={local:()=>undefined,fleet:()=>undefined,acquire:async()=>++asks===1?{granted:false,reason:"cancelled"}:{granted:true,...amount===undefined?{}:{megabytes:amount},release:()=>{releases++}}},runway=createCompilerRunwayV1({owner:{} as never,port,signal:owner.signal,check:()=>owner.signal.throwIfAborted(),waitMilliseconds:100,report:()=>{}});
  await expect(runway.attempt(async()=>{await runway.growth.acquire({unit:"demo",extraMegabytes:128,signal:unit.signal,waitMilliseconds:10,write:()=>{}});throw new AdmissionTempfailErrorV1("waited")})).rejects.toThrow("reservation");expect(releases).toBe(1);await runway.attempt(async()=>expect(runway.allowance()).toBeUndefined());runway.close();expect(releases).toBe(1);
 }
});


test("issued compiler binding stops on revocation and stays paid until the compiler settles",async()=>{
 const {createCompilerRunwayV1,bindCompilerRunwayV1}=await import(resolve(base,"🛣️runway/🟦️.ts")),{AdmissionTempfailErrorV1}=await import(resolve(base,"🟦️.ts")),runtime=await import(resolve("🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts"));
 await runtime.withScriptProcessEnvelope(runtime.createScriptProcessEnvelope({version:1,owner:"runway-revocation-law",maximumElapsedMilliseconds:5000},{},Date.now()),async(original:any)=>{const owner=runtime.createIssuedResourceControlV1(original,"runway",0),unit=new AbortController(),revoked=new AbortController();unit.abort();let asks=0,releases=0,stops=0,finish!:()=>void,started!:()=>void;const done=new Promise<void>(r=>finish=r),entered=new Promise<void>(r=>started=r);
  const port={local:()=>undefined,fleet:()=>undefined,acquire:async()=>++asks===1?{granted:false,reason:"cancelled"}:{granted:true,megabytes:128,revoked:revoked.signal,release:()=>{releases++}}},runway=createCompilerRunwayV1({owner,port,signal:owner.signal,check:()=>owner.signal.throwIfAborted(),waitMilliseconds:100,report:()=>{}});
  await expect(runway.attempt(async()=>{await runway.growth.acquire({unit:"demo",extraMegabytes:128,signal:unit.signal,waitMilliseconds:10,write:()=>{}});throw new AdmissionTempfailErrorV1("waited")})).rejects.toThrow();
  const attempt=runway.attempt(async()=>{const binding=bindCompilerRunwayV1(runway,owner,async()=>{stops++;await done});expect(binding?.megabytes).toBe(128);expect(()=>bindCompilerRunwayV1(runway,owner,async()=>{})).toThrow();try{started();await done}finally{binding?.close()}});await entered;revoked.abort();expect(stops).toBe(1);expect(releases).toBe(0);finish();await expect(attempt).rejects.toThrow();expect(releases).toBe(1);runway.close();
 });
});


test("component refresh and broker each count the live funded runway once",async()=>{
 const {fundedCompilerParentBytesV1}=await import(resolve(base,"🛣️runway/🟦️.ts")),{ParentComponentMemoryV1}=await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧵️job-slots/🟦️.ts"));const MiB=1048576,revoked=new AbortController(),runway={megabytes:128,revoked:revoked.signal};let parent=1536*MiB;
 const funded=()=>fundedCompilerParentBytesV1(parent,runway),memory=new ParentComponentMemoryV1(funded()/MiB,0,{ceilingMegabytes:32768,waitMilliseconds:100,refresh:()=>funded()/MiB,declare:()=>{}});expect(memory.refresh()).toBe(1664);parent=1700*MiB;expect(memory.refresh()).toBe(1828);expect(memory.brokerAllowanceBytes(funded())).toBe(1828*MiB);parent=0;expect(()=>funded()).toThrow();parent=1500*MiB;expect(()=>fundedCompilerParentBytesV1(parent,runway,1536*MiB)).toThrow();parent=1700*MiB;revoked.abort();expect(()=>funded()).toThrow();
});


test("an immediately timed-out parent is backed off and remains cancellable",async()=>{
 const {createCompilerRunwayV1}=await import(resolve(base,"🛣️runway/🟦️.ts")),{AdmissionTempfailErrorV1}=await import(resolve(base,"🟦️.ts")),owner=new AbortController(),unit=new AbortController();unit.abort();let asks=0,notified!:()=>void;const timedOut=new Promise<void>(r=>notified=r),port={local:()=>undefined,fleet:()=>undefined,acquire:async()=>{if(++asks===1)return {granted:false,reason:"cancelled"};notified();return {granted:false,reason:"timeout"}}},runway=createCompilerRunwayV1({owner:{} as never,port,signal:owner.signal,check:()=>owner.signal.throwIfAborted(),waitMilliseconds:100,report:()=>{}});
 const pending=runway.attempt(async()=>{await runway.growth.acquire({unit:"demo",extraMegabytes:128,signal:unit.signal,waitMilliseconds:10,write:()=>{}});throw new AdmissionTempfailErrorV1("waited")});await timedOut;await new Promise(r=>setTimeout(r,25));expect(asks).toBe(2);runway.close();await expect(pending).rejects.toThrow();
});
