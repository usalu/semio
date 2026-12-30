# Managed land/stage compact contract regression — 00:27 UTC

The seven source paths below differ from exact implementation manifest `cb5aaa8c4999c024f2d0e4b6f4b20ae6666c5cab368fed1dd1a5743bbbde9cb8` (which supplied the eight-file byte match receipt `20261229T173813073Z-83392-tlrbmd`). Each proposed full byte sequence is the manifest-pinned object from the owned content store, independently rehashed. The reverse diffs show loss of the known closed batch, online lock, sharding, result text and overlay input behavior; the alternatives introduced in current lines are the corresponding pre-feature single-stage paths, rather than independently identified newer behavior. This is a bounded textual comparison, not proof of concurrent owner intent. Preserve any subsequent live changes and re-review before applying.

The initially requested sixth path `🎭️stage-run/🧺️batch-input/🟦️.ts` remains exactly `477da090750d700469b4a7ef1c54080019f254c723d58a66e3872635d26cadf7`; no patch. Stage-run texts TypeScript and Cargo ingress also match the seal; the bilingual texts JSON and stage-run root were additional regressions. A complete manifest comparison under `🚉️land` found only these seven and the two land root/schema files reviewed by another owner (receipt `20261230T002724146Z-29124-unl9dw`). This does not cover untracked files or independently changed paths outside the sealed manifest. Restoring these objects relies on the separately reviewed land root/schema and requires focused validation; no compilation, source/stage mutation, promotion, or queue operation was performed.

## `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧺️batch/🟦️.ts`

Current live SHA-256 `2cf080506444deebd0089e9139fd7414eeaf6fb3662469aadc49765d84a94fbf`; sealed proposed SHA-256 `9942f95a53cc6f428bcacdd10dafbd187840b1a2f824bd7cf4e53581a803b309`.

