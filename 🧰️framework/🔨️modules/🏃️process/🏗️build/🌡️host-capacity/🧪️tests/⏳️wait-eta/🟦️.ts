/** ⏳️ Contract: every waiting request reports when it can start at the earliest and whom it waits for, read off the ends the grants declared (their learned duration stretched by the backfill margin, a grant past its end assumed to end one assumed duration from now), with no estimate where nothing declares an end and where only the host itself can change the wait; the estimate equals an independent Python model, the line reads in English and German, and a request behind the head of the line reports the head.
 * @see ./🐍️.py
 * @see ./🧫️fixtures.json */
import {expect,test} from "bun:test";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {readHostCapacityPolicyV1,type HostEvaluationV1,type HostGrantV1,type HostWaiterV1} from "../../📏️decision/🟦️.ts";
import {describeHostWaitReportV1,hostWaitReportsV1} from "../../📏️decision/⏳️eta/🟦️.ts";
import buildPolicyFull from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json" with {type:"json"};
import fixture from "./🧫️fixtures.json";
const {lightLane:_lane,...laneless}=buildPolicyFull.hostCapacity,policy=readHostCapacityPolicyV1(laneless);

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const expected=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {eta:number|null;basis:string;by:string|null}[];})();
const now=fixture.nowMs,host={totalMegabytes:32768};
const grants:HostGrantV1[]=fixture.grants.map(row=>({operation:"cargo",jobs:1,reservedMegabytes:row.observedMegabytes,startMs:1,bootAtMs:1,...row}) as never);
const waiter=(id:string,arrivedAtMs:number,need:number):HostWaiterV1=>({request:{id,operation:"cargo",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:need,perJobMegabytes:0,cpuPerJob:1},arrivedAtMs,pid:99,startMs:1} as never);
const evaluation=(headroom:number,rows:{id:string;reason:string}[],ahead:readonly number[]=[]):HostEvaluationV1=>({floorMegabytes:4096,unrealizedMegabytes:0,headroomMegabytes:headroom,binding:"available",loadRoom:null,reachableMegabytes:0,decisions:[...ahead.map((megabytes,index)=>({id:`ahead-${index}xxxxxxxxxx`,verdict:"admit",jobs:1,reservedMegabytes:megabytes,reason:"fits"})),...rows.map(row=>({id:row.id,verdict:"wait",jobs:0,reservedMegabytes:0,reason:row.reason}))]} as never);

test("the estimate of a waiting request is the end of the grant that frees enough, equal to the oracle",()=>{
 fixture.cases.forEach((row,index)=>{
  const asking=waiter(`ask-${index}xxxxxxxxxx`,now-60000,row.need),[report]=hostWaitReportsV1(policy,host,grants,[asking],evaluation(row.headroom,[{id:asking.request.id,reason:row.reason}],"aheadMegabytes" in row?row.aheadMegabytes:[]),now);
  expect(report!.etaMilliseconds,row.name).toBe(expected[index]!.eta);
  expect(report!.basis as unknown,row.name).toBe(expected[index]!.basis);
  expect(report!.releasedBy?.label??null,row.name).toBe(expected[index]!.by===null?null:fixture.grants.find(grant=>grant.id===expected[index]!.by)?.label??`cargo ${expected[index]!.by!.slice(0,6)}`);
  expect(report!.waitedMilliseconds).toBe(60000);
 });
});

test("without a duration anything declares nothing can be estimated, and a request admitted or held by the host names nobody",()=>{
 const {backfillAssumedMilliseconds:_assumed,...rest}=laneless.wait,blind=readHostCapacityPolicyV1({...laneless,wait:rest});
 const bare=grants.map(grant=>({...grant,expectedMilliseconds:undefined})) as HostGrantV1[],asking=waiter("ask-blindxxxxxxxx",now-1000,2000);
 expect(hostWaitReportsV1(blind,host,bare,[asking],evaluation(0,[{id:asking.request.id,reason:"memory"}]),now)[0]).toMatchObject({etaMilliseconds:null,basis:"unknown"});
 expect(hostWaitReportsV1(policy,host,grants,[asking],{...evaluation(0,[]),decisions:[{id:asking.request.id,verdict:"admit",jobs:1,reservedMegabytes:10,reason:"fits"}]} as never,now)).toEqual([]);
 const held=hostWaitReportsV1(policy,host,grants,[asking],evaluation(0,[{id:asking.request.id,reason:"swap"}]),now)[0]!;
 expect(held).toMatchObject({etaMilliseconds:null,basis:"host"});expect(held.releasedBy).toBeUndefined();
});

test("a request behind the head of the line reports the head's estimate and its grant, and an unknown head makes it unknown",()=>{
 const head=waiter("head-xxxxxxxxxxxx",now-5000,2500),second=waiter("second-xxxxxxxxxx",now-1000,200);
 const rows=hostWaitReportsV1(policy,host,grants,[head,second],evaluation(0,[{id:head.request.id,reason:"memory"},{id:second.request.id,reason:"queue-order"}]),now);
 expect(rows.map(row=>row.basis)).toEqual(["grant-ends","queue"]);
 expect(rows[1]!.etaMilliseconds).toBe(rows[0]!.etaMilliseconds);expect(rows[1]!.releasedBy).toEqual(rows[0]!.releasedBy);
 expect(rows[1]!.blockers.map(row=>row.state)).toEqual(["waiting"]);
 const unknown=hostWaitReportsV1(policy,host,grants,[{...head,request:{...head.request,fixedMegabytes:99999}} as HostWaiterV1,second],evaluation(0,[{id:head.request.id,reason:"memory"},{id:second.request.id,reason:"queue-order"}]),now);
 expect(unknown.map(row=>row.basis)).toEqual(["unknown","unknown"]);
});

test("the line names the reason, the shortfall, the estimate and the blockers in English and German",()=>{
 const asking=waiter("ask-linexxxxxxxxx",now-61000,2600),[report]=hostWaitReportsV1(policy,host,grants,[asking],evaluation(700,[{id:asking.request.id,reason:"memory"}]),now);
 const en=describeHostWaitReportV1("en",report!),de=describeHostWaitReportV1("de",report!);
 expect(en).toContain("not enough free memory");expect(en).toContain("waited 61s");expect(en).toContain("(1900 MB short)");expect(en).toContain("starts in about 450s (after cargo b, pid 12)");expect(en).toContain("held back by");
 expect(de).toContain("nicht genug freier Speicher");expect(de).toContain("wartet seit 61 s");expect(de).toContain("1900 MB fehlen");expect(de).toContain("startet in etwa 450 s (nach cargo b, pid 12)");expect(de).toContain("gehalten von");
 const held=hostWaitReportsV1(policy,host,grants,[asking],evaluation(0,[{id:asking.request.id,reason:"swap"}]),now)[0]!;
 expect(describeHostWaitReportV1("en",held)).toContain("at an unknown time (only the host itself can change this)");
 expect(describeHostWaitReportV1("de",held)).toContain("zu einem unbekannten Zeitpunkt (nur der Rechner selbst kann das ändern)");
});
