/** 🔬️ Contract: the readiness loop writes the cause of every stage run that did not pass (failed, stalled, without output, interrupted, cancelled by the warden, adopted from a former supervisor) into its timed run of `ready-timings.json`, and only there; it ends the stage's store log with the bilingual cause line inside the `mirrorLines` budget; the blocker it files carries the same cause, so a supervisor that gives up on a stalled stage and a run that ended without output name their cause, and the same cause on two workers is one blocker fingerprint; the real port publishes the timed runs with their causes, valid against `Timings` for the first-party validator and Ajv.
 * @see ../../🔬️stage-cause/🟦️.ts
 * @see ../../📣️blocker-report/🟦️.ts
 * @see ../../🧬️schema/🔣️.json `Timings` `StageCause` */
import{afterAll,expect,test}from"bun:test";
import Ajv from"ajv";
import{existsSync,mkdtempSync,readFileSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fingerprint}from"../../../../../../../🚧️blockers/🟦️.ts";
import{storeGateV1}from"../../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"../../🧬️schema/🔣️.json"with{type:"json"};
import tree from"../../🌲️process-tree/🧬️schema/🔣️.json"with{type:"json"};
import{readyBlockerRequestV1,type ReadyBlockerOccurrenceV1}from"../../📣️blocker-report/🟦️.ts";
import{readyStageCauseLineV1}from"../../🔬️stage-cause/🟦️.ts";
import{READY_POLICY_V1 as P,createReadyLeaseV1,createReadyPortsV1,emptyReadyStateV1,readyDigestsV1,runReadyV1,type ReadyLocalStateV1,type ReadyPortsV1,type ReadyRunResultV1,type ReadyTimingV1}from"../../🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const temp=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`ready-cause-${label}-`));scratch.push(path);return path;};
const RECEIPT=["[green] installing the green generation da7d9cb571f6 of darwin-arm64 (source a71f94f120f3) instead of compiling the live tree","[DATA] Fault detail / Fehlerdetail 3acdec74 [{\"name\":\"Error\",\"message\":\"Verified native release receipt required / Verifizierter nativer Release-Nachweis erforderlich\",\"stack\":[\"at observeReleasePairV1 (x)\"]}]","Internal error: Verified native release receipt required / Verifizierter nativer Release-Nachweis erforderlich (reference 3acdec74)","repository:command failed with exit code 1"];
const WAITS=["Waiting for the repo install, 600 s elapsed (Ctrl-C cancels). / Warte auf die repo-Installation, 600 s vergangen (Strg-C bricht ab).","The repo install was cancelled. / Die Installation von repo wurde abgebrochen."];
const STALLS=tree.definitions.Policy.const.stallRestartMaximum+1;
type WorldV1=Readonly<{ports:ReadyPortsV1;timings:ReadyTimingV1[];blockers:ReadyBlockerOccurrenceV1[];mirrors:Map<string,string[]>;signal:AbortSignal}>;
const world=(pid:number,result:(stage:string,now:number)=>Partial<ReadyRunResultV1>|undefined,enough:(w:Readonly<{runs:number;blockers:number;marker:boolean}>)=>boolean=w=>w.runs>=2||w.marker,timing?:(run:ReadyTimingV1)=>void):WorldV1=>{
 let state:ReadyLocalStateV1=emptyReadyStateV1(),now=1_000_000,runs=0,started=0,marker=false;
 const controller=new AbortController(),timings:ReadyTimingV1[]=[],blockers:ReadyBlockerOccurrenceV1[]=[],mirrors=new Map<string,string[]>();
 const digest=readyDigestsV1({platform:"linux",hash:()=>"b".repeat(64)});
 const ports:ReadyPortsV1={
  server:false,now:()=>now,jitter:0,cores:4,
  sleep:async milliseconds=>{now+=milliseconds;await new Promise<void>(done=>setTimeout(done,1));if(enough({runs,blockers:blockers.length,marker}))controller.abort();},
  digests:async()=>digest,
  state:{read:()=>structuredClone(state),write:next=>{state=structuredClone(next);}},
  marker:{exists:()=>marker,write:()=>{marker=true;}},
  repoPresent:()=>true,human:()=>false,
  lease:createReadyLeaseV1({directory:temp(`lease-${pid}`),owner:`w${pid}`,now:()=>Date.now()}),
  memory:()=>({availableMegabytes:8192,ok:true}),
  run:async stage=>{if(++started>60)controller.abort();await new Promise<void>(done=>setTimeout(done,1));const at=now;now+=612_000;const over=result(stage.name,at);if(over!==undefined)runs++;return{exit:0,timedOut:false,spawnFailed:false,cancelled:false,stalled:false,detached:false,startedMs:at,peakMegabytes:50,tail:[],...over};},
  status:{update:()=>{}},say:()=>{},
  mirror:(stage,lines)=>{mirrors.set(stage,[...lines]);},
  blocker:occurrence=>{blockers.push(occurrence);},
  timing:run=>{timings.push(run);timing?.(run);},
 };
 return{ports,timings,blockers,mirrors,signal:controller.signal};
};
const failing=(pid:number,stage="native")=>world(pid,name=>name===stage?{exit:1,tail:RECEIPT.slice(-2),failure:[`stage ${stage} (process ${pid}) started 2026-12-20T22:07:37.063Z and watched by supervisor ${pid-1} / Stufe ${stage} (Prozess ${pid}) gestartet`,...RECEIPT]}:undefined);
const stalling=(pid:number,timing?:(run:ReadyTimingV1)=>void)=>world(pid,name=>name==="native"?{exit:130,stalled:true,sender:"supervisor",stopBy:{supervisor:1271,reason:"stall",atMs:1},tail:WAITS,failure:["stage native (process 35266) started 2026-12-21T00:52:22.026Z and watched by supervisor 1271 / Stufe native",...WAITS]}:undefined,w=>w.blockers>0||w.runs>STALLS+1,timing);
const silent=(pid:number,timing?:(run:ReadyTimingV1)=>void)=>world(pid,name=>name==="native"?{exit:1,tail:[],failure:[]}:undefined,undefined,timing);
const failed=(w:WorldV1)=>w.timings.filter(run=>run.outcome!=="ok");

