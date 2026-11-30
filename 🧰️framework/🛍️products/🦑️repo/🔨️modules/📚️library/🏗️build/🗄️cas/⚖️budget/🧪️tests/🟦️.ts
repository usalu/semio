import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {CAS_ADMISSION_V1,casAdmitVerdictV1,casEvictableBytesV1,casStoreMarginV1,casUsageStaleV1,unitRetirementDueV1} from "../🟦️.ts";

type Case<T>={name:string}&T;
const path=join(import.meta.dir,"🧫️fixtures","🔣️.json"),fixture=JSON.parse(readFileSync(path,"utf8")) as {policy:typeof CAS_ADMISSION_V1;admit:Case<{input:Parameters<typeof casAdmitVerdictV1>[0]}>[];evictable:Case<{census:{atMs:number;unreferenced:number;expired:number}|null;nowMs:number;sweptAtMs:number|null}>[];stale:Case<{atMs:number|null;nowMs:number}>[];margin:Case<{input:Parameters<typeof casStoreMarginV1>[0]}>[];due:Case<{input:Record<string,number|boolean|null>}>[]};
const oracle=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),path],{encoding:"utf8"}).stdout) as Record<string,never>;
const policy=fixture.policy,undef=<T>(value:T|null):T|undefined=>value===null?undefined:value;

test("the declared admission policy of the schema is the fixture policy",()=>{expect(JSON.parse(JSON.stringify(CAS_ADMISSION_V1))).toMatchObject({hardFloorShare:policy.hardFloorShare,censusMaximumMilliseconds:policy.censusMaximumMilliseconds,usageMaximumMilliseconds:policy.usageMaximumMilliseconds,evictWaitMilliseconds:policy.evictWaitMilliseconds,marginBasisPoints:policy.marginBasisPoints,retirement:policy.retirement});});

test("admission verdicts equal an independent python rendering of the fixture (evict before refuse, hard floor, nothing collectable)",()=>{
 expect(fixture.admit.map(row=>{const v=casAdmitVerdictV1(row.input,policy);return[v.action,v.reason,v.needBytes];})).toEqual(oracle.admit);
 const incident=casAdmitVerdictV1(fixture.admit[1]!.input,policy);expect(incident.action).toBe("admit-evict");
});

test("collectable bytes come only from a census that is young enough and not yet swept",()=>{expect(fixture.evictable.map(row=>casEvictableBytesV1(row.census===null?undefined:{atMs:row.census.atMs,classes:{unreferenced:{bytes:row.census.unreferenced},expired:{bytes:row.census.expired}}},row.nowMs,undef(row.sweptAtMs),policy))).toEqual(oracle.evictable);});

test("a usage figure older than the maximum, unknown or from the future is measured again",()=>{expect(fixture.stale.map(row=>casUsageStaleV1(undef(row.atMs),row.nowMs,policy))).toEqual(oracle.stale);});

test("a store within the margin of its cap or of the reserve is near, beyond them over",()=>{expect(fixture.margin.map(row=>casStoreMarginV1(row.input,policy))).toEqual(oracle.margin);});

test("the unit cache retirement is due by schedule, at the high watermark and near the reserve, never while running or in the cooldown",()=>{
 expect(fixture.due.map(row=>{const i=row.input,v=unitRetirementDueV1({nowMs:i.nowMs as number,lastRunMs:undef(i.lastRunMs as number|null),running:i.running as boolean,usedBytes:undef(i.usedBytes as number|null),capBytes:i.capBytes as number,freeBytes:undef(i.freeBytes as number|null),reserveBytes:i.reserveBytes as number},policy);return[v.run,v.reason??null];})).toEqual(oracle.due);
});

test("an injected clock walks the schedule: due, running, cooldown, interval, then pressure inside the next interval",()=>{
 const base={usedBytes:10,capBytes:100,freeBytes:900,reserveBytes:100};let last:number|undefined;const steps:string[]=[];
 for(const [nowMs,running,used] of [[0,false,10],[1000,true,10],[30000,false,10],[600000,false,10],[660000,false,95],[690000,false,95]] as const){
  const v=unitRetirementDueV1({...base,nowMs,lastRunMs:last,running,usedBytes:used},policy);if(v.run&&!running)last=nowMs;steps.push(v.run?v.reason!:"wait");
 }
 expect(steps).toEqual(["interval","wait","wait","interval","high-watermark","wait"]);
});
