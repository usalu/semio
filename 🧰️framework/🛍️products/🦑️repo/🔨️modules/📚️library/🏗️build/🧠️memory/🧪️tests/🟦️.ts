import{test,expect}from"bun:test";
import{mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{fileURLToPath}from"node:url";
import{join}from"node:path";
import{mkdirSync}from"node:fs";
import{uptime}from"node:os";
import{heapStats}from"bun:jsc";
import Ajv from"ajv";
import{testPythonV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import fixtureSchema from"./🧬️schema/🔣️.json";
import fixture from"./🔣️.json";
import moduleSchema from"../🧬️schema/🔣️.json";
import*as memory from"../🟨️.mjs";
/** 🧪️ A private scratch directory created by the test itself: the temporary directory a previous test file of the same process was granted may be retired already. */
const scratchDirectory=(prefix:string):string=>{mkdirSync(tmpdir(),{recursive:true});return mkdtempSync(join(tmpdir(),prefix));};

const MEGABYTE=1048576;
const oraclePath=fileURLToPath(new URL("./🐍️.py",import.meta.url)),python=testPythonV1();

/** 🐍️ Runs the independent Python model and returns its JSON answer. */
function oracle(args:string[]):any{
 const done=Bun.spawnSync([python!,"-I",oraclePath,...args]);
 if(done.exitCode!==0)throw Error("Oracle failed: "+new TextDecoder().decode(done.stderr));
 return JSON.parse(new TextDecoder().decode(done.stdout));
}

/** 📄️ Writes a JSON document the oracle reads. */
function written(directory:string,name:string,value:unknown):string{
 const path=join(directory,name);writeFileSync(path,JSON.stringify(value));return path;
}

test("the fixture is closed, the policy and the texts equal their declaration",()=>{
 const ajv=new Ajv({strict:false});
 expect(ajv.validate(fixtureSchema,fixture),JSON.stringify(ajv.errors)).toBe(true);
 expect(fixture.policy).toEqual(moduleSchema.definitions.Policy.const);
 expect(fixture.messages).toEqual(moduleSchema.definitions.Messages.const);
 expect(JSON.parse(JSON.stringify(memory.GRAPH_MEMORY_POLICY_V1))).toEqual(moduleSchema.definitions.Policy.const);
 expect(JSON.parse(JSON.stringify(memory.GRAPH_MEMORY_MESSAGES_V1))).toEqual(moduleSchema.definitions.Messages.const);
 for(const key of Object.keys(moduleSchema.definitions.Messages.const.en))expect(Object.keys(moduleSchema.definitions.Messages.const.de)).toContain(key);
 const holders=(text:string)=>[...text.matchAll(/\{([a-z]+)\}/gu)].map(match=>match[1]!).sort();
 for(const key of Object.keys(moduleSchema.definitions.Messages.const.en) as ("waiting"|"serial"|"resumed"|"learning"|"stopped"|"admittedAlone"|"refused"|"fleet")[]){
  const english=holders(moduleSchema.definitions.Messages.const.en[key]),german=holders(moduleSchema.definitions.Messages.const.de[key]);
  expect(german,key).toEqual(english);for(const name of english)expect(["budget","used","running","kind","key","need","seconds","limit","available","count"],key).toContain(name);
 }
});

const fieldsOf=(fields:Readonly<Record<string,string|number|undefined>>):Record<string,string|number>=>Object.fromEntries(Object.entries(fields).flatMap(([name,value])=>value===undefined?[]:[[name,value]]));
test("the language choice, the messages and the owner concurrency of a headroom equal the independent model",()=>{
 const directory=scratchDirectory("memory-law-");
 try{
  const expected=oracle(["expect",written(directory,"fixture.json",fixture)]);
  fixture.languages.forEach((row,index)=>{expect(memory.selectGraphMemoryLanguagesV1(row.environment),row.name).toEqual(row.expect as ("en"|"de")[]);expect(expected.languages[index],row.name).toEqual(row.expect);});
  fixture.messageCases.forEach((row,index)=>{
   const actual=memory.renderGraphMemoryMessagesV1(row.key as "waiting",fieldsOf(row.fields),row.environment);
   expect(actual).toEqual(row.expect);expect(actual).toEqual(expected.messages[index]);
  });
  expect(()=>memory.renderGraphMemoryMessagesV1("unknown" as "waiting",{},{LANG:"de_DE"})).toThrow();
  expect(Object.isFrozen(memory.GRAPH_MEMORY_POLICY_V1)&&Object.isFrozen(memory.GRAPH_MEMORY_MESSAGES_V1.de)).toBe(true);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

/** ⏱️ A deterministic clock: timers fire in time order, every firing is followed by a full flush of the pending promise work. */
class FakeTime{
 clock=0;timers:{at:number;sequence:number;fire:()=>void}[]=[];sequence=0;
 now=()=>this.clock;
 sleep=(milliseconds:number,signal?:AbortSignal)=>new Promise<void>((resolve,reject)=>{
  if(signal?.aborted){reject(signal.reason);return;}
  const timer={at:this.clock+milliseconds,sequence:this.sequence++,fire:()=>{signal?.removeEventListener("abort",abort);resolve();}},abort=()=>{this.timers=this.timers.filter(row=>row!==timer);reject(signal!.reason);};
  signal?.addEventListener("abort",abort,{once:true});this.timers.push(timer);
 });
 at(milliseconds:number,action:()=>void){this.timers.push({at:milliseconds,sequence:this.sequence++,fire:action});}
 async settle(){for(let round=0;round<8;round++){await Promise.resolve();await new Promise<void>(done=>setImmediate(done));}}
 async drive(done:()=>boolean){
  await this.settle();
  while(!done()){
   this.timers.sort((a,b)=>a.at-b.at||a.sequence-b.sequence);
   const next=this.timers.shift();if(!next)throw Error("Deadlock: no timer left and the scenario is not finished");
   this.clock=Math.max(this.clock,next.at);next.fire();await this.settle();
  }
 }
}

test("the graph child heap is the declared size and equals the independent model",async()=>{
 const directory=scratchDirectory("memory-child-heap-");
 try{
  const expected=oracle(["expect",written(directory,"fixture.json",fixture)]),bytes=memory.graphChildHeapBytesV1();
  expect(expected.childHeap).toEqual({bytes,grantIndependent:true});
  expect(bytes).toBe(moduleSchema.definitions.Policy.const.childHeapMegabytes*MEGABYTE);
  expect(memory.graphChildHeapBytesV1({...memory.GRAPH_MEMORY_POLICY_V1,childHeapMegabytes:1024})).toBe(1024*MEGABYTE);
  const{graphChildEnvironmentV1}=await import("../🐏️child-environment/🟨️.mjs");
  expect(graphChildEnvironmentV1()).toEqual({[memory.GRAPH_MEMORY_POLICY_V1.heapEnvironment]:String(bytes),MIMALLOC_PURGE_DELAY:"0"});
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the default sample reads constant-time counters, never a heap walk",()=>{
 const ports=memory.createMemoryPortsV1(),retained:object[]=[];
 for(let index=0;index<400000;index++)retained.push({index,text:"x".repeat(12)+index,list:[index,index+1,{inner:index}]});
 const started=performance.now();let last=0;for(let round=0;round<200;round++)last=ports.sample();
 const perCall=(performance.now()-started)/200,counters=process.memoryUsage();
 expect(perCall).toBeLessThan(5);
 expect(Math.abs(last-memory.graphMemoryPressureBytesV1(counters))/last).toBeLessThan(0.25);expect(last).toBeGreaterThanOrEqual((counters.heapUsed+counters.external)*0.75);
 expect(retained.length).toBe(400000);
});

test("the governor refuses a missing worker count or headroom and rejects every waiter on abort",async()=>{
 expect(()=>memory.createMemoryGovernorV1({workers:0,headroom:()=>MEGABYTE})).toThrow();
 expect(()=>memory.createMemoryGovernorV1({workers:1} as never)).toThrow();
 expect(()=>memory.createMemoryGovernorV1({workers:1,headroom:()=>MEGABYTE,estimateBytes:0})).toThrow();
 const controller=new AbortController();controller.abort(Error("stopped"));
 const governor=memory.createMemoryGovernorV1({workers:1,headroom:()=>MEGABYTE,signal:controller.signal});
 await expect(governor.run(()=>1)).rejects.toThrow("stopped");
});

test("interning keeps the JSON bytes, shares equal long strings and never touches keys or short strings",()=>{
 const interner=memory.createStringInternerV1({minimumLength:8});
 const source={"a-long-key-that-is-never-shared":["/Users/x/semio/path/one.ts","/Users/x/semio/path/one.ts","short"],nested:{list:[{value:"/Users/x/semio/path/one.ts",number:7,flag:true,none:null}],text:"🧰️framework/📦️packages/🟦️typescript"},more:["🧰️framework/📦️packages/🟦️typescript"]};
 const text=JSON.stringify(source),interned=memory.internJsonStringsV1(JSON.parse(text),interner);
 expect(JSON.stringify(interned)).toBe(text);
 expect(interner.stats().hits).toBe(3);expect(interner.stats().entries).toBe(2);
 const bounded=memory.createStringInternerV1({maximumCharacters:40,minimumLength:8});
 for(let index=0;index<10;index++)bounded.share("0123456789".repeat(2)+index);
 expect(bounded.stats().clears).toBeGreaterThan(0);expect(bounded.stats().characters).toBeLessThanOrEqual(40);
 expect(bounded.share("abc")).toBe("abc");
});

/** 📏️ The live managed bytes after a full collection. */
function managed():number{Bun.gc(true);const statistics=heapStats();return statistics.heapSize+statistics.extraMemorySize;}

test("interned results cost a fraction of the memory of the same parsed results",()=>{
 const long="{workspaceRoot}/"+"🧰️framework/📦️packages/🟦️typescript/".repeat(8)+"file.ts",text=JSON.stringify({inputs:Array.from({length:20},(_,index)=>long+"?"+index%5),targets:{build:{inputs:[long]}}});
 const retain=(interner?:ReturnType<typeof memory.createStringInternerV1>)=>Array.from({length:2000},()=>{const value=JSON.parse(text);return interner?memory.internJsonStringsV1(value,interner):value;});
 const before=managed(),plain=retain(),plainBytes=managed()-before;
 const afterPlain=managed(),shared=retain(memory.createStringInternerV1()),sharedBytes=managed()-afterPlain;
 expect(plain.length).toBe(shared.length);
 expect(plainBytes).toBeGreaterThan(20*MEGABYTE);
 expect(sharedBytes).toBeLessThan(plainBytes/4);
});

test("a governor leaves no abort listener on a long-lived signal once disposed: a stage that runs a chunk of projects per call must not keep the environment of every chunk alive through the listener",async()=>{
 const listeners=new Set<unknown>(),signal={aborted:false,reason:undefined,throwIfAborted(){},addEventListener:(_type:string,listener:unknown)=>listeners.add(listener),removeEventListener:(_type:string,listener:unknown)=>listeners.delete(listener)} as unknown as AbortSignal;
 const governors=Array.from({length:5},()=>memory.createMemoryGovernorV1({workers:2,signal,headroom:()=>1<<30}));
 expect(listeners.size).toBe(5);
 for(const governor of governors){expect(await governor.run(async()=>7)).toBe(7);governor.dispose();}
 expect(listeners.size).toBe(0);
});

/** 🚦️ Runs `workers` owners of `ownerMegabytes` against a modeled cgroup and answers how many ran at once. */
async function peakOwners(row:typeof fixture.headroom[number],estimateMegabytes?:number,count=row.workers*2){
 const time=new FakeTime(),limit=row.limitMegabytes*MEGABYTE,margin=limit*memory.GRAPH_MEMORY_POLICY_V1.safetyMarginBasisPoints/10000;
 let live=0,running=0,peak=0,done=0;
 const headroom=()=>limit-row.currentMegabytes*MEGABYTE-live-margin;
 const governor=memory.createMemoryGovernorV1({workers:row.workers,headroom,estimateBytes:(estimateMegabytes??row.ownerMegabytes)*MEGABYTE,now:time.now,sleep:time.sleep});
 const task=async()=>{running++;peak=Math.max(peak,running);live+=row.ownerMegabytes*MEGABYTE;await time.sleep(5000);live-=row.ownerMegabytes*MEGABYTE;running--;done++;};
 const all=Array.from({length:count},()=>governor.run(task));
 await time.drive(()=>done===count);await Promise.all(all);governor.dispose();
 return{peak,cost:governor.stats().ownerCostMegabytes};
}

test("with a 4 GB cgroup, 2.5 GB in use and 200 MB owners more than one owner runs at a time, and every row equals the independent model",async()=>{
 const directory=scratchDirectory("memory-headroom-");
 try{
  const expected=oracle(["expect",written(directory,"fixture.json",fixture)]);
  for(const[index,row]of fixture.headroom.entries()){const{peak}=await peakOwners(row);expect(peak,row.name).toBe(expected.headroom[index]);}
  expect((await peakOwners(fixture.headroom[0]!)).peak).toBeGreaterThan(1);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the peak of an owner is learned from the headroom the running owners consume, and a wrong first guess is corrected",async()=>{
 const row=fixture.headroom[0]!,window=memory.GRAPH_MEMORY_POLICY_V1.peakSamples,low=await peakOwners(row,20,window),high=await peakOwners(row,900,window);
 expect(low.cost,"a first guess below the truth is raised to the consumed headroom").toBe(row.ownerMegabytes);
 expect(high.peak,"a first guess above the headroom still runs one owner and then learns").toBeGreaterThanOrEqual(1);
});

test("the service headroom is the cgroup limit less the usage less the safety margin, and the host answers when no cgroup is readable",()=>{
 const margin=memory.GRAPH_MEMORY_POLICY_V1.safetyMarginBasisPoints/10000;
 expect(memory.serviceMemoryHeadroomBytesV1({cgroup:()=>({limitBytes:4096*MEGABYTE,currentBytes:2560*MEGABYTE})})).toBe(Math.floor(4096*MEGABYTE*(1-margin)-2560*MEGABYTE));
 expect(memory.serviceMemoryHeadroomBytesV1({cgroup:()=>({limitBytes:Infinity,currentBytes:1000*MEGABYTE}),total:()=>8192*MEGABYTE})).toBe(Math.floor(8192*MEGABYTE*(1-margin)-1000*MEGABYTE));
 expect(memory.serviceMemoryHeadroomBytesV1({cgroup:()=>undefined,total:()=>8192*MEGABYTE,free:()=>3000*MEGABYTE})).toBe(Math.floor(8192*MEGABYTE*(1-margin)-5192*MEGABYTE));
});

test("the admission law of one more owner equals the independent model on every row",()=>{
 const directory=scratchDirectory("memory-admission-");
 try{
  const expected=oracle(["expect",written(directory,"fixture.json",fixture)]);
  fixture.admission.forEach((row,index)=>{
   const actual=memory.graphOwnerAdmissionV1({headroom:row.headroomMegabytes*MEGABYTE,running:row.running,inflight:row.inflight.map(owner=>({estimate:owner.estimateMegabytes*MEGABYTE,taken:owner.takenMegabytes*MEGABYTE})),estimate:row.estimateMegabytes*MEGABYTE,learned:row.learned});
   expect(actual,row.name).toBe(row.expect);expect(expected.admission[index],row.name).toBe(row.expect);
  });
 }finally{rmSync(directory,{recursive:true,force:true});}
});

/** 🚦️ Runs the tasks of a scenario through a governor against a modeled cgroup; every task takes the same time and grows the usage by its growth while it runs. */
async function runScenario(row:typeof fixture.scenarios[number],peaks:Record<string,number[]>){
 const time=new FakeTime(),limit=row.limitMegabytes*MEGABYTE,margin=limit*memory.GRAPH_MEMORY_POLICY_V1.safetyMarginBasisPoints/10000,total=limit-margin-row.currentMegabytes*MEGABYTE;
 let live=0,running=0,peak=0,done=0,maximumLive=0;
 const governor=memory.createMemoryGovernorV1({workers:row.workers,headroom:()=>total-live,estimateBytes:row.guessMegabytes*MEGABYTE,peaks:{read:()=>({...peaks}),write:value=>{for(const key of Object.keys(peaks))delete peaks[key];Object.assign(peaks,value);}},now:time.now,sleep:time.sleep});
 const all=row.tasks.map(task=>governor.run(async()=>{running++;peak=Math.max(peak,running);live+=task.growthMegabytes*MEGABYTE;maximumLive=Math.max(maximumLive,live);await time.sleep(5000);live-=task.growthMegabytes*MEGABYTE;running--;done++;},{kind:task.kind}));
 await time.drive(()=>done===row.tasks.length);await Promise.all(all);governor.dispose();
 return{peak,maximumLive,total};
}

test("owners of a kind without a learned peak run alone, learned and persisted peaks admit more, and no scenario exceeds the headroom, equal to the independent model",async()=>{
 const directory=scratchDirectory("memory-scenario-");
 try{
  const expected=oracle(["expect",written(directory,"fixture.json",fixture)]);
  for(const[index,row]of fixture.scenarios.entries()){
   const peaks:Record<string,number[]>=Object.fromEntries(Object.entries(row.persisted).map(([kind,megabytes])=>[kind,[megabytes*MEGABYTE]])),{peak,maximumLive,total}=await runScenario(row,peaks);
   expect(peak,row.name).toBe(row.expectPeak);expect(expected.scenarios[index].peak,row.name).toBe(row.expectPeak);
   expect<unknown>(Object.fromEntries(Object.entries(peaks).map(([kind,samples])=>[kind,Math.round(Math.max(...samples)/MEGABYTE)])),row.name).toEqual(row.expectLearned);expect(expected.scenarios[index].learned,row.name).toEqual(row.expectLearned);
   if(row.tasks.every(task=>task.growthMegabytes*MEGABYTE<=total))expect(maximumLive,row.name).toBeLessThanOrEqual(total);
  }
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the learned peaks of one governor persist into the next, which then admits concurrently at once",async()=>{
 const row=fixture.scenarios[0]!,peaks:Record<string,number[]>={};
 expect((await runScenario({...row,persisted:{}},peaks)).peak).toBe(row.expectPeak);
 const second=await runScenario({...row,tasks:row.tasks.slice(0,2)},peaks);
 expect(second.peak).toBe(2);
});

test("the learned owner peaks persist in a file, a missing or damaged file reads as nothing learned",()=>{
 const directory=scratchDirectory("memory-peaks-");
 try{
  const path=join(directory,"deep","peaks.json"),store=memory.createGraphOwnerPeaksFileV1(path);
  expect(store.read()).toEqual({});
  store.write({"language:cargo":[262144000,1048576]});expect(memory.createGraphOwnerPeaksFileV1(path).read()).toEqual({"language:cargo":[262144000,1048576]});
  writeFileSync(path,"{broken");expect(store.read()).toEqual({});
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a declared memory limit replaces the cgroup and charges the resident memory of this process",()=>{
 const margin=memory.GRAPH_MEMORY_POLICY_V1.safetyMarginBasisPoints/10000,name=memory.GRAPH_MEMORY_POLICY_V1.limitEnvironment;
 expect(memory.serviceMemoryHeadroomBytesV1({environment:{[name]:"4096"},usage:()=>1500*MEGABYTE,cgroup:()=>{throw Error("the cgroup must not be read");}})).toBe(Math.floor(4096*MEGABYTE*(1-margin)-1500*MEGABYTE));
 expect(memory.serviceMemoryHeadroomBytesV1({environment:{[name]:"nonsense"},cgroup:()=>({limitBytes:4096*MEGABYTE,currentBytes:2560*MEGABYTE})})).toBe(Math.floor(4096*MEGABYTE*(1-margin)-2560*MEGABYTE));
});

test("the governor reports pressure only when the host floor is crossed, never because a learned peak is large: a poisoned peak must not flush the shared state after every owner",()=>{
 const floor=memory.GRAPH_MEMORY_POLICY_V1.hostAvailableFloorMegabytes;let free=(floor+1000)*MEGABYTE;
 const governor=memory.createMemoryGovernorV1({workers:2,headroom:()=>free,estimateBytes:300*MEGABYTE,peaks:{read:()=>({rust:[5000*MEGABYTE]}),write:()=>undefined}});
 expect(governor.pressure(),"a headroom far below the learned peak but above the floor").toBe(false);
 free=(floor-1)*MEGABYTE;expect(governor.pressure()).toBe(true);free=(floor+1)*MEGABYTE;expect(governor.pressure()).toBe(false);
 const unlearned=memory.createMemoryGovernorV1({workers:2,headroom:()=>(floor-200)*MEGABYTE,estimateBytes:300*MEGABYTE});expect(unlearned.pressure()).toBe(true);
 governor.dispose();unlearned.dispose();
});

test("every admission decision reaches the decide port with its closed key, megabytes and kind, in addition to the bilingual lines",async()=>{
 const time=new FakeTime(),decisions:{key:string;used:number;budget:number;kind?:string}[]=[],lines:string[]=[];let live=0;
 const governor=memory.createMemoryGovernorV1({workers:2,headroom:()=>1386*MEGABYTE-live,estimateBytes:256*MEGABYTE,now:time.now,sleep:time.sleep,decide:decision=>decisions.push(decision),report:line=>lines.push(line),environment:{LANG:"en_US"}});
 let done=0;const task=async()=>{live+=250*MEGABYTE;await time.sleep(12000);live-=250*MEGABYTE;done++;};
 const all=[governor.run(task,{kind:"language:cargo"}),governor.run(task,{kind:"language:cargo"})];
 await time.drive(()=>done===2);await Promise.all(all);governor.dispose();
 const learning=decisions.find(row=>row.key==="learning");
 expect(learning).toEqual({key:"learning",used:256,budget:expect.any(Number),kind:"language:cargo"});
 expect(lines.some(line=>line.includes("language:cargo")||line.includes("one project"))).toBe(true);
 for(const row of decisions)expect(["waiting","serial","resumed","learning"]).toContain(row.key);
});

test("on a host that reports only machine-wide headroom the peak of an owner is the growth of this process, never what other processes took meanwhile",async()=>{
 const learn=async(attributed:boolean)=>{
  const time=new FakeTime(),total=64000*MEGABYTE;let own=0,other=0,done=0;
  const governor=memory.createMemoryGovernorV1({workers:2,headroom:()=>total-own-other,...(attributed?{attributable:()=>own}:{}),estimateBytes:20*MEGABYTE,now:time.now,sleep:time.sleep});
  const task=async()=>{own+=50*MEGABYTE;other+=1000*MEGABYTE;await time.sleep(5000);own-=50*MEGABYTE;done++;};
  const all=Array.from({length:4},()=>governor.run(task,{kind:"language:rust"}));
  await time.drive(()=>done===4);await Promise.all(all);const cost=governor.stats().kinds["language:rust"]!;governor.dispose();return cost;
 };
 expect(await learn(false),"without the own counter the noise of other processes is charged to the owner").toBeGreaterThanOrEqual(1000);
 expect(await learn(true),"with the own counter only the growth of this process is charged").toBe(50);
});

test("the learned peak of a kind is the largest of its last samples: an outlier leaves after the window, the persisted samples never outgrow it, and a root project kind does not decide for the crates",async()=>{
 const window=memory.GRAPH_MEMORY_POLICY_V1.peakSamples,time=new FakeTime(),stored:{value:Record<string,number[]>}={value:{"language:cargo":[2000*MEGABYTE],"root:language:cargo":[4600*MEGABYTE]}};
 let live=0,done=0;
 const governor=memory.createMemoryGovernorV1({workers:4,headroom:()=>3000*MEGABYTE-live,estimateBytes:256*MEGABYTE,peaks:{read:()=>stored.value,write:value=>{stored.value=structuredClone(value);}},now:time.now,sleep:time.sleep});
 const crate=async()=>{live+=100*MEGABYTE;await time.sleep(1000);live-=100*MEGABYTE;done++;};
 const all=Array.from({length:window+3},()=>governor.run(crate,{kind:"language:cargo"}));
 await time.drive(()=>done===window+3);await Promise.all(all);governor.dispose();
 expect(stored.value["language:cargo"]!.length).toBe(window);
 expect(Math.max(...stored.value["language:cargo"]!)).toBe(100*MEGABYTE);
 expect(stored.value["root:language:cargo"]).toEqual([4600*MEGABYTE]);
 expect(governor.stats().kinds).toEqual({"language:cargo":100,"root:language:cargo":4600});
});

test("a malformed learned entry reads as nothing learned for that kind and keeps the valid ones",()=>{
 const governor=memory.createMemoryGovernorV1({workers:2,headroom:()=>1000*MEGABYTE,peaks:{read:()=>({rust:4492472320,ts:[100*MEGABYTE]}) as never,write:()=>undefined}});
 expect(governor.stats().kinds).toEqual({ts:100});governor.dispose();
});

test("the cost of an owner is the growth measured for that owner: memory that peers take from the host while it runs is never billed to it",async()=>{
 const time=new FakeTime(),peaks:Record<string,number[]>={};let hostTaken=0,own=0,done=0;
 const governor=memory.createMemoryGovernorV1({workers:2,headroom:()=>8192*MEGABYTE-hostTaken,attributable:()=>own,estimateBytes:256*MEGABYTE,peaks:{read:()=>({}),write:value=>{Object.assign(peaks,value);}},now:time.now,sleep:time.sleep});
 const task=async()=>{own+=100*MEGABYTE;hostTaken+=6000*MEGABYTE;await time.sleep(5000);own-=100*MEGABYTE;hostTaken-=6000*MEGABYTE;done++;},all=[governor.run(task,{kind:"language:cargo"}),governor.run(task,{kind:"language:cargo"})];
 await time.drive(()=>done===2);await Promise.all(all);governor.dispose();
 expect(Math.round(Math.max(...peaks["language:cargo"]!)/MEGABYTE)).toBe(100);
});

test("the process tree reader sums the resident memory of the process and all its descendants and nothing else",()=>{
 const text=["  10     1   1000","  11    10   2000","  12    11   3000","  20     1   9000","junk"].join("\n"),rows=memory.psProcessRowsV1(text);
 expect(rows).toHaveLength(4);
 expect(memory.processTreeBytesV1(rows,10)).toBe(6000*1024);
 expect(memory.processTreeBytesV1(rows,12)).toBe(3000*1024);
 expect(memory.processTreeBytesV1(rows,99)).toBe(0);
 let calls=0,time=0;
 const reader=memory.createProcessTreeMemoryV1({pid:10,platform:"linux",run:()=>{calls++;return text;},now:()=>time,maximumAgeMilliseconds:1000});
 expect(reader()).toBe(6000*1024);expect(reader()).toBe(6000*1024);expect(calls).toBe(1);time=1500;reader();expect(calls).toBe(2);
 expect(memory.createProcessTreeMemoryV1({platform:"win32",own:()=>77,run:()=>{throw Error("no ps on windows");}})()).toBe(77);
 expect(memory.createProcessTreeMemoryV1({pid:10,platform:"linux",own:()=>55,run:()=>{throw Error("ps failed");}})()).toBe(55);
 expect(memory.createProcessTreeMemoryV1()()).toBeGreaterThan(0);
});

/** 🧪️ Runs one owner that holds its slot for `holdMilliseconds` of modeled time and answers when it started. */
const holdOwner=(governor:ReturnType<typeof memory.createMemoryGovernorV1>,time:FakeTime,key:string,holdMilliseconds:number,started:Record<string,number>,kind="rust")=>governor.run(async()=>{started[key]=time.now();await time.sleep(holdMilliseconds);},{kind,key});
const holdGrowing=(governor:ReturnType<typeof memory.createMemoryGovernorV1>,time:FakeTime,key:string,holdMilliseconds:number,started:Record<string,number>,live:{used:number},megabytes:number,kind="rust")=>governor.run(async()=>{started[key]=time.now();live.used+=megabytes*MEGABYTE;await time.sleep(holdMilliseconds);live.used-=megabytes*MEGABYTE;},{kind,key});
const learnedPeaks=(megabytes:number)=>({read:()=>({rust:[megabytes*MEGABYTE]}),write:()=>undefined});

test("with one project running and a headroom below its estimate the smallest pending project runs one bound after the last progress when it fits the grant, and every wait line names project, need and seconds",async()=>{
 const time=new FakeTime(),lines:string[]=[],started:Record<string,number>={},bound=memory.GRAPH_MEMORY_POLICY_V1.waitBoundMilliseconds;
 const governor=memory.createMemoryGovernorV1({workers:2,headroom:()=>413*MEGABYTE,peaks:learnedPeaks(465),now:time.now,sleep:time.sleep,report:line=>lines.push(`${time.now()} ${line}`),environment:{SEMIO_LANGUAGE:"en"}});
 const first=holdOwner(governor,time,"first",600000,started),second=holdOwner(governor,time,"second",1000,started);let firstDone=false;void first.then(()=>{firstDone=true;});
 await time.drive(()=>started.second!==undefined);
 expect(started.first).toBe(0);
 expect(started.second!,"never before the bound, and within one poll after it").toBeGreaterThanOrEqual(bound);expect(started.second!).toBeLessThan(bound+1000);
 const waiting=lines.filter(line=>line.includes("waiting for memory headroom"));
 expect(waiting.length).toBeGreaterThan(0);
 for(const line of waiting){expect(line).toContain("second needs 465 MB");expect(line).toMatch(/has waited \d+ s/u);expect(line).toContain("after 60 s");expect(line).toMatch(/\(\d+ of \d+ MB reserved/u);}
 expect(lines.some(line=>line.includes("second waited 60 s for 465 MB")&&line.includes("fits the 2048 MB"))).toBe(true);
 await time.drive(()=>firstDone);
 governor.dispose();
});

test("a headroom below the estimate with nothing running starts the project at once, and with one running the wait never exceeds the bound after the last progress",async()=>{
 const time=new FakeTime(),started:Record<string,number>={};
 const governor=memory.createMemoryGovernorV1({workers:2,headroom:()=>-81*MEGABYTE,peaks:learnedPeaks(486),now:time.now,sleep:time.sleep});
 const a=holdOwner(governor,time,"a",600000,started),b=holdOwner(governor,time,"b",5000,started),c=holdOwner(governor,time,"c",5000,started);
 const bound=memory.GRAPH_MEMORY_POLICY_V1.waitBoundMilliseconds;
 let finished=0;void b.then(()=>{finished++;});void c.then(()=>{finished++;});
 await time.drive(()=>finished===2);
 expect(started.a).toBe(0);expect(started.b!).toBeGreaterThanOrEqual(bound);expect(started.b!).toBeLessThan(bound+1000);
 expect(started.c!,"every admission and completion is progress and restarts the bound, so c runs one bound after b is done").toBeGreaterThanOrEqual(started.b!+5000);expect(started.c!).toBeLessThan(started.b!+5000+bound+1000);
 void a;
 governor.dispose();
});

test("a project above the grant that the free memory still holds is not refused: it waits for the running project and then runs",async()=>{
 const time=new FakeTime(),started:Record<string,number>={},lines:string[]=[];
 const live={used:0},governor=memory.createMemoryGovernorV1({workers:2,headroom:()=>1500*MEGABYTE-live.used,ownerLimitBytes:700*MEGABYTE,peaks:learnedPeaks(900),now:time.now,sleep:time.sleep,report:line=>lines.push(line),environment:{SEMIO_LANGUAGE:"en"}});
 const first=holdGrowing(governor,time,"first",200000,started,live,600),second=holdOwner(governor,time,"second",1000,started);
 let done=false;void second.then(()=>{done=true;});
 await time.drive(()=>done);
 await first.catch(()=>undefined);
 expect(started.second!).toBeGreaterThanOrEqual(200000);
 expect(lines.some(line=>line.includes("but one project is granted"))).toBe(false);
 governor.dispose();
});

test("a project that needs more than one project is granted is refused with the typed error naming need and available, exit code 75, within the bound",async()=>{
 const time=new FakeTime(),started:Record<string,number>={},lines:string[]=[];
 const governor=memory.createMemoryGovernorV1({workers:2,headroom:()=>300*MEGABYTE,ownerLimitBytes:400*MEGABYTE,peaks:learnedPeaks(900),now:time.now,sleep:time.sleep,report:line=>lines.push(line),environment:{SEMIO_LANGUAGE:"en"}});
 holdOwner(governor,time,"first",600000,started).catch(()=>undefined);
 const second=holdOwner(governor,time,"second",1000,started).then(()=>undefined,error=>error as Error&{code:string;exitCode:number;detail:{needBytes:number;availableBytes:number}});
 let outcome:unknown;void second.then(value=>{outcome=value;});
 await time.drive(()=>outcome!==undefined);
 expect(outcome).toBeInstanceOf(memory.GraphMemoryRefusedErrorV1);
 expect(outcome).toMatchObject({code:"BUILD_GRAPH_MEMORY_REFUSED",exitCode:75,detail:{needBytes:900*MEGABYTE,availableBytes:400*MEGABYTE}});
 expect((outcome as Error).message).toContain("second needs 900 MB but one project is granted 400 MB");expect((outcome as Error).message).toContain("exit 75");
 expect(time.now()).toBeLessThanOrEqual(memory.GRAPH_MEMORY_POLICY_V1.waitBoundMilliseconds+1000);
 expect(started.second).toBeUndefined();
 governor.dispose();
});

test("an owner of an unlearned kind waits for the running owner only up to the bound and its line says for how long",async()=>{
 const time=new FakeTime(),started:Record<string,number>={},lines:string[]=[];
 const live={used:0},governor=memory.createMemoryGovernorV1({workers:2,headroom:()=>10*1024*MEGABYTE-live.used,now:time.now,sleep:time.sleep,report:line=>lines.push(line),environment:{SEMIO_LANGUAGE:"en"}});
 const first=holdGrowing(governor,time,"first",600000,started,live,10*1024-100,"cold"),second=holdOwner(governor,time,"second",1000,started,"cold");
 await time.drive(()=>started.second!==undefined);
 expect(started.second!).toBeGreaterThanOrEqual(memory.GRAPH_MEMORY_POLICY_V1.waitBoundMilliseconds);
 expect(lines.some(line=>line.includes("no memory peak learned for cold projects")&&/second has waited \d+ s for the running project, at most 60 s/u.test(line))).toBe(true);
 governor.dispose();void first;
});

test("with two projects running the fleet is asked for the pending projects after the fleet bound, the owners it takes fail typed, once, and without a port the governor keeps waiting",async()=>{
 const time=new FakeTime(),started:Record<string,number>={},asked:{keys:readonly string[];seconds:number}[]=[],lines:string[]=[];
 const governor=memory.createMemoryGovernorV1({workers:3,headroom:()=>100*MEGABYTE,peaks:learnedPeaks(465),now:time.now,sleep:time.sleep,report:line=>lines.push(line),environment:{SEMIO_LANGUAGE:"en"},fleet:async ask=>{asked.push(ask);return ask.keys.filter(key=>key!=="keep");}});
 const hold=(key:string)=>holdOwner(governor,time,key,1_000_000,started).catch(error=>error as Error&{code:string});
 hold("one");hold("two");
 const taken=hold("third"),kept=hold("keep");let outcome:unknown,done=false;void taken.then(value=>{outcome=value;done=true;});
 await time.drive(()=>done);
 expect(asked.length).toBe(1);expect(asked[0]!.keys).toEqual(["third","keep"]);expect(asked[0]!.seconds).toBeGreaterThanOrEqual(memory.GRAPH_MEMORY_POLICY_V1.fleetFallbackMilliseconds/1000);
 expect(outcome).toBeInstanceOf(memory.GraphOwnerFleetErrorV1);expect(outcome).toMatchObject({code:"BUILD_GRAPH_OWNER_FLEET",detail:{key:"third"}});
 expect(lines.some(line=>line.includes("asking the fleet to infer the remaining 2 project(s)"))).toBe(true);
 expect(started.keep).toBeUndefined();
 governor.dispose();void kept;
});

test("the command entry finds the typed refusal behind wrappers and ends the command with exit code 75",async()=>{
 const refused=new memory.GraphMemoryRefusedErrorV1({key:"k",needBytes:2*MEGABYTE,availableBytes:MEGABYTE,freeBytes:0,seconds:61,message:"refused"});
 expect(memory.graphMemoryRefusalOfV1(Object.assign(Error("wrapped"),{cause:Object.assign(Error("again"),{cause:refused})}))).toBe(refused);
 expect(memory.graphMemoryRefusalOfV1(Error("other"))).toBeUndefined();expect(memory.graphMemoryRefusalOfV1(undefined)).toBeUndefined();
 const source=await Bun.file(new URL("../../⌨️command/📥️entry/🪪️original/🟦️.ts",import.meta.url)).text();
 expect(source).toContain("graphMemoryRefusalOfV1");expect(source).toContain("process.exitCode=refused.exitCode");
 const probe=Bun.spawnSync([process.execPath,"-e",`process.exitCode=75;`]);expect(probe.exitCode).toBe(refused.exitCode);
});

test("an owner that holds little is not charged its estimate: three owners estimated at 900 MB that hold 100 MB do not block a fourth within the measured headroom",async()=>{
 const time=new FakeTime(),started:Record<string,number>={},live={used:0};
 const governor=memory.createMemoryGovernorV1({workers:4,headroom:()=>2147*MEGABYTE-live.used,peaks:learnedPeaks(900),now:time.now,sleep:time.sleep,environment:{SEMIO_LANGUAGE:"en"}});
 const all=["a","b","c"].map(key=>holdGrowing(governor,time,key,600000,started,live,100));
 let done=false;const fourth=holdOwner(governor,time,"d",1000,started).then(()=>{done=true;});
 await time.drive(()=>done);await fourth;
 expect(started.d!,"admitted once the three are observed, long before they end").toBeLessThan(memory.GRAPH_MEMORY_POLICY_V1.observedRampMilliseconds+memory.GRAPH_MEMORY_POLICY_V1.waitBoundMilliseconds);
 governor.dispose();void all;
});
