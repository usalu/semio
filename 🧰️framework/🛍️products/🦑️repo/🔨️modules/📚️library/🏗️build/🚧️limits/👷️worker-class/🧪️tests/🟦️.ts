import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {ADMISSION_POLICY_V1,UNIT_CEILING_POLICY_V1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts";
import {workerClassDemandMegabytesV1,workerClassFitsV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🟦️.ts";
import {hostFloorMegabytesV1,hostInteractiveReserveMegabytesV1,readHostCapacityPolicyV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import buildPolicy from "../../../🔣️policy.json";
import policy from "../../🔣️.json";
import {limitsBudgetLinesV1,limitsBudgetRefusalsV1,limitsUnitBudgetV1,limitsWorkerBudgetV1} from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const report=(rows:readonly {kind:string;subject:string;value:number;status?:string}[])=>({version:1 as const,counts:{near:0,over:0},files:0,manifests:0,aggregates:0,crates:0,peaks:0,rows:rows.map(row=>({kind:row.kind,subject:row.subject,value:row.value,limit:2048,basisPoints:0,status:row.status??"over"}))}) as never;
const budget=limitsWorkerBudgetV1(),host=UNIT_CEILING_POLICY_V1.classes[UNIT_CEILING_POLICY_V1.workerClass]!;

test("the 16 GB worker budget is the single source: the limits policy projects it and the budgets fit the machine",()=>{
 expect(budget).toMatchObject({name:"16g",physicalMegabytes:16384,osReserveMegabytes:6144,holdableMegabytes:10240,unitMegabytes:1536,finalLinkMegabytes:4096,graphPlanMegabytes:2048,fits:true});
 expect(policy.memory.ceilingMegabytes).toBe(budget.unitMegabytes);
 expect(policy.predict.ceilingMegabytes).toBeGreaterThan(budget.unitMegabytes);
 expect(policy.predict.ceilingMegabytes).toBeLessThanOrEqual(budget.finalLinkMegabytes);
 expect(workerClassDemandMegabytesV1(host)).toBe(15360);
 expect(workerClassFitsV1({...host,graphPlanMegabytes:3500})).toBe(false);
 expect(ADMISSION_POLICY_V1.componentFinalBytes/1048576).toBeLessThanOrEqual(budget.holdableMegabytes);
});

test("the reserve of the class equals the floor plus the interactive reserve of the host capacity policy at the class memory",()=>{
 const capacity=readHostCapacityPolicyV1(buildPolicy.hostCapacity),machine={totalMegabytes:host.hostMegabytes};
 expect(hostFloorMegabytesV1(capacity,machine)+hostInteractiveReserveMegabytesV1(capacity,machine)).toBe(host.osReserveMegabytes);
});

test("enforcement flips to fail only when no carved unit measures above the final link budget",()=>{
 expect(["report","fail"]).toContain(UNIT_CEILING_POLICY_V1.enforcement);
 if(UNIT_CEILING_POLICY_V1.enforcement==="fail")expect(UNIT_CEILING_POLICY_V1.carving.filter(one=>one.measuredMegabytes>budget.finalLinkMegabytes)).toEqual([]);
});

test("a listed unit is measured against its declared budget, every other against the library budget",()=>{
 expect(limitsUnitBudgetV1("semio-s-artifact-process-process3d-editor")).toEqual({megabytes:6600,listed:true});
 expect(limitsUnitBudgetV1("semio_unknown_unit")).toEqual({megabytes:1536,listed:false});
});

test("every fixture case refuses exactly the units a change newly pushes over, equal to an independent computation (oracle: Python)",()=>{
 const rows=fixture.cases.map(row=>limitsBudgetRefusalsV1(report(row.after),report(row.before)).map(one=>one.subject));
 expect(rows).toEqual(fixture.cases.map(row=>row.expected));
 const python=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url)),fileURLToPath(new URL("./🧫️fixtures/🔣️.json",import.meta.url))],{encoding:"utf8"});
 expect(python.status,python.stderr).toBe(0);
 expect(JSON.parse(python.stdout)).toEqual(fixture.cases.map(row=>row.expected));
 expect(fixture.growthBasisPoints).toBe(policy.workerClass.growthBasisPoints);
});

test("a recorded peak never refuses and the refusal is printed in both languages",()=>{
 expect(limitsBudgetRefusalsV1(report([{kind:"memory",subject:"m",value:9000}]),report([]))).toEqual([]);
 const refusals=limitsBudgetRefusalsV1(report([{kind:"predict",subject:"a",value:2100}]),report([{kind:"predict",subject:"a",value:2000}]));
 expect(limitsBudgetLinesV1(refusals,"en")[0]).toContain("grows the predicted peak from 2000 MB to 2100 MB");
 expect(limitsBudgetLinesV1(refusals,"de")[0]).toContain("von 2000 MB auf 2100 MB");
 expect(limitsBudgetLinesV1(limitsBudgetRefusalsV1(report([{kind:"estimate",subject:"b",value:1800}]),undefined),"de")[0]).toContain("16g");
});
