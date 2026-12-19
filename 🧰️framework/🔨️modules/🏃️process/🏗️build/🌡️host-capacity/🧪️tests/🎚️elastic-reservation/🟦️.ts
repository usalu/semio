/** 🎚️ Contract: a grant is charged what it uses, not what it feared. On the live 16 GB gate (5304 MB available, two explicit-memory commands and a graph plan reserving 10.1 GB while they held 5.2 GB) seven requests of 1.2 to 3.6 GB waited 7 to 22 minutes under "-2558 MB spare". After a warm-up of 60 s and three heartbeats the charge of a retained grant converges within 60 s to what it holds plus a margin read off its measured curve (a floor, twice its steepest rise, a quarter of what its class still adds; a graph plan keeps its peak rule), never under what it holds and never over its reservation; the freed headroom is admittable at once; a grant that grows back is charged in full again at its next heartbeat; the 17:30 counters of 2026-11-27 (swap 95 % used, 705 MB/s out, pressure warn) still block every request whatever the charges are. The charges, the headroom and the verdicts of every case equal those of the independent Python oracle.
 * @see ./🐍️.py
 * @see ./🔣️.json
 * @see ../../📏️decision/🟦️.ts `elasticHostMegabytesV1` */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {ownProcessIdentityV1} from "../../../../🔖️identity/🟦️.ts";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {pinnedBuildPolicyV1 as buildPolicy,pinnedPolicyFileV1} from "../📌️policy/🟦️.ts";