```diff
--- current-live/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧺️batch/🟦️.ts
+++ proposed/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧺️batch/🟦️.ts
@@ -4,12 +4,13 @@
 import {basename,dirname,join,resolve} from "node:path";
 import {landTakenBackGateV1} from "../🕰️taken-back/🟦️.ts";
 import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
-import {landAppendLandingV1,landBaseProblemsV1,landCacheDirectoryV1,landCadencePathsV1,landChangesetV1,landLockV1,landRollbackBeforeV1,landVerifyAppliedV1,landVerifyRefusalV1,landMergeGitV1,landRecordRollbackV1,type LandChangesetV1,type LandPolicyV1,readLandPolicyV1} from "../🟦️.ts";
+import {landAppendLandingV1,landBaseProblemsV1,landCacheDirectoryV1,landCadencePathsV1,landChangesetV1,landClosureIdentityV1,landLockGroupIdentityV1,landLockV1,landRollbackBeforeV1,landStageReceiptV1,landVerifyAppliedV1,landVerifyRefusalV1,landMergeGitV1,landRecordRollbackV1,type LandChangesetV1,type LandPolicyV1,readLandPolicyV1} from "../🟦️.ts";
 import {landGroupedApplyV1} from "../🧩️group/🟦️.ts";
 import {landPublishMarkV1} from "../📡️published/🟦️.ts";
 import {landAdmitV1,landAwaitAdmissionV1,landRunningReadsV1,type LandCadencePathsV1,type LandVerdictV1} from "../🚦️admission/🟦️.ts";
 import {landRemarksV1,landConfirmPublishedV1,landProblemLinesV1,landRunV1,landSettleBasesV1,landWaitingTextV1,type LandAdmissionInfoV1,type LandFlowPortsV1,type LandRequestV1,type LandResultV1} from "../🧭️flow/🟦️.ts";
 import {landJudgedV1} from "../🧑‍⚖️judged/🟦️.ts";
+import {landClosureSourcesV1} from "./📌️sources/🟦️.ts";
 import {landTextV1,refuseLandV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";
 
 /** 🧺️ Why a staged changeset is not part of the batch: its `stage.json` is invalid, a base moved (and could not be rebased), it needs a stage that is not listed before it or that is left out (`order`, `dependency`), it shares a path with an earlier changeset, the declared maximum of stages or of gate runs is reached, or it is the first stage that turns the cumulative gates red (`red`) or leaves tests bound to the live workspace (`bound-tests`: it lands alone). `detail` says more in the chosen language. */
@@ -113,6 +114,47 @@
  return new Map(changeset.entries.flatMap(entry=>outputs.has(entry.path)?[[entry.path,outputs.get(entry.path) as string|null] as const]:[]));
 }
 
+/** 🧾️ Refuses a prerequisite receipt unless the named parent is present exactly once and has the recorded changeset. */
+export function landReceiptMismatchV1(changeset:LandChangesetV1,parents:readonly LandChangesetV1[]):readonly [string,string]|undefined{
+ const needs=changeset.stage.after??[];
+ return Object.entries(changeset.stage.requires??{}).find(([name,hash])=>!needs.includes(name)||parents.filter(parent=>parent.stage.id===name).length!==1||landStageReceiptV1(parents.find(parent=>parent.stage.id===name)!)!==hash);
+}
+
+const sameKeys=(first:readonly string[],second:readonly string[]):boolean=>JSON.stringify([...first].sort())===JSON.stringify([...second].sort());
+const orderedPins=(value:Readonly<Record<string,string|null>>):string=>JSON.stringify(Object.entries(value).sort(([a],[b])=>a<b?-1:a>b?1:0));
+
+/** 🧾️ Verifies the complete source closure and every bounded slice of its Cargo locks. */
+function landClosedLockV1(changesets:readonly LandChangesetV1[]):LandChangesetV1|undefined{
+ const locks=changesets.filter(row=>Object.keys(row.stage.requires??{}).length>0);
+ const sources=changesets.filter(row=>!Object.keys(row.stage.requires??{}).length);
+ const first=locks[0],sourceIds=sources.map(row=>row.stage.id);
+ if(!first||!sources.length||changesets.some(row=>row.stage.closure===undefined||row.stage.closure!==first.stage.closure)
+   ||new Set(changesets.map(row=>row.stage.id)).size!==changesets.length||sources.some(row=>row.stage.lockGroup!==undefined)
+   ||landClosureIdentityV1(sources)!==first.stage.closure) return undefined;
+ const inputPaths=new Set(sources.flatMap(row=>row.entries.map(entry=>entry.path)));
+ if(!sameKeys(sourceIds,Object.keys(first.stage.requires??{}))||!sameKeys(sourceIds,first.stage.after??[])
+   ||Object.keys(first.stage.sourcePins??{}).some(path=>inputPaths.has(path))
+   ||landReceiptMismatchV1(first,sources)) return undefined;
+ const group=first.stage.lockGroup;
+ if(group===undefined) return locks.length===1?first:undefined;
+ if(group.count!==locks.length||first.stage.sourcePins===undefined||first.stage.manifestInventory===undefined
+   ||landLockGroupIdentityV1(locks)!==group.sha256) return undefined;
+ const pinned=orderedPins(first.stage.sourcePins),receipts=orderedPins(first.stage.requires??{}),paths=new Set(inputPaths);
+ for(const lock of locks){
+  const {stage,entries}=lock;
+  if(stage.lockGroup?.count!==group.count||stage.lockGroup?.sha256!==group.sha256
+    ||stage.lane!==first.stage.lane||stage.manifestInventory!==first.stage.manifestInventory
+    ||stage.sourcePins===undefined||orderedPins(stage.sourcePins)!==pinned
+    ||orderedPins(stage.requires??{})!==receipts||!sameKeys(sourceIds,stage.after??[])
+    ||stage.takesBack?.length||!entries.length) return undefined;
+  for(const entry of entries){
+   if(basename(entry.path)!=="Cargo.lock"||paths.has(entry.path)||Object.hasOwn(stage.sourcePins,entry.path)) return undefined;
+   paths.add(entry.path);
+  }
+ }
+ return first;
+}
+
 /** 🧱️ The cumulative changeset of stages in landing order: for a path that several stages write (a chain), one entry from the first base to the last output (a path created and deleted again drops out), the bytes of the last writer; the entries, bases and deletions of the others in one. */
 export function landChainUnionV1(changesets:readonly LandChangesetV1[],id:string):LandChangesetV1{
  const entries=new Map<string,LandChangesetV1["entries"][number]>(),bytes=new Map<string,Uint8Array>();
@@ -144,12 +186,24 @@
   guard();
   try{
    const changeset=landChangesetV1(directory,limits);
-   if(!changeset.entries.length)throw refuseLandV1("refused","changeset.empty");
+   if(!changeset.entries.length&&!Object.keys(changeset.stage.requires??{}).length)throw refuseLandV1("refused","changeset.empty");
    read[index]=changeset;ids[index]=changeset.stage.id;
   }catch(error){
    if(!isRepoErrorV1(error))throw error;
    read[index]=said(error,language);ids[index]=basename(resolve(directory));
   }
+ }
+ const valid=read.filter((row):row is LandChangesetV1=>typeof row!=="string"),closed=valid.some(row=>row.stage.closure!==undefined||row.stage.lockGroup!==undefined||Object.keys(row.stage.requires??{}).length>0);
+ const closureRefusal=():LandBatchResultV1=>{
+  const detail=text("batch.detail.dependency",{needs:"closure"});
+  for(const [index,row] of read.entries())if(!leftRows.has(index))leave(index,ids[index]??"stage","dependency",detail,blank(ids[index]??"stage","refused",detail,typeof row==="string"?undefined:row));
+  return done("refused",[],{reason:detail});
+ };
+ if(closed){
+  const lock=read.length===valid.length?landClosedLockV1(valid):undefined;
+  if(!lock)return closureRefusal();
+  const sourcesCurrent=await landClosureSourcesV1(root,lock.stage,limits,ports.signal);guard();
+  if(!sourcesCurrent)return closureRefusal();
  }
  const mergedOf=new Map<number,readonly LandMergedV1[]>(),snapshots=new Map<string,LandSnapshotV1>();
  const chain=landChainOrderV1(ids,read.map(row=>typeof row==="string"?[]:row.stage.after??[])),rank=new Map(chain.order.map((index,position)=>[index,position])),cyclic=new Set(chain.cyclic);
@@ -161,6 +215,8 @@
   if(cyclic.has(index)){const detail=text("batch.detail.order",{needs:needs.filter(name=>ids.some((other,at)=>other===name&&cyclic.has(at))).join(", ")});leave(index,id,"order",detail,blank(id,"refused",detail,loaded));continue;}
   const lost=needs.find(name=>[...leftRows.entries()].some(([other,row])=>rank.has(other)&&rank.get(other)!<rank.get(index)!&&row.id===name));
   if(lost!==undefined){const detail=text("batch.detail.dependency",{needs:lost});leave(index,id,"dependency",detail,blank(id,"refused",detail,loaded));continue;}
+  const receiptMismatch=landReceiptMismatchV1(loaded,parents.map(parent=>parent.changeset));
+  if(receiptMismatch!==undefined){const detail=text("batch.detail.dependency",{needs:receiptMismatch[0]});leave(index,id,"dependency",detail,blank(id,"refused",detail,loaded));continue;}
   if(loaded.entries.some(entry=>[...touched.get(entry.path)??[]].some(other=>!ancestors.has(other)))){leave(index,id,"overlap",undefined,blank(id,"refused",text("batch.left.overlap"),loaded));continue;}
   const held=new Map<string,Uint8Array|null>();
   for(const entry of loaded.entries)if(touched.has(entry.path))held.set(entry.path,written.get(entry.path) as Uint8Array|null);
@@ -173,6 +229,7 @@
   for(const entry of changeset.entries){written.set(entry.path,changeset.bytes.get(entry.path)??null);touched.set(entry.path,new Set([...touched.get(entry.path)??[],index]));}
   const row={index,changeset,after:needs,ancestors};candidates.push(row);byIndex.set(index,row);
  }
+ if(closed&&candidates.length!==read.length)return closureRefusal();
  const judgeAdmission=async():Promise<LandVerdictV1>=>{const at=now();verdict=landAdmitV1({paths,nowMs:at,beginMs:begin,waitedMs:waitStart===undefined?0:at-waitStart,offsetMinutes:-new Date(at).getTimezoneOffset(),running:paths.closure.length?await (ports.running??(()=>landRunningReadsV1(root)))():[]},limits);return verdict;};
  paths=landCadencePathsV1(candidates.flatMap(row=>row.changeset.entries.map(entry=>entry.path)),limits);
  if(!(options.outage||options.dryRun||options.hold)&&paths.closure.length&&(await judgeAdmission()).reason==="busy")waitStart=now();
@@ -201,6 +258,7 @@
   const run=resultOf(row.run!),detail=row.files!==undefined?text("batch.detail.named",{count:row.run!.length,gates:run.gates.filter(gate=>gate.status==="failed").map(gate=>gate.id).join(", ")||"-",files:row.files.join(", ")}):row.reason==="red"?text("batch.detail.red",{count:row.run!.length,gates:run.gates.filter(gate=>gate.status==="failed"||gate.status==="unverified").map(gate=>gate.id).join(", ")||"-"}):text("batch.detail.bound-tests",{files:(run.deferred??[]).join(", ")});
   leave(index,id,row.reason,detail,{...run,id,entries:member.changeset.entries.map(entry=>({...entry})),areas:[...new Set(member.changeset.entries.map(entry=>entry.area))].sort()});
  }
+ if(closed&&plan.kept.length!==read.length)return closureRefusal();
  const final=plan.kept.length?resultOf(plan.kept):undefined;
  const accepted=plan.kept.map(key=>byIndex.get(Number(key))!);
  for(const member of accepted)rows[member.index]={...final!,id:member.changeset.stage.id,entries:member.changeset.entries.map(entry=>({...entry})),areas:[...new Set(member.changeset.entries.map(entry=>entry.area))].sort()};
@@ -241,9 +299,17 @@
    for(const entry of row.changeset.entries)after.set(entry.path,entry.after);
    return true;
   });
+  if(closed){
+   const lock=ready.length===accepted.length?landClosedLockV1(ready.map(row=>row.changeset)):undefined;
+   if(!lock)return closureRefusal();
+   notice(text("progress.bases",{count:Object.keys(lock.stage.sourcePins??{}).length}));
+   const sourcesCurrent=await landClosureSourcesV1(root,lock.stage,limits,ports.signal);guard();
+   if(!sourcesCurrent)return closureRefusal();
+  }
   guard();
   const seen=snapshots.get(plan.kept.join("\n"));
   if(seen!==undefined&&ready.length){await landSettleSnapshotV1(seen);drifted=landLateChangesV1(root,seen,landChainUnionV1(ready.map(row=>row.changeset),id),limits);}
+  if(closed&&drifted!==undefined)return closureRefusal();
   for(const row of ready){
    const rollback=landRecordRollbackV1(root,row.changeset,cacheDirectory,now());
    notice(text("progress.apply",{count:row.changeset.entries.length}));
```

## `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧭️flow/🟦️.ts`

Current live SHA-256 `3f552f652edbc3e7d327faef23f55271a85d8ffa29b54ceea550ef3eca04ec74`; sealed proposed SHA-256 `91a8a7ef06229fbea4ab1e09eaafd64e0d334f65648944e098f548a1896e7d2a`.

