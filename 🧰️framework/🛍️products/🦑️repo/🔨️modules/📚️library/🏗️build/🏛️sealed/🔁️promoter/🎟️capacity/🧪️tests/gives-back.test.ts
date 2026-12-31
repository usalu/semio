/** 🫴️ Contract: a renewal that holds the memory of its small check and does not get the rest gives it back after `degradeAfterMilliseconds` and gives up after `deferAfterMilliseconds` with the typed refusal; a promote run whose check does not come gives up at the same limit. Time is driven; an independent Python model judges the same vectors.
 * @see ../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdtempSync,readdirSync,readFileSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{requestHostCapacityUpgradeV1}from"../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🔼️upgrade/🟦️.ts";
import{BUILD_HOST_CAPACITY_POLICY_V1}from"../../../../🌡️host-capacity/🎛️control/🟦️.ts";
import{reserveRootCommandCapacityV1}from"../../../../🌡️host-capacity/🟦️.ts";
import{manualHostScheduleV1}from"../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/⏱️manual-schedule/🟦️.ts";
import{sealedEntryOfV1,sealedPolicyV1}from"../../../🟦️.ts";
import{startImplementationV1}from"../../../🚦️trampoline/🟦️.ts";
import serves from"../../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🍽️serves/🧬️schema/🔣️.json"with{type:"json"};
import{withSealedPromotionCapacityV1}from"../🟦️.ts";
import table from"./gives-back.json"with{type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),oracle=JSON.parse(spawnSync("python3",["-I",join(here,"gives-back.py"),here],{encoding:"utf8"}).stdout) as unknown[];
const roots:string[]=[],fresh=()=>{const root=mkdtempSync(join(tmpdir(),"gives-back-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const rules={...sealedPolicyV1.promotion.verify.publication,degradeAfterMilliseconds:table.degradeAfterMilliseconds,deferAfterMilliseconds:table.deferAfterMilliseconds};
const turns=async()=>{for(let turn=0;turn<20;turn++)await new Promise<void>(next=>setImmediate(next));};
/** ⏩️ Moves the driven clock to `at`, a second at a time, letting every run go on in between. */
const to=async(clock:ReturnType<typeof manualHostScheduleV1>,at:number)=>{await turns();while(clock.now()<at){clock.step();await turns();}};

/** 🚪️ A gate without the publication memory: the check is admitted or not, a growth waits until its signal ends it, and a reservation of its own waits until `free` is called. */
function gate(check:boolean){
 const grants=new Map<string,number>(),waiting=new Set<()=>void>();let next=0,open=false;
 const until=(signal:AbortSignal,arm?:(done:()=>void)=>void)=>new Promise<void>((done,fail)=>{if(signal.aborted){fail(signal.reason);return;}signal.addEventListener("abort",()=>fail(signal.reason),{once:true});arm?.(done);});
 return{held:()=>[...grants.values()].reduce((sum,value)=>sum+value,0),
  free:()=>{open=true;for(const done of waiting)done();},
  ports:(asked:number[])=>({
   read:((environment:Record<string,string|undefined>)=>{const id=environment.SEMIO_HOST_CAPACITY_GRANT;return id!==undefined&&grants.has(id)?{id,jobs:1,cpu:1,reservedMegabytes:grants.get(id)!,retainReservation:true}:undefined;}) as never,
   reserve:((input:{megabytes?:number;quietMegabytes?:number;signal?:AbortSignal})=>{
    const id="g"+ ++next,quiet=input.quietMegabytes!==undefined,megabytes=quiet?input.quietMegabytes!:input.megabytes!,wanted=input.megabytes!;asked.push(megabytes);
    const admitted=(quiet?check:open)?Promise.resolve():until(input.signal!,quiet?undefined:done=>waiting.add(done));
    const granted=admitted.then(()=>{grants.set(id,megabytes);return{jobs:1,megabytes:wanted,environment:{SEMIO_HOST_CAPACITY_GRANT:id}};});
    granted.catch(()=>{});wants.set(id,wanted);
    return{granted,release:()=>{grants.delete(id);},ended:async()=>{}};
   }) as never,
   upgrade:(async(signal:AbortSignal,environment:Record<string,string|undefined>)=>{const id=environment.SEMIO_HOST_CAPACITY_GRANT!,wanted=wants.get(id)!;if(grants.get(id)!>=wanted)return"held";asked.push(wanted);await until(signal);return"upgraded";}) as never,
   declare:()=>true,guard:async()=>undefined,check:()=>table.checkMegabytes,
  }),
 };
}
const wants=new Map<string,number>();

