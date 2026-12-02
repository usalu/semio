/** 🛡️ Contract: the fleet publication is bound in memory by the language-agnostic cases of the schema, starts only below its bound and is cancelled the moment the process reaches it.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{PUBLISH_BOUND_CASES_V1 as cases,publishBoundV1,publishLimitMegabytesV1}from"../🟦️.ts";

const MiB=1048576;

test("every case of the schema decides the limit and whether the publication starts",()=>{
 for(const row of cases.cases){
  const environment={[cases.ceilingEnvironment]:row.ceiling??undefined},limit=publishLimitMegabytesV1(environment);
  expect(Number.isFinite(limit)?limit:null).toBe(row.limitMegabytes);
  expect(publishBoundV1({environment,resident:()=>row.residentMegabytes*MiB}).room()).toBe(row.starts);
 }
});

test("an armed bound aborts its signal and throws from check once the resident size reaches the limit",()=>{
 let resident=100*MiB;
 const bound=publishBoundV1({environment:{[cases.ceilingEnvironment]:"1000"},resident:()=>resident});
 bound.arm();bound.check();expect(bound.signal.aborted).toBe(false);
 resident=900*MiB;
 expect(()=>{for(let at=0;at<200&&!bound.signal.aborted;at++){Bun.sleepSync(1);bound.check();}}).toThrow();
 expect(bound.signal.aborted).toBe(true);bound.stop();
});

test("an unarmed bound never judges and an unbound process is never refused",()=>{
 const unarmed=publishBoundV1({environment:{[cases.ceilingEnvironment]:"1"},resident:()=>500*MiB});
 unarmed.check();expect(unarmed.signal.aborted).toBe(false);
 const free=publishBoundV1({environment:{},resident:()=>500000*MiB});free.arm();free.check();expect(free.room()).toBe(true);free.stop();
});