test("a failed stage writes its cause into its timed run, ends its store log with the cause line and files the blocker with the cause as its summary",async()=>{
 const w=failing(79079);
 await runReadyV1(w.ports,w.signal);
 const run=failed(w).find(row=>row.stage==="native")!;
 expect(run.outcome).toBe("stage-failed");expect(run.seconds).toBe(612);
 expect(run.cause).toMatchObject({kind:"error",firstError:"Verified native release receipt required",exitCode:1,stoppedBy:null});
 expect(w.mirrors.get("native-failed")!.at(-1)).toBe(readyStageCauseLineV1(run.cause!));
 expect(w.mirrors.get("native")!.at(-2)).toBe(readyStageCauseLineV1(run.cause!));
 const occurrence=w.blockers.find(row=>row.stage==="native"&&row.state==="failed")!;
 expect(occurrence.cause).toEqual(run.cause!);
 const request=readyBlockerRequestV1("g1-m16",occurrence)!;
 expect(request.summary).toBe("Verified native release receipt required");
 expect(request.suggestion.summary).toContain("Verified native release receipt required (exit 1)");
 expect(request.evidence).toContain("v1/origins/g1-m16/ready-timings.json");
});

test("the same cause on two workers, other pids and supervisors, is one blocker fingerprint",async()=>{
 const one=failing(79079),two=failing(4242);
 await runReadyV1(one.ports,one.signal);await runReadyV1(two.ports,two.signal);
 const print=(w:WorldV1,origin:string)=>{const request=readyBlockerRequestV1(origin,w.blockers.find(row=>row.state==="failed")!)!;return fingerprint(request.category,request.area,request.summary);};
 expect(print(one,"g1-m16")).toBe(print(two,"g1-m13"));
});

test("every stop of a stage the supervisor stopped while it only waited carries the supervisor and the wait in its timed run, the stalled log ends with the cause line, and the blocker of the stage the supervisor gave up on carries the same cause",async()=>{
 const w=stalling(35266);
 await runReadyV1(w.ports,w.signal);
 const stops=failed(w).filter(row=>row.stage==="native");
 expect(stops.length).toBe(STALLS);
 for(const run of stops){
  expect(run.outcome).toBe("stalled");
  expect(run.cause).toMatchObject({kind:"stalled",stoppedBy:"supervisor",firstError:null,exitCode:130,summary:"Stopped by the supervisor while waiting: Waiting for the repo install"});
  expect(run.cause!.en).toBe("stopped by supervisor after 612 s while waiting: Waiting for the repo install, 600 s elapsed (Ctrl-C cancels).");
  expect(run.cause!.de).toStartWith("vom Aufseher nach 612 s gestoppt beim Warten:");
 }
 expect(w.mirrors.get("native-stalled")!.at(-1)).toBe(readyStageCauseLineV1(stops[0]!.cause!));
 const occurrence=w.blockers.find(row=>row.stage==="native")!;
 expect(occurrence.code).toBe("stage-stall-exhausted");expect(occurrence.cause).toEqual(stops.at(-1)!.cause!);
 const request=readyBlockerRequestV1("g1-m16",occurrence)!;
 expect(request.summary).toBe("Stopped by the supervisor while waiting: Waiting for the repo install");
 expect(request.detail!.split("\n")[0]).toBe(readyStageCauseLineV1(occurrence.cause));
});

