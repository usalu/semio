/** 🧪️ Plays the language-agnostic fixture of the supervision rules (`🧫️fixtures/🔣️.json`) against the TypeScript supervisor; the Rust crate plays the same file and an independent Python oracle recomputes the stall rule, the stamp, the shim end rule and the restart timeline.
 * @see ../🧬️schema/🔣️.json
 * @see ./🦀️.rs */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {BLOCK_KILL_POLICY_V1,blockedStreakV1,blockKillLimitV1,bootLimitsV1,codeSourcePlanV1,directiveVerdictV1,stallDueV1,stampLogLineV1} from "../🟦️.ts";
import {exhaustedEscalationV1,pickUpgradeCandidateV1,upgradeCheckDueV1,type RunningCodeSourceV1} from "../../🆕️newer-code/🟦️.ts";
import {codeSourcePlanV1 as bootCodeSourcePlanV1} from "../../🥾️entry/🟨️.mjs";

const fixture=JSON.parse(readFileSync(join(import.meta.dir,"🧫️fixtures","🔣️.json"),"utf8")) as {limits:{env:Record<string,string>;expected:unknown}[];stall:{phase:string;progressAtMs:number;nowMs:number;stallMs:number;expected:boolean}[];stamp:{line:string;atMs:number;expected:string}[]};

test("the fixture follows its schema",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$ref:"#/definitions/Fixture",definitions:schema.definitions});
 expect(check(fixture),JSON.stringify(check.errors?.[0])).toBe(true);
});

test("the boot limits, the stall rule and the log stamp match the fixture",()=>{
 for(const item of fixture.limits)expect<unknown>(bootLimitsV1(item.env),JSON.stringify(item.env)).toEqual(item.expected);
 for(const item of fixture.stall)expect(stallDueV1(item.phase,item.progressAtMs,item.nowMs,item.stallMs),JSON.stringify(item)).toBe(item.expected);
 for(const item of fixture.stamp)expect(stampLogLineV1(item.line,item.atMs),item.line).toBe(item.expected);
 type BlockRow={name:string;record:{streak?:unknown;wallMs?:unknown}|null;nowMs:number;killMs:number;readyMs:number;expectedStreak:number;expectedLimitMs:number};
 for(const item of (fixture as unknown as {blockKill:BlockRow[]}).blockKill){const streak=blockedStreakV1(item.record??undefined,item.nowMs);expect(streak,item.name).toBe(item.expectedStreak);expect(blockKillLimitV1(item.killMs,item.readyMs,streak),item.name).toBe(item.expectedLimitMs);}
});

test("an independent python oracle agrees with every vector",()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(run.status,run.stdout+run.stderr).toBe(0);
});

test("an order file gets the verdict of the fixture",()=>{
 const rows=(fixture as unknown as {directive:{name:string;present:boolean;content?:unknown;originId:string;handled:number;expected:string}[]}).directive;
 expect(rows.length).toBeGreaterThan(10);
 for(const row of rows){
  const got=directiveVerdictV1(row.present?row.content:undefined,row.originId,row.handled),label=got.kind==="refused"?`refused-${got.why}`:got.kind;
  expect(label,row.name).toBe(row.expected);
 }
});

type SourceRow={name:string;locals:{digest:string;createdMs:number}[];offers:{digest:string;createdMs:number;healthy:number;pinned:boolean}[];expected:string[]};
type BaselineRow={name:string;source:RunningCodeSourceV1;startedMs:number;runningDigest:string;runningCreatedMs:number|null;candidates:{digest:string;createdMs:number}[];expected:string|null};
type TimerRow={lastMs:number|null;nowMs:number;intervalMs:number;expected:boolean};
type EscalationRow={state:string;atMs:number;escalatedMs:number|null;nowMs:number;afterMs:number;everyMs:number;expected:boolean};

test("a lagging machine tries the green generation of the store before the old sealed code, in the supervisor and in the boot program",()=>{
 const rows=(fixture as unknown as {codeSource:SourceRow[]}).codeSource;
 expect(rows.length).toBeGreaterThan(7);
 for(const row of rows){
  const want=row.expected;
  expect(codeSourcePlanV1(row.locals,row.offers).map(step=>`${step.source}:${step.digest}`),row.name).toEqual(want);
  expect(bootCodeSourcePlanV1(row.locals,row.offers).map((step:{source:string;digest:string})=>`${step.source}:${step.digest}`),`boot ${row.name}`).toEqual(want);
 }
});

test("the upgrade candidate of a running daemon and the cadence of the upgrade check match the fixture",()=>{
 const baselines=(fixture as unknown as {upgradeBaseline:BaselineRow[]}).upgradeBaseline,timers=(fixture as unknown as {upgradeTimer:TimerRow[]}).upgradeTimer;
 expect(baselines.length).toBeGreaterThan(5);
 for(const row of baselines)expect(pickUpgradeCandidateV1(row.source,row.startedMs,row.runningDigest,row.runningCreatedMs??undefined,row.candidates)??null,row.name).toBe(row.expected);
 for(const row of timers)expect(upgradeCheckDueV1(row.lastMs??undefined,row.nowMs,row.intervalMs),JSON.stringify(row)).toBe(row.expected);
});

test("an upgrade that ended exhausted escalates once per bound and only after its wait, as the fixture says",()=>{
 const rows=(fixture as unknown as {exhaustedEscalation:EscalationRow[]}).exhaustedEscalation;
 expect(rows.length).toBeGreaterThan(7);
 for(const row of rows)expect(exhaustedEscalationV1(row.state,row.atMs,row.escalatedMs??undefined,row.nowMs,{afterMilliseconds:row.afterMs,everyMilliseconds:row.everyMs}),JSON.stringify(row)).toBe(row.expected);
});

test("the escalation constants of the supervisor are the ones of its schema",()=>{
 const policy=JSON.parse(readFileSync(join(import.meta.dir,"..","🧬️schema","🔣️.json"),"utf8")).definitions.Policy.const as Record<string,number>;
 expect(BLOCK_KILL_POLICY_V1).toEqual({streakWindowMs:policy.blockStreakWindowMs,maximumDoublings:policy.blockMaximumDoublings});
});