```diff
--- current-live/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧭️flow/🟦️.ts
+++ proposed/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧭️flow/🟦️.ts
@@ -104,6 +104,7 @@
   if(request.paths!==undefined&&request.mode!=="check")throw refuseLandV1("usage","usage");
   if(request.changeset!==undefined&&request.mode!=="check")throw refuseLandV1("usage","usage");
   changeset=request.changeset??(request.paths!==undefined?landVerifyChangesetV1(root,request.directory!,request.paths,{lane,title:request.options.title??""},limits):landChangesetV1(request.directory!,limits));
+  if(request.changeset===undefined&&(changeset.stage.closure!==undefined||changeset.stage.lockGroup!==undefined||Object.keys(changeset.stage.requires??{}).length))throw refuseLandV1("invalid","stage.invalid",{directory:request.directory??"",details:"prerequisite receipts require a batch"});
   if(!changeset.entries.length)throw refuseLandV1("refused","changeset.empty");
   lane=request.options.lane??changeset.stage.lane;
  }
```

## `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🟦️.ts`

Current live SHA-256 `fab0dc1777bb974e4459e3913cca9a12ee20cc6654ae6e80430ce45cffd77761`; sealed proposed SHA-256 `5232df624179eb7b9b659ee6bff8fecb65a9f9b361a100a11eb77ae258f320bc`.