import {chargedHostMegabytesV1,elasticHostMegabytesV1,evaluateHostCapacityV1,readHostCapacityPolicyV1,withUnmanagedHostV1,type HostGrantV1,type HostSampleV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {hostBootAtV1,readGrants} from "../../🎫️gate/📖️status/🟦️.ts";
import fixture from "./🔣️.json";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

type Oracle={name:string;charges:Record<string,number>;unrealizedMegabytes:number;headroomMegabytes:number;probe:"admit"|"wait"}[];
import {chargeLawsPolicyV1} from "../🪨️unit-peak/🧰️plain.ts";
const python=testPythonV1()??Bun.which("python3")??"python3",script=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",script],{env:{...process.env,POLICY:pinnedPolicyFileV1()}});if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as Oracle;})();
const now=1_000_000_000_000,laws=chargeLawsPolicyV1(buildPolicy.hostCapacity),policy=readHostCapacityPolicyV1(laws),{memory:{elastic:_,...rigid}}=laws,plain=readHostCapacityPolicyV1({...laws,memory:rigid} as never);
type Case=(typeof fixture)["cases"][number]&{ages?:Record<string,number>;observations?:number;overrides?:Record<string,Partial<HostGrantV1>>;elastic?:boolean};
const ledgerOf=(row:Case):HostGrantV1[]=>fixture.grants.map(each=>{
 const grant=each as (typeof fixture)["grants"][number]&{peakMegabytes?:number;deviationMegabytes?:number;observations?:number;retain?:boolean;quiet?:boolean},age=(row.ages?.[each.id]??each.ageSeconds)*1000,over=row.overrides?.[each.id]??{};
 return {id:each.id.padEnd(8,"_"),operation:each.operation,jobs:1,cpu:1,reservedMegabytes:each.reservedMegabytes,observedMegabytes:each.observedMegabytes,admittedAtMs:now-age,pid:100,startMs:1,bootAtMs:0,label:each.operation,priority:"batch",session:`a3fba9d52db0.${each.session}`,...grant.retain?{retainReservation:true}:{},...grant.quiet?{quiet:true,rampMilliseconds:300000}:{},...grant.peakMegabytes===undefined?{}:{peakMegabytes:grant.peakMegabytes,deviationMegabytes:grant.deviationMegabytes,observations:row.observations??grant.observations},...over} as never;
});
const hostOf=(row:Case,pressure:Partial<HostSampleV1>={}):HostSampleV1=>({version:1,atMs:now,platform:"darwin",cores:fixture.cores,totalMegabytes:fixture.totalMegabytes,availableMegabytes:row.availableMegabytes,pressure:"normal",swapUsedMegabytes:fixture.swapUsedMegabytes,swapOutMegabytesPerSecond:fixture.swapOutMegabytesPerSecond,load:fixture.load,openFiles:6000,openFilesMaximum:122880,attachedImages:null,compressedMegabytes:fixture.compressedMegabytes,...pressure}) as HostSampleV1;
const probe=(megabytes:number,id="probe",waited=600):HostWaiterV1=>({arrivedAtMs:now-waited*1000,pid:1,session:"a3fba9d52db0.z",request:{id:id.padEnd(8,"_"),operation:"command",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1,label:"command",retainReservation:true}}) as never;
const decide=(row:Case,megabytes:number,host:Partial<HostSampleV1>={},use=row.elastic===false?plain:policy)=>{const ledger=ledgerOf(row);return evaluateHostCapacityV1(use,withUnmanagedHostV1(hostOf(row,host),ledger),ledger,[probe(megabytes)],now);};

test("every case gives the charges, the headroom and the verdict of the oracle",()=>{
 expect(expected.length).toBe(fixture.cases.length);
 for(const [at,row] of (fixture.cases as Case[]).entries()){
  const want=expected[at]!,ledger=ledgerOf(row),use=row.elastic===false?plain:policy,evaluation=decide(row,row.probe);
  expect(want.name).toBe(row.name);
  for(const grant of ledger)if(grant.retainReservation===true)expect(Math.min(elasticHostMegabytesV1(use,grant,now)??grant.reservedMegabytes,grant.reservedMegabytes),`${row.name}: ${grant.id}`).toBeLessThanOrEqual(grant.reservedMegabytes);
  expect({unrealized:evaluation.unrealizedMegabytes,headroom:evaluation.headroomMegabytes,verdict:evaluation.decisions[0]!.verdict},row.name).toEqual({unrealized:want.unrealizedMegabytes,headroom:want.headroomMegabytes,verdict:want.probe});
 }
});

test("the live snapshot: the 7 minute old requests of 1200 and 1900 MB are admitted, 3600 MB waits for real room, and without elastic reservations nothing fits",()=>{
 const live=fixture.cases[2] as Case;
 expect(decide(live,1200).decisions[0]).toMatchObject({verdict:"admit"});
 expect(decide(live,1900).decisions[0]).toMatchObject({verdict:"admit"});
 expect(decide(live,3600).decisions[0]).toMatchObject({verdict:"wait",reason:"memory"});
 const rigid=fixture.cases[7] as Case;
 expect(decide(rigid,1200).decisions[0]).toMatchObject({verdict:"wait"});
 expect(decide(rigid,1200).headroomMegabytes).toBeLessThan(0);
});

test("the charge: whole reservation while warming up, never under what the grant holds, never over the reservation, nothing for a quiet grant, a holder or a farm child",()=>{
 const grant=(over:Partial<HostGrantV1>):HostGrantV1=>({id:"g".repeat(8),operation:"command",jobs:1,cpu:1,reservedMegabytes:3600,observedMegabytes:1557,admittedAtMs:now-600000,pid:1,startMs:1,bootAtMs:0,retainReservation:true,peakMegabytes:1600,deviationMegabytes:120,observations:26,...over} as never);
 expect(elasticHostMegabytesV1(policy,grant({}),now)).toBe(1813);
 expect(elasticHostMegabytesV1(policy,grant({admittedAtMs:now-59000}),now),"warm-up").toBeUndefined();
 expect(elasticHostMegabytesV1(policy,grant({observations:2}),now),"observations").toBeUndefined();
 expect(elasticHostMegabytesV1(policy,grant({peakMegabytes:undefined}),now),"no peak yet").toBeUndefined();
 expect(elasticHostMegabytesV1(policy,grant({admittedAtMs:now-60000}),now),"converging starts at the reservation").toBe(3600);
 expect(elasticHostMegabytesV1(policy,grant({admittedAtMs:now-90000}),now)).toBe(3600-Math.floor((3600-1813)*30000/60000));
 expect(elasticHostMegabytesV1(policy,grant({resumedAtMs:now-1000}),now),"a resumed grant warms up again").toBeUndefined();
 expect(elasticHostMegabytesV1(policy,grant({observedMegabytes:3000,peakMegabytes:1600}),now),"holds more than its peak: the margin follows what it holds").toBe(3256);
 expect(elasticHostMegabytesV1(policy,grant({peakMegabytes:1000,observedMegabytes:200,deviationMegabytes:0}),now),"floor margin above what it holds, the past peak is no floor").toBe(200+256);
 expect(elasticHostMegabytesV1(policy,grant({peakMegabytes:5000,observedMegabytes:5000}),now),"above the reservation").toBe(3600);
 for(const over of [{quiet:true},{holder:"h".repeat(8)},{label:"graph-farm"}])expect(elasticHostMegabytesV1(policy,grant(over as never),now)).toBeUndefined();
 expect(elasticHostMegabytesV1(plain,grant({}),now)).toBeUndefined();
});

test("the policy carries the elastic rule and every field is bounded",()=>{
 expect(buildPolicy.hostCapacity.memory.elastic).toEqual({warmupMilliseconds:60000,convergeMilliseconds:60000,minimumObservations:3,marginMinimumMegabytes:256,riseFactor:2,riseWindowMilliseconds:300000,curveKeepBasisPoints:2500,regrowBasisPoints:10000,classKeepBasisPoints:1500,planPeakKeepBasisPoints:8000});
 expect(()=>readHostCapacityPolicyV1({...buildPolicy.hostCapacity,memory:{...buildPolicy.hostCapacity.memory,elastic:{...buildPolicy.hostCapacity.memory.elastic,riseFactor:99}}} as never)).toThrow();
});

test("the 17:30 incident counters block every request whatever the charges: swap 95 % used at 705 MB/s with pressure warn",()=>{
 const incident:Partial<HostSampleV1>={availableMegabytes:2980,swapUsedMegabytes:3060,swapTotalMegabytes:3220,swapOutMegabytesPerSecond:705,pressure:"warn",compressedMegabytes:8460} as never,live=fixture.cases[2] as Case;
 for(const megabytes of [512,1200,1900]){
  const evaluation=decide({...live,availableMegabytes:2980},megabytes,incident);
  expect(evaluation.decisions[0]!.verdict,`${megabytes} MB at 17:30`).toBe("wait");
  expect(["swap","swap-activity","pressure-warn","memory"]).toContain(evaluation.decisions[0]!.reason);
 }
});

test("a grant that grows back is charged what it holds at once, so nothing more is admitted into its room",()=>{
 const grown=fixture.cases[5] as Case,evaluation=decide(grown,1200);
 expect(evaluation.decisions[0]).toMatchObject({verdict:"wait"});
 expect(evaluation.headroomMegabytes).toBeLessThan(1200);
});

const roots:string[]=[];afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
test("the reader merges the sidecar of a grant into its row, and a row without a valid sidecar charges its whole reservation",()=>{
 const directory=mkdtempSync(join(tmpdir(),"hcel-"));roots.push(directory);mkdirSync(join(directory,"grants"),{recursive:true});
 const at=Date.now(),boot=hostBootAtV1(directory,at),row=(id:string)=>({id,operation:"command",jobs:1,cpu:1,reservedMegabytes:3600,admittedAtMs:at-600000,observedMegabytes:1557,pid:process.pid,startMs:ownProcessIdentityV1().startMs,bootAtMs:boot,retainReservation:true});
 for(const [id,stats] of [["withstats",'{"peakMegabytes":1600,"observations":26,"deviationMegabytes":120,"riseMegabytes":0}'],["badstats_",'{"peakMegabytes":"x"}'],["nostats__",undefined]] as const){
  writeFileSync(join(directory,"grants",`${id}.format`),JSON.stringify({format:schema.definitions.Protocol.const.grantFormat}));writeFileSync(join(directory,"grants",`${id}.json`),JSON.stringify(row(id)));
  if(stats!==undefined)writeFileSync(join(directory,"grants",`${id}.stats`),stats);
 }
 const rows=readGrants(directory,at,policy,undefined,undefined,false),byId=new Map(rows.map(grant=>[grant.id,grant]));
 expect(byId.get("withstats")).toMatchObject({peakMegabytes:1600,observations:26,deviationMegabytes:120,riseMegabytes:0});
 expect(byId.get("badstats_")?.peakMegabytes).toBeUndefined();expect(byId.get("nostats__")?.peakMegabytes).toBeUndefined();
 expect(elasticHostMegabytesV1(policy,byId.get("withstats")!,at)).toBe(1813);
 expect(elasticHostMegabytesV1(policy,byId.get("badstats_")!,at)).toBeUndefined();
 expect(Object.keys(JSON.parse(require("node:fs").readFileSync(join(directory,"grants","withstats.json"),"utf8")))).not.toContain("peakMegabytes");
});

test("the 2026-12-05 live graph plan (6062 MB reserved, 1928 MB held, peak 3639, 100 observations, resumed 1004 s ago) is charged 3385 MB: the status line names its reservation, the ledger charges its settled residency",()=>{
 const live={id:"UBnQ2Z01ITM32J3f2yBkvg",operation:"graph-plan",jobs:1,cpu:1,reservedMegabytes:6062,observedMegabytes:1928,admittedAtMs:now-1100000,resumedAtMs:now-1004000,priority:"interactive",pid:1,startMs:1,bootAtMs:0,retainReservation:true,peakMegabytes:3639,deviationMegabytes:739,observations:100,label:"graph-plan"} as never;
 expect(elasticHostMegabytesV1(policy,live,now)).toBe(3385);
 expect(chargedHostMegabytesV1(policy,live,now)).toBe(3385);
 expect(chargedHostMegabytesV1(policy,{...(live as object),resumedAtMs:now-1000} as never,now),"a resumed plan is charged in full while it warms up again").toBe(6062);
});
