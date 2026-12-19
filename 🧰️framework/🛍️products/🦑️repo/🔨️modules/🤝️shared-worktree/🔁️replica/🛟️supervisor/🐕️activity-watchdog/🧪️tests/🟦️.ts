/** 🧪️ Plays the language-agnostic fixture of the replica stall watchdog (`🧫️fixtures/🔣️.json`) against the TypeScript rules; the Rust twin plays the same file and an independent Python oracle recomputes the verdicts, the rate limit and the bound. Then the watchdog runs against a real store folder: an idle replica is never restarted, a stalled one is restarted once, rate limited, and reported as one fleet blocker through the blockers domain.
 * @see ../🧬️schema/🔣️.json
 * @see ../🟦️.ts
 * @see ./🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {ACTIVITY_WATCHDOG_POLICY_V1,activityBlockerRequestV1,activityRestartVerdictV1,activityStallLimitV1,activityVerdictV1,createActivityWatchdogV1,readActivityRestartsV1} from "../🟦️.ts";
import {Blockers} from "../../../../../🚧️blockers/🟦️.ts";

type Fixture={verdict:{name:string;record:unknown;nowMs:number;spawnMs:number;stallMs?:number;expected:string}[];restart:{name:string;history:number[];nowMs:number;expected:string}[];limits:{name:string;env:Record<string,string>;expectedStallMs:number}[];report:{name:string;state:"restarted"|"limited";stage:string;expectedSeverity:string;expectedSummary:string}[]};
const fixture=JSON.parse(readFileSync(join(import.meta.dir,"🧫️fixtures","🔣️.json"),"utf8")) as Fixture;
const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("the fixture follows its schema",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$ref:"#/definitions/Fixture",definitions:schema.definitions});
 expect(check(fixture),JSON.stringify(check.errors?.[0])).toBe(true);
 expect(fixture.verdict.length).toBeGreaterThan(25);
 for(const verdict of ["invalid","foreign","stale","paused","idle","ok","stalled"])expect(fixture.verdict.some(row=>row.expected===verdict),verdict).toBe(true);
});

test("the stall verdict tells an idle pause from a stall, as the fixture says",()=>{
 for(const row of fixture.verdict)expect(activityVerdictV1(row.record,row.nowMs,row.spawnMs,{stallMs:row.stallMs??ACTIVITY_WATCHDOG_POLICY_V1.stallMs,freshMs:ACTIVITY_WATCHDOG_POLICY_V1.freshMs}),row.name).toBe(row.expected);
});

test("the restart rate limit and the bound of the environment match the fixture",()=>{
 for(const row of fixture.restart)expect(activityRestartVerdictV1(row.history,row.nowMs),row.name).toBe(row.expected);
 for(const row of fixture.limits)expect(activityStallLimitV1(row.env),row.name).toBe(row.expectedStallMs);
});

test("an independent python oracle agrees with every vector",()=>{
 const run=spawnSync(process.env.SEMIO_PYTHON??"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stdout+run.stderr).toBe(0);
});

test("the blocker request is fleet scoped, bilingual, one blocker for every stage and origin, as the fixture says",()=>{
 for(const row of fixture.report){
  const request=activityBlockerRequestV1("g1-m02",row.state,{stage:row.stage,minutes:164,left:18,total:1691,reason:"cooldown"});
  expect(request.severity,row.name).toBe(row.expectedSeverity);
  expect(request.summary,row.name).toBe(row.expectedSummary);
  expect(request.category).toBe("replica");expect(request.suggestion.scope).toBe("fleet");expect(request.area).toBe("fleet replica stall");
  expect(request.suggestion.summary).toContain(" / ");expect(request.suggestion.summary).toContain("v1/origins/g1-m02/activity.json");
  expect(request.evidence).toEqual(["v1/origins/g1-m02/activity.json"]);
  expect(request.detail).toContain("164");
 }
 const a=activityBlockerRequestV1("g1-m02","restarted",{stage:"apply",minutes:164,left:1,total:2,reason:"allowed"}),b=activityBlockerRequestV1("g1-m10","restarted",{stage:"pause",minutes:61,left:5,total:9,reason:"allowed"});
 expect([a.summary,a.area,a.severity]).toEqual([b.summary,b.area,b.severity]);
});

const NOW=5_000_000_000,SPAWN=NOW-7_200_000;
const harness=(record:unknown,options:{history?:number[];stallMs?:number}={})=>{
 const root=mkdtempSync(join(tmpdir(),"activity-watchdog-"));scratch.push(root);
 const store=join(root,"store");mkdirSync(join(store,"v1","origins","g1-m02"),{recursive:true});mkdirSync(join(root,".cache","f","boot"),{recursive:true});
 writeFileSync(join(store,"v1","origins","g1-m02","activity.json"),JSON.stringify(record));
 if(options.history!==undefined)writeFileSync(join(root,".cache","f","boot",ACTIVITY_WATCHDOG_POLICY_V1.historyFile),JSON.stringify({version:1,restarts:options.history}));
 const restarts:string[]=[],said:string[]=[],submitted:unknown[]=[];
 const tick=createActivityWatchdogV1({root,origin:"g1-m02",store,storeMs:2000,stallMs:options.stallMs??ACTIVITY_WATCHDOG_POLICY_V1.stallMs,spawnMs:SPAWN,now:()=>NOW,say:line=>{said.push(line);},restart:reason=>{restarts.push(reason);},submit:request=>{submitted.push(request);return new Blockers(root,"g1-m02").report({...request,evidence:[...request.evidence]});}});
 return {root,tick,restarts,said,submitted};
};
const wall=NOW-1000,record=(over:Record<string,unknown>)=>({stage:"apply",done:10,total:20,progressMs:wall-9_840_000,sinceMs:wall,wallMs:wall,startedMs:SPAWN+500,...over});
const flush=()=>new Promise<void>(done=>{setTimeout(done,50);});

test("an idle replica that made no progress for 164 minutes is never restarted nor reported",async()=>{
 const run=harness(record({stage:"pause",done:20,total:20}));
 expect(await run.tick()).toBe("idle");await flush();
 expect(run.restarts).toEqual([]);expect(run.submitted).toEqual([]);expect(readActivityRestartsV1(run.root)).toEqual([]);
});

test("a stalled replica is restarted once, the time is recorded and one degrading fleet blocker is filed",async()=>{
 const run=harness(record({}));
 expect(await run.tick()).toBe("stalled");expect(await run.tick()).toBe("stalled");await flush();
 expect(run.restarts.length).toBe(1);expect(run.restarts[0]).toContain("apply");
 expect(readActivityRestartsV1(run.root)).toEqual([NOW]);
 expect(run.submitted.length).toBe(1);expect(run.said.length).toBe(1);expect(run.said[0]).toContain(" / ");
 const list=new Blockers(run.root,"g1-m02").list({},Date.now()).blockers;
 expect(list.length).toBe(1);expect(list[0]!.severity).toBe("degrading");expect(list[0]!.category).toBe("replica");
});

test("a stall inside the cool-down is not restarted and files a blocking blocker instead",async()=>{
 const run=harness(record({}),{history:[NOW-1_800_000]});
 expect(await run.tick()).toBe("stalled");await flush();
 expect(run.restarts).toEqual([]);expect(readActivityRestartsV1(run.root)).toEqual([NOW-1_800_000]);
 const list=new Blockers(run.root,"g1-m02").list({},Date.now()).blockers;
 expect(list.length).toBe(1);expect(list[0]!.severity).toBe("blocking");
});

test("a spent budget and a switched off bound never restart, a foreign or stale record is left to the other watchdogs",async()=>{
 const spent=harness(record({}),{history:[NOW-80_000_000,NOW-40_000_000,NOW-10_000_000]});
 expect(await spent.tick()).toBe("stalled");expect(spent.restarts).toEqual([]);
 const off=harness(record({}),{stallMs:0});
 expect(await off.tick()).toBe("ok");expect(off.restarts).toEqual([]);
 const foreign=harness(record({startedMs:SPAWN-1}));
 expect(await foreign.tick()).toBe("foreign");expect(foreign.restarts).toEqual([]);
 const stale=harness(record({wallMs:NOW-600_000,progressMs:NOW-900_000_000}));
 expect(await stale.tick()).toBe("stale");expect(stale.restarts).toEqual([]);
});

test("a missing or torn record is no verdict and never throws",async()=>{
 const missing=harness(record({}));rmSync(join(missing.root,"store","v1","origins","g1-m02","activity.json"));
 expect(await missing.tick()).toBe("invalid");
 const torn=harness(record({}));writeFileSync(join(torn.root,"store","v1","origins","g1-m02","activity.json"),"{\"stage\":");
 expect(await torn.tick()).toBe("invalid");expect(torn.restarts).toEqual([]);
});