```diff
--- current-live/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🟦️.ts
+++ proposed/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🟦️.ts
@@ -1,14 +1,15 @@
-import {existsSync,mkdirSync,renameSync,writeFileSync} from "node:fs";
-import {dirname,join,posix} from "node:path";
+import {existsSync,lstatSync,mkdirSync,realpathSync,rmSync,writeFileSync} from "node:fs";
+import {basename,dirname,join,posix,relative,resolve,sep} from "node:path";
 import {stageLockWorkspacesV1} from "./🫧️owners/🟦️.ts";
 import limitsPolicy from "../../../🚧️limits/🔣️.json" with {type:"json"};
 import {asynchronousLimitsInventoryV1} from "../../../🚧️limits/📁️inventory/🟦️.ts";
 import {limitsAllRootsV1} from "../../../🚧️limits/🟦️.ts";
 import {lockCheckV1} from "../../../🚧️limits/🔒️lock/🟦️.ts";
-import {landCheckoutV1,landChangesetV1,landDeleteV1,landHashV1,readLandStageV1} from "../../🟦️.ts";
+import {landAreaOfV1,landChangesetV1,landDeleteV1,landHashV1,landLockGroupIdentityV1,landStageWriteV1,readLandPolicyV1,readLandStageV1,type LandChangesetV1} from "../../🟦️.ts";
 import {runtimeParseTomlV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
 import {landLiveBytesV1} from "../../📖️live-read/🟦️.ts";
 import {withStageOverlayV1,type StageRunRequestV1,type StageRunResultV1} from "../🟦️.ts";
+import {stageBatchInputsV1} from "../🧺️batch-input/🟦️.ts";
 import {stageCargoEnvironmentV1,stageCargoIngressV1,STAGE_CARGO_PROTOCOL_V1,type StageCargoPortsV1} from "../🦀️cargo/🟦️.ts";
 import schema from "../🧬️schema/🔣️.json" with {type:"json"};
 import {refuseStageRunV1,stageRunTextV1,type StageRunTextKeyV1} from "../📖️texts/🟦️.ts";
@@ -22,6 +23,7 @@
 export type StageLockPlanV1=Readonly<{regenerate:readonly string[];remove:readonly string[];total:number}>;
 
 const rule=STAGE_LOCK_PROTOCOL_V1;
+const capacityWaitLine=new RegExp(rule.capacityWaitLine,"u");
 const isManifest=(path:string):boolean=>posix.basename(path)===rule.manifest;
 
 /** 🧷️ Names the workspaces a stage affects: those of the overlay whose inputs hold a changed manifest and, for deleted manifests, those of the live tree that held one (a workspace whose manifest is gone loses its lock). */
@@ -35,7 +37,6 @@
  return {regenerate:[...regenerate].sort(),remove:[...remove].sort(),total:new Set([...overlay.keys(),...live.keys()]).size};
 }
 
-const atomic=(path:string,bytes:Uint8Array):void=>{mkdirSync(dirname(path),{recursive:true});const temporary=path+"."+process.pid+".tmp";writeFileSync(temporary,bytes);renameSync(temporary,path);};
 /** 🩺️ The workspaces whose own Cargo.lock fails the lock check of `repo limits`, one check per workspace (manifest faults that no resolution repairs name no lock and are left out); `undefined` once cancelled. */
 async function stageLockFailingV1(overlay:string,workspaces:ReadonlyMap<string,Readonly<{members:readonly string[]}>>,signal?:AbortSignal):Promise<readonly string[]|undefined>{
  const parsed=new Map<string,unknown>(),toml=(source:string):unknown=>parsed.get(source)??parsed.set(source,runtimeParseTomlV1(source)).get(source),failing:string[]=[];
@@ -49,21 +50,42 @@
 const tail=(output:string):string=>output.split("\n").filter(Boolean).slice(-3).join(" | ").slice(0,300);
 
 /** 🎛️ A lock request: `stale` also regenerates every lock of the overlay that fails the lock check, whether or not the stage touches its manifests. */
-export type StageLockRequestV1=StageRunRequestV1&Readonly<{stale?:boolean}>;
-
-/** 🔐️ `repo stage lock`: regenerates, inside the overlay of the stage, the Cargo.lock of every workspace whose manifests the stage changes, adds or deletes (the path-dependency closure of the workspace, read from the overlay and, for deletions, from the live tree) with the offline Cargo ingress command of the protocol, one workspace after the other with a progress line each and cancellation between and during the calls; every lock must then resolve its manifests (the lock check of `repo limits`). Only when all of that holds are the locks written into the stage (a new base per live lock, a staged deletion for the lock of a vanished workspace), so a later `repo land` applies manifests and locks atomically; a failed or cancelled run stages nothing. With `stale` the locks that already fail the lock check are regenerated too; one of these that cannot be regenerated is named and fails the run, while every other lock is still staged.
+export type StageLockRequestV1=StageRunRequestV1&Readonly<{stale?:boolean;online?:boolean}>;
+
+/** 🔐️ `repo stage lock`: regenerates, inside the overlay of the stage, the Cargo.lock of every workspace whose manifests the stage changes, adds or deletes (the path-dependency closure of the workspace, read from the overlay and, for deletions, from the live tree) with the Cargo ingress command of the protocol (offline unless explicitly online), one workspace after the other with a progress line each and cancellation between and during the calls; every lock must then resolve its manifests (the lock check of `repo limits`). Only when all of that holds are the locks written into the stage (a new base per live lock, a staged deletion for the lock of a vanished workspace), so a later `repo land` applies manifests and locks atomically; a failed or cancelled run stages nothing. With `stale` the locks that already fail the lock check are regenerated too; one of these that cannot be regenerated is named and fails the run, while every other lock is still staged.
  * @see ../../🟦️.ts landCheckoutV1 the staging of a base */
 export async function stageLockV1(request:StageLockRequestV1,ports:StageLockPortsV1={},now:()=>number=Date.now):Promise<StageRunResultV1>{
+ return stageLockCoreV1(request,ports,now);
+}
+
+/** 🧺️ Resolves locks against disjoint staged inputs and publishes a separately receipted compact stage. */
+export async function stageLockBatchV1(request:StageLockRequestV1&Readonly<{inputs:readonly string[]}>,ports:StageLockPortsV1={},now:()=>number=Date.now):Promise<StageRunResultV1>{
+ const chosen=resolve(request.directory),output=join(realpathSync(dirname(chosen)),basename(chosen)),inputs=request.inputs.map(path=>realpathSync(resolve(path))),policy=ports.policy??readLandPolicyV1();
+ if(existsSync(output)||request.files.length||inputs.some(path=>{const inside=relative(path,output);return inside===""||(!inside.startsWith(".."+sep)&&inside!=="..");}))throw refuseStageRunV1("usage","usage");
+ const held=stageBatchInputsV1(request.root,inputs,policy);
+ return stageLockCoreV1({...request,directory:inputs[0]!},ports,now,{output,inputs,receipts:held.receipts});
+}
+
+async function stageLockCoreV1(request:StageLockRequestV1,ports:StageLockPortsV1,now:()=>number,batch?:Readonly<{output:string;inputs:readonly string[];receipts:Readonly<Record<string,string>>}>):Promise<StageRunResultV1>{
  const begin=now(),notice=request.notice??(()=>{}),text=(key:StageRunTextKeyV1,values:Record<string,string|number>={})=>stageRunTextV1(request.language,key,values),seconds=():number=>Math.round((now()-begin)/100)/10;
  const answer=(overlay:string,status:StageRunResultV1["status"],lines:readonly string[]):StageRunResultV1=>({version:1,command:"lock",stage:request.directory,overlay,status,seconds:seconds(),lines});
  if(request.files.length)throw refuseStageRunV1("usage","lock.files");
- const early=landChangesetV1(request.directory);
- if(!request.stale&&!early.entries.some(entry=>isManifest(entry.path)))return answer("","passed",[text("none.lock")]);
+ const early=batch===undefined?landChangesetV1(request.directory):stageBatchInputsV1(request.root,batch.inputs,ports.policy??readLandPolicyV1()).changeset;
+ if(batch===undefined&&!request.stale&&!early.entries.some(entry=>isManifest(entry.path)))return answer("","passed",[text("none.lock")]);
  return withStageOverlayV1(request,ports,async(overlay,changeset)=>{
   const entries=changeset.entries.filter(entry=>isManifest(entry.path)),changed=entries.map(entry=>entry.path),deleted=entries.filter(entry=>entry.op==="delete").map(entry=>entry.path);
   notice(text("progress.lock.scan"));
+  if(request.online)notice(text("progress.lock.online"));
   const inventory=async(root:string)=>(await asynchronousLimitsInventoryV1(root,limitsAllRootsV1(root),limitsPolicy,request.signal)).manifests;
-  const here=stageLockWorkspacesV1(overlay,await inventory(overlay),changed.filter(path=>existsSync(join(overlay,path)))),there=deleted.length?stageLockWorkspacesV1(request.root,await inventory(request.root)):new Map<string,{inputs:ReadonlySet<string>;members:readonly string[]}>();
+  const overlayInventory=await inventory(overlay),liveInventory=batch!==undefined||deleted.length?await inventory(request.root):[],here=stageLockWorkspacesV1(overlay,overlayInventory,changed.filter(path=>existsSync(join(overlay,path)))),there=deleted.length?stageLockWorkspacesV1(request.root,liveInventory):new Map<string,{inputs:ReadonlySet<string>;members:readonly string[]}>();
+  const inventoryKey=(paths:readonly string[])=>JSON.stringify([...paths].sort());
+  if(batch!==undefined){
+   const expected=new Set(liveInventory);
+   for(const entry of entries)if(entry.op==="delete")expected.delete(entry.path);else expected.add(entry.path);
+   if(request.signal?.aborted)return answer(overlay,"cancelled",[]);
+   const seen=new Set(overlayInventory),different=[...new Set([...expected,...seen])].sort().find(path=>expected.has(path)!==seen.has(path));
+   if(different!==undefined)return answer(overlay,"failed",[text("lock.batch.inventory",{path:different})]);
+  }
   const plan=stageLockPlanV1(here,there,changed,deleted,path=>existsSync(join(overlay,path)));
   notice(text("progress.lock.affected",{affected:plan.regenerate.length+plan.remove.length,total:plan.total}));
   let regenerate=plan.regenerate;
@@ -74,25 +96,109 @@
    notice(text("progress.lock.failing",{count:failing.length,total:here.size}));
    regenerate=[...new Set([...regenerate,...failing])].sort();
   }
-  if(!regenerate.length&&!plan.remove.length)return answer(overlay,"passed",[text(request.stale?"none.stale":"none.lock")]);
+  if(batch===undefined&&!regenerate.length&&!plan.remove.length)return answer(overlay,"passed",[text(request.stale?"none.stale":"none.lock")]);
+  const lockPaths=new Set([...regenerate,...plan.remove].map(workspace=>posix.join(workspace,rule.lock)));
+  const stagedLock=batch===undefined?undefined:changeset.entries.find(entry=>lockPaths.has(entry.path));
+  if(stagedLock!==undefined)return answer(overlay,"failed",[text("lock.batch.staged-lock",{path:stagedLock.path})]);
+  const stagedPaths=new Set(changeset.entries.map(entry=>entry.path)),closure=new Map<string,string|null>();
+  if(batch!==undefined)for(const name of new Set([...regenerate,...plan.remove]))for(const workspace of [here.get(name),there.get(name)])for(const path of workspace?.inputs??[])if(!stagedPaths.has(path)){
+   const live=join(request.root,path),view=join(overlay,path),before=existsSync(live)?landHashV1(landLiveBytesV1(live)):null,seen=existsSync(view)?landHashV1(landLiveBytesV1(view)):null;
+   if(before!==seen)return answer(overlay,"failed",[text("lock.batch.retained-input",{path,workspace:name,live:before??"-",overlay:seen??"-"})]);
+   closure.set(path,before);
+  }
+  const bases=new Map([...lockPaths].map(path=>{const file=join(request.root,path);return [path,existsSync(file)?landLiveBytesV1(file):undefined] as const;}));
   const lines:string[]=[],failed:string[]=[],locked:string[]=[],required=new Set(plan.regenerate),run=ports.cargo??stageCargoIngressV1,environment=stageCargoEnvironmentV1(request),store=rule.store,configuration=STAGE_CARGO_PROTOCOL_V1.defaultConfiguration;
+  const argumentsTemplate=request.online?rule.onlineArguments:rule.arguments;
   for(const [index,workspace] of regenerate.entries()){
    if(request.signal?.aborted)return answer(overlay,"cancelled",lines);
    notice(text("progress.lock",{index:index+1,count:regenerate.length,workspace}));
    const manifest=posix.join(workspace,rule.manifest);
-   let outcome:Awaited<ReturnType<typeof stageCargoIngressV1>>;
-   try{outcome=await run({root:request.root,overlay,store,configuration,arguments:rule.arguments.map(argument=>argument.replace("{manifest}",manifest)),environment,...request.signal?{signal:request.signal}:{}});}
+   let outcome:Awaited<ReturnType<typeof stageCargoIngressV1>>,capacityReported=false;
+   const line=(value:string):void=>{
+    if(capacityReported||request.signal?.aborted||!capacityWaitLine.test(value))return;
+    capacityReported=true;
+    notice(text("progress.lock.capacity",{index:index+1,count:regenerate.length,workspace}));
+   };
+   try{outcome=await run({root:request.root,overlay,store,configuration,arguments:argumentsTemplate.map(argument=>argument.replace("{manifest}",manifest)),environment,line,...request.signal?{signal:request.signal}:{}});}
    catch(error){if(request.signal?.aborted)return answer(overlay,"cancelled",lines);throw error;}
    if(outcome.status!==0){const line=text("lock.failed",{workspace,status:outcome.status??"-",detail:tail(outcome.output)});if(required.has(workspace))return answer(overlay,"failed",[line]);notice(line);failed.push(line);continue;}
    const unresolved=lockCheckV1(overlay,here.get(workspace)?.members??[]);
    if(unresolved.length){const found=unresolved.map(finding=>text("lock.unresolved",{file:finding.file,item:finding.item,code:finding.code}));if(required.has(workspace))return answer(overlay,"failed",found);failed.push(...found);continue;}
    locked.push(workspace);
   }
+  if(batch!==undefined){
+   if(request.signal?.aborted)return answer(overlay,"cancelled",lines);
+   if(failed.length)return answer(overlay,"failed",failed);
+   const policy=ports.policy??readLandPolicyV1();
+   const fresh=async():Promise<boolean>=>{
+    try{
+     if(request.signal?.aborted)return false;
+     if(inventoryKey(await inventory(request.root))!==inventoryKey(liveInventory)||request.signal?.aborted)return false;
+     const current=stageBatchInputsV1(request.root,batch.inputs,policy).receipts;
+     if(JSON.stringify(current)!==JSON.stringify(batch.receipts))return false;
+     for(const [path,before] of bases){const file=join(request.root,path),after=existsSync(file)?landLiveBytesV1(file):undefined;if((before===undefined?null:landHashV1(before))!==(after===undefined?null:landHashV1(after)))return false;}
+     for(const [path,before] of closure){const file=join(request.root,path),after=existsSync(file)?landHashV1(landLiveBytesV1(file)):null;if(before!==after)return false;}
+     return true;
+    }catch{return false;}
+   };
+   if(!await fresh())return request.signal?.aborted?answer(overlay,"cancelled",[]):answer(overlay,"failed",[text("lock.batch.changed")]);
+   const id=basename(batch.output).replace(/[^A-Za-z0-9._-]+/gu,"-").replace(/^[^A-Za-z0-9]+/u,"").slice(0,64)||"lock";
+   if(Object.hasOwn(batch.receipts,id))return answer(overlay,"failed",[text("lock.batch.output-id",{id})]);
+   const descriptor={version:1 as const,id,lane:changeset.stage.lane,title:"Batch Cargo locks",bases:{} as Record<string,string|null>,deletes:[] as string[],objects:{} as Record<string,string>,closure:readLandStageV1(batch.inputs[0]!).closure!,sourcePins:Object.fromEntries(closure),manifestInventory:landHashV1(new TextEncoder().encode(inventoryKey(liveInventory))),after:Object.keys(batch.receipts),requires:{...batch.receipts}};
+   const payloads=new Map<string,Uint8Array>(),originals=new Map<string,Uint8Array>();
+   for(const workspace of locked){
+    const path=posix.join(workspace,rule.lock),bytes=landLiveBytesV1(join(overlay,path)),before=bases.get(path),hash=landHashV1(bytes),base=before===undefined?null:landHashV1(before);
+    if(hash===base)continue;
+    descriptor.bases[path]=base;descriptor.objects[path]=hash;payloads.set(hash,bytes);if(before!==undefined)originals.set(base!,before);
+   }
+   for(const workspace of plan.remove){
+    const path=posix.join(workspace,rule.lock),before=bases.get(path);if(before===undefined)continue;
+    const base=landHashV1(before);descriptor.bases[path]=base;descriptor.deletes.push(path);originals.set(base,before);
+   }
+   const partitions:{paths:string[];bytes:number}[]=[{paths:[],bytes:0}];
+   for(const path of Object.keys(descriptor.bases).sort()){
+    const size=descriptor.objects[path]===undefined?0:payloads.get(descriptor.objects[path]!)!.byteLength;
+    if(size>policy.limits.maximumBytes)return answer(overlay,"failed",[text("lock.batch.output-limits")]);
+    let part=partitions[partitions.length-1]!;
+    if(part.paths.length>=policy.limits.maximumEntries||part.bytes+size>policy.limits.maximumBytes){part={paths:[],bytes:0};partitions.push(part);}
+    part.paths.push(path);part.bytes+=size;
+   }
+   if(batch.inputs.length+partitions.length>policy.cadence.batch.maximumChangesets)return answer(overlay,"failed",[text("lock.batch.output-limits")]);
+   const slices=partitions.map((part,index)=>{
+    const sliceId=index===0?id:`${id.slice(0,55)}-p${index}`;
+    const bases=Object.fromEntries(part.paths.map(path=>[path,descriptor.bases[path]!])),objects=Object.fromEntries(part.paths.filter(path=>Object.hasOwn(descriptor.objects,path)).map(path=>[path,descriptor.objects[path]!]));
+    return {...descriptor,id:sliceId,bases,objects,deletes:part.paths.filter(path=>descriptor.deletes.includes(path))};
+   });
+   if(new Set(slices.map(slice=>slice.id)).size!==slices.length||slices.some(slice=>Object.hasOwn(batch.receipts,slice.id)))return answer(overlay,"failed",[text("lock.batch.output-id",{id})]);
+   const changesets:LandChangesetV1[]=slices.map(slice=>({stage:slice,entries:Object.keys(slice.bases).sort().map(path=>({path,op:Object.hasOwn(slice.objects,path)?"write" as const:"delete" as const,base:slice.bases[path]!,after:slice.objects[path]??null,area:landAreaOfV1(path,policy).area})),bytes:new Map(Object.entries(slice.objects).map(([path,hash])=>[path,payloads.get(hash)!]))}));
+   const group=slices.length>1?{count:slices.length,sha256:landLockGroupIdentityV1(changesets)}:undefined;
+   if(existsSync(batch.output))return answer(overlay,"failed",[text("lock.batch.output-exists")]);
+   mkdirSync(batch.output);
+   const identity=lstatSync(batch.output);
+   try{
+    for(const [index,slice] of slices.entries()){
+     const directory=index===0?batch.output:join(batch.output,"parts",String(index));
+     if(index!==0)mkdirSync(directory,{recursive:true});
+     const objects=new Set(Object.values(slice.objects)),base=new Set(Object.values(slice.bases).filter((value):value is string=>value!==null));
+     for(const [folder,values,selected] of [["objects",payloads,objects],["base",originals,base]] as const)if(selected.size){mkdirSync(join(directory,folder));for(const hash of selected)writeFileSync(join(directory,folder,hash),values.get(hash)!,{flag:"wx"});}
+     if(index!==0)writeFileSync(join(directory,"stage.json"),JSON.stringify({...slice,lockGroup:group},null,1),{flag:"wx"});
+    }
+    if(!await fresh())return request.signal?.aborted?answer(overlay,"cancelled",[]):answer(overlay,"failed",[text("lock.batch.changed")]);
+    const current=lstatSync(batch.output,{throwIfNoEntry:false});
+    if(current?.dev!==identity.dev||current.ino!==identity.ino)return answer(overlay,"failed",[text("lock.batch.changed")]);
+    writeFileSync(join(batch.output,"stage.json"),JSON.stringify({...slices[0],...(group===undefined?{}:{lockGroup:group})},null,1),{flag:"wx"});
+    return {...answer(overlay,"passed",lines),stage:batch.output,...group===undefined?{}:{stages:slices.map((_,index)=>index===0?batch.output:join(batch.output,"parts",String(index)))} };
+   }finally{
+    const named=lstatSync(batch.output,{throwIfNoEntry:false});
+    if(named?.dev===identity.dev&&named.ino===identity.ino&&!existsSync(join(batch.output,"stage.json")))rmSync(batch.output,{recursive:true,force:true});
+   }
+  }
   const directory=request.directory,staged=new Set(readLandStageV1(directory).deletes);
   for(const workspace of locked){
    const path=posix.join(workspace,rule.lock),bytes=landLiveBytesV1(join(overlay,path)),held=existsSync(join(request.root,path))?landLiveBytesV1(join(request.root,path)):undefined;
-   if(held!==undefined&&landHashV1(held)===landHashV1(bytes)&&!existsSync(join(directory,"tree",path))){lines.push(text("lock.current",{path}));continue;}
-   landCheckoutV1(request.root,directory,[path],{lane:"",title:""},request.root);atomic(join(directory,"tree",path),bytes);lines.push(text("lock.staged",{path}));
+   const objects=readLandStageV1(directory).objects,alreadyStaged=objects===undefined?existsSync(join(directory,"tree",path)):Object.hasOwn(objects,path);
+   if(held!==undefined&&landHashV1(held)===landHashV1(bytes)&&!alreadyStaged){lines.push(text("lock.current",{path}));continue;}
+   landStageWriteV1(request.root,directory,path,bytes,request.root);lines.push(text("lock.staged",{path}));
   }
   for(const workspace of plan.remove){
    const path=posix.join(workspace,rule.lock);
@@ -100,5 +206,5 @@
    landDeleteV1(request.root,directory,[path],request.root);lines.push(text("lock.deleted",{path}));
   }
   return answer(overlay,failed.length?"failed":"passed",[...lines,...failed]);
- });
-}
+ },batch?.inputs);
+}
```

