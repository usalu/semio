/** 🎚️ Tests for ledger machine. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import platformProjection from "../../../🔒️enforcement/📦️budget/🧪️tests/🧫️fixtures/platform-projection.json" with {type:"json"};
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import budgetPolicy from "../../../🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import {formatMachinePlanV1,machineCapacityV1,machineHostCapV1,machineHostFloorV1,machineHostReserveV1,machinePolicyV1,parseMachineBytesV1,planMachineBudgetV1,readMachinePolicyV1,resolveMachineTotalV1,splitMachineBudgetV1,type MachinePolicyV1,type MachineUseV1} from "../🟦️.ts";
import admission from "../../../../🦀️cargo/🗃️unit-cache/🧹️gc/🏦️headroom/🧬️schema/🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import policy from "../🔣️policy.json" with {type:"json"};
import fixtures from "./🧫️fixtures/🔣️.json" with {type:"json"};

const GIB=1024**3,clone=<T>(value:T):T=>JSON.parse(JSON.stringify(value)),declared=machinePolicyV1();
function generator(seed:number):()=>number{let state=seed>>>0;return()=>{state=(state+0x6d2b79f5)>>>0;let value=state;value=Math.imul(value^value>>>15,value|1);value^=value+Math.imul(value^value>>>7,value|61);return((value^value>>>14)>>>0)/4294967296;};}

function corpus(count:number):Array<{totalBytes:number;hostFreeBytes:number|null;hostTotalBytes:number|null;uses:MachineUseV1[]}>{
 const random=generator(20261026),out=[];
 for(let index=0;index<count;index++){
  const heavy=random()<0.5,uses=declared.stores.map(store=>{
   const empty=random()<0.1,used=empty?0:Math.floor(random()*(heavy?30:6)*GIB*(store.loose?1:random()<0.5?1:0.1)),image=random()<0.2?null:used+Math.floor(random()*8*GIB)+(store.admitsCommands?40*GIB:0);
   return {id:store.id,usedBytes:used,envelopeBytes:store.loose?null:image,evictableBytes:random()<0.4?null:Math.floor(used*random())};
  });
  out.push({totalBytes:Math.max(declared.stores.reduce((sum,store)=>sum+store.floorBytes,0),Math.floor((4+random()*90)*GIB)),hostFreeBytes:random()<0.2?null:random()<0.3?Math.floor(random()*declared.hostFreeFloorBytes):Math.floor((15+random()*200)*GIB),hostTotalBytes:random()<0.4?null:Math.floor((30+random()*500)*GIB),uses});
 }
 return out;
}

test("the authored policy is closed and Ajv agrees with the schema validator",()=>{
 expect(readMachinePolicyV1(policy)).toEqual(declared);
 const validate=new Ajv({strict:true,allowUnionTypes:true}).compile(schema);
 expect(validate(policy)).toBe(true);
 const probes:Array<(document:any)=>void>=[
  document=>{delete document.stores;},document=>{document.version=2;},document=>{document.extra=1;},document=>{document.stores[0].weightBasisPoints=0;},
  document=>{document.stores[0].headroomBasisPoints=9000;},document=>{document.stores[0].purpose={en:"x"};},document=>{document.environment="lower";},document=>{document.alignBytes=1;},document=>{document.stores[0].id="Bad Id";}
 ];
 for(const probe of probes){const document=clone(policy);probe(document);expect(validate(document)).toBe(false);}
 expect(validate(policy)).toBe(true);
});

test("the semantic closure refuses what the schema cannot see",()=>{
 const refused:Array<[string,(document:any)=>void]>=[
  ["duplicate store",document=>{document.stores[1].id=document.stores[0].id;}],
  ["weights below the whole",document=>{document.stores[0].weightBasisPoints-=1;}],
  ["partition and loose together",document=>{document.stores[0].loose=true;}],
  ["neither partition nor loose",document=>{delete document.stores[0].partition;}],
  ["unknown partition",document=>{document.stores[0].partition="nowhere";}],
  ["a partition in two stores",document=>{document.stores[1].partition=document.stores[0].partition;}],
  ["a partition in no store",document=>{document.stores.splice(1,1);document.stores[0].weightBasisPoints+=policy.stores[1]!.weightBasisPoints;}],
  ["floors above the default total",document=>{document.defaultTotalBytes=1<<20;}],
  ["duplicate dedupe target",document=>{document.dedupe.push(clone(document.dedupe[0]));}],
  ["dedupe target in an unknown partition",document=>{document.dedupe[0].partition="nowhere";}],
  ["dedupe directory with a parent segment",document=>{document.dedupe[0].directory="a/../b";}],
  ["two loose stores",document=>{document.stores[0]={...document.stores[0],partition:undefined,loose:true};}]
 ];
 for(const[name,mutate]of refused){const document=clone(policy);mutate(document);expect(()=>readMachinePolicyV1(document),name).toThrow("Closed machine disk budget required");}
 expect(declared.stores.filter(store=>store.partition!==undefined).map(store=>store.partition).sort()).toEqual(Object.keys(budgetPolicy.partitions).sort());
});

test("byte counts and the total resolve in a fixed order of precedence, refused in both languages",()=>{
 const rows:Array<[string|number,number|null]>=[[0,0],[1024,1024],["1024",1024],["40GiB",40*GIB],["40G",40*GIB],["40 gib",40*GIB],["1.5GiB",1.5*GIB],["512MiB",512*1024**2],["2T",2*1024**4],["64KiB",65536],["7B",7],["",null],["abc",null],["-1",null],[-1,null],[1.5,null],["40XB",null],["1e3",null]];
 for(const[text,bytes]of rows){if(bytes===null)expect(()=>parseMachineBytesV1(text),String(text)).toThrow();else expect(parseMachineBytesV1(text),String(text)).toBe(bytes);}
 const environment={[declared.environment]:"30GiB"},file=JSON.stringify({version:1,totalBytes:"20GiB"});
 expect(resolveMachineTotalV1({})).toEqual({bytes:declared.defaultTotalBytes,source:"default"});
 expect(resolveMachineTotalV1({fileText:file})).toEqual({bytes:20*GIB,source:"file"});
 expect(resolveMachineTotalV1({fileText:file,environment})).toEqual({bytes:30*GIB,source:"environment"});
 expect(resolveMachineTotalV1({fileText:file,environment,argument:"50GiB"})).toEqual({bytes:50*GIB,source:"argument"});
 expect(resolveMachineTotalV1({environment:{[declared.environment]:""}})).toEqual({bytes:declared.defaultTotalBytes,source:"default"});
 for(const bad of ["{","{}",JSON.stringify({version:1,totalBytes:-4}),JSON.stringify({version:1,totalBytes:"x"})])expect(()=>resolveMachineTotalV1({fileText:bad})).toThrow("Die Rechner-Budget-Datei");
 expect(()=>resolveMachineTotalV1({argument:"1MiB"})).toThrow("Untergrenzen");
 expect(()=>resolveMachineTotalV1({argument:"1MiB"})).toThrow("below the floors");
});

test("the split is exact: floors, demands, weights, spare and rounding",()=>{
 const rows=[{id:"a",weight:1,floor:0,demand:100},{id:"b",weight:1,floor:0,demand:10},{id:"c",weight:2,floor:5,demand:1000}];
 expect([...splitMachineBudgetV1(120,rows,false)]).toEqual([["a",35],["b",10],["c",75]]);
 expect([...splitMachineBudgetV1(120,rows,false)].reduce((sum,[,value])=>sum+value,0)).toBe(120);
 expect([...splitMachineBudgetV1(5000,rows,true)].reduce((sum,[,value])=>sum+value,0)).toBe(5000);
 expect([...splitMachineBudgetV1(5000,rows,false)].reduce((sum,[,value])=>sum+value,0)).toBe(1110);
 expect([...splitMachineBudgetV1(7,[{id:"x",weight:1,floor:0,demand:9},{id:"y",weight:1,floor:0,demand:9},{id:"z",weight:1,floor:0,demand:9}],false)]).toEqual([["x",3],["y",2],["z",2]]);
 expect(()=>splitMachineBudgetV1(4,rows,false)).toThrow("below the floors");
});

test("the plan equals an independent exact-rational oracle on 400 seeded machines",()=>{
 const cases=corpus(400),directory=mkdtempSync(join(tmpdir(),"mb-")),file=join(directory,"cases.json");
 try{
  writeFileSync(file,JSON.stringify({admission:admission.definitions.Policy.const,stores:declared.stores,hostFreeFloorBytes:declared.hostFreeFloorBytes,hostFreeFloorPercent:declared.hostFreeFloorPercent,hostReserveBytes:declared.hostReserveBytes,hostReservePercent:declared.hostReservePercent,hostSharePercent:declared.hostSharePercent,alignBytes:declared.alignBytes,toleranceBytes:declared.toleranceBytes,cases}));
  const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),file],{encoding:"utf8",maxBuffer:1<<28});
  expect(run.status,run.stderr).toBe(0);
  const expected=JSON.parse(run.stdout) as Array<Record<string,unknown>>;
  expect(expected.length).toBe(cases.length);
  cases.forEach((input,index)=>{const{version:_version,...plan}=planMachineBudgetV1(input);expect(JSON.parse(JSON.stringify(plan)),"case "+index).toEqual(expected[index]);});
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("laws: quotas add up, nothing under its fair share is cut, planning converges in one step, a larger budget never evicts more",()=>{
 const floors=declared.stores.reduce((sum,store)=>sum+store.floorBytes,0);
 for(const[index,input]of corpus(300).entries()){
  const plan=planMachineBudgetV1(input),label="case "+index;
  const bound=plan.stores.some(row=>machineCapacityV1(declared.stores.find(store=>store.id===row.id)!,row.envelopeBytes)<plan.effectiveTotalBytes),added=plan.stores.reduce((sum,row)=>sum+row.quotaBytes,0);
  if(bound)expect(added,label).toBeLessThanOrEqual(plan.effectiveTotalBytes);else expect(added,label).toBe(plan.effectiveTotalBytes);
  expect(plan.effectiveTotalBytes,label).toBeGreaterThanOrEqual(floors);expect(plan.effectiveTotalBytes,label).toBeLessThanOrEqual(input.totalBytes);
  for(const row of plan.stores){
   const use=input.uses.find(candidate=>candidate.id===row.id)!;
   expect(row.evictBytes+row.blockedBytes,label).toBe(row.excessBytes);expect(row.evictBytes,label).toBeLessThanOrEqual(use.evictableBytes??use.usedBytes);
   if(row.demandBytes<=row.quotaBytes)expect(row.excessBytes,label+" "+row.id+" is under its share").toBe(0);
   expect(row.quotaBytes,label).toBeGreaterThanOrEqual(declared.stores.find(store=>store.id===row.id)!.floorBytes);
  }
  if(plan.stores.every(row=>machineCapacityV1(declared.stores.find(store=>store.id===row.id)!,row.envelopeBytes)>=row.demandBytes)&&plan.stores.reduce((sum,row)=>sum+Math.max(row.demandBytes,declared.stores.find(store=>store.id===row.id)!.floorBytes),0)<=plan.effectiveTotalBytes)expect(plan.evictBytes+plan.blockedBytes,label+" fits").toBe(0);
  const after=planMachineBudgetV1({...input,hostFreeBytes:plan.pressureBytes>0?plan.reserveBytes:input.hostFreeBytes,uses:input.uses.map(use=>{const row=plan.stores.find(candidate=>candidate.id===use.id)!;return{...use,usedBytes:use.usedBytes-row.evictBytes,evictableBytes:use.evictableBytes===null?null:use.evictableBytes-row.evictBytes};})});
  expect(after.evictBytes,label+" converges once the host is relieved").toBe(0);
  expect(after.blockedBytes,label+" blocked never grows beyond the one byte per store the largest-remainder split may move").toBeLessThanOrEqual(plan.blockedBytes+plan.stores.length);
  const larger=planMachineBudgetV1({...input,totalBytes:input.totalBytes+4*GIB});
  expect(larger.evictBytes+larger.blockedBytes,label+" monotone").toBeLessThanOrEqual(plan.evictBytes+plan.blockedBytes);
 }
});

test("host pressure shrinks the budget by what the host lacks, never below the floors",()=>{
 const uses=declared.stores.map(store=>({id:store.id,usedBytes:3*GIB,envelopeBytes:store.loose?null:6*GIB,evictableBytes:null})),calm=planMachineBudgetV1({totalBytes:60*GIB,hostFreeBytes:declared.hostReserveBytes!,uses}),tight=planMachineBudgetV1({totalBytes:60*GIB,hostFreeBytes:declared.hostReserveBytes!-4*GIB,uses});
 expect(calm.pressureBytes).toBe(0);expect(calm.evictBytes).toBe(0);
 expect(tight.pressureBytes).toBe(4*GIB);
 expect(tight.effectiveTotalBytes).toBeLessThan(calm.effectiveTotalBytes);
 expect(tight.evictBytes).toBeGreaterThan(0);
 const starved=planMachineBudgetV1({totalBytes:60*GIB,hostFreeBytes:0,uses:uses.map(use=>({...use,usedBytes:0}))});
 expect(starved.effectiveTotalBytes).toBe(declared.stores.reduce((sum,store)=>sum+store.floorBytes,0));
});

test("the report reads the same in English and German and names what must go and what must stay",()=>{
 const uses=declared.stores.map(store=>({id:store.id,usedBytes:store.id==="rust"?30*GIB:2*GIB,envelopeBytes:store.loose?null:store.id==="rust"?48*GIB:4*GIB,evictableBytes:store.id==="rust"?10*GIB:null})),plan=planMachineBudgetV1({totalBytes:40*GIB,hostFreeBytes:5*GIB,uses}),en=formatMachinePlanV1("en",plan,"argument"),de=formatMachinePlanV1("de",plan,"file");
 expect(en.length).toBe(de.length);expect(en.length).toBe(declared.stores.length+3);
 expect(en[0]).toContain("from --budget");expect(de[0]).toContain("aus der Rechnerdatei");
 expect(en.join("\n")).toContain("kept by holders or owners");expect(de.join("\n")).toContain("von Haltern oder Verwaltern behalten");
 expect(en.join("\n")).toContain("below its free-space reserve");expect(de.join("\n")).toContain("Reserve von");
 for(const line of[...en,...de])expect(line).not.toMatch(/\{[a-z]+\}/u);
});

test("the machine footprint counts the host allocation of an image, never less than the bytes used inside it",()=>{
 const base:MachineUseV1[]=[{id:"rust",usedBytes:3*GIB,envelopeBytes:45*GIB,evictableBytes:null},{id:"loose",usedBytes:GIB,envelopeBytes:null,evictableBytes:null}];
 const plan=(uses:readonly MachineUseV1[])=>planMachineBudgetV1({totalBytes:declared.defaultTotalBytes,hostFreeBytes:null,uses},declared);
 expect(plan(base).footprintBytes).toBe(46*GIB);
 expect(plan(base.map(use=>use.id==="rust"?{...use,allocatedBytes:24*GIB}:use)).footprintBytes).toBe(25*GIB);
 expect(plan(base.map(use=>use.id==="rust"?{...use,allocatedBytes:GIB}:use)).footprintBytes).toBe(4*GIB);
});

test("the quota of an image that admits build commands never exceeds the image minus the kept-free floor and the largest command reservation of the headroom policy",()=>{
 const reserve=admission.definitions.Policy.const,image=67*GIB,room=image-Math.max(reserve.floorMinimumBytes,Math.floor(image*reserve.floorBasisPoints/10000))-Math.floor(image*reserve.maximumShareBasisPoints/10000);
 const uses:MachineUseV1[]=declared.stores.map(store=>({id:store.id,usedBytes:store.id==="rust"?Math.floor(50.6*GIB):GIB,envelopeBytes:store.id==="rust"?image:store.loose?null:Math.max(store.floorBytes,4*GIB),evictableBytes:null}));
 for(const totalBytes of[400*GIB,declared.defaultTotalBytes]){
  const plan=planMachineBudgetV1({totalBytes,hostFreeBytes:null,uses}),rust=plan.stores.find(row=>row.id==="rust")!;
  expect(rust.quotaBytes).toBe(room);expect(rust.quotaBytes).toBeLessThan(image-reserve.floorMinimumBytes);expect(rust.contentLimitBytes).toBeLessThan(rust.quotaBytes);expect(rust.excessBytes).toBeGreaterThan(0);
  expect(plan.stores.filter(row=>row.id!=="rust"&&row.envelopeBytes!==null).every(row=>row.quotaBytes<=row.envelopeBytes!)).toBe(true);
 }
 expect(machineCapacityV1({},image)).toBe(image);expect(machineCapacityV1({admitsCommands:true},null)).toBe(Infinity);expect(machineCapacityV1({admitsCommands:true},GIB)).toBe(0);
 expect(declared.stores.filter(store=>store.admitsCommands).map(store=>store.id)).toEqual(["rust"]);
});

/** 🧯️ Contract: the free-space floor of the host is a fraction of the volume with the declared bytes as its upper bound, so a 60 GB volume never demands 15 GiB kept free and a 256 GB one keeps the bound; an unknown volume size keeps the declared bytes; the same decision is made by the independent oracle in `🐍️.py` for every seeded machine above. */
/** 🧱️ Contract: the caches of a machine never plan more than `hostSharePercent` of the volume, so the declared 194 GiB total on a 228 GiB disk plans 60 % of it; an unknown volume stays unbounded; the same ceiling is applied by the oracle in `🐍️.py` for every seeded machine. */
test("the effective total is bounded by a share of the host volume",()=>{
 expect(declared.hostSharePercent).toBeGreaterThan(0);
 const disk=228*GIB,cap=machineHostCapV1(declared,disk),uses=declared.stores.map(store=>({id:store.id,usedBytes:3*GIB,envelopeBytes:store.loose?null:6*GIB,evictableBytes:null}));
 expect(cap).toBe(Math.floor(disk*declared.hostSharePercent!/100/declared.alignBytes)*declared.alignBytes);expect(cap).toBeLessThan(disk-declared.hostFreeFloorBytes);
 expect(machineHostCapV1(declared,null)).toBe(Infinity);expect(machineHostCapV1({...declared,hostSharePercent:undefined},disk)).toBe(Infinity);expect(machineHostCapV1(declared,100*1048576)).toBe(declared.alignBytes);
 const huge=planMachineBudgetV1({totalBytes:declared.defaultTotalBytes,hostFreeBytes:200*GIB,hostTotalBytes:disk,uses});
 expect(huge.effectiveTotalBytes).toBe(Math.max(declared.stores.reduce((sum,store)=>sum+store.floorBytes,0),Math.min(declared.defaultTotalBytes,cap)));expect(huge.effectiveTotalBytes).toBeLessThanOrEqual(cap);
 expect(planMachineBudgetV1({totalBytes:declared.defaultTotalBytes,hostFreeBytes:declared.defaultTotalBytes+declared.hostReserveBytes!,uses}).effectiveTotalBytes).toBe(declared.defaultTotalBytes);
});

