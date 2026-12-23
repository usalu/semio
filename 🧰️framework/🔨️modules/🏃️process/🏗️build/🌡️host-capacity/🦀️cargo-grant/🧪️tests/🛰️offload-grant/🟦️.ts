import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{join}from"node:path";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
import{cargoFleetSlotsV1,cargoOffloadBookingV1,cargoOffloadGrantV1,cargoOffloadJobsV1}from"../../🟦️.ts";
import vectors from"./🧫️cases.json"with{type:"json"};

const policy=schema.definitions.Policy.const;

/** 🛰️ Contract: while the fleet takes the compiler units, a Cargo build books its orchestrator plus a wrapper per job and its jobs follow the fleet; a subcommand that runs a binary, an unknown or empty fleet keeps the local formula. Equal to an independent Python model.
 * @see ./🐍️oracle.py */
test("the offloaded cargo grant equals the vectors and the independent model",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️oracle.py")],{input:JSON.stringify({...vectors,rule:{...policy.offload,unitMegabytes:policy.subcommandUnitMegabytes,typicalUnitMegabytes:policy.typicalUnitMegabytes},globalValueFlags:policy.globalValueFlags}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const model=JSON.parse(run.stdout) as {grants:unknown[];jobs:number[];booking:{whole:number;least:number}[]};
 vectors.cases.forEach((row,at)=>{
  const grant=cargoOffloadGrantV1(row.arguments,row.environment,row.cores,row.fixed);
  expect(grant??null,row.name).toEqual(row.grant);
  expect(model.grants[at],row.name).toEqual(row.grant);
 });
 vectors.reserved.forEach((row,at)=>{
  expect(cargoOffloadJobsV1(row.asked,row.orchestration,row.localUnit??0,row.wrapper,row.reserved),row.name).toBe(row.jobs);
  expect(model.jobs[at],row.name).toBe(row.jobs);
 });
 vectors.booking.forEach((row,at)=>{
  const booked=cargoOffloadBookingV1({jobs:row.jobs,fixedMegabytes:row.fixed,localUnitMegabytes:row.localUnit??0,perJobMegabytes:row.wrapper,localSlots:1});
  expect({whole:booked.wholeMegabytes,least:booked.leastMegabytes},row.name).toEqual({whole:row.whole,least:row.least});
  expect(model.booking[at],row.name).toEqual({whole:row.whole,least:row.least});
 });
});

test("a job of an offloaded build is priced far below a local compiler unit, so the fleet width does not need local memory",()=>{
 const grant=cargoOffloadGrantV1(["check"],{[policy.offload.fleetSlotsEnvironment]:"105"},10,514)!;
 const local=514+10*policy.typicalUnitMegabytes;
 expect(grant.jobs).toBeGreaterThan(20);
 expect(cargoOffloadBookingV1(grant).wholeMegabytes).toBeLessThan(local);
 expect(cargoFleetSlotsV1({})).toBeUndefined();
});