## `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/⌨️command/🟦️.ts`

Current live SHA-256 `4625766b32896869d44076e2bc0df59724ea71870a00bfe2b735517a5c5aa31e`; sealed proposed SHA-256 `419a6fdaa2cf8720b7ec8f2fb36b589dcc1705dffa505ddb688b0a2caf2d40fb`.

```diff
--- current-live/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/⌨️command/🟦️.ts
+++ proposed/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/⌨️command/🟦️.ts
@@ -3,7 +3,7 @@
 import {writeDiagnosticLineV1,writeResultLineV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
 import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
 import {STAGE_RUN_PROTOCOL_V1,stageTestV1,stageTypecheckV1,type StageRunCommandV1,type StageRunLanguageV1,type StageRunResultV1} from "../🟦️.ts";
-import {stageLockV1} from "../🔒️lock/🟦️.ts";
+import {stageLockBatchV1,stageLockV1} from "../🔒️lock/🟦️.ts";
 import {landBrakeV1} from "../../🧯️brake/🟦️.ts";
 import {stageCargoV1,type StageCargoPortsV1} from "../🦀️cargo/🟦️.ts";
 import {stageQuickCheckV1} from "../⚡️quickcheck/🟦️.ts";
@@ -15,8 +15,8 @@
 export type StageCommandPortsV1=Readonly<{directory?:string;notice?:(line:string)=>void;run?:StageCargoPortsV1}>;
 
 /** 🧮️ Reads `stage test|typecheck|lock|cargo|quickcheck <stage> [--store=<store>] [--configuration=<configuration>] [--resync] [--json] [--language en|de] [--] [<file>...]`; `--stale` belongs to `lock` alone. */
-export function stageArgumentsV1(args:readonly string[]):Readonly<{command:StageRunCommandV1;stage:string;files:readonly string[];json:boolean;resync:boolean;stale?:true;store?:string;configuration?:string;language?:StageRunLanguageV1}>{
- const words:string[]=[],files:string[]=[];let json=false,resync=false,stale=false,language:string|undefined,store:string|undefined,configuration:string|undefined,tail=false;
+export function stageArgumentsV1(args:readonly string[]):Readonly<{command:StageRunCommandV1;stage:string;files:readonly string[];json:boolean;resync:boolean;stale?:true;batch?:true;online?:true;store?:string;configuration?:string;language?:StageRunLanguageV1}>{
+ const words:string[]=[],files:string[]=[];let json=false,resync=false,stale=false,batch=false,online=false,language:string|undefined,store:string|undefined,configuration:string|undefined,tail=false;
  for(let index=0;index<args.length;index++){
   let argument=args[index]!;
   if(tail){files.push(argument);continue;}
@@ -24,6 +24,8 @@
   if(argument==="--json"){json=true;continue;}
   if(argument==="--resync"){resync=true;continue;}
   if(argument==="--stale"){stale=true;continue;}
+  if(argument===STAGE_RUN_PROTOCOL_V1.lockBatchOption){batch=true;continue;}
+  if(argument===STAGE_RUN_PROTOCOL_V1.lockOnlineOption){online=true;continue;}
   if(argument==="--language"||argument.startsWith("--language=")){
    const value=argument==="--language"?args[++index]:argument.slice(11);
    if(value===undefined)throw refuseStageRunV1("usage","option.value",{option:"--language"});
@@ -43,11 +45,13 @@
  const command=words[0] as StageRunCommandV1;
  if(words.length<2||!(STAGE_RUN_PROTOCOL_V1.commands as readonly string[]).includes(command))throw refuseStageRunV1("usage","usage");
  if(stale&&command!=="lock")throw refuseStageRunV1("usage","option.unknown",{option:"--stale"});
- return {command,stage:words[1]!,files,json,resync,...stale?{stale}:{},...store===undefined?{}:{store},...configuration===undefined?{}:{configuration},...language===undefined?{}:{language:language as StageRunLanguageV1}};
+ if(online&&command!=="lock")throw refuseStageRunV1("usage","option.unknown",{option:STAGE_RUN_PROTOCOL_V1.lockOnlineOption});
+ if(batch&&(command!=="lock"||files.length<2))throw refuseStageRunV1("usage","usage");
+ return {command,stage:words[1]!,files,json,resync,...stale?{stale}:{},...batch?{batch}:{},...online?{online}:{},...store===undefined?{}:{store},...configuration===undefined?{}:{configuration},...language===undefined?{}:{language:language as StageRunLanguageV1}};
 }
 
 /** 🖨️ Renders a result: the lines of the gate and the verdict. */
-export const renderStageResultV1=(result:StageRunResultV1,language:StageRunLanguageV1):string=>[...result.lines,stageRunTextV1(language,`verdict.${result.status}` as "verdict.passed",{command:result.command,seconds:result.seconds})].join("\n");
+export const renderStageResultV1=(result:StageRunResultV1,language:StageRunLanguageV1):string=>[...result.lines,...result.stages===undefined?[]:[stageRunTextV1(language,"lock.output-group"),...result.stages.map(path=>stageRunTextV1(language,"lock.output-stage",{path}))],stageRunTextV1(language,`verdict.${result.status}` as "verdict.passed",{command:result.command,seconds:result.seconds})].join("\n");
 
 /** ▶️ Runs `repo stage test|typecheck|lock|cargo|quickcheck <stage>`; it keeps the class of its parent and only the compilers it spawns run in the build class (`🪜️priority`); Ctrl-C and SIGTERM cancel as a landing does (`landCancelV1`): the running test and its own process tree end (a process that left the tree is never signalled), a second signal or the grace ends the command at once. Exit code: 0 passed, 1 failed, 2 refused, 3 not verified, 130 cancelled. */
 export async function runStageCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void=writeResultLineV1,ports:StageCommandPortsV1={}):Promise<number>{
@@ -58,8 +62,8 @@
   const cancel=landCancelV1((key,values)=>notice(landTextV1(shown,key,values)));
   let result:StageRunResultV1;
   try{
-   const request={root,directory:resolve(ports.directory??process.cwd(),options.stage),files:options.files,language:shown,environment,cwd:ports.directory??process.cwd(),notice,signal:cancel.signal,resync:options.resync,...options.stale?{stale:options.stale}:{},...options.store===undefined?{}:{store:options.store},...options.configuration===undefined?{}:{configuration:options.configuration}};
-   result=await ({test:stageTestV1,typecheck:stageTypecheckV1,lock:stageLockV1,cargo:stageCargoV1,quickcheck:(input:Parameters<typeof stageQuickCheckV1>[0])=>stageQuickCheckV1(input)})[options.command](request,ports.run);
+   const request={root,directory:resolve(ports.directory??process.cwd(),options.stage),files:options.files,language:shown,environment,cwd:ports.directory??process.cwd(),notice,signal:cancel.signal,resync:options.resync,...options.stale?{stale:options.stale}:{},...options.online?{online:options.online}:{},...options.store===undefined?{}:{store:options.store},...options.configuration===undefined?{}:{configuration:options.configuration}};
+   result=options.batch?await stageLockBatchV1({...request,files:[],inputs:options.files.map(path=>resolve(request.cwd,path))},ports.run):await ({test:stageTestV1,typecheck:stageTypecheckV1,lock:stageLockV1,cargo:stageCargoV1,quickcheck:(input:Parameters<typeof stageQuickCheckV1>[0])=>stageQuickCheckV1(input)})[options.command](request,ports.run);
   }finally{cancel.close();}
   write(options.json?JSON.stringify(result,null,2):renderStageResultV1(result,shown));
   return result.status==="passed"?0:result.status==="failed"?1:result.status==="unverified"?3:result.status==="banned"?5:130;
```