test("the host free floor is a share of the volume bounded by the declared bytes",()=>{
 expect(declared.hostFreeFloorPercent).toBeGreaterThan(0);
 for(const[total,expected]of[[60*10**9,Math.floor(60*10**9*declared.hostFreeFloorPercent!/100/declared.alignBytes)*declared.alignBytes],[400*10**9,declared.hostFreeFloorBytes],[2**40,declared.hostFreeFloorBytes],[GIB,declared.alignBytes]]as const)expect(machineHostFloorV1(declared,total),String(total)).toBe(expected);
 expect(machineHostFloorV1(declared,null)).toBe(declared.hostFreeFloorBytes);expect(machineHostFloorV1(declared,undefined)).toBe(declared.hostFreeFloorBytes);expect(machineHostFloorV1({...declared,hostFreeFloorPercent:undefined},60*10**9)).toBe(declared.hostFreeFloorBytes);
 const uses=declared.stores.map(store=>({id:store.id,usedBytes:3*GIB,envelopeBytes:store.loose?null:6*GIB,evictableBytes:null}));
 const smallVolume=60*10**9;
 const smallReserve=machineHostReserveV1(declared,smallVolume);
 expect(planMachineBudgetV1({totalBytes:60*GIB,hostFreeBytes:smallReserve,hostTotalBytes:smallVolume,uses}).pressureBytes).toBe(0);
 expect(planMachineBudgetV1({totalBytes:60*GIB,hostFreeBytes:smallReserve-1,hostTotalBytes:smallVolume,uses}).pressureBytes).toBe(1);
 expect(planMachineBudgetV1({totalBytes:60*GIB,hostFreeBytes:6*GIB,hostTotalBytes:400*10**9,uses}).pressureBytes).toBe(declared.hostReserveBytes!-6*GIB);
});

