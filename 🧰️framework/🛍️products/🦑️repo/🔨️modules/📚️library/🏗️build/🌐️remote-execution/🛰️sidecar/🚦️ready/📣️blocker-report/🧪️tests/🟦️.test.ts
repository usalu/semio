/** 📣️ Contract: the readiness supervisor reports a blocker for every failed stage and for degraded readiness through the blockers domain; the normalized summary equals the shared vectors and an independent Python model (`re`, `hashlib`), the same fault on many workers is one blocker with its occurrences and distinct origins counted, a retry is reported once per supervisor epoch, and a failing report never fails the supervisor.
 * @see ../🟦️.ts @see ../🧪️vectors.json @see ../🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {Blockers,fingerprint} from "../../../../../../../🚧️blockers/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import vectors from "../🧪️vectors.json" with {type:"json"};
import {createReadyBlockerReporterV1,readyBlockerCauseV1,readyBlockerRequestV1,readyBlockerSummaryV1,type ReadyBlockerOccurrenceV1} from "../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const python=process.env.SEMIO_PYTHON??"python3";
const model=()=>{const run=spawnSync(python,["-I",here("../🐍️.py"),here("../🧬️schema/🔣️.json"),here("../🧪️vectors.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as {summaries:{summary:string;fingerprint:string}[];causes:string[]};};
const occurrence=(over:Partial<ReadyBlockerOccurrenceV1>={}):ReadyBlockerOccurrenceV1=>({stage:"native",state:"failed",code:"stage-failed",attempts:3,exit:1,lines:["Internal error: Existing lease database required (reference c267f9ab)"],...over});

test("the normalized summary equals the vectors and the independent Python model, fingerprint included",()=>{
 const expected=model();
 vectors.summaries.forEach((row,index)=>{
  const got=readyBlockerSummaryV1(row.line,row.code);
  expect(got,row.name).toBe(row.expected);
  expect(got,row.name).toBe(expected.summaries[index]!.summary);
  expect(fingerprint("tooling","fleet readiness native",got),row.name).toBe(expected.summaries[index]!.fingerprint);
 });
});

test("the cause line of a stage log skips run endings, exit codes, records and disk facts, equal to the Python model",()=>{
 const expected=model();
 vectors.causes.forEach((row,index)=>{
  const got=readyBlockerSummaryV1(readyBlockerCauseV1(row.lines),"stage-failed");
  expect(got,row.name).toBe(row.expected);
  expect(got,row.name).toBe(expected.causes[index]!);
 });
});

test("the request is fleet scoped, blocking for a failed stage and degrading when degraded, with bilingual suggestion and evidence",()=>{
 const failed=readyBlockerRequestV1("g1-m01",occurrence())!,degraded=readyBlockerRequestV1("g1-m01",occurrence({state:"degraded"}))!;
 expect(failed.severity).toBe("blocking");expect(degraded.severity).toBe("degrading");
 expect(failed.category).toBe("tooling");expect(failed.area).toBe("fleet readiness native");expect(failed.suggestion.scope).toBe("fleet");
 expect(failed.suggestion.summary).toContain("Inspect the log");expect(failed.suggestion.summary).toContain("Das Protokoll");
 expect(failed.suggestion.summary).toContain("v1/origins/g1-m01/ready-log-native-failed.txt");
 expect(failed.evidence).toEqual(["v1/origins/g1-m01/ready-log-native-failed.txt","v1/origins/g1-m01/ready.json"]);
 expect(readyBlockerRequestV1("g1-m01",occurrence({code:"interrupted"}))).toBeNull();
});

test("the same fault on many workers is one blocker with occurrences and distinct origins counted, and a retry reports once per epoch",async()=>{
 const root=mkdtempSync(join(tmpdir(),"ready-blocker-"));scratch.push(root);
 const reporters=["g1-m01","g1-m02","g1-m03"].map(origin=>createReadyBlockerReporterV1({origin,say:()=>{},schedule:run=>run(),submit:request=>{new Blockers(root,origin).report({...request,evidence:[...request.evidence]});}}));
 for(const [index,report] of reporters.entries()){
  const noisy=`2026-12-17T14:0${index}:00Z Internal error: Existing lease database required /Users/x/run-${index}/db (pid ${100+index}) (reference c267f9ab)`;
  report(occurrence({lines:[noisy]}));report(occurrence({lines:[noisy]}));report(occurrence({lines:[noisy],attempts:9}));
 }
 const list=new Blockers(root,"g1-m01").list({},Date.now());
 expect(list.warnings).toEqual([]);expect(list.blockers.length).toBe(1);
 expect(list.blockers[0]!.origins).toEqual(["g1-m01","g1-m02","g1-m03"]);expect(list.blockers[0]!.confirmations).toBe(2);
 expect(readFileSync(join(root,".🧬semio","🦑️repo","🚧️blockers","g1-m02.jsonl"),"utf8").trim().split("\n").length).toBe(1);
 const other=createReadyBlockerReporterV1({origin:"g1-m04",say:()=>{},schedule:run=>run(),submit:request=>{new Blockers(root,"g1-m04").report({...request,evidence:[...request.evidence]});}});
 other(occurrence({lines:["Internal error: undefined is not an object (evaluating 'request.kind') (reference 67f2f3bb)"]}));
 expect(new Blockers(root,"g1-m01").list({},Date.now()).blockers.length).toBe(2);
});

test("degraded readiness is reported once more as degrading, and a failing submit is swallowed and said, never thrown",async()=>{
 const said:string[]=[],sent:string[]=[];
 const report=createReadyBlockerReporterV1({origin:"g1-m01",say:line=>said.push(line),schedule:run=>run(),submit:request=>{sent.push(request.severity);throw new Error("disk full");}});
 expect(()=>{report(occurrence());report(occurrence({state:"degraded"}));report(occurrence({state:"degraded"}));}).not.toThrow();
 await new Promise(done=>setTimeout(done,5));
 expect(sent).toEqual(["blocking","degrading"]);
 expect(said.length).toBe(2);expect(said[0]).toContain("disk full");expect(said[0]).toContain("Blocker-Meldung");
 const broken=createReadyBlockerReporterV1({origin:"g1-m01",say:()=>{throw new Error("say");},schedule:()=>{throw new Error("schedule");},submit:()=>{}});
 expect(()=>broken(occurrence())).not.toThrow();
});

test("the policy declares the categories and severities of the blockers schema",()=>{
 const blockers=JSON.parse(readFileSync(here("../../../../../../../🚧️blockers/🧬️schema/🔣️.json"),"utf8")).$defs,P=schema.definitions.ReportPolicy.const;
 expect(blockers.Category.enum).toContain(P.category);expect(blockers.SuggestionScope.enum).toContain(P.scope);expect(blockers.SuggestionKind.enum).toContain(P.suggestionKind);
 for(const severity of Object.values(P.severities))expect(blockers.Severity.enum).toContain(severity);
});