## `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🧬️schema/🔣️.json`

Current live SHA-256 `8864a78ff75de1f29bc7ab36545c8491812869514c09bf9e52fb4e7785ff3378`; sealed proposed SHA-256 `6ae3a542f62d5785167b4961ae68f668ad2bae92c452994a44cb4b07260c1fb9`.

```diff
--- current-live/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🧬️schema/🔣️.json
+++ proposed/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🧬️schema/🔣️.json
@@ -15,6 +15,8 @@
         "maximumOverlayCharacters": 64,
         "fallbackLabel": "stage",
         "commands": ["test", "typecheck", "lock", "cargo", "quickcheck"],
+        "lockBatchOption": "--batch",
+        "lockOnlineOption": "--online",
         "niceness": 10,
         "realFolders": ["✏️s", ".🧬semio", "🌎️hub"],
         "mirrorSkip": ["node_modules", "target", ".git", "🗑️generated"],
@@ -45,7 +47,9 @@
         "store": "isolated",
         "manifest": "Cargo.toml",
         "lock": "Cargo.lock",
-        "arguments": ["update", "--workspace", "--offline", "--manifest-path", "{manifest}"]
+        "arguments": ["update", "--workspace", "--offline", "--manifest-path", "{manifest}"],
+        "onlineArguments": ["update", "--workspace", "--manifest-path", "{manifest}"],
+        "capacityWaitLine": "^(?:\\[tools\\] cargo waits for machine capacity\\.$|\\[capacity\\] waiting )"
       }
     },
     "NativeCompiler": {
@@ -82,6 +86,7 @@
         "version": {"const": 1},
         "command": {"enum": ["test", "typecheck", "lock", "cargo", "quickcheck"]},
         "stage": {"type": "string"},
+        "stages": {"type": "array", "minItems": 2, "uniqueItems": true, "items": {"type": "string", "minLength": 1}},
         "overlay": {"type": "string"},
         "status": {"enum": ["passed", "failed", "unverified", "cancelled", "banned"]},
         "seconds": {"type": "number", "minimum": 0},
```