/** 🛟️ Contract: gc keeps a reserve free on the volume, a share of it bounded by the declared bytes and never below the hard floor; the budget of a machine is derived from the live volume (what the caches hold now plus what is free, minus the reserve), so the 194 GiB default on a 228 GiB volume that other data already fills evicts instead of reporting "within the budget". The oracle in `🐍️.py` applies the same arithmetic to the seeded machines and to `🧫️fixtures/🔣️.json`. */
test("the reserve is a share of the volume between the hard floor and the declared bytes",()=>{
 expect(declared.hostReserveBytes!).toBeGreaterThanOrEqual(declared.hostFreeFloorBytes);
 for(const[total,expected]of[[228*GIB,Math.floor(228*GIB*declared.hostReservePercent!/100/declared.alignBytes)*declared.alignBytes],[2**40,declared.hostReserveBytes!],[GIB,declared.alignBytes]]as const)expect(machineHostReserveV1(declared,total),String(total)).toBe(Math.max(machineHostFloorV1(declared,total),Math.min(declared.hostReserveBytes!,expected)));
 expect(machineHostReserveV1(declared,null)).toBe(declared.hostReserveBytes!);expect(machineHostReserveV1({...declared,hostReservePercent:undefined},228*GIB)).toBe(declared.hostReserveBytes!);
 expect(()=>readMachinePolicyV1({...clone(policy),hostReserveBytes:policy.hostFreeFloorBytes-1})).toThrow("Closed machine disk budget required");
});

