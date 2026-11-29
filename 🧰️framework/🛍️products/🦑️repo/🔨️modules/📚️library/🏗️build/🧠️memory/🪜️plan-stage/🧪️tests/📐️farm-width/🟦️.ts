/** 📐️ Contract: the width of the project farm counts its funds once (what the granted host holds beyond the parent, never below zero, plus the free memory above the floor, on a guarded host never more than the share of the whole host leaves), the width a read asks of the host gate is the capacity of the host and not the sample of one moment, the lease of the plan stage plans the width of the cap it is given, and every batch says the inputs; an independent Python model computes the same table from the declared schemas.
 * @see ../../🧬️schema/🔣️.json */
import{expect,test}from"bun:test";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{testPythonV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import{PLAN_STAGE_POLICY_V1,farmAloneCapV1,farmHostMegabytesV1,farmPlanV1,farmWidthV1,grantedHostMegabytesV1,planFarmWorkersV1,renderPlanStageMessageV1,reserveFarmV1}from"../../🟨️.mjs";
import fixture from"./🔣️.json";

type Row={host:number;others:number;grant?:number;available?:number;live?:number};
const here=dirname(fileURLToPath(import.meta.url)),python=testPythonV1(),child=PLAN_STAGE_POLICY_V1.farmChildFootprintMegabytes["project-farm"],P=PLAN_STAGE_POLICY_V1;
const environmentOf=(row:Row)=>({SEMIO_SLICE_LEAN:"off",...row.grant===undefined?{}:{[P.grantEnvironment]:String(row.grant)}}) as Record<string,string|undefined>;
const widthOf=(host:number,environment:Record<string,string|undefined>,available?:number,others=0,live=0)=>farmWidthV1({hostMegabytes:farmHostMegabytesV1(host,environment,available),grantedHostMegabytes:grantedHostMegabytesV1(host,environment),parentMegabytes:Math.max(P.parentFootprintMegabytes,live),reservedMegabytes:others,child});
const input=(row:Row)=>({workerMegabytes:1536,hostMegabytes:row.host,environment:environmentOf(row),kind:"project-farm",...row.live===undefined?{}:{liveMegabytes:row.live}});

test("free memory above the floor widens the farm beyond a shrunk reservation, never beyond the host, and a missing reading changes nothing",()=>{
 const environment={[P.grantEnvironment]:"2304"},floor=P.availableFloorMegabytes;
 expect(widthOf(32768,environment)).toBe(0);
 expect(widthOf(32768,environment,floor)).toBe(0);
 expect(widthOf(32768,environment,12000)).toBeGreaterThanOrEqual(5);
 expect(farmHostMegabytesV1(16384,environment,1e9)).toBe(16384);
 expect(farmHostMegabytesV1(32768,{},12000)).toBe(32768);
 expect(planFarmWorkersV1({workerMegabytes:1536,environment,hostMegabytes:32768,kind:"project-farm",availableMegabytes:12000})).toBeGreaterThanOrEqual(5);
 expect(planFarmWorkersV1({workerMegabytes:1536,environment,hostMegabytes:32768,kind:"project-farm"})).toBe(0);
});

test("the farm width, the width funded now and the width asked of the host equal the independent model on every host of the table",()=>{
 expect(python,"python3 is required for the independent model").toBeTruthy();
 const model=JSON.parse(Bun.spawnSync([python!,"-I",join(here,"🐍️.py"),join(here,"🔣️.json"),join(here,"..","..","🧬️schema","🔣️.json"),join(here,"..","..","..","🦶️footprint","🧬️schema","🔣️.json"),join(here,"..","..","..","🪶️lean","🧬️schema","🔣️.json")]).stdout.toString()) as {cases:{now:number|null;capacity:number|null}[];plain:(number|null)[];alone:number[]};
 expect(model.cases.length).toBe(fixture.cases.length);
 (fixture.cases as Row[]).forEach((row,at)=>{
  const label=" on "+row.host+" MB, "+row.others+" held, grant "+(row.grant??"none")+", free "+(row.available??"unread")+", live "+(row.live??"unread"),now=model.cases[at]!.now??Infinity,capacity=model.cases[at]!.capacity??Infinity;
  if(row.others>0){expect(widthOf(row.host,environmentOf(row),row.available,row.others,row.live),"held by other farms"+label).toBe(now);return;}
  expect(planFarmWorkersV1({...input(row),availableMegabytes:row.available}),"now"+label).toBe(now);
  expect(farmPlanV1({...input(row),availableMegabytes:row.available}).now,"plan now"+label).toBe(now);
  expect(farmPlanV1({...input(row),availableMegabytes:row.available}).workers,"capacity"+label).toBe(capacity);
  if(row.live===undefined&&now!==Infinity&&row.host<P.serveHostMegabytes)expect(widthOf(row.host,environmentOf(row),row.available),"direct"+label).toBe(now);
 });
 fixture.plain.forEach((row,at)=>{
  const workers=planFarmWorkersV1({hostMegabytes:row.host,environment:{},workerMegabytes:row.worker,residentMegabytes:row.resident});
  expect(workers,"whole workers beside the plan on "+row.host+" MB with "+row.resident+" MB resident").toBe(model.plain[at]??Infinity);
 });
 fixture.alone.forEach((host,at)=>expect(farmAloneCapV1(host),"the footprint a child alone may reach on "+host+" MB").toBe(model.alone[at]!));
 const of=(row:Row)=>fixture.cases.findIndex(each=>JSON.stringify(each)===JSON.stringify(row));
 expect(model.cases[of({host:16384,others:0})]!.now,"a 16 GB machine runs four children beside the parent").toBe(4);
 expect(model.cases[of({host:8192,others:0})]!.now,"an 8 GB machine runs its one child").toBe(1);
 expect(model.cases[of({host:4096,others:0})]!.now,"a 4 GB machine runs none").toBe(0);
});

test("the failing batch: a 32 GB host, a rebuild grant of 3072 MB and no free memory above the floor funds no child now, asks the host for the whole capacity, and the same host with 4203 MB free funds three or four children whatever the parent holds beyond its grant",()=>{
 const grant={[P.grantEnvironment]:"3072"},busy={workerMegabytes:1536,hostMegabytes:32768,environment:grant,kind:"project-farm",availableMegabytes:P.availableFloorMegabytes},idle={...busy,availableMegabytes:P.availableFloorMegabytes+4203};
 const before=farmPlanV1(busy);
 expect(before.now).toBe(0);expect(before.fundedNow).toBe(false);expect(before.workers).toBe(Infinity);
 for(const live of[0,3500,5400])expect(farmPlanV1({...idle,liveMegabytes:live}).now,"live "+live).toBeGreaterThanOrEqual(3);
 expect(farmPlanV1({...idle,liveMegabytes:5400}).now,"a parent above its grant is no further cut of the free memory").toBe(farmPlanV1({...idle,liveMegabytes:4000}).now);
 const lease=reserveFarmV1({kind:"project-farm",workerMegabytes:1536,wanted:8,environment:grant,hostMegabytes:32768,residentMegabytes:3500,availableMegabytes:before.availableMegabytes,liveMegabytes:before.liveMegabytes});
 expect(lease.workers,"the lease plans the width of the cap it is given").toBe(8);lease.release();
 expect(reserveFarmV1({kind:"project-farm",workerMegabytes:1536,wanted:8,environment:grant,hostMegabytes:32768,residentMegabytes:3500}).workers,"a lease planned without the sample of the plan sees the busy host again").toBe(0);
});

test("16 GB and 32 GB hosts: the guard of a host below the serving size still bounds the tree by the live bytes of the parent, a busy machine waits for the gate instead of starting a child it was not funded for",()=>{
 const sixteen={workerMegabytes:1536,hostMegabytes:16384,environment:{SEMIO_SLICE_LEAN:"off"}};
 expect(farmPlanV1(sixteen).workers).toBe(4);
 expect(farmPlanV1({...sixteen,liveMegabytes:3900}).workers,"a slice parent of 3.9 GB leaves room for one child").toBe(1);
 const grant={...sixteen,environment:{SEMIO_SLICE_LEAN:"off",[P.grantEnvironment]:"3072"},availableMegabytes:P.availableFloorMegabytes};
 expect(farmPlanV1(grant).workers).toBe(4);expect(farmPlanV1(grant).now).toBe(0);expect(farmPlanV1(grant).fundedNow).toBe(false);
 expect(farmPlanV1({...grant,liveMegabytes:3900,availableMegabytes:8299}).now,"never above the share of the whole host").toBe(1);
});

test("every batch says its inputs in both languages, English first, with no number lost",()=>{
 const plan=farmPlanV1({workerMegabytes:1536,hostMegabytes:32768,environment:{[P.grantEnvironment]:"3072"},availableMegabytes:P.availableFloorMegabytes,liveMegabytes:3526});
 const all=renderPlanStageMessageV1("farm",{...plan.fields,projects:192},{SEMIO_LANGUAGE:"en,de"});
 expect(all.length).toBe(2);expect(all[0]).toStartWith("graph: farm of 192 projects: 0 workers fundable now, up to ∞");
 expect(all[1]).toStartWith("Graph: Farm für 192 Projekte: 0 Arbeiter jetzt finanzierbar");
 for(const line of all)for(const number of["32768","3072","4096","0","1300","3526","1400"])expect(line).toContain(number);
});
