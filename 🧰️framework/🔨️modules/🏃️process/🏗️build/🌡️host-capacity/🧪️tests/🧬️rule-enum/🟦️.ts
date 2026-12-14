/** 🧬️ Contract: every admission rule a producer can emit (the TypeScript evaluator, the Rust evaluator and its light lane) is listed by the closed schema, in the grant `admission` and in the decision `trace` alike, so a grant row can never be refused when it is written after an admission by a rule the schema does not know (`/admission/rule must be an allowed enum value`, workers m03 m12 m14 m15, 2026-12-12).
 * @see ../../🧬️schema/🔣️.json (`Rule`, `Admission`, `Decision`)
 * @see ../🎟️lane-loan/🟦️.ts */
import {expect,test} from "bun:test";
import {readdirSync,readFileSync,statSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {evaluateHostCapacityV1,hostAdmissionOfV1,isHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import fixture from "../🎟️lane-loan/🧫️fixtures/🔣️.json";
import schema from "../../🧬️schema/🔣️.json";

const decision=join(dirname(fileURLToPath(import.meta.url)),"..","..","📏️decision");
const sources=(directory:string):string[]=>readdirSync(directory).flatMap(name=>{
 const path=join(directory,name);
 if(statSync(path).isDirectory())return /tests|🧪️|target|node_modules/u.test(name)?[]:sources(path);
 return name.endsWith(".rs")||name==="🟦️.ts"?[path]:[];
});
const emitted=():Set<string>=>{
 const found=new Set<string>();
 for(const path of sources(decision)){
  const text=readFileSync(path,"utf8");
  if(path.endsWith(".ts")){const type=/HostAdmissionV1=Readonly<\{reason:string;rule:([^;]+);/u.exec(text);for(const literal of type?.[1]?.matchAll(/"([a-z-]+)"/gu)??[])found.add(literal[1]!);for(const literal of text.matchAll(/rule:\s*"([a-z-]+)"/gu))found.add(literal[1]!);continue;}
  for(const literal of text.matchAll(/"rule"\s*:\s*"([a-z-]+)"/gu))found.add(literal[1]!);
  for(const line of text.split("\n").filter(row=>/let rule\s*=/u.test(row)||/^\s*else if .*\{"[a-z-]+"\}/u.test(row)&&text.includes("let rule")))for(const literal of line.matchAll(/\{"([a-z-]+)"\}/gu))found.add(literal[1]!);
 }
 return found;
};
const admissionRules=(schema.definitions.Admission.properties.rule as {enum?:string[];$ref?:string}),traceRules=(schema.definitions.Decision.properties.trace.properties.rule as {enum?:string[];$ref?:string});
const listed=(field:{enum?:string[];$ref?:string}):string[]=>field.enum??(schema.definitions as unknown as Record<string,{enum:string[]}>)[field.$ref!.split("/").pop()!]!.enum;

test("the rules the producers emit are all listed, the same in the grant admission and in the decision trace",()=>{
 const rules=emitted();
 expect([...rules].sort()).toEqual(expect.arrayContaining(["room","grow","rebuild","backfill","lent","lent-backfill","essential","lane-loan"]));
 expect(listed(admissionRules).sort()).toEqual(listed(traceRules).sort());
 for(const rule of rules){expect(listed(admissionRules),rule).toContain(rule);expect(listed(traceRules),rule).toContain(rule);}
});

test("a grant written after a lane loan matches the closed grant schema",()=>{
 const now=1000000000,hostCapacity=shipped.hostCapacity as unknown as {memory:object;wait:object};
 const policy=readHostCapacityPolicyV1({...hostCapacity,memory:{...hostCapacity.memory,floorBasisPoints:fixture.floorBasisPoints},wait:{...hostCapacity.wait,headOfLineMilliseconds:fixture.headOfLineSeconds*1000},lightLane:fixture.lane});
 let borrowed=0;
 for(const row of fixture.cases.filter(entry=>entry.lane)){
  const ledger:HostGrantV1[]=row.grants.map((grant,at)=>({id:`grant${at}xxxxxxxx`,operation:"command",jobs:1,cpu:1,reservedMegabytes:grant.reservedMegabytes,admittedAtMs:now-fixture.grantAgeSeconds*1000,observedMegabytes:grant.reservedMegabytes,pid:1,startMs:1,bootAtMs:0}));
  const host:HostSampleV1=withUnmanagedHostV1({version:1,atMs:now,platform:"darwin",cores:10,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:0},ledger);
  const queue:HostWaiterV1[]=row.waiters.map((entry,at)=>({request:{id:entry.id,operation:"command",priority:"batch" as const,minimumJobs:1,preferredJobs:1,fixedMegabytes:entry.megabytes,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs:now-entry.waitedSeconds*1000,pid:at+1,startMs:1}));
  for(const verdict of evaluateHostCapacityV1(policy,host,ledger,queue,now).decisions.filter(entry=>entry.verdict==="admit"&&entry.trace!==undefined)){
   expect(isHostCapacityV1("Decision",verdict),`${row.name}: ${verdict.id}`).toBe(true);
   const grant={id:verdict.id.padEnd(8,"x"),operation:"command",jobs:verdict.jobs,cpu:verdict.jobs,reservedMegabytes:verdict.reservedMegabytes,admittedAtMs:now,observedMegabytes:null,pid:1,startMs:1,bootAtMs:0,admission:hostAdmissionOfV1(verdict.reason,verdict.trace!,row.availableMegabytes)};
   expect(isHostCapacityV1("Grant",grant),`${row.name}: grant of ${verdict.id} (${verdict.trace!.rule})`).toBe(true);
   if(verdict.reason==="lane-loan")borrowed++;
  }
 }
 expect(borrowed).toBeGreaterThan(0);
});