test("fixtures: a default total larger than what the volume leaves is derived from the live volume and evicts under pressure",()=>{
 const cases=fixtures.cases as Array<{name:string;totalBytes:number;source:"default"|"argument";hostTotalBytes:number;hostFreeBytes:number;uses:Array<{id:string;usedBytes:number;envelopeBytes:number|null;evictableBytes:number|null}>;expect:{pressure:boolean;derived:boolean;evicts:boolean;withinReserve:boolean}}>;
 expect(cases.length).toBeGreaterThan(2);
 for(const row of cases){
  const plan=planMachineBudgetV1({totalBytes:row.totalBytes,hostFreeBytes:row.hostFreeBytes,hostTotalBytes:row.hostTotalBytes,uses:row.uses}),title=formatMachinePlanV1("en",plan,row.source)[0]!;
  expect(plan.pressureBytes>0,row.name).toBe(row.expect.pressure);
  expect(plan.evictBytes>0,row.name).toBe(row.expect.evicts);
  expect(title.includes("derived from the volume"),row.name).toBe(row.expect.derived);
  expect(plan.hostBudgetBytes===null||plan.effectiveTotalBytes<=Math.max(plan.hostBudgetBytes,declared.stores.reduce((sum,store)=>sum+store.floorBytes,0)),row.name).toBe(true);
  if(row.expect.withinReserve){const freed=planMachineBudgetV1({totalBytes:row.totalBytes,hostFreeBytes:row.hostFreeBytes+plan.evictBytes,hostTotalBytes:row.hostTotalBytes,uses:row.uses.map(use=>({...use,usedBytes:use.usedBytes-(plan.stores.find(item=>item.id===use.id)?.evictBytes??0)}))});expect(freed.evictBytes,row.name+" converges within 5 % of the pressure (headroom differs per store)").toBeLessThanOrEqual(plan.pressureBytes*0.05);}
 }
});