test("a run that ended without any output carries no output and its exit in its timed run, its store log and its blocker",async()=>{
 const w=silent(5150);
 await runReadyV1(w.ports,w.signal);
 const run=failed(w).find(row=>row.stage==="native")!;
 expect(run.outcome).toBe("stage-failed");
 expect(run.cause).toEqual({kind:"no-output",firstError:null,exitCode:1,signal:null,stoppedBy:null,summary:"No output; exit 1",en:"no output; exit 1",de:"keine Ausgabe; Exit 1"});
 expect(w.mirrors.get("native-failed")).toEqual(["Cause: no output; exit 1 / Ursache: keine Ausgabe; Exit 1"]);
 const occurrence=w.blockers.find(row=>row.stage==="native")!;
 expect(occurrence.cause).toEqual(run.cause!);
 expect(readyBlockerRequestV1("g1-m17",occurrence)!.summary).toBe("No output; exit 1");
});

test("a warden cancel writes the warden as the stopper into its timed run and the blocker of the cancelled stage names it",async()=>{
 const w=world(4711,name=>name==="native"?{exit:null,signal:"SIGTERM",wardenCancel:{reason:"danger",kind:"stage",pid:4711,megabytes:71},sender:"warden",tail:["[script] build:neutral-child · Running the neutral build child"]}:undefined);
 await runReadyV1(w.ports,w.signal);
 const run=failed(w).find(row=>row.stage==="native")!;
 expect(run.outcome).toBe("interrupted");
 expect(run.cause).toMatchObject({kind:"warden",stoppedBy:"warden",signal:"SIGTERM"});
 expect(run.cause!.en).toContain("host warden (danger, 71 MB) after 612 s");
 const occurrence=w.blockers.find(row=>row.stage==="native")!;
 expect(occurrence.code).toBe("memory-cancelled");expect(readyBlockerRequestV1("g1-m12",occurrence)!.summary).toStartWith("Stopped by the host warden (danger)");
});

test("a stage adopted from a former supervisor that failed carries its cause in its own timed run",async()=>{
 const w=world(6006,name=>name==="native"?{stage:"tools",exit:1,tail:["error: tools refused the pinned bun"]}:undefined);
 await runReadyV1(w.ports,w.signal);
 const adopted=w.timings.filter(row=>row.stage==="tools");
 expect(adopted.length).toBeGreaterThan(0);
 for(const run of adopted){expect(run.outcome).toBe("stage-failed");expect(run.cause).toMatchObject({kind:"error",firstError:"error: tools refused the pinned bun",exitCode:1});}
});

test("a passing stage records no cause",async()=>{
 const w=world(1,()=>({exit:0}));
 await runReadyV1(w.ports,w.signal);
 expect(w.timings.length).toBeGreaterThan(0);expect(w.timings.every(run=>run.outcome==="ok"&&run.cause===undefined)).toBe(true);
});

test("a failure log longer than its budget keeps exactly mirrorLines lines, the cause line and the reason line last",async()=>{
 const lines=Array.from({length:P.mirrorLines*2},(_,index)=>`line ${index}`);
 const w=world(7007,name=>name==="native"?{exit:1,tail:lines.slice(-20),failure:lines}:undefined);
 await runReadyV1(w.ports,w.signal);
 const cause=readyStageCauseLineV1(failed(w).find(row=>row.stage==="native")!.cause!);
 const log=w.mirrors.get("native-failed")!,live=w.mirrors.get("native")!;
 expect(log.length).toBe(P.mirrorLines);expect(live.length).toBe(P.mirrorLines);
 expect(log.at(-1)).toBe(cause);expect(live.at(-2)).toBe(cause);expect(live.at(-1)).toContain("stage native failed");
 expect(log[0]).toBe("line 0");expect(log.at(-2)).toBe(`line ${P.mirrorLines*2-1}`);
});

test("the real port publishes the timed runs of a supervisor stop and of a run without output with their causes in ready-timings.json, valid against Timings for the first-party validator and Ajv, and no ready-causes.json",async()=>{
 const store=temp("store"),root=temp("root"),real=await createReadyPortsV1({root,environment:{SEMIO_FLEET_STORE_ROOT:store},origin:"g1-m98",group:"g1",say:()=>undefined});
 await storeGateV1.settle(store);
 const a=stalling(35266,run=>real.timing!(run));await runReadyV1(a.ports,a.signal);
 const b=silent(5150,run=>real.timing!(run));await runReadyV1(b.ports,b.signal);
 const folder=join(store,"v1","origins","g1-m98"),doc=JSON.parse(readFileSync(join(folder,P.timingsName),"utf8")) as {runs:ReadyTimingV1[]};
 expect(validateJsonSchemaSubset(schema.definitions.Timings,doc,schema)).toEqual([]);
 expect(new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/Timings"})(doc)).toBe(true);
 const kinds=doc.runs.filter(run=>run.cause!==undefined).map(run=>[run.outcome,run.cause!.kind,run.cause!.stoppedBy]);
 expect(kinds).toContainEqual(["stalled","stalled","supervisor"]);expect(kinds).toContainEqual(["stage-failed","no-output",null]);
 expect(doc.runs.filter(run=>run.outcome==="ok").every(run=>run.cause===undefined)).toBe(true);
 expect(existsSync(join(folder,"ready-causes.json"))).toBe(false);
});
