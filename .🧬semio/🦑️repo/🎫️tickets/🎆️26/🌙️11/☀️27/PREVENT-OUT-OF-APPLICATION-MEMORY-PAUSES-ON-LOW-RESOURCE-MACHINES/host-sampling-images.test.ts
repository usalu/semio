import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {resolve} from "node:path";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import vectors from "./host-sampling-images-vectors.json" with {type:"json"};
import vectorSchema from "./host-sampling-images-vectors.schema.json" with {type:"json"};
const root=process.cwd(),base=resolve(root,"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const sampling=await import(resolve(base,"📡️sampling/🟦️.ts"));
const decision=await import(resolve(base,"📏️decision/🟦️.ts"));
const schema=JSON.parse(readFileSync(resolve(base,"🧬️schema/🔣️.json"),"utf8"));
const policy=decision.readHostCapacityPolicyV1(JSON.parse(readFileSync(resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json"),"utf8")).hostCapacity);
const vm="Mach Virtual Memory Statistics: (page size of 16384 bytes)\nPages free: 500000.\nPages inactive: 1.\nPages speculative: 1.\n";
test("host samples retain observed image counts and the ceiling",async()=>{
 expect(new Ajv({strict:false}).validate(vectorSchema,vectors)).toBe(true);
 const db=new Database(":memory:"),sql=db.query("SELECT ?1 IS NOT NULL AND ?1 >= ?2 AS blocked");
 for(const row of vectors.cases){
  const probe={platform:"darwin",run:async(command:string)=>command==="vm_stat"?vm:"",read:async()=>null,attachedImages:async()=>row.count};
  const counters=await sampling.readHostCountersV1(probe);
  expect(counters.attachedImages).toBe(row.count);
  const host=sampling.reduceHostSampleV1(policy,{platform:"darwin",cores:10,totalMegabytes:16384,atMs:1,load:1},counters);
  expect(host.attachedImages).toBe(row.count);
  expect(decision.isHostCapacityV1("Host",host)).toBe(true);
  expect(decision.softHostReasonV1(policy,host)==="attaches").toBe(row.blocked);
  expect(Boolean((sql.get(row.count,row.ceiling) as {blocked:number}).blocked)).toBe(row.blocked);
 }
 db.close();
});

test("the Warden fast sample does not launch a separate image probe",async()=>{
 const warden=await import(resolve(base,"🛡️warden/📡️sample/🟦️.ts"));let probes=0;
 const probe={platform:"darwin",run:async(command:string)=>command==="vm_stat"?vm:"",read:async()=>null,attachedImages:async()=>{probes++;return 10;}};
 const sample=await warden.readWardenHostSampleV1(policy,probe,undefined,()=>1,{}, {skipsAttachedImages:true});
 expect(probes).toBe(0);expect(sample.record.host.attachedImages).toBeNull();
});