## `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts`

Current live SHA-256 `d533308eb3e59a7c48dbf0e612964f959488d5d17e490e24369b53320ad1c482`; sealed proposed SHA-256 `84e548e8a072a3e94f593cef1fa0ac209320229b95d547e5ee59b0ca523f220e`.

```diff
--- current-live/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts
+++ proposed/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts
@@ -6,6 +6,7 @@
 import {constants,copyFileSync,existsSync,lstatSync,mkdirSync,realpathSync,renameSync,rmSync,statSync,unlinkSync,writeFileSync} from "node:fs";
 import {basename,dirname,join,resolve} from "node:path";
 import {landCacheDirectoryV1,landBaseProblemsV1,landChangesetV1,landPathV1,readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
+import {stageBatchInputsV1} from "./🧺️batch-input/🟦️.ts";
 import {landOverlayBaseV1} from "../🏠️overlay-base/🟦️.ts";
 import {landBuildOverlayV1,landCloneTreeV1,landOverlayMarkerV1,landRemoveOverlayV1,landUpdateTreeV1} from "../🪟️overlay/🟦️.ts";
 import {readPatchStageV1} from "./🩹️patch/🟦️.ts";
@@ -32,7 +33,7 @@
 /** 🎬️ The commands of `repo stage`. */
 export type StageRunCommandV1="test"|"typecheck"|"lock"|"cargo"|"quickcheck";
 /** 🧾️ The verdict of a run: a result of the land check, named by the command that ran. */
-export type StageRunResultV1=Readonly<{version:1;command:StageRunCommandV1;stage:string;overlay:string;status:"passed"|"failed"|"unverified"|"cancelled"|"banned";seconds:number;lines:readonly string[]}>;
+export type StageRunResultV1=Readonly<{version:1;command:StageRunCommandV1;stage:string;stages?:readonly string[];overlay:string;status:"passed"|"failed"|"unverified"|"cancelled"|"banned";seconds:number;lines:readonly string[]}>;
 /** 🔌️ The seams of a run; tests replace them, the defaults are the land gates. */
 export type StageRunPortsV1=Readonly<Pick<LandGatePortsV1,"tests"|"typecheck"|"affected">&{remote?:LandRemotePortV1|null;fleet?:StageFleetPolicyV1;build?:typeof landBuildOverlayV1;policy?:LandPolicyV1;overlayBase?:string;rule?:typeof STAGE_RUN_PROTOCOL_V1;journal?:StageSyncJournalV1|null;now?:()=>number;pool?:StagePoolPolicyV1&Readonly<{images?:import("./💿️images/🟦️.ts").StageImagesPortsV1;count?:number}>;omitted?:OmittedFoldersV1;cloneTree?:CloneTreeV1}>;
 /** 🎛️ What one run needs besides its ports. */
@@ -149,10 +150,10 @@
 
 /** 🧱️ Takes an overlay of the pool, brings it up to date with live plus stage and hands it to `body` under the overlay lock: the rows of the change journal since the last complete sync, or a walk when the journal cannot vouch; what the last run wrote or staged is taken back first and proven against the live tree. An overlay whose build never finished is set aside, never repaired; the marker, written when a build is complete, means finished, and the state after the run is judged by the record, which stays open with `gated`: the next run lists what changed since then. So the lock is free as soon as the body ends or calls `release` (after which it must not touch the overlay), and a killed body costs no rebuild.
  * @see ./🎰️pool/🟦️.ts */
-export async function withStageOverlayV1<T>(request:StageRunRequestV1,ports:StageRunPortsV1,body:(overlay:string,changeset:LandChangesetV1,policy:LandPolicyV1,release:()=>Promise<void>)=>Promise<T>):Promise<T>{
+export async function withStageOverlayV1<T>(request:StageRunRequestV1,ports:StageRunPortsV1,body:(overlay:string,changeset:LandChangesetV1,policy:LandPolicyV1,release:()=>Promise<void>)=>Promise<T>,batchDirectories?:readonly string[]):Promise<T>{
  const policy=ports.policy??readLandPolicyV1(),notice=request.notice??(()=>{}),text=(key:StageRunTextKeyV1,values:Record<string,string|number>={})=>stageRunTextV1(request.language,key,values),now=ports.now??Date.now;
  if(!existsSync(request.directory)||!statSync(request.directory).isDirectory())throw refuseStageRunV1("missing","stage.missing",{directory:request.directory});
- const directory=realpathSync(request.directory),changeset=landChangesetV1(directory,policy);
+ const directory=realpathSync(request.directory),changeset=batchDirectories===undefined?landChangesetV1(directory,policy):stageBatchInputsV1(request.root,batchDirectories,policy).changeset;
  if(ports.overlayBase===undefined)machineStateUnindexedV1(landOverlayBaseV1(request.root,request.environment));
  const base=ports.overlayBase??landOverlayBaseV1(request.root,request.environment),rule=STAGE_RUN_PROTOCOL_V1,pool=ports.pool??STAGE_POOL_POLICY_V1,omitted=ports.omitted??OMITTED_FOLDERS_V1,maximum=(ports.rule??rule).maximumOverlayCharacters;
  const longest=join(base,pool.prefix+"0");
```

