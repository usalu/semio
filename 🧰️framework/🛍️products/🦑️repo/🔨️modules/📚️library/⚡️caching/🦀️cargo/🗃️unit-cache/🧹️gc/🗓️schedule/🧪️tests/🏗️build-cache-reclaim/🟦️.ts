import {expect,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {buildCacheReclaimBytesV1,buildCacheReclaimTextV1,createUnitRetirementScheduleV1,type UnitRetirementFactsV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const G=1073741824,python=testPythonV1(),oracle=join(import.meta.dir,"🐍️.py"),schema=join(import.meta.dir,"../../🧬️schema/🔣️.json");
const facts=(freeGib:number,reserveGib:number):UnitRetirementFactsV1=>({usedBytes:1*G,capBytes:5*G,freeBytes:freeGib*G,reserveBytes:reserveGib*G});

test("the bytes asked of the build cache gc follow the vectors: nothing above reserve plus target, else the gap within the minimum and the maximum",()=>{
 for(const row of vectors.cases)expect({row,got:Math.round(buildCacheReclaimBytesV1(facts(row.freeGib,row.reserveGib))/G*100)/100}).toEqual({row,got:row.want});
 expect(buildCacheReclaimBytesV1({...facts(0,74),freeBytes:undefined})).toBe(0);
});

test.skipIf(!python)("the size equals an independent Python model on the vectors and on 500 seeded partitions",()=>{
 let seed=15;const next=()=>{seed=seed*48271%2147483647;return seed/2147483647;};
 const cases=[...vectors.cases.map(({freeGib,reserveGib})=>({freeGib,reserveGib}))];
 for(let count=0;count<500;count++)cases.push({freeGib:Math.round(next()*300*100)/100,reserveGib:Math.round(next()*160*100)/100});
 const answer=Bun.spawnSync([python!,"-I",oracle,schema],{stdin:new TextEncoder().encode(JSON.stringify({cases})),stdout:"pipe",stderr:"pipe"});
 expect(new TextDecoder().decode(answer.stderr)).toBe("");
 const model=JSON.parse(new TextDecoder().decode(answer.stdout)).results as number[];
 expect(cases.map(row=>Math.round(buildCacheReclaimBytesV1(facts(row.freeGib,row.reserveGib))/G*100)/100)).toEqual(model);
});

test("the reclaim texts exist in English and German",()=>{
 for(const id of ["reclaimStarted","reclaimFailed"] as const){
  const en=buildCacheReclaimTextV1(id,"en",{freeGib:1,reserveGib:2,wantGib:3,error:"x"}),de=buildCacheReclaimTextV1(id,"de",{freeGib:1,reserveGib:2,wantGib:3,error:"x"});
  expect(en.length).toBeGreaterThan(0);expect(de.length).toBeGreaterThan(0);expect(en).not.toBe(de);expect(en).not.toContain("{");expect(de).not.toContain("{");
 }
});

test("a pressure pass that retired nothing asks the build cache gc once per cooldown for the gap, tells it in both languages, and a failing gc is told and never thrown",async()=>{
 let at=10_000_000;const asked:number[]=[],lines:string[]=[];let fail=false;
 const schedule=createUnitRetirementScheduleV1({root:join(import.meta.dir,"nowhere"),workspace:"/workspace",say:line=>lines.push(line),now:()=>at,facts:async()=>facts(60,61.42),lastRunMs:0,retire:async()=>0,reclaim:async bytes=>{asked.push(bytes);if(fail)throw Error("lease held");return bytes;}});
 await schedule.tick();await schedule.settle();
 expect(asked).toHaveLength(1);expect(Math.round(asked[0]!/G*100)/100).toBe(41.42);
 expect(lines.some(line=>line.includes("Build cache reclaim started")&&line.includes("Rückgewinnung der Build-Caches gestartet"))).toBe(true);
 at+=130_000;await schedule.tick();await schedule.settle();expect(asked).toHaveLength(1);
 at+=3_600_000;fail=true;await schedule.tick();await schedule.settle();expect(asked).toHaveLength(2);
 expect(lines.some(line=>line.includes("Build cache reclaim failed: lease held")&&line.includes("Rückgewinnung der Build-Caches fehlgeschlagen: lease held"))).toBe(true);
});

test("no gc is asked while the partition holds the reserve plus the target, even when the store itself is pressed",async()=>{
 const asked:number[]=[];
 const schedule=createUnitRetirementScheduleV1({root:join(import.meta.dir,"nowhere"),workspace:"/workspace",say:()=>undefined,now:()=>10_000_000,facts:async()=>({usedBytes:95*G,capBytes:100*G,freeBytes:400*G,reserveBytes:74*G}),lastRunMs:0,retire:async()=>0,reclaim:async bytes=>{asked.push(bytes);return bytes;}});
 await schedule.tick();await schedule.settle();expect(asked).toEqual([]);
});
