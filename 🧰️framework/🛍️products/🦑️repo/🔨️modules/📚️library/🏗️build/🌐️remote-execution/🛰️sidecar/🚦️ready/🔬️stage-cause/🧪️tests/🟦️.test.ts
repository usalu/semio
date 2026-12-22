/** 🔬️ Contract: every stage run that did not pass gets a cause: the first real error of real round-11 tails (rustc, the install door, the undeclared Source read, the `policy.labels` TypeError, a panic) past their wrapper lines, "no output; exit N" for a silent run, the supervisor and its wait for a stall, the warden for a warden cancel; the same cause on two workers is one blocker fingerprint; everything equals the shared vectors and the independent Python model (`re`, `hashlib`).
 * @see ../🟦️.ts @see ../🧪️vectors.json @see ../🐍️.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import {fingerprint} from "../../../../../../../🚧️blockers/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import report from "../../📣️blocker-report/🧬️schema/🔣️.json" with {type:"json"};
import {readyBlockerSummaryV1} from "../../📣️blocker-report/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import {READY_STAGE_CAUSE_POLICY_V1 as P,readyStageCauseLineV1,readyStageCauseOfFailureV1,readyStageCauseOfRunV1,readyStageCauseV1,type ReadyStageCauseInputV1,type ReadyStageCauseV1} from "../🟦️.ts";

type OracleV1={causes:(ReadyStageCauseV1&{blockerSummary:string;fingerprint:string})[]};
const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const oracle=():OracleV1=>{const run=spawnSync(process.env.SEMIO_PYTHON??"python3",["-I",here("../🐍️.py"),here("../🧬️schema/🔣️.json"),here("../../📣️blocker-report/🧬️schema/🔣️.json"),here("../🧪️vectors.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as OracleV1;};
const causes=vectors.causes.map(row=>readyStageCauseV1(row.input as ReadyStageCauseInputV1));
const blocker=(cause:ReadyStageCauseV1)=>{const summary=readyBlockerSummaryV1(cause.summary,"stage-failed");return {summary,print:fingerprint(report.definitions.ReportPolicy.const.category,report.definitions.ReportPolicy.const.area,summary)};};
const run=(over:Partial<Parameters<typeof readyStageCauseOfRunV1>[0]>={})=>({tail:[],exit:1,timedOut:false,cancelled:false,stalled:false,startedMs:1_000,...over});

test("each round-11 tail and hand-made run gives the cause of the vectors, equal to the Python model, and follows the Cause schema",()=>{
 const expected=oracle();
 causes.forEach((cause,index)=>{
  const row=vectors.causes[index]!;
  expect(cause,row.name).toMatchObject(row.expected);
  const {blockerSummary:_summary,fingerprint:_print,...model}=expected.causes[index]!;
  expect(cause,row.name).toEqual(model);
  expect(validateJsonSchemaSubset(schema.definitions.Cause,cause,schema),row.name).toEqual([]);
  expect(cause.en,row.name).not.toBe("");expect(cause.de,row.name).not.toBe("");
 });
});

test("the blocker summary and fingerprint of every cause equal the Python model, and the pairs are one blocker exactly when the vectors say so",()=>{
 const expected=oracle();
 causes.forEach((cause,index)=>{const {summary,print}=blocker(cause);expect(summary,vectors.causes[index]!.name).toBe(expected.causes[index]!.blockerSummary);expect(print,vectors.causes[index]!.name).toBe(expected.causes[index]!.fingerprint);});
 for(const pair of vectors.pairs)expect(blocker(causes[pair.first]!).print===blocker(causes[pair.second]!).print,pair.name).toBe(pair.same);
});

test("a stall stopped by the supervisor with only install waits names the stopper, the seconds and the wait",()=>{
 const cause=causes[0]!;
 expect(cause.stoppedBy).toBe("supervisor");expect(cause.kind).toBe("stalled");
 expect(cause.en).toStartWith("stopped by supervisor after 1618 s while waiting: Waiting for the repo install");
 expect(cause.de).toContain("vom Aufseher");
});

test("a run with no output, or only wrapper lines, carries no output and its exit",()=>{
 expect(causes[3]!.en).toBe("no output; exit 1");expect(causes[4]!.en).toBe("no output; exit 2");
 expect(readyStageCauseV1({lines:[],exit:null,signal:null,outcome:"stage-failed",seconds:4}).en).toBe("no output; no exit status");
});

test("a warden cancel names the warden in both languages",()=>{
 const cause=readyStageCauseOfRunV1(run({exit:null,signal:"SIGTERM",wardenCancel:{reason:"danger",megabytes:71},tail:["[script] working"]}),"interrupted",61_000);
 expect(cause.stoppedBy).toBe("warden");expect(cause.kind).toBe("warden");
 expect(cause.en).toBe("stopped by the host warden (danger, 71 MB) after 60 s last line: [script] working");expect(cause.de).toContain("Host-Wächter");
});

test("the run adapter takes the recorded stop, else the stop the flags imply, puts a missing fault line first and the loop's extra lines last",()=>{
 expect(readyStageCauseOfRunV1(run({exit:130,stalled:true}),"stalled",2_000).stoppedBy).toBe("supervisor");
 expect(readyStageCauseOfRunV1(run({exit:null,signal:"SIGTERM",timedOut:true}),"stage-timeout",2_000).kind).toBe("timeout");
 expect(readyStageCauseOfRunV1(run({exit:null,signal:"SIGTERM",cancelled:true}),"interrupted",2_000).stoppedBy).toBe("cancel");
 expect(readyStageCauseOfRunV1(run({exit:null,signal:"SIGTERM",stopBy:{reason:"restart"},sender:"supervisor"}),"interrupted",2_000).kind).toBe("stalled");
 const faulted=readyStageCauseOfRunV1(run({fault:"Internal error: Existing lease database required (reference c267f9ab)",failure:["Internal error: a later refusal (reference 0badc0de)"]}),"stage-failed",2_000);
 expect(faulted.firstError).toBe("Existing lease database required");expect(faulted.en).toBe("Existing lease database required (exit 1)");
 expect(readyStageCauseOfRunV1(run({exit:0,tail:["done"]}),"stage-failed",2_000,["the dependencies were built by another compiler"]).en).toBe("exit 0 after: the dependencies were built by another compiler");
});

test("a recorded failure without a run gives the cause its code implies, with no seconds",()=>{
 const stalled=readyStageCauseOfFailureV1({code:"stage-stall-exhausted",exit:130,tail:["Waiting for the repo install, 600 s elapsed (Ctrl-C cancels). / Warte"]});
 expect(stalled.summary).toBe(causes[0]!.summary);expect(stalled.en).toContain(`after ${P.texts.unknown} s`);
 expect(readyStageCauseOfFailureV1({code:"stage-failed",exit:1,tail:["Internal error: X (reference 1)"],fault:"error[E0425]: cannot find value `x`"}).firstError).toBe("error[E0425]: cannot find value `x`");
});

test("the cause line of a log is bilingual",()=>{
 expect(readyStageCauseLineV1(causes[3]!)).toBe("Cause: no output; exit 1 / Ursache: keine Ausgabe; Exit 1");
});

test("every sentence, detail and ending of the policy is declared in English and German, and every kind has a sentence and a summary",()=>{
 const pairs=[...Object.values(P.texts.ending),...Object.values(P.texts.detail),...Object.values(P.texts.kinds),P.texts.line];
 for(const text of pairs){expect(text.en.length).toBeGreaterThan(0);expect(text.de.length).toBeGreaterThan(0);}
 for(const kind of schema.definitions.Kind.enum){expect(Object.keys(P.texts.kinds)).toContain(kind);expect(Object.keys(P.texts.summaries)).toContain(kind);}
 for(const kind of Object.values(P.kinds))expect(schema.definitions.Kind.enum).toContain(kind);
});
