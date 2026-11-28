/** 📏️ Contract of the image unit: the declared maximum lies between the largest measured size that gave blocks back and the smallest that never did, an oversize image held by a writer is drained instead of retired so the births of its successors run at once, and the decision equals an independent Python model on seeded snapshots.
 * @see ../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../../🧰️framework/🛍️products/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{allocateHostBudgetV1,hostBudgetInputFromCensusV1}from"../m24.ts";
import{hostBudgetStepsV1}from"../m5.ts";
import{HOST_BUDGET_IMAGE_UNIT_POLICY_V1 as policy,HOST_BUDGET_UNMAP_RECORDS_V1 as records,hostBudgetDrainFileV1,hostBudgetImageDrainingV1,hostBudgetImageUnitBytesV1,hostBudgetImageUnitNoteV1,hostBudgetReshardLinesV1,hostBudgetReshardPlanV1,hostBudgetReshardV1,hostBudgetUnmapBoundV1,readHostBudgetDrainsV1,writeHostBudgetDrainsV1,type HostBudgetReshardImageV1}from"../m7.ts";
import schema from"../m10.json"with{type:"json"};

const GIB=2**30,oracle=fileURLToPath(new URL("file:///Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H187/proof/r3/m8.py")),scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const python=(args:readonly string[],input?:string):string=>{
 const run=spawnSync("python3",["-I",oracle,...args],{input,encoding:"utf8",maxBuffer:2**28});
 expect(run.status,run.stderr).toBe(0);return run.stdout;
};
const directory=(label:string):string=>{const path=mkdtempSync(join(tmpdir(),`image-unit-${label}-`));scratch.push(path);return path;};
const json=(value:unknown):unknown=>JSON.parse(JSON.stringify(value));

test("the macOS bound equals the largest measured size that returned blocks and stays below the smallest that never did, and is the unit of darwin",()=>{
 const bound=hostBudgetUnmapBoundV1(records);
 expect(json(bound)).toEqual(JSON.parse(python(["bound"],JSON.stringify(records))));
 const darwin=policy.maximumImageBytes.darwin;
 expect(darwin).toBeGreaterThanOrEqual(bound.largestReturningBytes);
 expect(darwin).toBeLessThan(bound.smallestFailingBytes!);
 expect(hostBudgetImageUnitBytesV1("darwin")).toBe(32*GIB);
 expect(hostBudgetImageUnitBytesV1("darwin",16*GIB),"a declared maximum below the bound wins").toBe(16*GIB);
 expect(hostBudgetImageUnitBytesV1("darwin",96*GIB),"a declared maximum above the bound never raises it").toBe(32*GIB);
});

test("Linux and Windows have no measured bound: their unit is the platform maximum, and every platform states what bounds it in both languages",()=>{
 expect(hostBudgetImageUnitBytesV1("linux")).toBeGreaterThan(32*GIB);
 expect(hostBudgetImageUnitBytesV1("win32")).toBeGreaterThan(32*GIB);
 for(const platform of["darwin","linux","win32"]){const note=hostBudgetImageUnitNoteV1(platform);expect(note?.en.length).toBeGreaterThan(20);expect(note?.de.length).toBeGreaterThan(20);}
 expect(hostBudgetImageUnitNoteV1("freebsd")).toBeUndefined();
});

const cases=JSON.parse(python(["gen","250","180"])) as{name:string;unitBytes:number;nowMs:number;actions:never[];images:Record<string,HostBudgetReshardImageV1>;drains:Record<string,number>;expected:{actions:unknown[];drains:unknown;rows:unknown[]}}[];
test("the re-shard equals the Python model on 250 seeded snapshots, validates its schema and is idempotent",()=>{
 expect(cases.length).toBe(250);
 const kinds=new Set<string>();
 cases.forEach((row,index)=>{
  expect(validateJsonSchemaSubset(schema.definitions.ReshardCase,row,schema),`case ${index}`).toEqual([]);
  const result=hostBudgetReshardV1(row),rows=result.rows;
  expect(json({actions:result.actions,drains:result.drains,rows}),`case ${index}`).toEqual(row.expected);
  rows.forEach(entry=>kinds.add(entry.state));
  const again=hostBudgetReshardV1({...row,actions:result.actions,drains:result.drains,images:row.images});
  expect(json(again.actions),`idempotent ${index}`).toEqual(json(result.actions));expect(json(again.drains)).toEqual(json(result.drains));
 });
 expect([...kinds].sort(),"every state occurs").toEqual(["drain","gone","retire"]);
});

const census=(contentGiB:number,capacityGiB:number)=>[{name:"r",bytes:(contentGiB+capacityGiB)*GIB,allocatedBytes:(contentGiB+capacityGiB)*GIB,capacityBytes:capacityGiB*GIB,partial:true,top:[{path:"fixed.dmg",bytes:capacityGiB*GIB,allocatedBytes:capacityGiB*GIB}]}];
const stepsOf=(plan:ReturnType<typeof allocateHostBudgetV1>,holders:number)=>hostBudgetStepsV1({plan,nowMs:10**9,betweenStages:true,hostFreeBytes:200*GIB,allowed:{r:true},images:{r:{holders,linked:false,lastActionAtMs:null}},cooldownMs:1800000,maximumActions:2});

test("a 55 GiB compiler image that builds hold is drained: its successors are born at once instead of waiting behind a retire that never comes, and it is retired when no writer holds it",()=>{
 const plan=allocateHostBudgetV1(hostBudgetInputFromCensusV1(census(30,55),{platform:"darwin",totalBytes:228*GIB,freeBytes:60*GIB}));
 expect(plan.actions.some(action=>action.kind==="retire"&&action.purpose==="r"&&action.fromBytes===55*GIB)).toBe(true);
 const births=plan.actions.filter(action=>action.kind==="birth"&&action.purpose==="r");
 expect(births.length).toBeGreaterThanOrEqual(1);
 births.forEach(action=>expect(action.toBytes).toBeLessThanOrEqual(32*GIB));
 const blocked=stepsOf(plan,3).filter(step=>step.kind==="birth");
 expect(blocked.every(step=>step.verdict==="defer"&&step.reason==="retire-blocked"),"without the re-shard the held image blocks every successor").toBe(true);
 const held=hostBudgetReshardV1({actions:plan.actions,images:{r:{holders:3,linked:false,usedBytes:30*GIB,capacityBytes:55*GIB}},drains:{},unitBytes:hostBudgetImageUnitBytesV1("darwin"),nowMs:10**9});
 expect(held.rows).toEqual([{image:"r",purpose:"r",state:"drain",sinceMs:10**9}]);
 expect(hostBudgetImageDrainingV1(held.drains,"r")).toBe(true);
 const steps=stepsOf(hostBudgetReshardPlanV1(plan,held),3);
 expect(steps.filter(step=>step.kind==="birth").every(step=>step.verdict==="run"),"the successors are born while the build runs").toBe(true);
 expect(steps.some(step=>step.kind==="retire"&&step.purpose==="r"),"nothing retires the held image").toBe(false);
 const quiet=hostBudgetReshardV1({actions:plan.actions,images:{r:{holders:0,linked:false,usedBytes:3*GIB,capacityBytes:55*GIB}},drains:held.drains,unitBytes:32*GIB,nowMs:2*10**9});
 expect(quiet.rows).toEqual([{image:"r",purpose:"r",state:"retire",sinceMs:10**9}]);
 expect(quiet.actions.some(action=>action.kind==="retire"&&action.image==="r")).toBe(true);
 expect(hostBudgetReshardLinesV1(held.rows,{r:3}).join("\n")).toContain("drains");
 expect(hostBudgetReshardLinesV1(held.rows,{r:3}).join("\n")).toContain("leert sich");
});

test("the drain marks are closed, atomic and gone with the last drained image",()=>{
 const root=directory("drain");
 expect(readHostBudgetDrainsV1(root)).toEqual({});
 writeHostBudgetDrainsV1(root,{r:123},1000);
 expect(readHostBudgetDrainsV1(root)).toEqual({r:123});
 writeFileSync(hostBudgetDrainFileV1(root),JSON.stringify({version:1,atMs:1,images:{r:"x"}}));
 expect(readHostBudgetDrainsV1(root),"a foreign shape means none").toEqual({});
 writeFileSync(hostBudgetDrainFileV1(root),"{not json");expect(readHostBudgetDrainsV1(root)).toEqual({});
 writeHostBudgetDrainsV1(root,{r:5},2000);writeHostBudgetDrainsV1(root,{},3000);
 expect(existsSync(hostBudgetDrainFileV1(root))).toBe(false);
 mkdirSync(join(root,"x"),{recursive:true});
});