test.each(table.cases.map((row,index)=>({...row,index})))("$name",async row=>{
 const clock=manualHostScheduleV1(1000,0),host=gate(row.check==="granted"),stop=new AbortController(),exit=process.exitCode;
 const size=()=>({megabytes:row.need,segmentMegabytes:row.segment,capMegabytes:row.need,basis:"learned" as const});
 const asked=Array.from({length:row.renewals},()=>[] as number[]),ends=asked.map(()=>({ends:"waiting"} as{ends:string;refusedMegabytes?:number}));
 const runs=asked.map((list,index)=>withSealedPromotionCapacityV1({SEMIO_HOST_CAPACITY_DIRECTORY:fresh(),...row.run==="promote"?{SEMIO_REPO_SEAL:"promote"}:{}},()=>{},stop.signal,async(_admitted,_stop,due)=>{await due();return 0;},{...host.ports(list),phased:true,rules,size,schedule:clock.schedule}).then(
  ()=>{ends[index]={ends:"published"};},
  (error:Error&{code?:string})=>{if(error.code==="SEMIO_PUBLICATION_DEFERRED")ends[index]={ends:"refused",refusedMegabytes:Number(new RegExp(/(\d+) MB/u).exec(error.message)![1])};}));
 try{
  const held:number[]=[];
  await to(clock,table.degradeAfterMilliseconds-1000);held.push(host.held());
  await to(clock,table.degradeAfterMilliseconds+1000);held.push(host.held());
  if(row.rest==="after"){host.free();await turns();}
  await to(clock,table.deferAfterMilliseconds-1000);
  if(row.ends==="refused")expect(ends.map(end=>end.ends)).toEqual(ends.map(()=>"waiting"));
  await to(clock,table.deferAfterMilliseconds+table.degradeAfterMilliseconds+1000);
  const{ends:ended,refusedMegabytes}=row,expected={held:row.held,asked:row.asked,ends:ended,...refusedMegabytes===undefined?{}:{refusedMegabytes}};
  expect(oracle[row.index]).toEqual(expected);
  for(const[index,list]of asked.entries())expect({held,asked:list,...ends[index]!}).toEqual(expected);
  expect(host.held()).toBe(0);
 }finally{stop.abort();await Promise.allSettled(runs);process.exitCode=exit??0;}
});

test("a renewal that gives up inside the promotion ends with the typed refusal, not as a refused content",async()=>{
 const root=fresh(),clock=manualHostScheduleV1(1000,0),host=gate(true),asked:number[]=[],said:string[]=[],write=process.stderr.write,exit=process.exitCode;
 process.stderr.write=((text:string)=>{said.push(String(text));return true;}) as never;
 try{
  const run=startImplementationV1(root,["repo","test-file"],{SEMIO_REPO_SEAL:"promote",SEMIO_HOST_CAPACITY_DIRECTORY:fresh()},{entry:"door.ts",
   promotionCapacity:(environment,say,signal,work,ports)=>withSealedPromotionCapacityV1(environment,say,signal,work,{...ports,...host.ports(asked),rules,schedule:clock.schedule,size:()=>({megabytes:989,segmentMegabytes:989,capMegabytes:989,basis:"learned" as const})}),
   promote:async(_root,_entry,_environment,_write,_stage,_generation,demand)=>{await demand!.due!();return{status:"fresh",pointer:{digest:"a".repeat(64)}};}});
  await clock.drive(run);
  expect(process.exitCode).toBe(1);
  expect(said.some(line=>new RegExp(serves.definitions.Policy.const.deferredPattern,"u").test(line))).toBe(true);
  expect(existsSync(join(sealedEntryOfV1(root,"door.ts").directory,"verifications.jsonl"))).toBe(false);
 }finally{process.stderr.write=write;process.exitCode=exit??0;}
},60_000);