## `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/📖️texts/🔣️.json`

Current live SHA-256 `d713fe785a60ada6ad7d12d0f67ba3acad1cc4e15552ea35c30d2dcc670c164a`; sealed proposed SHA-256 `c4b4d2d1b381b14634dc7f317e78f4a7cc43f3cafee29a8572daee2a1d99f8bd`.

```diff
--- current-live/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/📖️texts/🔣️.json
+++ proposed/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/📖️texts/🔣️.json
@@ -6,10 +6,12 @@
     "de"
   ],
   "messages": {
+    "lock.output-stage": {"en": "Output stage: {path}", "de": "Ausgabe-Stage: {path}"},
+    "lock.output-group": {"en": "Land every output stage together with its input stages:", "de": "Alle Ausgabe-Stages zusammen mit ihren Eingabe-Stages landen:"},
     "verdict.banned": {"en": "stage {command} not green after {seconds} s: a banned test file was not run; nothing failed.", "de": "stage {command} nach {seconds} s nicht grün: eine verbotene Testdatei wurde nicht ausgeführt; nichts ist fehlgeschlagen."},
     "usage": {
-      "en": "Expected: repo stage quickcheck <stage> [--json] [--language en|de] | repo stage test <stage> [--resync] [--json] [--language en|de] [--] [<file>...] | repo stage typecheck <stage> [--resync] [--json] [--language en|de] [--] [<file>...] | repo stage lock <stage> [--stale] [--resync] [--json] [--language en|de] | repo stage cargo <stage> [--store=shared|isolated] [--configuration=prototype|release] [--json] [--language en|de] -- <cargo args>",
-      "de": "Erwartet: repo stage quickcheck <Stage> [--json] [--language en|de] | repo stage test <Stage> [--resync] [--json] [--language en|de] [--] [<Datei>...] | repo stage typecheck <Stage> [--resync] [--json] [--language en|de] [--] [<Datei>...] | repo stage lock <Stage> [--stale] [--resync] [--json] [--language en|de] | repo stage cargo <Stage> [--store=shared|isolated] [--configuration=prototype|release] [--json] [--language en|de] -- <Cargo-Argumente>"
+      "en": "Expected: repo stage quickcheck <stage> [--json] [--language en|de] | repo stage test <stage> [--resync] [--json] [--language en|de] [--] [<file>...] | repo stage typecheck <stage> [--resync] [--json] [--language en|de] [--] [<file>...] | repo stage lock <stage> [--stale] [--online] [--resync] [--json] [--language en|de] | repo stage lock <output> --batch [--stale] [--online] -- <input-stage>... | repo stage cargo <stage> [--store=shared|isolated] [--configuration=prototype|release] [--json] [--language en|de] -- <cargo args>",
+      "de": "Erwartet: repo stage quickcheck <Stage> [--json] [--language en|de] | repo stage test <Stage> [--resync] [--json] [--language en|de] [--] [<Datei>...] | repo stage typecheck <Stage> [--resync] [--json] [--language en|de] [--] [<Datei>...] | repo stage lock <Stage> [--stale] [--online] [--resync] [--json] [--language en|de] | repo stage lock <Ausgabe> --batch [--stale] [--online] -- <Eingabe-Stage>... | repo stage cargo <Stage> [--store=shared|isolated] [--configuration=prototype|release] [--json] [--language en|de] -- <Cargo-Argumente>"
     },
     "option.unknown": {
       "en": "Unknown option for stage: {option}",
@@ -91,6 +93,10 @@
       "en": "[stage] type-checking {count} file(s)",
       "de": "[stage] prüfe die Typen von {count} Datei(en)"
     },
+    "progress.lock.online": {
+      "en": "[stage] Cargo may resolve missing dependencies through the configured registry",
+      "de": "[stage] Cargo darf fehlende Abhängigkeiten über die konfigurierte Registry auflösen"
+    },
     "progress.lock.scan": {
       "en": "[stage] looking for Cargo workspaces in the overlay",
       "de": "[stage] suche Cargo-Workspaces im Overlay"
@@ -111,6 +117,10 @@
       "en": "[stage] ({index}/{count}) locking {workspace}",
       "de": "[stage] ({index}/{count}) sperre {workspace}"
     },
+    "progress.lock.capacity": {
+      "en": "[stage] ({index}/{count}) waiting for machine capacity to lock {workspace}",
+      "de": "[stage] ({index}/{count}) warte auf Rechnerkapazität für {workspace}"
+    },
     "progress.cargo": {
       "en": "[stage] cargo {arguments} in the overlay (store {store}, configuration {configuration})",
       "de": "[stage] cargo {arguments} im Overlay (Speicher {store}, Konfiguration {configuration})"
@@ -230,6 +240,34 @@
     "cargo.run": {
       "en": "[stage] log of the inner run {id}: {path}",
       "de": "[stage] Protokoll des inneren Laufs {id}: {path}"
+    },
+    "lock.batch.inventory": {
+      "en": "Cargo manifest inventory differs in the batch overlay at {path}",
+      "de": "Das Verzeichnis der Cargo-Manifeste im Batch-Overlay weicht bei {path} ab"
+    },
+    "lock.batch.staged-lock": {
+      "en": "{path} is already staged by a batch input; remove it from the source stages",
+      "de": "{path} ist bereits in einer Batch-Eingabe vorbereitet; entferne sie aus den Quell-Stages"
+    },
+    "lock.batch.retained-input": {
+      "en": "{workspace} uses {path}, which differs between the live tree ({live}) and the batch overlay ({overlay})",
+      "de": "{workspace} verwendet {path}, das sich zwischen Arbeitsbaum ({live}) und Batch-Overlay ({overlay}) unterscheidet"
+    },
+    "lock.batch.changed": {
+      "en": "Cargo manifests, retained inputs, staged sources, or lock files changed during the batch",
+      "de": "Cargo-Manifeste, beibehaltene Eingaben, vorbereitete Quellen oder Lockdateien haben sich während des Batch geändert"
+    },
+    "lock.batch.output-id": {
+      "en": "The lock output stage ID {id} is already used by a batch input",
+      "de": "Die ID {id} des Lock-Ausgabe-Stages wird bereits von einer Batch-Eingabe verwendet"
+    },
+    "lock.batch.output-limits": {
+      "en": "The lock output exceeds the configured stage entry or byte limit",
+      "de": "Die Lock-Ausgabe überschreitet die konfigurierte Anzahl oder Bytegröße für einen Stage"
+    },
+    "lock.batch.output-exists": {
+      "en": "The lock output stage appeared while the batch was running",
+      "de": "Der Lock-Ausgabe-Stage wurde während des Batch angelegt"
     },
     "lock.failed": {
       "en": "{workspace}: cargo ended with status {status}: {detail}",
```
