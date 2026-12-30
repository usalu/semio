# Group 2: changed since the text accepted on 28 December, 06:55

14 files. Plain `diff` output, not the renderer of parts 1 to 5 (that one shows two lines of `landChainUnionV1` in the wrong order in part 1; the stage's text is right).

1. **Rebase on live of 19:49.** Two files had moved; both sides are kept: `checkout-test/client` (live's `waitingMilliseconds`) and `stage-run` (live moved `stageOverlayLockV1` to `retention`).
2. **Who judged a merged text** (`🧑‍⚖️judged`): in the last lines, the JSON result and `landings.md`. The unjudged ones stand first and name `--hold`. Only a gate that passed and whose recorded inputs name the file counts: the type check for scripts, the Rust gate for `.rs`, and green tests that import or name the file. Not counted, although they may have read it: folders beside a test, computed paths, the suite law. So "nothing judged" can appear too often, not too rarely.
3. **`green` in a gate's row:** the test files that really ran green. A red that live has too, a file without an answer and one no worker took are not in it.
4. **End-to-end run** (`🧪️tests/🎬️end-to-end`): the real command as its own process, cases a to f; Ctrl-C both in the checks and between two written files.
5. A type error in the test `🤝️beside` (live's policy had gained a field).

## 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts

```diff
--- accepted
+++ now
@@ -115,5 +115,5 @@
     try{
      if(!placement.signal.aborted)submitted=true;
-     execution=await (ports.execute??executeOffloadV1)({deadlineMilliseconds:seconds*1000+waitMs,executeMilliseconds:offloadExecuteBudgetMillisecondsV1(seconds)+waitMs,...queued?{queueMilliseconds:waitMs}:{},endpoint,token:executionToken,...(workspace===undefined||executionToken!==undefined?{}:{sign:(method:string,body:string)=>fleetHeadersV1(workspace,"submit","execution","POST",`http://x/${method}`,body)}),instance,action:built.digest,signal:placement.signal,onStage:stage=>{if(stage==="EXECUTING"){executing=true;begin();}else if(stage==="QUEUED"&&executing){executing=false;if(!queued&&++requeues>policy.wait.maximumRequeues){bounced=true;abortPlacement();}}input.onStage?.(stage);},repair:(missing,signal)=>built.repair(missing,signal)});
+     execution=await (ports.execute??executeOffloadV1)({deadlineMilliseconds:seconds*1000+waitMs,executeMilliseconds:offloadExecuteBudgetMillisecondsV1(seconds)+waitMs,...queued?{queueMilliseconds:waitMs,waitingMilliseconds:waitMs}:{},endpoint,token:executionToken,...(workspace===undefined||executionToken!==undefined?{}:{sign:(method:string,body:string)=>fleetHeadersV1(workspace,"submit","execution","POST",`http://x/${method}`,body)}),instance,action:built.digest,signal:placement.signal,onStage:stage=>{if(stage==="EXECUTING"){executing=true;begin();}else if(stage==="QUEUED"&&executing){executing=false;if(!queued&&++requeues>policy.wait.maximumRequeues){bounced=true;abortPlacement();}}input.onStage?.(stage);},repair:(missing,signal)=>built.repair(missing,signal)});
     }catch(error){if(!bounced)throw error;}finally{cancelled.removeEventListener("abort",abortPlacement);void built.release();await following.current?.stop();}
     if(bounced&&!cancelled.aborted)return local("no-idle-machine",checkoutTestBothV1("detail.bounced",{count:requeues}));
```

## 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/⌨️command/🟦️.ts

```diff
--- accepted
+++ now
@@ -17,4 +17,5 @@
 import {landTypecheckBaselineV1} from "../📒️baseline/🔬️typecheck/🟦️.ts";
 import {landReleaseV1} from "../✋️hold/🟦️.ts";
+import {landHasJudgeV1,landMergedLinesV1} from "../🧑‍⚖️judged/🟦️.ts";
 import {landBrakeV1} from "../🧯️brake/🟦️.ts";
 import {landNativeBuiltV1,landNativeNoticeV1,landNativeViewV1} from "../🧬️native/🟦️.ts";
@@ -62,9 +63,10 @@
 }
 
-/** 🧾️ The last lines of a landing: what it landed on unseen, and every merged file with the time of live's other change and the landing it came from. */
+/** 🧾️ The last lines of a landing: first every merged file nothing judged, then what it landed on unseen, then the other merged files with what judged them; each with the time of live's other change and the landing it came from. */
 export function landAfterLinesV1(result:LandResultV1,language:LandLanguageV1):string[]{
  if(result.status!=="landed")return [];
  const text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(language,key,values),drifted=result.drifted;
- return [...drifted?[text("totals.drifted",{count:drifted.count,paths:drifted.paths.join(", ")+(drifted.count>drifted.paths.length?", …":"")})]:[],...(result.merged??[]).map(row=>text("totals.merged",{path:row.path,time:row.at,from:row.from??text("merged.unknown")}))];
+ const lines=landMergedLinesV1(result.merged??[],language),unjudged=(result.merged??[]).filter(row=>!landHasJudgeV1(row.judged)).length;
+ return [...lines.slice(0,unjudged),...drifted?[text("totals.drifted",{count:drifted.count,paths:drifted.paths.join(", ")+(drifted.count>drifted.paths.length?", …":"")})]:[],...lines.slice(unjudged)];
 }
 
```

## 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts

```diff
--- accepted
+++ now
@@ -1,4 +1,5 @@
 import {landAffectedLimitV1,landHubTestsV1,landTestPlanV1,landWriteOmittedV1} from "../🧮️test-parts/🟦️.ts";
-import {preparePersistentPhysicalLockV1} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
+import {stageOverlayLockV1} from "./🧹️retention/🟦️.ts";
+export {stageOverlayLockV1} from "./🧹️retention/🟦️.ts";
 import {createHash} from "node:crypto";
 import {constants,copyFileSync,existsSync,lstatSync,mkdirSync,realpathSync,renameSync,rmSync,statSync,unlinkSync,writeFileSync} from "node:fs";
@@ -51,13 +52,5 @@
 }
 
-/** 🔒️ Holds the writer of one overlay until release or process exit. */
-export function stageOverlayLockV1(overlay:string):()=>void{
- const writer=preparePersistentPhysicalLockV1(overlay+STAGE_RUN_PROTOCOL_V1.writerLockSuffix);
- try{
-  if(!writer.tryLock("exclusive"))throw refuseStageRunV1("refused","overlay.busy",{overlay});
-  writer.verify();
-  return writer.close;
- }catch(error){writer.close();throw error;}
-}
+
 
 /** 🪞️ Mirrors the live folder `source` as a real folder `target`, in place and incrementally (see `stageSyncTreeV1`): a member named in `skip` (dependencies, build output, the repository) is linked to the live one, because such a folder is read-only for tests and a copy of it would cost more than it protects. No folder of the mirror is a link to a folder with sources, so a child process that resolves a sibling path stays inside the overlay. */
```

## 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/📖️texts/🔣️.json

```diff
--- accepted
+++ now
@@ -311,6 +311,12 @@
       "de": "Keine Live-Datei, von der die Prüfungen abhängen, hat sich geändert; die früheren Urteile gelten"
     },