const booked=(directory:string,folder:string)=>{try{return readdirSync(join(directory,folder)).filter(name=>/^[^.]+\.json$/u.test(name)).map(name=>JSON.parse(readFileSync(join(directory,folder,name),"utf8")));}catch{return[];}};
const waiters=(directory:string)=>booked(directory,"queue").map(row=>({id:row.request.id,label:row.request.label,operation:row.request.operation,priority:row.request.priority,megabytes:row.request.fixedMegabytes,upgrade:row.upgrade===true}));

/** 🏷️ The gate tells a renewal by its label, so these are read from the ledger and the queue of the real gate, on a host where another program holds memory, so that the check fits and the publication does not. A waiting request is in the class `tooling`; the gate writes a grant of that class as `batch`. */
test.each([true,false])("the real gate names the bookings of a renewal (phased %s)",async phased=>{
 const directory=fresh(),row=table.booking,clock=manualHostScheduleV1(10),stop=new AbortController(),start=clock.now();
 const sample=async()=>({host:{version:1 as const,atMs:clock.now(),platform:"darwin" as const,cores:8,totalMegabytes:row.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:"normal" as const,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:1,openFiles:100,openFilesMaximum:245760,attachedImages:null},swappedOutMegabytes:0});
 const real=(input:Parameters<typeof reserveRootCommandCapacityV1>[0])=>reserveRootCommandCapacityV1({...input,sample,schedule:clock.schedule,policy:{...BUILD_HOST_CAPACITY_POLICY_V1,wait:{...BUILD_HOST_CAPACITY_POLICY_V1.wait,sampleMaximumAgeMilliseconds:0}},write:()=>{}});
 const other=real({label:"another program",megabytes:table.checkMegabytes,priority:"batch",environment:{SEMIO_HOST_CAPACITY_DIRECTORY:directory},directory,retainReservation:true,requireAdmission:true});
 await clock.drive(other.granted);
 const ours=(folder:string)=>booked(directory,folder).filter(entry=>(entry.request??entry).label!=="another program");
 const run=withSealedPromotionCapacityV1({SEMIO_HOST_CAPACITY_DIRECTORY:directory},()=>{},stop.signal,async(_admitted,_stop,due)=>{await due();},{phased,rules:{...rules,degradeAfterMilliseconds:2000,deferAfterMilliseconds:600000},schedule:clock.schedule,check:()=>table.checkMegabytes,size:()=>({megabytes:row.need,segmentMegabytes:row.need,capMegabytes:row.need,basis:"learned" as const}),guard:async()=>undefined,
  reserve:real,
  upgrade:(signal,environment)=>requestHostCapacityUpgradeV1(environment!,{signal:signal as AbortSignal,remainingMilliseconds:()=>null,publish:()=>undefined,yieldContinuation:async()=>{}},{schedule:clock.schedule})}).then(()=>"published",error=>(error as Error).message);
 const until=async(seen:()=>boolean)=>{for(let turn=0;turn<2000&&!seen();turn++){clock.step();await new Promise<void>(next=>setImmediate(next));}expect(seen()).toBe(true);};
 const outright={label:row.publicationLabel,operation:row.operation,priority:row.priority,megabytes:row.need,upgrade:false};
 try{
  if(phased){
   await until(()=>waiters(directory).some(waiter=>waiter.upgrade));
   const[grant]=ours("grants"),[growth]=waiters(directory);
   expect(grant).toMatchObject({label:row.checkLabel,operation:row.operation,priority:row.grantPriority,quiet:true,reservedMegabytes:table.checkMegabytes});
   expect(growth).toEqual({id:grant.id,label:row.checkLabel,operation:row.operation,priority:row.priority,megabytes:row.need,upgrade:true});
   await until(()=>ours("grants").length===0&&waiters(directory).some(waiter=>!waiter.upgrade));
   expect(clock.now()-start).toBeGreaterThanOrEqual(2000);
  }else await until(()=>waiters(directory).length>0);
  expect(waiters(directory).map(({id:_,...waiter})=>waiter)).toEqual([outright]);
 }finally{stop.abort();await clock.drive(run);other.release();await clock.drive(other.ended());}
},60_000);