test("fixtures: with little free space on the volume every store is capped below its declared budget and the quotas never add up to more than the budget derived from the free space",()=>{
 const cases=fixtures.cases as Array<{name:string;totalBytes:number;hostTotalBytes:number;hostFreeBytes:number;uses:Array<{id:string;usedBytes:number;envelopeBytes:number|null;evictableBytes:number|null}>;expect:{pressure:boolean}}>;
 for(const row of cases.filter(item=>item.expect.pressure)){
  const plan=planMachineBudgetV1({totalBytes:row.totalBytes,hostFreeBytes:row.hostFreeBytes,hostTotalBytes:row.hostTotalBytes,uses:row.uses}),floors=declared.stores.reduce((sum,store)=>sum+store.floorBytes,0);
  expect(plan.effectiveTotalBytes,row.name).toBeLessThan(row.totalBytes);
  expect(plan.effectiveTotalBytes,row.name).toBeLessThanOrEqual(Math.max(floors,plan.hostBudgetBytes!));
  expect(plan.stores.reduce((sum,store)=>sum+store.quotaBytes,0),row.name).toBeLessThanOrEqual(Math.max(floors,plan.effectiveTotalBytes)+declared.alignBytes);
  expect(plan.evictBytes+plan.blockedBytes,row.name).toBeGreaterThan(0);
 }
});

test("the compiler parent and its machine quota project only on Darwin",()=>{
 const db=new Database(":memory:");
 try{
  for(const sample of platformProjection){
   const platform=sample.platform==="macos"?"darwin":sample.platform==="windows"?"win32":"linux";
   const actual=readMachinePolicyV1(policy,budgetPolicy.partitions,platform);
   const oracle=db.query("SELECT count(*) stores,sum(json_extract(value,'$.weightBasisPoints')) weights FROM json_each(?)").get(JSON.stringify(actual.stores)) as {stores:number;weights:number};
   expect(oracle.stores).toBe(sample.partitionCount+1);
   expect(oracle.weights).toBe(10000);
   expect(actual.stores.some(store=>store.partition==="darwinCompilerParent")).toBe(sample.includesParent);
   expect(actual.stores.find(store=>store.loose)?.weightBasisPoints).toBe(sample.includesParent?1763:2213);
  }
 }finally{db.close();}
});