-    "recheck.kept-report": {"en": "Not repeated after {count} changed file(s): {kept}", "de": "Nach {count} geänderten Datei(en) nicht wiederholt: {kept}"},
-    "recheck.shadow": {"en": "The checks {id} did not repeat now run once on workers in the background for comparison", "de": "Die bei {id} nicht wiederholten Prüfungen laufen jetzt zum Vergleich einmal im Hintergrund auf Workern"},
+    "recheck.kept-report": {
+      "en": "Not repeated after {count} changed file(s): {kept}",
+      "de": "Nach {count} geänderten Datei(en) nicht wiederholt: {kept}"
+    },
+    "recheck.shadow": {
+      "en": "The checks {id} did not repeat now run once on workers in the background for comparison",
+      "de": "Die bei {id} nicht wiederholten Prüfungen laufen jetzt zum Vergleich einmal im Hintergrund auf Workern"
+    },
     "recheck.scoped": {
       "en": "{count} live file(s) the checks depend on changed; checking again: {gates}",
@@ -578,10 +584,26 @@
     },
     "totals.merged": {
-      "en": "Merged: {path} (the other change on live: {time}, from {from})",
-      "de": "Zusammengeführt: {path} (die andere Änderung auf Live: {time}, aus {from})"
+      "en": "Merged: {path} (the other change on live: {time}, from {from}); judged by {by}",
+      "de": "Zusammengeführt: {path} (die andere Änderung auf Live: {time}, aus {from}); geprüft durch {by}"
+    },
+    "totals.merged-unjudged": {
+      "en": "NOTHING JUDGED THIS MERGED TEXT: {path} (the other change on live: {time}, from {from}). Read it now; next time use --hold to read it before it is live",
+      "de": "NICHTS HAT DIESEN ZUSAMMENGEFÜHRTEN TEXT GEPRÜFT: {path} (die andere Änderung auf Live: {time}, aus {from}). Jetzt lesen; nächstes Mal mit --hold lesen, bevor er live ist"
     },
     "merged.unknown": {
       "en": "unknown",
       "de": "unbekannt"
+    },
+    "merged.types": {
+      "en": "the type check",
+      "de": "die Typprüfung"
+    },
+    "merged.rust": {
+      "en": "the Rust gate",
+      "de": "die Rust-Prüfung"
+    },
+    "merged.tests": {
+      "en": "{count} green test file(s): {files}",
+      "de": "{count} grüne Testdatei(en): {files}"
     },
     "taken-back.help": {
```

## 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts

```diff
--- accepted
+++ now
@@ -54,5 +54,5 @@
 export type LandGateCauseV1="capacity"|"baseline"|"fleet"|"host";
 /** 🧾️ The verdict of one check. */
-export type LandGateRowV1=Readonly<{id:LandGateIdV1;status:"passed"|"failed"|"skipped"|"unverified";verdict?:LandGateVerdictV1;cause?:LandGateCauseV1;seconds:number;detail:readonly string[];notVerified?:readonly string[];unjudged?:readonly string[];ran?:LandRanV1;reason?:"capacity"|"too-large"|"baseline";blame?:readonly string[];unsteady?:readonly string[];omitted?:LandOmittedV1;unplaced?:LandOmittedV1}>;
+export type LandGateRowV1=Readonly<{id:LandGateIdV1;status:"passed"|"failed"|"skipped"|"unverified";verdict?:LandGateVerdictV1;cause?:LandGateCauseV1;seconds:number;detail:readonly string[];notVerified?:readonly string[];unjudged?:readonly string[];ran?:LandRanV1;reason?:"capacity"|"too-large"|"baseline";blame?:readonly string[];unsteady?:readonly string[];green?:readonly string[];omitted?:LandOmittedV1;unplaced?:LandOmittedV1}>;
 /** 🧺️ Affected tests a gate did not run, because the selection is above its limit (`omitted`) or no worker took them and this machine runs no more (`unplaced`): how many, and the file that lists them. */
 export type LandOmittedV1=Readonly<{count:number;list:string}>;
@@ -372,5 +372,9 @@
  const halt=new AbortController(),gateSignal=ports.signal===undefined?halt.signal:AbortSignal.any([ports.signal,halt.signal]),ending:LandGateIdV1[]=[],unrun:LandGateIdV1[]=[];
  const halted=(error:unknown):undefined=>{if(halt.signal.aborted&&!ports.signal?.aborted)return undefined;throw error;};
- const judge=async(outcome:LandTestOutcomeV1&Readonly<{unverified?:boolean}>,repeats:boolean):Promise<LandTestOutcomeV1&Readonly<{unverified?:boolean}>>=>{
+ const judge=async(outcome:LandTestOutcomeV1&Readonly<{unverified?:boolean}>,repeats:boolean):Promise<LandTestOutcomeV1&Readonly<{unverified?:boolean;open:readonly string[]}>>=>{
+  const judged=await judgeOnce(outcome,repeats),steady=new Set(judged.unsteady??[]);
+  return {...judged,open:[...(outcome.failures??[]).map(row=>row.file).filter(file=>!steady.has(file)),...(outcome.notVerified??[]).map(row=>row.file),...(outcome.expired??[]).map(row=>row.file)]};
+ };
+ const judgeOnce=async(outcome:LandTestOutcomeV1&Readonly<{unverified?:boolean}>,repeats:boolean):Promise<LandTestOutcomeV1&Readonly<{unverified?:boolean}>>=>{
   const laws=ports.deferred===undefined?[]:landLiveLawsV1((outcome.notVerified??[]).filter(row=>!row.fault).map(row=>row.file),readTestFilePolicyV1()).filter(file=>existsSync(join(input.root,file)));
   for(const file of laws)ports.deferred!.push(file);
@@ -394,5 +398,5 @@
  };
  const unverified=(error:unknown):boolean=>(error as {code?:string})?.code==="timeout"||landCompilerAbortedV1(error,ports.signal?.aborted===true);
- const timed=async(id:LandGateIdV1,skip:LandTextKeyV1|undefined,work:()=>Promise<{passed:boolean;lines:readonly string[];skipped?:boolean;omitted?:LandOmittedV1;unplaced?:LandOmittedV1;kept?:readonly string[];unverified?:boolean;liveRed?:boolean;unjudged?:readonly string[];reason?:"capacity"|"too-large"|"baseline";notVerified?:readonly LandNotVerifiedV1[];ran?:LandRanV1;seconds?:number;blame?:readonly string[];unsteady?:readonly string[]}>,key:string=id):Promise<void>=>{
+ const timed=async(id:LandGateIdV1,skip:LandTextKeyV1|undefined,work:()=>Promise<{passed:boolean;green?:readonly string[];lines:readonly string[];skipped?:boolean;omitted?:LandOmittedV1;unplaced?:LandOmittedV1;kept?:readonly string[];unverified?:boolean;liveRed?:boolean;unjudged?:readonly string[];reason?:"capacity"|"too-large"|"baseline";notVerified?:readonly LandNotVerifiedV1[];ran?:LandRanV1;seconds?:number;blame?:readonly string[];unsteady?:readonly string[]}>,key:string=id):Promise<void>=>{
   if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");
   if(skip!==undefined){rows.push({id,status:"skipped",seconds:0,detail:[text(skip)]});notice(text("gate.skipped",{gate:id,reason:text(skip)}));return;}
@@ -406,5 +410,5 @@
   if(halt.signal.aborted){notRun("skip.not-run",0,[]);return;}
   notice(text("progress.gate",{gate:id}));
-  const begin=now();let thrown=false,outcome:{passed:boolean;lines:readonly string[];skipped?:boolean;omitted?:LandOmittedV1;unplaced?:LandOmittedV1;kept?:readonly string[];unverified?:boolean;liveRed?:boolean;unjudged?:readonly string[];reason?:"capacity"|"too-large"|"baseline";notVerified?:readonly LandNotVerifiedV1[];ran?:LandRanV1;seconds?:number;blame?:readonly string[];unsteady?:readonly string[]};
+  const begin=now();let thrown=false,outcome:{passed:boolean;green?:readonly string[];lines:readonly string[];skipped?:boolean;omitted?:LandOmittedV1;unplaced?:LandOmittedV1;kept?:readonly string[];unverified?:boolean;liveRed?:boolean;unjudged?:readonly string[];reason?:"capacity"|"too-large"|"baseline";notVerified?:readonly LandNotVerifiedV1[];ran?:LandRanV1;seconds?:number;blame?:readonly string[];unsteady?:readonly string[]};
   try{outcome=await work();}catch(error){if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");if(staleImplementationOfV1(error)!==undefined)throw error;thrown=true;outcome={passed:false,lines:[String((error as Error).message??error)]};}
   const seconds=Math.max(Math.round((now()-begin)/10)/100,outcome.seconds??0),files=outcome.notVerified?.map(row=>row.file)??[];
@@ -412,5 +416,6 @@
   if(outcome.skipped){rows.push({id,status:"skipped",seconds,detail:cut(outcome.lines)});notice(text("gate.skipped",{gate:id,reason:outcome.lines[0]??""}));return;}
   const open=outcome.unverified===true&&outcome.reason!=="too-large",cause:LandGateCauseV1=outcome.reason==="capacity"?"capacity":outcome.reason==="baseline"?"baseline":outcome.ran?.kind==="local"&&(outcome.ran.detail==="infrastructure"||outcome.ran.detail===FLEET_STORE_FULL_REASON_V1||outcome.ran.detail===LAND_FLEET_CIRCUIT_REASON_V1)?"fleet":"host";
-  rows.push({id,status:outcome.unverified?"unverified":outcome.passed?"passed":"failed",verdict:open?"unverified":outcome.unverified||!outcome.passed?"caused":outcome.liveRed===true?"live-red":"passed",...open?{cause}:{},seconds,...outcome.unjudged?.length?{unjudged:outcome.unjudged}:{},detail:[...cut(outcome.lines),...outcome.kept??[]],...files.length?{notVerified:files}:{},...outcome.unsteady?.length?{unsteady:outcome.unsteady}:{},...outcome.ran?{ran:outcome.ran}:{},...outcome.omitted?{omitted:outcome.omitted}:{},...outcome.unplaced?{unplaced:outcome.unplaced}:{},...outcome.unverified&&outcome.reason!==undefined?{reason:outcome.reason}:{},...!outcome.unverified&&!outcome.passed&&outcome.blame?.length?{blame:[...new Set(outcome.blame)].sort()}:{}});
+  const green=[...outcome.green??[],...id==="tests"&&input.scope!==undefined?(before?.green??[]).filter(file=>!input.scope!.stale.has("test:"+file)):[]];
+  rows.push({id,status:outcome.unverified?"unverified":outcome.passed?"passed":"failed",verdict:open?"unverified":outcome.unverified||!outcome.passed?"caused":outcome.liveRed===true?"live-red":"passed",...open?{cause}:{},seconds,...outcome.unjudged?.length?{unjudged:outcome.unjudged}:{},detail:[...cut(outcome.lines),...outcome.kept??[]],...files.length?{notVerified:files}:{},...outcome.unsteady?.length?{unsteady:outcome.unsteady}:{},...green.length?{green:[...new Set(green)].sort()}:{},...outcome.ran?{ran:outcome.ran}:{},...outcome.omitted?{omitted:outcome.omitted}:{},...outcome.unplaced?{unplaced:outcome.unplaced}:{},...outcome.unverified&&outcome.reason!==undefined?{reason:outcome.reason}:{},...!outcome.unverified&&!outcome.passed&&outcome.blame?.length?{blame:[...new Set(outcome.blame)].sort()}:{}});
   const row=rows[rows.length-1]!;
   if(ports.failFast===true&&row.status==="failed")stop.abort();
@@ -539,6 +544,6 @@
  type Judged=LandTestOutcomeV1&Readonly<{unverified?:boolean}>;
  /** 🧩️ Asks the fleet for every part at once and judges each as it answers: what no worker takes runs here, one file at a time and only what `landHubTestsV1` allows. A certain red ends the other parts, a part that did not run leaves the gate unverified, and what was not run is named by why. */
- const testParts=async():Promise<Judged&Readonly<{kept?:readonly string[];omitted?:LandOmittedV1;unplaced?:LandOmittedV1}>>=>{
-  const judged:Judged[]=[],unplaced:string[]=[],begin=now(),total=testsGate.paths.length;
+ const testParts=async():Promise<Judged&Readonly<{green:readonly string[];kept?:readonly string[];omitted?:LandOmittedV1;unplaced?:LandOmittedV1}>>=>{
+  const judged:Judged[]=[],unplaced:string[]=[],green:string[]=[],begin=now(),total=testsGate.paths.length;
   const waiting=new Map(pendingParts.map((pending,at)=>[at,pending.then(answer=>({at,answer}))]));
   if(parts.length>1)for(const [at,paths] of parts.entries())notice(text("tests.part",{part:at+1,parts:parts.length,files:paths.length}));
@@ -552,4 +557,5 @@
    });
    const part=await inTurn(()=>judge(outcome,true));judged.push(part);done+=parts[at]!.length;ran++;
+   if(part.passed)green.push(...parts[at]!.filter(file=>!part.open.includes(file)&&!unplaced.includes(file)));
    if(parts.length>1){
     finished=text("tests.progress",{done:ran,parts:parts.length,files:done,total});
@@ -567,5 +573,5 @@
   const whole:Judged={passed:red.length===0&&open.length===0,lines,...red.length===0&&open.length>0?{unverified:true,...open[0]!.reason===undefined?{}:{reason:open[0]!.reason}}:{},...judged.some(part=>part.liveRed)?{liveRed:true}:{},...blame.length?{blame}:{},...notVerified.length?{notVerified}:{},...unsteady.length?{unsteady}:{},...where===undefined?{}:{ran:where},seconds:judged.reduce((sum,part)=>sum+(part.seconds??0),0)};
   const verdict:Judged=unselected===undefined||!whole.passed&&!whole.unverified?whole:{...whole,passed:false,unverified:true,lines:[unselected,...whole.lines]};
-  return {...verdict,...kept.length?{kept}:{},...omitted===undefined?{}:{omitted},...absent===undefined?{}:{unplaced:absent}};
+  return {...verdict,green,...kept.length?{kept}:{},...omitted===undefined?{}:{omitted},...absent===undefined?{}:{unplaced:absent}};
  };
  const slow:readonly Readonly<{id:LandGateIdV1;busy:()=>boolean;run:()=>Promise<void>}>[]=[
```

## 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧑‍⚖️judged/🟦️.ts (new)

```diff
--- accepted
+++ now
@@ -0,0 +1,35 @@
+/** 🧑‍⚖️ Who judged a merged text: only what the gates of the landing are known to have read counts, a test that ran without a known connection to the file does not.
+ * @see ../🔁️recheck/🟦️.ts `landGateInputsV1` @see ../🔬️gates/🟦️.ts `LandGateRowV1` @see ./🧪️tests/🔣️.json */
+import type {LandMergedV1} from "../🟦️.ts";
+import type {LandSnapshotV1} from "../🔁️recheck/🟦️.ts";
+import {landTextV1,type LandLanguageV1} from "../📖️texts/🟦️.ts";
+
+/** ⚖️ What judged one file: the type check, the Rust gate, and the green test files whose import closure or named reads hold it. */
+export type LandJudgesV1=Readonly<{types:boolean;rust:boolean;tests:readonly string[]}>;
+/** 🧾️ One merged file of a landing with what judged its merged text. */
+export type LandJudgedMergeV1=LandMergedV1&Readonly<{judged:LandJudgesV1}>;
+
+const SCRIPT=/\.(?:ts|tsx|mts|cts|mjs|cjs|js)$/u,NAMED=3;
+
+/** 🧑‍⚖️ What judged `path` in the run a snapshot describes. A gate counts when it passed and its recorded inputs name the file; the globs of a test (the folders beside it) are a guess about its reads and do not count, those of the Rust gate are the folders it compiles. */
+export function landJudgesV1(path:string,snapshot:Pick<LandSnapshotV1,"inputs"|"rows">|undefined):LandJudgesV1{
+ const passed=(id:string)=>snapshot?.rows.find(row=>row.id===id&&row.status==="passed"),names=(key:string):boolean=>snapshot?.inputs[key]?.includes(path)===true;
+ const green=[...passed("tests")?.green??[]].filter(file=>names("test:"+file));
+ return Object.freeze({types:SCRIPT.test(path)&&passed("typecheck")!==undefined&&names("typecheck"),rust:path.endsWith(".rs")&&passed("rust")!==undefined&&(snapshot!.inputs.rust??[]).some(input=>input!=="*"&&input!=="**"&&(input===path||input.includes("*")&&new Bun.Glob(input).match(path))),tests:Object.freeze([...new Set(green)].sort())});
+}
+
+/** 🧾️ The merged files with their judges, those nothing judged first. */
+export function landJudgedV1(merged:readonly LandMergedV1[],snapshot:Pick<LandSnapshotV1,"inputs"|"rows">|undefined):readonly LandJudgedMergeV1[]{
+ return Object.freeze(merged.map(row=>({...row,judged:landJudgesV1(row.path,snapshot)})).sort((left,right)=>Number(landHasJudgeV1(left.judged))-Number(landHasJudgeV1(right.judged))));
+}
+
+/** ❔️ Whether anything judged the file. */
+export const landHasJudgeV1=(judged:LandJudgesV1):boolean=>judged.types||judged.rust||judged.tests.length>0;
+
+/** 🗣️ One line per merged file: the ones nothing judged first, with the way to read them before they are live. */
+export const landMergedLinesV1=(merged:readonly LandJudgedMergeV1[],language:LandLanguageV1):readonly string[]=>merged.map(({path,at,from,judged})=>{
+ const source={path,time:at,from:from??landTextV1(language,"merged.unknown")};
+ if(!landHasJudgeV1(judged))return landTextV1(language,"totals.merged-unjudged",source);
+ const by=[...judged.types?[landTextV1(language,"merged.types")]:[],...judged.rust?[landTextV1(language,"merged.rust")]:[],...judged.tests.length?[landTextV1(language,"merged.tests",{count:judged.tests.length,files:judged.tests.slice(0,NAMED).join(", ")+(judged.tests.length>NAMED?", …":"")})]:[]];
+ return landTextV1(language,"totals.merged",{...source,by:by.join("; ")});
+});
```

## 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧑‍⚖️judged/🧪️tests/🔣️.json (new)

```diff
--- accepted
+++ now
@@ -0,0 +1,14 @@
+{
+  "version": 1,
+  "cases": [
+    {"name": "a script the type check read and a green test imports", "path": "lib/a.ts", "inputs": {"typecheck": ["lib/a.ts", "**/package.json"], "test:lib/🧪️tests/a.ts": ["lib/🧪️tests/a.ts", "lib/a.ts"]}, "rows": [{"id": "typecheck", "status": "passed"}, {"id": "tests", "status": "passed", "green": ["lib/🧪️tests/a.ts"]}], "judged": {"types": true, "rust": false, "tests": ["lib/🧪️tests/a.ts"]}},
+    {"name": "a green test without a known connection does not count", "path": "lib/a.ts", "inputs": {"test:lib/🧪️tests/b.ts": ["lib/🧪️tests/b.ts", "lib/b.ts"]}, "rows": [{"id": "tests", "status": "passed", "green": ["lib/🧪️tests/b.ts"]}], "judged": {"types": false, "rust": false, "tests": []}},
+    {"name": "a folder beside a test and a computed read are guesses", "path": "lib/🧬️schema/x.json", "inputs": {"test:lib/🧪️tests/a.ts": ["lib/🧪️tests/a.ts", "lib/🧬️schema/**", "**"]}, "rows": [{"id": "tests", "status": "passed", "green": ["lib/🧪️tests/a.ts"]}], "judged": {"types": false, "rust": false, "tests": []}},
+    {"name": "a connected test that is not green does not count", "path": "lib/a.ts", "inputs": {"test:lib/🧪️tests/a.ts": ["lib/a.ts"]}, "rows": [{"id": "tests", "status": "passed"}], "judged": {"types": false, "rust": false, "tests": []}},
+    {"name": "a gate that was skipped judges nothing", "path": "lib/a.ts", "inputs": {"typecheck": ["lib/a.ts"]}, "rows": [{"id": "typecheck", "status": "skipped"}], "judged": {"types": false, "rust": false, "tests": []}},
+    {"name": "a text the type check does not judge although a script imports it", "path": "lib/data.json", "inputs": {"typecheck": ["lib/a.ts", "lib/data.json"]}, "rows": [{"id": "typecheck", "status": "passed"}], "judged": {"types": false, "rust": false, "tests": []}},
+    {"name": "a source of a compiled crate", "path": "crates/c/src/lib.rs", "inputs": {"rust": ["Cargo.toml", "crates/c/**"]}, "rows": [{"id": "rust", "status": "passed"}], "judged": {"types": false, "rust": true, "tests": []}},
+    {"name": "a Rust gate that depends on everything names no crate", "path": "crates/c/src/lib.rs", "inputs": {"rust": ["*", "**"]}, "rows": [{"id": "rust", "status": "passed"}], "judged": {"types": false, "rust": false, "tests": []}},
+    {"name": "no recorded run", "path": "lib/a.ts", "inputs": null, "rows": [], "judged": {"types": false, "rust": false, "tests": []}}
+  ]
+}
```

## 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧑‍⚖️judged/🧪️tests/🟦️.ts (new)

```diff
--- accepted
+++ now
@@ -0,0 +1,25 @@
+/** 🧪️ Laws of who judged a merged text, from language-neutral cases; an independent reading of the same cases with minimatch agrees. @see ./🔣️.json */
+import {expect,test} from "bun:test";
+import {minimatch} from "minimatch";
+import cases from "./🔣️.json" with {type:"json"};
+import {landHasJudgeV1,landJudgedV1,landJudgesV1,landMergedLinesV1} from "../🟦️.ts";
+import type {LandSnapshotV1} from "../../🔁️recheck/🟦️.ts";
+
+const snapshotOf=(row:(typeof cases.cases)[number])=>row.inputs===null?undefined:{inputs:row.inputs,rows:row.rows.map(gate=>({seconds:0,detail:[],...gate}))} as unknown as Pick<LandSnapshotV1,"inputs"|"rows">;
+
+for(const row of cases.cases)test(row.name,()=>{
+ expect(landJudgesV1(row.path,snapshotOf(row))).toEqual(row.judged);
+ const inputs=(row.inputs??{}) as Record<string,readonly string[]>,ran=(id:string)=>row.rows.find(gate=>gate.id===id&&gate.status==="passed") as {green?:string[]}|undefined;
+ expect({types:/\.[cm]?[jt]sx?$/u.test(row.path)&&ran("typecheck")!==undefined&&(inputs.typecheck??[]).some(input=>input===row.path),rust:row.path.endsWith(".rs")&&ran("rust")!==undefined&&(inputs.rust??[]).some(input=>input.length>2&&minimatch(row.path,input)),tests:(ran("tests")?.green??[]).filter(file=>(inputs["test:"+file]??[]).some(input=>input===row.path))}).toEqual(row.judged);
+});
+
+test("what nothing judged stands first and names --hold, in both languages; long test lists are shortened with their count",()=>{
+ const tests=["a","b","c","d"].map(name=>`lib/🧪️tests/${name}.ts`),snapshot={inputs:Object.fromEntries(tests.map(file=>["test:"+file,["lib/a.ts"]])),rows:[{id:"tests",status:"passed",seconds:0,detail:[],green:tests}]} as unknown as LandSnapshotV1;
+ const merged=landJudgedV1([{path:"lib/a.ts",at:"2026-12-28T00:00:00.000Z",from:"peer"},{path:"lib/x.json",at:"2026-12-28T00:00:00.000Z",from:null}],snapshot);
+ expect(merged.map(row=>[row.path,landHasJudgeV1(row.judged)])).toEqual([["lib/x.json",false],["lib/a.ts",true]]);
+ for(const language of ["en","de"] as const){
+  const [first,second]=landMergedLinesV1(merged,language);
+  expect(first).toContain("--hold");expect(first).toContain("lib/x.json");
+  expect(second).toContain("4 ");expect(second).toContain(tests[2]!);expect(second).not.toContain(tests[3]!);
+ }
+});
```

## 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧪️tests/🎬️end-to-end/👶️land.ts (new)

```diff
--- accepted
+++ now
@@ -0,0 +1,21 @@
+/** 👶️ One real `repo land` process on a small tree: the real command, flow, merge, overlay, locks, apply, records and rollback; only the type check, the tests, the Rust gate and the latency check answer green without work. `SEMIO_LAND_E2E_HANG` names where it waits after writing the file `reached`: `gate` (in the type check, until cancelled) or `apply` (blocking, between two written files). Usage: bun 👶️land.ts <directory> <word>... */
+import {existsSync,writeFileSync} from "node:fs";
+import {join} from "node:path";
+import {readLandPolicyV1,type LandPolicyV1} from "../../🟦️.ts";
+import {runLandCliV1} from "../../⌨️command/🟦️.ts";
+
+const [directory,...words]=process.argv.slice(2) as [string,...string[]],root=join(directory,"live"),hang=process.env.SEMIO_LAND_E2E_HANG,policy=readLandPolicyV1();
+const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:2000,pollMilliseconds:5},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["lib"],rustRoots:[],links:["node_modules"],inputs:[],mirrors:{}},gates:{...policy.gates,affected:false}} as unknown as LandPolicyV1;
+const green=async()=>({passed:true,lines:[] as string[]}),reached=()=>writeFileSync(join(directory,"reached"),"");
+const typecheck=async(_overlay:string,_paths:readonly string[],_language:unknown,signal?:AbortSignal)=>{
+ if(hang==="gate"){reached();await new Promise<void>((_done,failed)=>{const keep=setInterval(()=>{},1000);signal?.addEventListener("abort",()=>{clearInterval(keep);failed(signal.reason);},{once:true});});}
+ return green();
+};
+let writes=0;
+const before=({phase}:Readonly<{phase:string}>)=>{
+ if(hang!=="apply"||phase!=="rename"||++writes!==2)return;
+ reached();
+ const wait=new Int32Array(new SharedArrayBuffer(4)),deadline=Date.now()+20000;
+ while(!existsSync(join(directory,"go"))&&Date.now()<deadline)Atomics.wait(wait,0,0,10);
+};
+process.exit(await runLandCliV1(root,[...words,"--language","en"],process.env,line=>console.log(line),{directory,policy:limits,notice:line=>console.error(line),run:{cacheDirectory:join(directory,"cache"),running:async()=>[],healthy:async()=>{},liveGaps:async()=>[],bench:green,typecheck,tests:green,rust:green,apply:{before}}}));
```

## 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧪️tests/🎬️end-to-end/🟦️.ts (new)

```diff
--- accepted
+++ now
@@ -0,0 +1,98 @@
+/** 🎬️ `repo land` from end to end as a process of its own, on a small tree: merge, conflict, batch, Ctrl-C before and during the writing, rollback after a merge, and a merged text nothing judged. The merged texts are checked against `diff3`.
+ * @see ./👶️land.ts @see https://www.gnu.org/software/diffutils/manual/html_node/Invoking-diff3.html */
+import {expect,test} from "bun:test";
+import {spawn,spawnSync} from "node:child_process";
+import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
+import {tmpdir} from "node:os";
+import {dirname,join,resolve} from "node:path";
+import policy from "../../🔣️.json" with {type:"json"};
+import {landCheckoutV1,validateLandDocumentV1,type LandPolicyV1} from "../../🟦️.ts";
+import type {LandBatchResultV1} from "../../🧺️batch/🟦️.ts";
+import type {LandResultV1} from "../../🧭️flow/🟦️.ts";
+
+const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
+const FILES={"lib/a.ts":"export const a=1;\n\n\n\nexport const z=1;\n","lib/b.ts":"export const b=1;\n\n\n\nexport const y=1;\n","lib/c.ts":"export const c=1;\n","lib/data.json":"{\n \"a\":1,\n \"b\":1,\n \"c\":1,\n \"d\":1,\n \"e\":1\n}\n"} as const;
+type Name=keyof typeof FILES;
+const MINE:Record<Name,readonly [string,string]>={"lib/a.ts":["a=1","a=2"],"lib/b.ts":["b=1","b=2"],"lib/c.ts":["c=1","c=2"],"lib/data.json":["\"a\":1","\"a\":2"]},PEER:Record<Name,readonly [string,string]>={"lib/a.ts":["z=1","z=2"],"lib/b.ts":["y=1","y=2"],"lib/c.ts":["c=1","c=3"],"lib/data.json":["\"e\":1","\"e\":2"]};
+const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}]} as unknown as LandPolicyV1;
+const mine=(name:Name)=>FILES[name].replace(...MINE[name]),peer=(name:Name)=>FILES[name].replace(...PEER[name]),both=(name:Name)=>peer(name).replace(...MINE[name]);
+const oracle=(directory:string,name:Name):string=>{const at=(side:string,text:string)=>{const file=join(directory,"diff3-"+side);writeFileSync(file,text);return file;};return spawnSync("diff3",["-m",at("mine",mine(name)),at("base",FILES[name]),at("peer",peer(name))],{encoding:"utf8"}).stdout;};
+
+const scratch=(run:(env:ReturnType<typeof tree>)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-land-e2e-"));try{await run(tree(directory));}finally{rmSync(directory,{recursive:true,force:true});}};
+const put=(file:string,text:string)=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
+const tree=(directory:string)=>{
+ const root=join(directory,"live"),live=()=>Object.fromEntries((Object.keys(FILES) as Name[]).map(name=>[name,readFileSync(join(root,name),"utf8")])) as Record<Name,string>;
+ mkdirSync(join(root,"locks"),{recursive:true});put(join(directory,"landings.md"),"");put(join(root,"landings.md"),"# landings\n");
+ put(join(root,"tsconfig.json"),JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));put(join(root,"package.json"),"{}");
+ symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
+ for(const [name,text] of Object.entries(FILES))put(join(root,name),text);
+ const stage=(id:string,names:readonly Name[])=>{const at=join(directory,id);landCheckoutV1(root,at,[...names],{lane:"T1",title:id},root,limits);for(const name of names)put(join(at,"tree",name),mine(name));return at;};
+ const start=(words:readonly string[],hang="")=>{
+  const child=spawn(process.execPath,[join(import.meta.dir,"👶️land.ts"),directory,...words],{env:{...process.env,SEMIO_LAND_E2E_HANG:hang},stdio:["ignore","pipe","pipe"]});let out="",error="";
+  child.stdout.on("data",chunk=>{out+=chunk;});child.stderr.on("data",chunk=>{error+=chunk;});
+  return {child,ended:new Promise<Readonly<{code:number|null;out:string;error:string}>>(done=>child.on("close",code=>done({code,out,error})))};
+ };
+ const locks=()=>readdirSync(join(root,"locks")).filter(name=>name.startsWith(policy.locks.directoryPrefix)),leftovers=()=>readdirSync(join(root,"lib")).filter(name=>name.startsWith(".land-"));
+ const reached=async()=>{const deadline=Date.now()+60000;while(!existsSync(join(directory,"reached"))){if(Date.now()>deadline)throw Error("the landing did not come this far");await new Promise(done=>setTimeout(done,20));}};
+ return {directory,root,live,stage,start,locks,leftovers,reached,record:()=>readFileSync(join(root,"landings.md"),"utf8"),write:(name:Name,text:string)=>writeFileSync(join(root,name),text),land:async(...words:string[])=>{const {code,out,error}=await start([...words,"--outage","--json"]).ended;return {code,error,result:JSON.parse(out||"null") as LandResultV1&LandBatchResultV1};}};
+};
+
+test("a, e: a moved file is merged and landed, says what judged it, and a rollback brings back exactly the text of before, with the other side's change",scratch(async env=>{
+ const stage=env.stage("mine",["lib/a.ts"]);env.write("lib/a.ts",peer("lib/a.ts"));const before=env.live();
+ const {code,error,result}=await env.land(stage);
+ expect([code,result.status],error).toEqual([0,"landed"]);
+ expect(env.live()).toEqual({...before,"lib/a.ts":both("lib/a.ts")});
+ expect(oracle(env.directory,"lib/a.ts")).toBe(both("lib/a.ts"));
+ expect(result.merged!.map(row=>[row.path,row.judged])).toEqual([["lib/a.ts",{types:true,rust:false,tests:[]}]]);
+ expect(validateLandDocumentV1("Result",result)).toEqual([]);
+ expect(env.record()).toContain("Merged: lib/a.ts");expect(env.record()).toContain("the type check");
+ const back=await env.land("rollback",result.rollback);
+ expect([back.code,back.result.status],back.error).toEqual([0,"rolled-back"]);
+ expect([env.live(),env.locks(),env.leftovers()]).toEqual([before,[],[]]);
+}),120_000);
+
+test("b: a conflict is refused, nothing is written, and the three texts are named and there",scratch(async env=>{
+ const stage=env.stage("mine",["lib/a.ts","lib/c.ts"]);env.write("lib/c.ts",peer("lib/c.ts"));const before=env.live(),record=env.record();
+ const {code,result}=await env.land(stage);
+ expect([code,result.status,result.conflicts!.map(row=>row.path)]).toEqual([2,"refused",["lib/c.ts"]]);
+ expect([result.conflicts![0]!.stage,result.conflicts![0]!.live,result.conflicts![0]!.base].map(file=>readFileSync(file,"utf8"))).toEqual([mine("lib/c.ts"),peer("lib/c.ts"),FILES["lib/c.ts"]]);
+ expect([env.live(),env.record(),env.locks(),env.leftovers()]).toEqual([before,record,[],[]]);
+}),120_000);
+
+test("c: a batch of two lands together, one of them merged",scratch(async env=>{
+ const stages=[env.stage("one",["lib/a.ts"]),env.stage("two",["lib/b.ts"])];env.write("lib/b.ts",peer("lib/b.ts"));const before=env.live();
+ const {code,error,result}=await env.land("batch",...stages);
+ expect([code,result.status],error).toEqual([0,"landed"]);
+ expect(env.live()).toEqual({...before,"lib/a.ts":mine("lib/a.ts"),"lib/b.ts":both("lib/b.ts")});
+ expect(result.results.map(row=>(row.merged??[]).map(file=>[file.path,file.judged.types]))).toEqual([[],[["lib/b.ts",true]]]);
+ expect(validateLandDocumentV1("BatchResult",result)).toEqual([]);
+ expect([env.locks(),env.leftovers()]).toEqual([[],[]]);
+}),120_000);
+
+test.if(process.platform!=="win32")("d: Ctrl-C in the checks writes nothing and leaves no lock",scratch(async env=>{
+ const stage=env.stage("mine",["lib/a.ts","lib/b.ts"]);env.write("lib/b.ts",peer("lib/b.ts"));const before=env.live(),record=env.record(),run=env.start([stage,"--outage"],"gate");
+ await env.reached();run.child.kill("SIGINT");
+ const {code}=await run.ended;
+ expect(code).not.toBe(0);
+ expect([env.live(),env.record(),env.locks(),env.leftovers()]).toEqual([before,record,[],[]]);
+}),120_000);
+
+test.if(process.platform!=="win32")("d: Ctrl-C while the files are written ends with the whole landing, recorded and told as landed",scratch(async env=>{
+ const stage=env.stage("mine",["lib/a.ts","lib/b.ts"]);env.write("lib/b.ts",peer("lib/b.ts"));const before=env.live(),run=env.start([stage,"--outage","--json"],"apply");
+ await env.reached();run.child.kill("SIGINT");writeFileSync(join(env.directory,"go"),"");
+ const {code,out,error}=await run.ended;
+ expect([env.live(),env.locks(),env.leftovers()],error).toEqual([{...before,"lib/a.ts":mine("lib/a.ts"),"lib/b.ts":both("lib/b.ts")},[],[]]);
+ expect([code,(JSON.parse(out) as LandResultV1).status],error).toEqual([0,"landed"]);
+ expect(env.record()).toContain("mine");
+}),120_000);
+
+test("f: a merged file nothing judged is named first, in the last lines, in the result and in the record",scratch(async env=>{
+ const stage=env.stage("mine",["lib/a.ts","lib/data.json"]);for(const name of ["lib/a.ts","lib/data.json"] as const)env.write(name,peer(name));
+ const {code,out,error}=await env.start([stage,"--outage"]).ended,lines=out.trimEnd().split("\n").filter(line=>/lib\/(?:a\.ts|data\.json) \(/u.test(line));
+ expect(code,error).toBe(0);
+ expect(lines).toHaveLength(2);
+ expect(lines[0]).toContain("lib/data.json");expect(lines[0]).toContain("--hold");
+ expect(lines[1]).toContain("the type check");
+ const record=env.record();
+ expect(record.indexOf("NOTHING JUDGED")).toBeGreaterThan(-1);expect(record.indexOf("NOTHING JUDGED")).toBeLessThan(record.indexOf("Merged: lib/a.ts"));
+}),120_000);
```

## 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧪️tests/🤝️beside/🟦️.ts

```diff
--- accepted
+++ now
@@ -100,5 +100,5 @@
  write(join(root,"package.json"),"{}");write(join(root,"landings.md"),"# landings\n");
  symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
- const local={...limits,locks:{...limits.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...limits.landings,file:"../landings.md"},overlay:{...limits.overlay,roots:["lib"],rustRoots:[],links:["node_modules"],inputs:[],mirrors:{}},gates:{...limits.gates,affected:false}} as LandPolicyV1;
+ const local={...limits,locks:{...limits.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...limits.landings,file:"../landings.md"},overlay:{...limits.overlay,roots:["lib"],rustRoots:[],links:["node_modules"],inputs:[],mirrors:{}},gates:{...limits.gates,affected:false}} as unknown as LandPolicyV1;
  write(join(root,"lib/a.ts"),FIRST);write(join(root,"lib/b.ts"),"export const b=1;\n");write(join(root,"lib/c.ts"),"export const c=1;\n");
  const stages=names.map((name,index)=>{const stage=join(directory,name),path=index?"lib/c.ts":"lib/a.ts";landCheckoutV1(root,stage,[path],{lane:"T1",title:name},root,local);write(join(stage,"tree",path),index?"import {b} from \"./b.ts\";\nexport const c=b;\n":MINE);return stage;});
```

## 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧬️schema/🔣️.json

```diff
--- accepted
+++ now
@@ -239,4 +239,5 @@
         "omitted": {"description": "The affected tests the gate did not run because the selection is above its limit: how many, and the file that lists them. The verdict covers only what ran.", "type": "object", "additionalProperties": false, "required": ["count", "list"], "properties": {"count": {"type": "integer", "minimum": 1}, "list": {"type": "string", "minLength": 1}}},
         "unplaced": {"description": "Affected tests no worker took and this machine does not run beyond its share: how many, and the file that lists them.", "type": "object", "additionalProperties": false, "required": ["count", "list"], "properties": {"count": {"type": "integer", "minimum": 1}, "list": {"type": "string", "minLength": 1}}},
+        "green": {"description": "The test files that ran and were green in this gate; a red the live tree has too, a file that did not run and one that gave no answer are not among them.", "type": "array", "minItems": 1, "items": {"type": "string", "minLength": 1}},
         "unsteady": {"description": "Test files that were red once with the stage and green on their one repeat (they are green on the live tree); recorded in the ledger of the live reds.", "type": "array", "minItems": 1, "items": {"type": "string", "minLength": 1}},
         "notVerified": {"type": "array", "minItems": 1, "items": {"type": "string", "minLength": 1}},
@@ -269,5 +270,5 @@
         "refusal": {"description": "Why a failed landing was refused: caused (a gate failed because of the stage: restage it) or infrastructure (every gate that did not pass is unverified for a cause of the host, the fleet or the capacity: nothing was judged against the stage, requeue it as it is without a restage).", "enum": ["caused", "infrastructure"]},
         "conflicts": {"description": "The files a three-way merge could not merge, each with the absolute paths of the three texts.", "type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["path", "stage", "live", "base"], "properties": {"path": {"$ref": "#/definitions/Path"}, "stage": {"type": "string"}, "live": {"type": "string"}, "base": {"type": "string"}}}},
-        "merged": {"description": "The files this landing merged with a change of someone else: when that change was made and the landing it came from, null when no record names it.", "type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["path", "at", "from"], "properties": {"path": {"$ref": "#/definitions/Path"}, "at": {"type": "string"}, "from": {"type": ["string", "null"]}}}},
+        "merged": {"description": "The files this landing merged with a change of someone else: when that change was made and the landing it came from, null when no record names it.", "type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["path", "at", "from", "judged"], "properties": {"path": {"$ref": "#/definitions/Path"}, "at": {"type": "string"}, "from": {"type": ["string", "null"]}, "judged": {"description": "What judged the merged text: a passed gate whose recorded inputs name the file. Nothing true and no test: nothing judged it.", "type": "object", "additionalProperties": false, "required": ["types", "rust", "tests"], "properties": {"types": {"type": "boolean"}, "rust": {"type": "boolean"}, "tests": {"type": "array", "items": {"type": "string", "minLength": 1}}}}}}},
         "drifted": {"description": "Files the gates read that changed on live after they had read them and that the landing landed on all the same.", "type": "object", "additionalProperties": false, "required": ["count", "paths"], "properties": {"count": {"type": "integer", "minimum": 1}, "paths": {"type": "array", "items": {"type": "string"}}}},
         "causes": {"description": "The causes of an infrastructure refusal, sorted, each once.", "type": "array", "items": {"enum": ["capacity", "baseline", "fleet", "host"]}}
```

## 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧭️flow/🟦️.ts

```diff
--- accepted
+++ now
@@ -1,4 +1,5 @@
 import {snapshotRetireBaseV1} from "../../📸️snapshot/🪨️lane-store/🟦️.ts";
 import {landTakenBackGateV1} from "../🕰️taken-back/🟦️.ts";
+import {landJudgedV1,landMergedLinesV1,type LandJudgedMergeV1} from "../🧑‍⚖️judged/🟦️.ts";
 import {appendFileSync} from "node:fs";
 import {join,resolve,dirname} from "node:path";
@@ -25,5 +26,5 @@
 
 /** 📤️ The structured result of one run. */
-export type LandResultV1=Readonly<{version:1;mode:"land"|"check"|"rollback";status:"landed"|"checked"|"held"|"failed"|"refused"|"queued"|"rolled-back";id:string;lane:string;seconds:number;areas:readonly string[];admission:LandAdmissionInfoV1;entries:readonly Readonly<{path:string;op:"write"|"delete";base:string|null;after:string|null;area:string}>[];gates:readonly LandGateRowV1[];rollback:string;landings:boolean;reason?:string;deferred?:readonly string[];refusal?:"caused"|"infrastructure";causes?:readonly string[];unpublished?:readonly string[];conflicts?:readonly Readonly<{path:string}&LandConflictTextsV1>[];merged?:readonly LandMergedV1[];drifted?:Readonly<{count:number;paths:readonly string[]}>}>;
+export type LandResultV1=Readonly<{version:1;mode:"land"|"check"|"rollback";status:"landed"|"checked"|"held"|"failed"|"refused"|"queued"|"rolled-back";id:string;lane:string;seconds:number;areas:readonly string[];admission:LandAdmissionInfoV1;entries:readonly Readonly<{path:string;op:"write"|"delete";base:string|null;after:string|null;area:string}>[];gates:readonly LandGateRowV1[];rollback:string;landings:boolean;reason?:string;deferred?:readonly string[];refusal?:"caused"|"infrastructure";causes?:readonly string[];unpublished?:readonly string[];conflicts?:readonly Readonly<{path:string}&LandConflictTextsV1>[];merged?:readonly LandJudgedMergeV1[];drifted?:Readonly<{count:number;paths:readonly string[]}>}>;
 /** 🚦️ What the result says about admission: whether a path is bound to a cadence, whether it may apply, the next fixed opening (`now` when open) and the operations it waits for. */
 export type LandAdmissionInfoV1=Readonly<{bound:boolean;open:boolean;next:string;waiting:readonly Readonly<{id:string;command:string;paths:number;etaMs:number|null}>[]}>;
@@ -230,6 +231,7 @@
   withdrawLandingReadyV1(landingReadyDirectoryV1(root),process.pid);
   notice(text("rollback.recorded",{id:rollback}));
+  const judged=landJudgedV1([...merged.values()],memo),remarks=landRemarksV1(judged,drifted);
   const wave=request.options.wave??request.environment.SEMIO_LAND_WAVE??limits.landings.defaultWave;
-  const file=landAppendLandingV1(root,wave,changeset,{rollback,areas:locks.areas,gates:gates.map(row=>row.id+" "+row.status+(row.unsteady?.length?" ("+text("landings.unsteady",{files:row.unsteady.join(", ")})+")":"")+(row.notVerified?.length?" ("+text("landings.not-verified",{files:row.notVerified.join(", ")})+")":"")+(row.omitted?" ("+text("tests.omitted",row.omitted)+")":"")+(row.unplaced?" ("+text("tests.unplaced",row.unplaced)+")":"")),heldMilliseconds:locks.heldMilliseconds(),atMs:now(),...drifted?{note:landTextV1("en","totals.drifted",{count:drifted.count,paths:drifted.paths.join(", ")+(drifted.count>drifted.paths.length?", …":"")})}:{}},limits);
+  const file=landAppendLandingV1(root,wave,changeset,{rollback,areas:locks.areas,gates:gates.map(row=>row.id+" "+row.status+(row.unsteady?.length?" ("+text("landings.unsteady",{files:row.unsteady.join(", ")})+")":"")+(row.notVerified?.length?" ("+text("landings.not-verified",{files:row.notVerified.join(", ")})+")":"")+(row.omitted?" ("+text("tests.omitted",row.omitted)+")":"")+(row.unplaced?" ("+text("tests.unplaced",row.unplaced)+")":"")),heldMilliseconds:locks.heldMilliseconds(),atMs:now(),...remarks===undefined?{}:{note:remarks}},limits);
   notice(text("landings.appended",{file}));
   if(deferred.length&&request.mode==="land"){
@@ -242,5 +244,5 @@
   }
   const unpublished=await landConfirmPublishedV1(root,changeset.entries,mark,ports.signal,notice,language,limits);
-  return done(request.mode==="rollback"?"rolled-back":"landed",{rollback,landings:true,areas:[...locks.areas],...unpublished.length?{unpublished}:{},...merged.size?{merged:[...merged.values()]}:{},...drifted?{drifted}:{}});
+  return done(request.mode==="rollback"?"rolled-back":"landed",{rollback,landings:true,areas:[...locks.areas],...unpublished.length?{unpublished}:{},...judged.length?{merged:judged}:{},...drifted?{drifted}:{}});
  }catch(error){
   const cancelledRefusal=isRepoErrorV1(error)&&(error as {code?:string}).code==="cancelled";
@@ -250,4 +252,7 @@
 }
 
+/** 📝️ What the record of a landing says after its gates, in English: what judged every merged file, the unjudged first, and what it landed on unseen. */
+export const landRemarksV1=(merged:readonly LandJudgedMergeV1[],drifted:LandResultV1["drifted"]):string|undefined=>[...landMergedLinesV1(merged,"en"),...drifted?[landTextV1("en","totals.drifted",{count:drifted.count,paths:drifted.paths.join(", ")+(drifted.count>drifted.paths.length?", …":"")})]:[]].join(". ")||undefined;
+
 /** 🔎️ Whether a result document satisfies its closed schema; the problems are returned. */
 export const landResultProblemsV1=(result:LandResultV1):readonly string[]=>validateLandDocumentV1("Result",result);
```

## 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧺️batch/🟦️.ts

```diff
--- accepted
+++ now
@@ -9,5 +9,6 @@
 import {landPublishMarkV1} from "../📡️published/🟦️.ts";
 import {landAdmitV1,landAwaitAdmissionV1,landRunningReadsV1,type LandCadencePathsV1,type LandVerdictV1} from "../🚦️admission/🟦️.ts";
-import {landConfirmPublishedV1,landProblemLinesV1,landRunV1,landSettleBasesV1,landWaitingTextV1,type LandAdmissionInfoV1,type LandFlowPortsV1,type LandRequestV1,type LandResultV1} from "../🧭️flow/🟦️.ts";
+import {landRemarksV1,landConfirmPublishedV1,landProblemLinesV1,landRunV1,landSettleBasesV1,landWaitingTextV1,type LandAdmissionInfoV1,type LandFlowPortsV1,type LandRequestV1,type LandResultV1} from "../🧭️flow/🟦️.ts";
+import {landJudgedV1} from "../🧑‍⚖️judged/🟦️.ts";
 import {landTextV1,refuseLandV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";
 
@@ -271,6 +272,7 @@
  const wave=options.wave??request.template.environment.SEMIO_LAND_WAVE??limits.landings.defaultWave;
  for(const row of applied){
-  landAppendLandingV1(root,wave,row.changeset,{rollback:row.rollback,areas:locks.areas,gates:["batch"],heldMilliseconds:locks.heldMilliseconds(),atMs:now(),...drifted?{note:landTextV1("en","totals.drifted",{count:drifted.count,paths:drifted.paths.join(", ")+(drifted.count>drifted.paths.length?", …":"")})}:{}},limits);
-  rows[row.index]={...rows[row.index]!,status:"landed",mode:"land",rollback:row.rollback,landings:true,areas:[...locks.areas],...mergedOf.get(row.index)?.length?{merged:mergedOf.get(row.index)!}:{},...drifted?{drifted}:{}};
+  const judged=landJudgedV1(mergedOf.get(row.index)??[],snapshots.get(plan.kept.join("\n"))),remarks=landRemarksV1(judged,drifted);
+  landAppendLandingV1(root,wave,row.changeset,{rollback:row.rollback,areas:locks.areas,gates:["batch"],heldMilliseconds:locks.heldMilliseconds(),atMs:now(),...remarks===undefined?{}:{note:remarks}},limits);
+  rows[row.index]={...rows[row.index]!,status:"landed",mode:"land",rollback:row.rollback,landings:true,areas:[...locks.areas],...judged.length?{merged:judged}:{},...drifted?{drifted}:{}};
  }
  const unpublished=new Set(await landConfirmPublishedV1(root,applied.flatMap(row=>row.changeset.entries),mark,ports.signal,notice,language,limits));
```
