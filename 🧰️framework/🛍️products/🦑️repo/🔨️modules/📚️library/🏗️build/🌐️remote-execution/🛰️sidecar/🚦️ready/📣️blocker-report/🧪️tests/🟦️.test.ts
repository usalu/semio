/** 📣️ Contract: the readiness supervisor reports a blocker for every failed stage and for degraded readiness through the blockers domain, keyed on the cause of the stage run; the normalized summary equals the shared vectors and an independent Python model (`re`, `hashlib`), the same cause on many workers is one blocker with its occurrences and distinct origins counted, a retry is reported once per supervisor epoch, and a failing report never fails the supervisor.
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
import {readyStageCauseLineV1,readyStageCauseV1} from "../../🔬️stage-cause/🟦️.ts";
import {createReadyBlockerReporterV1,readyDegradedReportV1,readyBlockerCauseV1,readyBlockerFallbackRequestV1,readyBlockerFluxPersistingV1,readyBlockerDeferredRequestV1,readyBlockerFluxRequestV1,readyBlockerRequestV1,readyBlockerSummaryV1,type ReadyBlockerOccurrenceV1} from "../🟦️.ts";
import {createReadyLeaseV1,emptyReadyStateV1,readyDigestsV1,runReadyV1,type ReadyLocalStateV1} from "../../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const here=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const python=process.env.SEMIO_PYTHON??"python3";
const model=()=>{const run=spawnSync(python,["-I",here("../🐍️.py"),here("../🧬️schema/🔣️.json"),here("../🧪️vectors.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout) as {summaries:{summary:string;fingerprint:string}[];causes:string[];degraded:boolean[][];deferred:{summary:string;severity:string;fingerprint:string;detail:string}[];flux:{summary:string;severity:string;fingerprint:string;detail:string}[];persistence:boolean[]};};
const occurrence=(over:Partial<ReadyBlockerOccurrenceV1>={}):ReadyBlockerOccurrenceV1=>{const lines=over.lines??["Internal error: Existing lease database required (reference c267f9ab)"];return {stage:"native",state:"failed",code:"stage-failed",attempts:3,exit:1,cause:readyStageCauseV1({lines,exit:over.exit??1,signal:null,outcome:"stage-failed",seconds:42}),...over,lines};};

test("the normalized summary equals the vectors and the independent Python model, fingerprint included",()=>{
 const expected=model();
 vectors.summaries.forEach((row,index)=>{
  const got=readyBlockerSummaryV1(row.line,row.code);
  expect(got,row.name).toBe(row.expected);
  expect(got,row.name).toBe(expected.summaries[index]!.summary);
  expect(fingerprint("tooling",schema.definitions.ReportPolicy.const.area,got),row.name).toBe(expected.summaries[index]!.fingerprint);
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

test("a run that left only wrapper lines is one stage-independent blocker through its cause",()=>{
 const lines=["repository:command failed with exit code 1","Run 20261218T115318818Z-61490-qv0y0e ended with exit code 1: output and log in /Users/x/runs/x"];
 const first=readyBlockerRequestV1("g1-m01",occurrence({stage:"native",lines}))!,second=readyBlockerRequestV1("g1-m02",occurrence({stage:"dependencies",lines:[lines[0]!,"Run 20261219T010101010Z-7-abcdef ended with exit code 1: output and log in /Users/y/runs/y"]}))!;
 expect(first.summary).toBe("No output; exit 1");
 expect(first.summary).toBe(second.summary);
});

test("the request is fleet scoped, blocking for a failed stage and degrading when degraded, with bilingual suggestion and evidence",()=>{
 const failed=readyBlockerRequestV1("g1-m01",occurrence())!,degraded=readyBlockerRequestV1("g1-m01",occurrence({state:"degraded"}))!,cause=occurrence().cause;
 expect(failed.severity).toBe("blocking");expect(degraded.severity).toBe("degrading");
 expect(failed.category).toBe("tooling");expect(failed.area).toBe("fleet readiness");expect(failed.detail).toContain("Stage native / Stufe native");expect(failed.suggestion.scope).toBe("fleet");
 expect(failed.summary).toBe("Existing lease database required");expect(failed.detail!.split("\n")[0]).toBe(readyStageCauseLineV1(cause));
 expect(failed.suggestion.summary).toContain(`Fix the cause of stage native: ${cause.en}.`);expect(failed.suggestion.summary).toContain(`Die Ursache der Stufe native beheben: ${cause.de}.`);
 expect(failed.suggestion.summary).toContain("v1/origins/g1-m01/ready-log-native-failed.txt");expect(failed.suggestion.summary).toContain("runs[].cause of v1/origins/g1-m01/ready-timings.json");expect(failed.suggestion.summary).toContain("runs[].cause von v1/origins/g1-m01/ready-timings.json");
 expect(failed.evidence).toEqual(["v1/origins/g1-m01/ready-log-native-failed.txt","v1/origins/g1-m01/ready.json","v1/origins/g1-m01/ready-timings.json"]);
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

test("the same cause from different stages and logs is one blocker, a size that differs only by number is the same blocker",()=>{
 const root=mkdtempSync(join(tmpdir(),"ready-blocker-"));scratch.push(root);
 const send=(origin:string,stage:string,line:string)=>createReadyBlockerReporterV1({origin,say:()=>{},schedule:run=>run(),submit:request=>{new Blockers(root,origin).report({...request,evidence:[...request.evidence]});}})(occurrence({stage,lines:[line]}));
 const toml="The package @iarna/toml cannot be resolved because /Users/a/node_modules/@iarna/toml points to /Volumes/img/x which does not exist: the storage image behind it is not attached";
 send("g1-m20","native",toml);send("g1-m20","dependencies",toml);send("g1-m10","native",toml);send("g1-m10","dependencies",toml);
 send("g1-m12","native","The \"rust\" cache image needs 24640 MiB but the host volume has only 11087 MiB free.");
 send("g1-m12","dependencies","The \"rust\" cache image needs 24640 MiB but the host volume has only 11050 MiB free.");
 const list=new Blockers(root,"g1-m01").list({},Date.now());
 expect(list.blockers.length).toBe(2);
 expect(list.blockers.map(row=>row.origins.length).sort()).toEqual([1,2]);
 expect(list.blockers.map(row=>row.confirmations).sort()).toEqual([1,3]);
 expect(list.blockers.map(row=>row.area)).toEqual(["fleet readiness","fleet readiness"]);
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

test("a sealed fallback is one degrading fleet blocker per import fault across workers, bilingual, with the record as evidence",()=>{
 const fallback=(path:string)=>({digest:"a".repeat(64),crashes:2,exit:1,reason:`SyntaxError: Export named 'machineResolvedPathV1' not found in module '${path}/machine-state/🟦️.ts'.`,en:"English text",de:"Deutscher Text"});
 const first=readyBlockerFallbackRequestV1("g1-m06",fallback("/Users/a/repo")),second=readyBlockerFallbackRequestV1("g1-m21",fallback("/home/b/checkout"));
 expect(first).toMatchObject({severity:"degrading",category:"tooling",area:"fleet readiness",evidence:["v1/origins/g1-m06/ready.json"],suggestion:{kind:"fix",scope:"fleet"}});
 expect(first.summary).toBe(second.summary);
 expect(fingerprint(first.category,first.area,first.summary)).toBe(fingerprint(second.category,second.area,second.summary));
 expect(first.summary).toContain("runs from sealed code");expect(first.summary).toContain("<path>");
 expect(first.suggestion.summary).toContain(" / ");expect(first.suggestion.summary).toContain("Replica");
 expect(first.detail).toContain("English text");expect(first.detail).toContain("Deutscher Text");expect(first.detail).toContain("snapshot "+"a".repeat(64));
});

test("an inline JSON tail is folded to its reason, so the numbers of one commitment fault make one blocker per reason",()=>{
 const root=mkdtempSync(join(tmpdir(),"ready-blocker-"));scratch.push(root);
 const send=(origin:string,line:string)=>createReadyBlockerReporterV1({origin,say:()=>{},schedule:run=>run(),submit:request=>{new Blockers(root,origin).report({...request,evidence:[...request.evidence]});}})(occurrence({lines:[line]}));
 const apfs=(reason:string,available:number)=>`APFS host commitment would exceed free space above its reserve: {"version":1,"reason":"${reason}","availableBytes":${available},"floorBytes":24510719591,"heldBytes":8589934592,"requestedBytes":4294967296}`;
 send("g1-m11",apfs("held-commitments",32982646784));send("g1-m18",apfs("held-commitments",49261187072));send("g1-m12",apfs("insufficient-free-after-floor",30320410624));
 const list=new Blockers(root,"g1-m01").list({},Date.now());
 expect(list.blockers.map(row=>row.summary).sort()).toEqual(["Ended with exit 1 after: APFS host commitment would exceed free space above its reserve (held-commitments)","Ended with exit 1 after: APFS host commitment would exceed free space above its reserve (insufficient-free-after-floor)"]);
});

test("a source-in-flux fault is one blocker per file and error code with the severity and detail of the vectors and the Python model",()=>{
 const expected=model();
 vectors.flux.forEach((row,index)=>{
  const request=readyBlockerFluxRequestV1("g1-m01",occurrence({stage:row.stage,state:"in-flux",code:"source-in-flux",file:row.file,errorCode:row.code}),{persisting:row.persisting,...row.writer===undefined?{}:{writer:row.writer}})!;
  expect(request.summary,row.name).toBe(row.expected.summary);expect(request.severity,row.name).toBe(row.expected.severity);
  expect(request.summary,row.name).toBe(expected.flux[index]!.summary);expect(request.severity,row.name).toBe(expected.flux[index]!.severity);
  expect(fingerprint(request.category,request.area,request.summary),row.name).toBe(expected.flux[index]!.fingerprint);
  expect(request.detail!.startsWith(expected.flux[index]!.detail),row.name).toBe(true);
  expect(request.detail!.includes(row.writer??"\u0000"),row.name).toBe(row.writer!==undefined);
 });
 vectors.persistence.forEach((row,index)=>{
  expect(readyBlockerFluxPersistingV1(row.firstSeenMs,row.nowMs),row.name).toBe(row.expected);
  expect(expected.persistence[index],row.name).toBe(row.expected);
 });
 expect(readyBlockerFluxRequestV1("g1-m01",occurrence({state:"in-flux"}),{persisting:false})).toBeNull();
});

test("source-in-flux occurrences of many workers, stages and attempts fold into one friction blocker that turns blocking after the declared duration, with the last writer",async()=>{
 const root=mkdtempSync(join(tmpdir(),"flux-report-"));scratch.push(root);
 let now=1_000_000;const pending:(()=>void)[]=[],submitted:{severity:string;detail?:string}[]=[];
 const make=(origin:string)=>createReadyBlockerReporterV1({origin,say:()=>undefined,schedule:run=>{pending.push(run);},now:()=>now,
  submit:request=>{submitted.push(request);return new Blockers(root,origin).report({...request,at:now,evidence:[...request.evidence]});},
  firstSeen:print=>new Blockers(root,origin).list({},now).blockers.find(row=>row.fingerprint===print&&row.status!=="resolved")?.firstAt,
  writerOf:file=>file==="a/b.rs"?"g1-m15":undefined});
 const flush=async()=>{while(pending.length>0)pending.shift()!();await new Promise<void>(done=>setTimeout(done,20));};
 const fault=(stage:string,attempts:number)=>occurrence({stage,state:"in-flux",code:"source-in-flux",attempts,file:"a/b.rs",errorCode:"E0308",lines:["error[E0308]: mismatched types"]});
 const [one,two]=[make("g1-m01"),make("g1-m02")];
 one(fault("native",1));one(fault("native",2));one(fault("workspace",1));two(fault("native",1));await flush();
 expect(submitted.length).toBe(2);
 const store=new Blockers(root,"g1-m01"),listed=()=>store.list({},now).blockers;
 expect(listed().length).toBe(1);expect(listed()[0]!.severity).toBe("friction");expect(listed()[0]!.confirmations).toBe(1);
 now+=schema.definitions.ReportPolicy.const.inFlux.persistMilliseconds;
 one(fault("native",3));two(fault("native",2));await flush();
 const after=listed();
 expect(after.length).toBe(2);expect(after.filter(row=>row.severity==="blocking").length).toBe(1);
 const blocking=after.find(row=>row.severity==="blocking")!;
 expect(blocking.summary).toContain("a/b.rs");expect(blocking.summary).toContain("E0308");expect(blocking.detail).toContain("g1-m15");
});

test("no summary, cause line or request evidence is cut inside an emoji, so every report encodes to well-formed UTF-8",()=>{
 vectors.summaries.forEach(row=>expect(readyBlockerSummaryV1(row.line,row.code).isWellFormed(),row.name).toBe(true));
 const line=`Internal error: ${"w".repeat(199)}🚧 tail`,request=readyBlockerRequestV1("g1-m08",occurrence({lines:[line]}));
 expect(request?.summary.isWellFormed()).toBe(true);
 expect(JSON.stringify(request).includes("\\ud83d")).toBe(false);
 const cause=readyStageCauseLineV1(readyStageCauseV1({lines:[`${"w".repeat(299)}🚧 tail`],exit:1,signal:null,outcome:"stage-failed",seconds:1}));
 expect(cause.isWellFormed()).toBe(true);
 expect(cause.includes("🚧")).toBe(true);
});

test("a persisting deferred promotion is one friction blocker for every worker and stage with the summary and detail of the vectors and the Python model",()=>{
 const expected=model();
 vectors.deferred.forEach((row,index)=>{
  const request=readyBlockerDeferredRequestV1("g1-m01",occurrence({stage:row.stage,state:"deferred",code:"promotion-deferred"}));
  expect(request.summary,row.name).toBe(row.expected.summary);expect(request.severity,row.name).toBe(row.expected.severity);
  expect(request.summary,row.name).toBe(expected.deferred[index]!.summary);expect(request.severity,row.name).toBe(expected.deferred[index]!.severity);
  expect(fingerprint(request.category,request.area,request.summary),row.name).toBe(expected.deferred[index]!.fingerprint);
  expect(request.detail!.startsWith(expected.deferred[index]!.detail),row.name).toBe(true);
 });
 expect(fingerprint("tooling","fleet readiness",readyBlockerDeferredRequestV1("g1-m01",occurrence({stage:"a",state:"deferred"})).summary)).toBe(fingerprint("tooling","fleet readiness",readyBlockerDeferredRequestV1("g1-m02",occurrence({stage:"b",state:"deferred"})).summary));
});

test("degraded reports follow the vectors and the Python model: held stages file nothing, a failure files once",()=>{
 const expected=model().degraded;
 vectors.degraded.forEach((row,index)=>{
  let reported:Readonly<Record<string,number>>={};
  const filed=row.steps.map(step=>{const next=readyDegradedReportV1({...step,reported});reported=next??reported;return next!==null;});
  expect(filed,row.name).toEqual(row.filed);expect(expected[index],row.name).toEqual(row.filed);
 });
});

test("two starts of the role over one local state report a degraded failure once, a newer failure once more, and a held stage never",async()=>{
 const scratch=mkdtempSync(join(tmpdir(),"ready-degraded-report-"));
 const digest=readyDigestsV1({platform:"linux",hash:path=>path==="bun.lock"?"a".repeat(64):"b".repeat(64)});
 let state:ReadyLocalStateV1={...emptyReadyStateV1(),readyMs:1,attempts:3,stages:Object.fromEntries(digest.stages.map(stage=>[stage.name,{digest:stage.name==="native"?"old":stage.digest,doneMs:999_000}])),
  failure:{digest:digest.digest,stage:"native",stageDigest:digest.stages[0]!.digest,attempts:3,exit:1,code:"stage-failed",atMs:999_000,nextAttemptMs:9_000_000,tail:["error: broken"]}};
 const start=async(held:boolean):Promise<number>=>{
  const controller=new AbortController(),reports:ReadyBlockerOccurrenceV1[]=[];let now=1_000_000,sleeps=0;
  await runReadyV1({server:false,now:()=>now,jitter:0,cores:4,sleep:async milliseconds=>{now+=milliseconds;if(++sleeps>=4)controller.abort();},digests:async()=>digest,
   state:{read:()=>structuredClone(state),write:next=>{state=structuredClone(next);}},marker:{exists:()=>true,write:()=>{}},repoPresent:()=>true,human:()=>false,
   lease:createReadyLeaseV1({directory:scratch,owner:"one",now:()=>Date.now()}),memory:()=>({availableMegabytes:8192,ok:true}),
   run:async()=>({exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:now,peakMegabytes:1,tail:[]}),
   status:{update:()=>{}},say:()=>{},blocker:report=>{if(report.state==="degraded")reports.push(report);},
   ...held?{holds:()=>[{stage:"native",state:"held" as const,code:"held" as const,reason:"grant",en:"grant",de:"Berechtigung"}],probes:()=>({repo:null,toolchain:null,dependencies:null,workspace:null})}:{}},controller.signal);
  return reports.length;
 };
 try{
  expect(await start(true)).toBe(0);
  expect(await start(false)).toBe(1);
  expect(await start(false)).toBe(0);
  state={...state,failure:{...state.failure!,atMs:999_500}};
  expect(await start(false)).toBe(1);
 }finally{rmSync(scratch,{recursive:true,force:true});}
},600_000);
