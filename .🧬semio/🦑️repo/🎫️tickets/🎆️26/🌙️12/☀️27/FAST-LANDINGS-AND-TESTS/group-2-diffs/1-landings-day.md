# Part 1: landings-day

**What changes for you when you land.** A file that moved on live is now merged three-way by default (`--no-rebase` refuses it as before), and a conflict refuses the landing and names the three texts; you can stop before the apply (`--hold`, `--await-release`), a red gate ends the others early, affected tests run in parts and what is left out is named, and new quick gates look at the Cargo workspace, the repo tools, dangling imports and gaps already on live.

**What could go wrong.** This is the largest part and it rewrites the gate runner and the overlay build, so a mistake here can refuse good landings for everyone or pass one that should have been refused; a merged file can be wrong in meaning although it fits as text, and a landing can land on files that changed after its checks read them (it now says so).

**How it is taken back.** It lands as one stage with the other parts, so the normal way back is `repo land rollback <id>` of the whole landing, which restores the earlier bytes and refuses if a landed file changed afterwards. The other parts build on its gates and flow, so it cannot be taken out alone.

The merge changes of this round (what resolves by itself, the three texts at a conflict, the merged files and the late changes in the last lines) are part of the diff below.

## Diff against live

### `💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts` (2 lines)  · tool file

```diff
@@ live 64, new 64 @@
 /** 🔬️ The smoke of a staged binary: it prints its help and exits cleanly within the declared time. */
 export function greenSmokeV1(binary:string):boolean{
- const run=spawnSync(binary,["--help"],{stdio:"ignore",timeout:P.smokeProbeMilliseconds});
+ const run=spawnSync(binary,["--help"],{stdio:"ignore",env:process.env,timeout:P.smokeProbeMilliseconds});
  return run.status===0&&run.signal===null;
 }
```

### `📚️library/🏗️build/🌐️remote-execution/🚀️offload/📜️action/🟦️.ts` (8 lines)  · tool file

```diff
@@ live 59, new 59 @@
 export type OffloadUploadStageV1=typeof schema.definitions.UploadStage.enum[number];
 
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…269⟩ad. Resolves to a decline when an input cannot be read or the policy bounds are exceeded. */
+⟨…269⟩ad. Resolves to a decline when an input cannot be read or the policy bounds are exceeded. `onStage` names each stage as it begins, with the number of blobs it works
+  ⤷  on: all of them when the store is asked (`missing`), the lacking ones when they travel (`write`). */
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…179⟩ignal?:AbortSignal;digest?:(path:string)=>string|null;onStage?:(stage:OffloadUploadStageV1)=>void}>):Promise<OffloadActionV1|Readonly<{declined:OffloadReasonV1;deta
-  ⤷ il:string}>>{
+⟨…179⟩ignal?:AbortSignal;digest?:(path:string)=>string|null;onStage?:(stage:OffloadUploadStageV1,blobs?:number)=>void}>):Promise<OffloadActionV1|Readonly<{declined:Offloa
+  ⤷ dReasonV1;detail:string}>>{
  input.onStage?.("prepare");
  const {spec,content,instance,platform,signal}=input,blobs=new Map<string,{digest:OffloadDigestV1;path?:string;bytes?:Uint8Array}>(),root:Node={files:⟨33 more…⟩
@@ live 93, new 93 @@
  try{
  signal?.throwIfAborted();
- input.onStage?.("missing");
+ input.onStage?.("missing",blobs.size);
  const absent=new Set((await content.missing(instance,[...blobs.values()].map(row=>({hash:row.digest.hash,size:row.digest.size_bytes})),signal,lease))⟨21 more…⟩
  signal?.throwIfAborted();
@@ live 122, new 122 @@
   if(failed)throw firstError;
  };
- input.onStage?.("write");
+ input.onStage?.("write",rows.length);
  await send(rows,signal);
  signal?.throwIfAborted();
```

### `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts` (20 lines)  · tool file

```diff
@@ live 10, new 10 @@
 import {fleetHeadersV1} from "../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
 import {remoteExecutionOriginV1} from "../../../🌡️load/🟦️.ts";
-import {shipOffloadActionV1} from "../../📜️action/🟦️.ts";
+import {shipOffloadActionV1,type OffloadUploadStageV1} from "../../📜️action/🟦️.ts";
 import {executeOffloadV1,offloadExecuteBudgetMillisecondsV1,readOffloadOutputsV1,runBoundedOffloadPhaseV1,type OffloadExecutionV1,type OffloadStageV1}⟨29 more…⟩
 import {openOffloadSessionV1,type OffloadSessionV1} from "../../🟦️.ts";
@@ live 53, new 53 @@
 
 /** 🔌️ The seams of one remote test run; tests replace them (a fake scheduler answers `execute`, an in-memory store backs the session), production use⟨15 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…277⟩|undefined>;sleep?:(milliseconds:number,signal:AbortSignal)=>Promise<void>;now?:()=>number}>;
+⟨…277⟩|undefined>;sleep?:(milliseconds:number,signal:AbortSignal)=>Promise<void>;now?:()=>number;phase?:typeof runBoundedOffloadPhaseV1}>;
 
 /** 🔁️ The reasons after which the next Ready machine is tried: the machine had no room, refused the file (not Ready, replica behind, other file conte⟨35 more…⟩
 const NEXT_MACHINE_V1:ReadonlySet<OffloadReasonV1>=new Set<OffloadReasonV1>(["no-idle-machine","no-compatible-worker","queue-timeout","worker-policy"]⟨2 more…⟩
 
-/** 🏁️ How one remote test run ended: the origin that ran the file with its structured result, its exit status and its output; or a reason to run the file here. A failing
-  ⤷  test file is a result, never a reason to run it again here. */
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…119⟩amed:boolean;seconds:number}>|Readonly<{kind:"local";reason:OffloadReasonV1;detail:string;worker?:string;fault?:CheckoutTestFaultV1;retryAfterMilliseconds?:number}>
-  ⤷ |Readonly<{kind:⟨93…⟩
+⟨…119⟩amed:boolean;seconds:number}>|Readonly<{kind:"local";reason:OffloadReasonV1;detail:string;submitted:boolean;worker?:string;fault?:CheckoutTestFaultV1;retryAfterMill
+  ⤷ iseconds?:number}>|Readonly<{kind:⟨93…⟩
+/** 🏁️ How one remote test run ended: the origin that ran the file with its structured result, its exit status and its output; or a reason to run the file here. A failing
+  ⤷  test file is a result, never a reason to run it again here. `submitted` of a `local` outcome says whether this call handed a request to the scheduler: `false` means no 
+  ⤷ worker can have seen it, `true` means it was handed over at least once, whatever happened afterwards. */
 
 /** 🧷️ Where the memos of the offload of one checkout live: the git-ignored `.cache/f/offload-test` below its root, never the root itself (a memo rewr⟨94 more…⟩
@@ live 67, new 67 @@
 /** 🚀️ Hands one test file to an idle Ready machine of the fleet and waits for it: takes the Ready machines of this platform from their readiness reco⟨1771 more…⟩
 export async function offloadCheckoutTestV1(input:Readonly<{target?:Readonly<{platform:CheckoutExecutionPlatformV1;worker?:string}>;root:string;memoRo⟨567 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…157⟩ocal",reason,detail:detail.slice(0,CHECKOUT_TEST_POLICY_V1.limits.maximumDetailCharacters),...retryAfterMilliseconds===undefined?{}:{retryAfterMilliseconds},...work
-  ⤷ er===undefined?{⟨107…⟩
+⟨…157⟩ocal",reason,detail:detail.slice(0,CHECKOUT_TEST_POLICY_V1.limits.maximumDetailCharacters),submitted,...retryAfterMilliseconds===undefined?{}:{retryAfterMillisecond
+  ⤷ s},...worker===undefined?{⟨107…⟩
+ let submitted=false;
  try{
   const replica=ports.replica??fleetCheckoutReplicaV1(input.root,undefined,undefined,checkoutPollReadV1(input.root,input.environment));
@@ live 99, new 100 @@
     for(const [after,bytes] of input.overlay?.bytes??[]){const path=join(staging,after);writeFileSync(path,bytes);shipped.set(checkoutTestOverlayInput⟨17 more…⟩
     const platform=checkoutTestPlatformV1(host,origin,pin,klass,need,queued,undefined,[...avoided]);
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-    const phase=await runBoundedOffloadPhaseV1(signal=>(ports.ship??shipOffloadActionV1)({spec:{files:shipped,arguments:[checkoutTestPro⟨281…⟩
-⟨…184⟩,content:checkoutContentRecoveryV1(content,ports.now,ports.sleep),instance,platform,signal}),{cancelled,milliseconds:policy.timeouts.uploadMilliseconds,discard:valu
-  ⤷ e=>{if(!("declin⟨53…⟩
+    const phase=await (ports.phase??runBoundedOffloadPhaseV1)(signal=>(ports.ship??shipOffloadActionV1)({spec:{files:shipped,arguments:[checkoutTestPro⟨331…⟩
+⟨…199⟩,content:checkoutContentRecoveryV1(content,ports.now,ports.sleep),instance,platform,signal,onStage:(stage,blobs)=>{uploading={stage,blobs};}}),{cancelled,millisecon
+  ⤷ ds:policy.timeouts.uploadMilliseconds,discard:value=>{if(!("declin⟨53…⟩
-    if(phase.kind==="timeout")return local("infrastructure",checkoutTestBothV1("detail.upload"));
+    const clock=ports.now??Date.now,uploadStarted=clock();
+    let uploading:Readonly<{stage:OffloadUploadStageV1;blobs?:number|undefined}>={stage:"prepare"};
+    if(phase.kind==="timeout")return 
+  ⤷ local("infrastructure",checkoutTestBothV1(`detail.upload-${uploading.stage}`,{seconds:Math.round((clock()-uploadStarted)/1000),blobs:uploading.blobs??"?"}));
     if(phase.kind==="cancelled")return local("cancelled");
     const built=phase.value;
@@ live 111, new 114 @@
     const following:{current?:ChunkFollowV1}={},begin=():void=>{if(input.onOutput!==undefined&&following.current===undefined)following.current=followC⟨286 more…⟩
     try{
+     if(!placement.signal.aborted)submitted=true;
      execution=await (ports.execute??executeOffloadV1)({deadlineMilliseconds:seconds*1000+waitMs,executeMilliseconds:offloadExecuteBudgetMillisecondsV⟨597 more…⟩
     }catch(error){if(!bounced)throw error;}finally{cancelled.removeEventListener("abort",abortPlacement);void built.release();await following.current?⟨9 more…⟩
@@ live 122, new 126 @@
     if(lacking!==undefined)return{kind:"unmet",origin:lacking.origin,unmet:lacking.unmet,detail:checkoutTestBothV1("detail.unmet",{needs:lacking.unmet⟨67 more…⟩
     const faulted=checkoutTestFaultOfV1(outputs.stdout);
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-    if(faulted!==undefined)return{kind:"local",reason:"remote-failed-local-redo",worker:faulted.origin,detail:checkoutTestBothV1("detail.fault",{origin:faulted.origin,rea
-  ⤷ ⟨255…⟩
+    if(faulted!==undefined)return{kind:"local",reason:"remote-failed-local-redo",submitted,worker:faulted.origin,detail:checkoutTestBothV1("detail.fault",{origin:faulted.
+  ⤷ origin,rea⟨255…⟩
     const ran=execution.origin==="fleet"?undefined:execution.origin;
     if(outputs.exitCode!==0&&outputs.exitCode!==1)return local("remote-failed-local-redo",checkoutTestBothV1("detail.exit",{code:outputs.exitCode,tail⟨94 more…⟩
```

### `📚️library/🏗️build/🏡️resident/📜️journal/⌨️main/🟦️.ts` (1 lines)  · tool file

```diff
@@ live 20, new 20 @@
    return ensureResidentWatcherV1();
   },
+  renewWatcher:async()=>{await hub?.stop();},
   release:async()=>{await hub?.stop();},
  });
```

### `📚️library/🏗️build/🏡️resident/📜️journal/🟦️.ts` (16 lines)  · tool file

```diff
@@ live 183, new 183 @@
 export type ChangeJournalOpenRequestV1=Readonly<{root:string;directory:string}>;
 
-/** 🏠️ Everything one host run needs: the services it opens share one watcher factory (and so one native watcher process). */
+/** 🏠️ Everything one host run needs: the services it opens share one watcher factory (and so one native watcher process); `renewWatcher` ends that process after a 
+  ⤷ service found it deaf, and no service opens before it ended. */
 export type ChangeJournalHostOptionsV1=Readonly<{
  directory:string;fence:string;exclude:ChangeJournalServiceOptionsV1["exclude"];binary?:string;watcherPolicy:Record<string,unknown>;createSupervisor:C⟨20 more…⟩
- policy?:ChangeJournalPolicyV1;now?:()=>number;log?:(kind:string,detail:string)=>void;maximumRoots?:number;idleHostMilliseconds?:number;pollMilliseconds?:number;residentB
-  ⤷ ytes?:()=>number;
+ renewWatcher?:()=>Promise<void>;policy?:ChangeJournalPolicyV1;now?:()=>number;log?:(kind:string,detail:string)=>void;maximumRoots?:number;idleHostMilliseconds?:number;po
+  ⤷ llMilliseconds?:number;residentBytes?:()=>number;
 }>;
 
@@ live 212, new 212 @@
  const requests=join(directory,"requests"),services=new Map<string,Awaited<ReturnType<typeof runChangeJournalServiceV1>>>();
  mkdirSync(requests,{recursive:true,mode:0o700});
- let closeResolve!:(reason:string)=>void,stopping:Promise<void>|undefined,timer:ReturnType<typeof setInterval>|undefined,quietSince=now(),busy=false;
+ let closeResolve!:(reason:string)=>void,stopping:Promise<void>|undefined,timer:ReturnType<typeof 
+  ⤷ setInterval>|undefined,renewing:Promise<void>|undefined,quietSince=now(),busy=false;
  const closed=new Promise<string>(resolve=>{closeResolve=resolve;});
  const stop=(reason:string):Promise<void>=>stopping??=(async()=>{
@@ live 225, new 225 @@
    const service=await runChangeJournalServiceV1({root:request.root,directory:request.directory,fence:options.fence,exclude:options.exclude,binary:opt⟨194 more…⟩
    services.set(request.directory,service);
-   void service.closed.then(()=>{services.delete(request.directory);});
+   void service.closed.then(reason=>{
+    services.delete(request.directory);
+    if(reason==="deaf"&&options.renewWatcher!==undefined)renewing??=options.renewWatcher().catch(error=>{log("renew-failed",String((error as 
+  ⤷ Error).message));}).finally(()=>{renewing=undefined;});
+   });
   }catch(error){if(!(error instanceof ChangeJournalRunningErrorV1))log("open-failed",request.root+": "+String((error as Error).message));}
  };
@@ live 233, new 236 @@
    if(!changeLockOwnedV1(directory)){void stop("lock-lost");return;}
    const at=now();touchChangeFileV1(directory,CHANGE_JOURNAL_FILES_V1.heartbeat,at);
+   if(renewing!==undefined)return;
    let names:string[]=[];try{names=readdirSync(requests).filter(name=>name.endsWith(".json")).sort();}catch{}
    for(const name of names){
@@ live 272, new 276 @@
 
 /** 🏁️ The command line of the detached host process: `--host <host directory> [--binary <watcher>]`. */
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…175⟩hangeJournalServiceOptionsV1["exclude"];fence:string;locate:()=>Promise<string|undefined>;release?:()=>Promise<void>}>):Promise<number>{
+⟨…175⟩hangeJournalServiceOptionsV1["exclude"];fence:string;locate:()=>Promise<string|undefined>;renewWatcher?:()=>Promise<void>;release?:()=>Promise<void>}>):Promise<numb
+  ⤷ er>{
  const value=(name:string):string|undefined=>{const at=argv.indexOf(name);return at<0?undefined:argv[at+1];};
  const directory=value("--host");
@@ live 278, new 282 @@
  const binary=value("--binary")??await dependencies.locate();
  let host;
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…109⟩y,watcherPolicy:dependencies.watcherPolicy,createSupervisor:dependencies.createSupervisor,residentBytes:()=>process.memoryUsage().rss});}
+⟨…109⟩y,watcherPolicy:dependencies.watcherPolicy,createSupervisor:dependencies.createSupervisor,...dependencies.renewWatcher===undefined?{}:{renewWatcher:dependencies.ren
+  ⤷ ewWatcher},residentBytes:()=>process.memoryUsage().rss});}
  catch(error){return error instanceof ChangeJournalRunningErrorV1?0:1;}
  for(const signal of["SIGTERM","SIGINT"] as const)process.once(signal,()=>{void host.stop(signal);setTimeout(()=>process.exit(1),CHANGE_JOURNAL_POLICY⟨39 more…⟩
```

### `📚️library/🏗️build/🔬️test-file/🎯️affected/🟦️.ts` (59 lines)  · tool file

Also changed here by **2-land-stop** (14 lines of its own change). Its lines start with: `import {drainV1,drainYieldingV1} from "../../⏯️steps/🟦️.ts";`; `export type AffectedPortsV1=Readonly<{cacheDirectory?:string;signal?:AbortSignal`; `function* walk(directory:string,rules:AffectedPolicyV1,found:string[]):Generator`; `yield;`; `if(entry.isDirectory())yield* walk(path,rules,found);else if(entry.isFile()&&isS`; `return drainV1(affectedGraphStepsV1(root,rules,extensions,cacheDirectory,read));`; `/** 🚶️ {@link affectedGraphV1} as steps, one per folder and source, so a driver `; `export function* affectedGraphStepsV1(root:string,rules:AffectedPolicyV1,extensi` …

```diff
@@ live 1, new 1 @@
 import {opendir} from "node:fs/promises";
+import {drainV1,drainYieldingV1} from "../../⏯️steps/🟦️.ts";
 import {writeTextAtomicV1} from "../../../🎛️commands/🧬️schema/🔏️atomic-write/🟦️.ts";
 import {existsSync,mkdirSync,readFileSync,readdirSync,realpathSync,statSync} from "node:fs";
@@ live 25, new 26 @@
 export type AffectedConfirmV1=(files:readonly string[])=>Promise<ReadonlySet<string>>;
 /** 🔌️ The seams of a selection; tests replace them. */
-export type AffectedPortsV1=Readonly<{cacheDirectory?:string;liveRoot?:string;discover?:(root:string)=>readonly 
-  ⤷ string[];vitest?:TestFileVitestLoadV1;progress?:(done:number,total:number,tests:number)=>void}>;
+export type AffectedPortsV1=Readonly<{cacheDirectory?:string;signal?:AbortSignal;liveRoot?:string;discover?:(root:string)=>readonly 
+  ⤷ string[];vitest?:TestFileVitestLoadV1;progress?:(done:number,total:number,tests:number)=>void;
+ /** 🏅️ The caller runs what it can of the selection and names the rest: nothing is refused for its size, and `tests` is ordered by import distance (a changed test 
+  ⤷ itself, then its direct importers), stable by path. */
+ ranked?:boolean}>;
 
 type IndexV1=Record<string,[number,number,string[],0|1|2]>;
@@ live 47, new 50 @@
 
 const isSource=(name:string,rules:AffectedPolicyV1):boolean=>rules.sourceExtensions.some(extension=>name.endsWith(extension));
-const walk=(directory:string,rules:AffectedPolicyV1,found:string[]):void=>{
+function* walk(directory:string,rules:AffectedPolicyV1,found:string[]):Generator<void,void>{
+ yield;
  let entries;try{entries=readdirSync(directory,{withFileTypes:true});}catch{return;}
  for(const entry of entries){
   if(rules.skipDirectories.includes(entry.name))continue;
   const path=join(directory,entry.name);
-  if(entry.isDirectory())walk(path,rules,found);else if(entry.isFile()&&isSource(entry.name,rules))found.push(path);
+  if(entry.isDirectory())yield* walk(path,rules,found);else if(entry.isFile()&&isSource(entry.name,rules))found.push(path);
  }
-};
+}
 const underTests=(file:string,rules:AffectedPolicyV1,extensions:readonly string[]):boolean=>{
  const segments=file.split("/");
@@ live 61, new 65 @@
 
 /** 🕸️ Reads the reverse import graph of the scan roots: only sources whose size or time changed since the last call are read again (the index lives i⟨282 more…⟩
-export function affectedGraphV1(root:string,rules:AffectedPolicyV1,extensions:readonly 
-  ⤷ string[],cacheDirectory:string=typecheckCacheDirectoryV1(resolve(root))):AffectedGraphV1{
+export function affectedGraphV1(root:string,rules:AffectedPolicyV1,extensions:readonly 
+  ⤷ string[],cacheDirectory:string=typecheckCacheDirectoryV1(resolve(root)),read:(path:string)=>string=path=>readFileSync(path,"utf8")):AffectedGraphV1{
+ return drainV1(affectedGraphStepsV1(root,rules,extensions,cacheDirectory,read));
+}
+
+/** 🚶️ {@link affectedGraphV1} as steps, one per folder and source, so a driver may let the event loop run between them. */
+export function* affectedGraphStepsV1(root:string,rules:AffectedPolicyV1,extensions:readonly 
+  ⤷ string[],cacheDirectory:string=typecheckCacheDirectoryV1(resolve(root)),read:(path:string)=>string=path=>readFileSync(path,"utf8")):Generator<void,AffectedGraphV1>{
  const vitestPatterns=rules.vitestImportPatterns.map(pattern=>new RegExp(pattern,"u"));
  const indexPath=join(cacheDirectory,rules.indexFile);
@@ live 72, new 81 @@
  const next:IndexV1={},paths:string[]=[],files=new Map<string,string>(),importers=new Map<string,string[]>(),tests=new Set<string>(),candidates=new Se⟨12 more…⟩
  let changed=false;
- for(const scan of rules.scanRoots){const directory=resolve(root,scan);if(existsSync(directory))walk(directory,rules,paths);}
+ for(const scan of rules.scanRoots){const directory=resolve(root,scan);if(existsSync(directory))yield* walk(directory,rules,paths);}
  for(const path of paths){
+  yield;
   const name=relative(resolve(root),path).split(sep).join("/");
   if(!keyPattern.test(name)&&!name.endsWith(".json"))continue;
@@ live 79, new 89 @@
   let row=known;
   if(known===undefined||known[0]!==stat.mtimeMs||known[1]!==stat.size){
-   const json=name.endsWith(".json"),text=json?"":readFileSync(path,"utf8"),inTests=!json&&underTests(name,rules,extensions);
+   const json=name.endsWith(".json"),text=json?"":read(path),inTests=!json&&underTests(name,rules,extensions);
    row=[stat.mtimeMs,stat.size,json?[]:[...importKeysV1(name,text)],inTests&&processPatterns.some(pattern=>pattern.test(text))?1:inTests&&vitestPatter⟨42 more…⟩
    changed=true;
@@ live 97, new 107 @@
 
 /** 🌊️ The importers of a module that lie within `depth` import steps, split into test files and other modules; the walk never continues through a tes⟨121 more…⟩
-export async function affectedClosureV1(graph:AffectedGraphV1,file:string,depth:number,confirm:AffectedConfirmV1=async()=>new Set()):Promise<Readonly<{modules:readonly 
-  ⤷ string[];tests:readonly string[]}>>{
+export async function affectedClosureV1(graph:AffectedGraphV1,file:string,depth:number,confirm:AffectedConfirmV1=async()=>new 
+  ⤷ Set(),found:(test:string,distance:number)=>void=()=>{}):Promise<Readonly<{modules:readonly string[];tests:readonly string[]}>>{
  const start=affectedKeyV1(file),seen=new Set<string>([start]),modules:string[]=[],tests:string[]=[];
  let frontier=[start];
@@ live 109, new 119 @@
   const asked=fresh.filter(importer=>graph.candidates.has(importer)),selected=asked.length?await confirm(asked):new Set<string>();
   for(const importer of fresh){
-   if(graph.tests.has(importer)||selected.has(importer)){tests.push(importer);continue;}
+   if(graph.tests.has(importer)||selected.has(importer)){tests.push(importer);found(importer,level+1);continue;}
    modules.push(importer);following.push(affectedKeyV1(importer));
   }
@@ live 175, new 185 @@
  * @see ./🧪️tests/🟦️.ts */
 export async function selectAffectedTestsV1(root:string,changed:readonly string[],tables:ReadonlyMap<string,ProcessTestTableV1>,policy:TestFilePolicyV⟨57 more…⟩
- const rules=policy.affected,patterns=rules.directTestPatterns.map(pattern=>compileGlobV1(pattern)),rows:AffectedRowV1[]=[],selected=new Set<string>(),owners=new 
-  ⤷ Map<string,TestFileVitestOwnerV1>(),asked=new Map<string,boolean>();
+ const rules=ports.ranked?{...policy.affected,maximumTests:Number.POSITIVE_INFINITY}:policy.affected,bounded=ports.ranked?{...policy,affected:rules}:policy,near=new Map<s
+  ⤷ tring,number>(),at=(test:string,distance:number):void=>{if(!(near.get(test)!<=distance))near.set(test,distance);},patterns=rules.directTestPatterns.map(pattern=>compileGl
+  ⤷ obV1(pattern)),rows:AffectedRowV1[]=[],selected=new Set<string>(),owners=new Map<string,TestFileVitestOwnerV1>(),asked=new Map<string,boolean>();
  const confirm:AffectedConfirmV1=async files=>{
   const fresh=files.filter(file=>!asked.has(file));
@@ live 183, new 193 @@
  };
  let index:AffectedGraphV1|undefined;
- const graphForSelection=()=>index??=affectedGraphV1(root,rules,[...policy.extensions],ports.cacheDirectory);
+ const graphForSelection=async()=>index??=await drainYieldingV1(affectedGraphStepsV1(root,rules,[...policy.extensions],ports.cacheDirectory),ports.signal);
  const declarations:VitestDeclarationCacheV1=new Map();
  const extensions=policy.runners.find(runner=>runner.id===policy.vitest.id)?.extensions??[];
@@ live 196, new 206 @@
  for(const file of changed){
   if(selected.size>rules.maximumTests)break;
+  ports.signal?.throwIfAborted();
   ports.progress?.(done++,changed.length,selected.size);
   if(!file.split("/").includes(rules.fixtureDirectory)&&(direct(file)||testFileCaseV1(root,file,policy))&&statSync(resolve(root,file),{throwIfNoEntry:⟨19 more…⟩
    const [test]=resolveTestFilesV1(root,root,[file],policy,ports.liveRoot);
-   selected.add(test!);rows.push({file,mode:"test",importers:0,tests:1,suites:[]});continue;
+   selected.add(test!);at(test!,0);rows.push({file,mode:"test",importers:0,tests:1,suites:[]});continue;
   }
   if(isMemberV1(root,file)){
    const overlaps=rules.scanRoots.some(scan=>scan==="."||scan===file||scan.startsWith(file+"/")||file.startsWith(scan+"/"));
-   const scriptTests=overlaps?await affectedMemberTestsV1(graphForSelection(),file,confirm):[];
-   const tests=new Set([...scriptTests,...await directMemberTests(root,file,policy,direct,exact,ports.liveRoot)]);
-   for(const test of tests)selected.add(test);
+   const scriptTests=overlaps?await affectedMemberTestsV1(await graphForSelection(),file,confirm):[];
+   const tests=new Set([...scriptTests,...await directMemberTests(root,file,bounded,direct,exact,ports.liveRoot)]);
+   for(const test of tests){selected.add(test);at(test,0);}
    rows.push({file,mode:tests.size?"member":"unmapped",importers:0,tests:tests.size,suites:[]});
    continue;
   }
   if(!file.split("/").includes(rules.fixtureDirectory)&&statSync(resolve(root,file),{throwIfNoEntry:false})?.isFile()&&exact(file)){
-   selected.add(file);rows.push({file,mode:"test",importers:0,tests:1,suites:[]});continue;
+   selected.add(file);at(file,0);rows.push({file,mode:"test",importers:0,tests:1,suites:[]});continue;
   }
-  const graph=graphForSelection();
-  if(graph.tests.has(file)||graph.candidates.has(file)&&(await 
-  ⤷ confirm([file])).has(file)){selected.add(file);rows.push({file,mode:"test",importers:0,tests:1,suites:[]});continue;}
-  const closure=await affectedClosureV1(graph,file,rules.maximumDepth,confirm),beside=affectedDeclaredTestV1(graph,file,rules),own=new 
-  ⤷ Set<string>([...closure.tests,...beside===undefined?[]:[beside]]);
+  const graph=await graphForSelection();
+  if(graph.tests.has(file)||graph.candidates.has(file)&&(await 
+  ⤷ confirm([file])).has(file)){selected.add(file);at(file,0);rows.push({file,mode:"test",importers:0,tests:1,suites:[]});continue;}
+  const distances=new Map<string,number>(),closure=await 
+  ⤷ affectedClosureV1(graph,file,rules.maximumDepth,confirm,(test,distance)=>distances.set(test,distance)),beside=affectedDeclaredTestV1(graph,file,rules),own=new 
+  ⤷ Set<string>([...closure.tests,...beside===undefined?[]:[beside]]);
   const wide=closure.modules.length>rules.wideImporters,suited=wide||!own.size?affectedSuitesV1(root,file,tables,policy,ports.discover):{suites:[] as ⟨31 more…⟩
   const [mode,tests,suites]:[AffectedModeV1,readonly string[],readonly string[]]=wide&&suited.tests.length?["wide",suited.tests,suited.suites]:own.siz⟨109 more…⟩
-  for(const test of tests)selected.add(test);
+  for(const test of tests){selected.add(test);at(test,distances.get(test)??(test===beside?1:rules.maximumDepth+1));}
   rows.push({file,mode,importers:closure.modules.length,tests:tests.length,suites});
  }
  if(selected.size>rules.maximumTests)throw refuseTestFileV1("invalid","affected.too-wide",{maximum:rules.maximumTests});
  const vitest=new Map<string,TestFileVitestOwnerV1>([...owners].filter(([file])=>selected.has(file)));
- return Object.freeze({tests:Object.freeze([...selected].sort()),rows:Object.freeze(rows),vitest});
+ const ordered=[...selected].sort();
+ if(ports.ranked)ordered.sort((left,right)=>near.get(left)!-near.get(right)!);
+ return Object.freeze({tests:Object.freeze(ordered),rows:Object.freeze(rows),vitest});
 }
 
```

### `📚️library/🏗️build/🕸️graph/💽️persist/📤️publish/🟦️.ts` (2 lines)  · tool file

```diff
@@ live 78, new 78 @@
 export function readFleetWorkersV1(root:string):BuilderWorkerV1[]{
  try{
-  const run=spawnSync("repo",["fleet","status","--json"],{cwd:root,encoding:"utf8",timeout:30_000,maxBuffer:64*1048576});
+  const run=spawnSync("repo",["fleet","status","--json"],{cwd:root,env:process.env,encoding:"utf8",timeout:30_000,maxBuffer:64*1048576});
   const text=run.stdout??"",value=JSON.parse(text.slice(text.indexOf("{"))) as {workers?:{rows?:Parameters<typeof workerRowsV1>[0]}};
   return workerRowsV1(value.workers?.rows??[]);
```

### `📚️library/🏗️build/🚉️land/⌨️command/🟦️.ts` (59 lines)  · tool file

Also changed here by **2-land-stop** (12 lines of its own change). Its lines start with: `import {landCancelV1} from "../✂️child/🟦️.ts";`; `if(row.unjudged)lines.push("  "+text("gate.unjudged",{count:row.unjudged.length,`; `const language=resolveLanguageV1(["en","de"] as const,args,environment).language`; `const stop=cancelling();`; `try{await runLandBaselineV1(root,{list:options.list,json:options.json,dryRun:opt`; `finally{stop.close();}`; `const stop=cancelling();`; `try{batch=await landBatchV1(root,{directories:rest.map(name=>resolve(cwd,name)),` …

```diff
@@ live 1, new 1 @@
-import {existsSync,readdirSync,readFileSync,statSync} from "node:fs";
+import {existsSync,readdirSync,statSync} from "node:fs";
 import {resolve} from "node:path";
 import {resolveLanguageV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
 import {writeDiagnosticLineV1,writeResultLineV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/📤️output/🟦️.ts";
 import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
-import {landArgumentsV1,landCacheDirectoryV1,landCheckoutV1,landDeleteV1,readLandPolicyV1,validateLandDocumentV1,type LandPolicyV1} from "../🟦️.ts";
+import {landArgumentsV1,landCacheDirectoryV1,landChangesetV1,landCheckoutV1,landDeleteV1,readLandPolicyV1,validateLandDocumentV1,type LandPolicyV1} from "../🟦️.ts";
 import {landBatchV1,type LandBatchResultV1} from "../🧺️batch/🟦️.ts";
 import {landFixedWindowV1,landReadSummariesV1} from "../🚦️admission/🟦️.ts";
@@ live 17, new 17 @@
 import {landTypecheckBaselineV1} from "../📒️baseline/🔬️typecheck/🟦️.ts";
 import {landReleaseV1} from "../✋️hold/🟦️.ts";
+import {landBrakeV1} from "../🧯️brake/🟦️.ts";
+import {landNativeBuiltV1,landNativeNoticeV1,landNativeViewV1} from "../🧬️native/🟦️.ts";
 import {landTextV1,landUnverifiedKeyV1,refuseLandV1,type LandLanguageV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";
+import {landCancelV1} from "../✂️child/🟦️.ts";
+import {landLiveTextV1} from "../📖️live-read/🟦️.ts";
 
 /** 🎛️ What the command touches besides the checkout: the working directory, the notices and the ports of the run; tests replace them. */
@@ live 27, new 31 @@
  const journal=connectChangeJournalV1(root,environment);
  return baseline?{remote,journal,baseline:landBaselineV1({root,remote,tests:landTestsV1,scope:()=>landBaselineScopeV1(root,policy.gates.suiteLaw)}),ty⟨90 more…⟩
+};
+
+/** 🏗️ Says before the gates which files of the changesets are built into the native program; a changeset that cannot be read is left to the landing, which refuses it 
+  ⤷ with its reason. */
+const sayNativeV1=(root:string,directories:readonly string[],policy:LandPolicyV1,language:LandLanguageV1,notice:(line:string)=>void):void=>{
+ for(const directory of directories){
+  let line:string|undefined;
+  try{const {entries,bytes}=landChangesetV1(directory,policy);line=landNativeNoticeV1(language,landNativeBuiltV1(root,entries.map(entry=>entry.path),landNativeViewV1(root
+  ⤷ ,entries,bytes)));}catch{continue;}
+  if(line!==undefined)notice(line);
+ }
 };
 
@@ live 40, new 53 @@
   lines.push(row.status==="skipped"?text("gate.skipped",{gate:row.id,reason:row.detail[0]??""}):row.status==="unverified"?text(landUnverifiedKeyV1(row⟨168 more…⟩
   if(row.unsteady?.length)lines.push(text("gate.unsteady",{gate:row.id,files:row.unsteady.join(", ")}));
+  if(row.unjudged)lines.push("  "+text("gate.unjudged",{count:row.unjudged.length,files:row.unjudged.slice(0,20).join(", ")}));
+  if(row.omitted)lines.push("  "+text("tests.omitted",row.omitted));
+  if(row.unplaced)lines.push("  "+text("tests.unplaced",row.unplaced));
   if(row.ran!==undefined)lines.push(row.ran.kind==="fleet"?text("gate.ran-fleet",{worker:row.ran.detail}):row.ran.detail===""?text("gate.ran-here"):te⟨46 more…⟩
   if(row.status==="failed"||row.status==="unverified")lines.push(...row.detail.slice(row.status==="unverified"?1:0).map(line=>"  "+line));
  }
  return lines;
+}
+
+/** 🧾️ The last lines of a landing: what it landed on unseen, and every merged file with the time of live's other change and the landing it came from. */
+export function landAfterLinesV1(result:LandResultV1,language:LandLanguageV1):string[]{
+ if(result.status!=="landed")return [];
+ const text=(key:LandTextKeyV1,values:Record<string,string|number>={})=>landTextV1(language,key,values),drifted=result.drifted;
+ return [...drifted?[text("totals.drifted",{count:drifted.count,paths:drifted.paths.join(", ")+(drifted.count>drifted.paths.length?", 
+  ⤷ …":"")})]:[],...(result.merged??[]).map(row=>text("totals.merged",{path:row.path,time:row.at,from:row.from??text("merged.unknown")}))];
 }
 
@@ live 53, new 76 @@
  lines.push(result.status==="landed"?text("totals.landed",{count:result.entries.length,areas,rollback:result.rollback}):result.status==="rolled-back"?⟨628 more…⟩
  if(result.unpublished?.length)lines.push(text("totals.unpublished",{count:result.unpublished.length}));
+ lines.push(...landAfterLinesV1(result,language));
  return lines.join("\n");
 }
 
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…364⟩nd `repo land status` with `[--json] [--dry-run] [--hold] [--await-release] [--outage] [--rebase] [--no-wait] [--lane] [--title] [--wave]`. Exit code: 0 landed, 
-  ⤷ checked, rolled back or r⟨246…⟩
+⟨…364⟩nd `repo land status` with `[--json] [--dry-run] [--hold] [--await-release] [--outage] [--no-rebase] [--resolve-added-lines] [--no-wait] [--lane] [--title] 
+  ⤷ [--wave]`. Exit code: 0 landed, checked, rolled back or r⟨246…⟩
 export async function runLandCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void=writeResultLineV1,ports:⟨39 more…⟩
- const language=resolveLanguageV1(["en","de"] as const,args,environment).language as LandLanguageV1,notice=ports.notice??writeDiagnosticLineV1,controller=new 
-  ⤷ AbortController(),abort=():void=>controller.abort();
+ const language=resolveLanguageV1(["en","de"] as const,args,environment).language as 
+  ⤷ LandLanguageV1,notice=ports.notice??writeDiagnosticLineV1,cancelling=()=>landCancelV1((key,values)=>notice(landTextV1(language,key,values)));
+ const brake=landBrakeV1(root,environment);environment=brake.environment;
  try{
   const options=landArgumentsV1(args),shown=options.language??language,policy=ports.policy??readLandPolicyV1(),cwd=ports.directory??process.cwd(),text⟨90 more…⟩
@@ live 88, new 113 @@
   }
   if(keyword==="status"){
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…163⟩).map(name=>({area:name.slice(policy.locks.directoryPrefix.length),owner:(()=>{try{return 
-  ⤷ readFileSync(resolve(lockRoot,name,policy.locks.ownerFile),"utf8").trim();}catch{return "?";}})()})):[],at=Date.now(),window=landFixedWindowV1(at,at,-new D⟨141…⟩
+⟨…163⟩).map(name=>({area:name.slice(policy.locks.directoryPrefix.length),owner:(()=>{try{return 
+  ⤷ landLiveTextV1(resolve(lockRoot,name,policy.locks.ownerFile)).trim();}catch{return "?";}})()})):[],at=Date.now(),window=landFixedWindowV1(at,at,-new D⟨141…⟩
    if(options.json)write(JSON.stringify({version:1,fixed:{open:window.open,next},reads:reads??null,locks:held},null,2));
    else write([text("status.fixed",{state:text(window.open?"state.open":"state.closed"),next:window.open?"now":next}),reads===undefined?text("status.u⟨227 more…⟩
@@ live 95, new 120 @@
   if(keyword==="baseline"){
    if(rest.length)throw refuseLandV1("usage","usage");
-   process.once("SIGINT",abort);process.once("SIGTERM",abort);
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…123⟩n?.baseline??landFleetPortsV1(root,environment,policy,true).baseline!,write,notice,signal:controller.signal,cancelled:()=>refuseLandV1("cancelled","cancelled")},por
-  ⤷ ts.baseline);}
+⟨…123⟩n?.baseline??landFleetPortsV1(root,environment,policy,true).baseline!,write,notice,signal:stop.signal,cancelled:()=>refuseLandV1("cancelled","cancelled")},ports.bas
+  ⤷ eline);}
-   finally{process.off("SIGINT",abort);process.off("SIGTERM",abort);}
+   const stop=cancelling();
+   finally{stop.close();}
    return 0;
   }
   if(keyword==="batch"){
-   process.once("SIGINT",abort);process.once("SIGTERM",abort);
+   sayNativeV1(root,rest.map(name=>resolve(cwd,name)),policy,shown,notice);
+   const stop=cancelling();
    let batch:LandBatchResultV1;
-   try{batch=await landBatchV1(root,{directories:rest.map(name=>resolve(cwd,name)),template:{options,language:shown,environment}},{notice,signal:controller.signal,...(por
-  ⤷ ts.run??landFleetPortsV1(root,environment,policy,true))},policy);}
-   finally{process.off("SIGINT",abort);process.off("SIGTERM",abort);}
+   try{batch=await landBatchV1(root,{directories:rest.map(name=>resolve(cwd,name)),template:{options,language:shown,environment}},{notice,signal:stop.signal,...(ports.run
+  ⤷ ??landFleetPortsV1(root,environment,policy,true))},policy);}
+   finally{stop.close();}
    const problems=validateLandDocumentV1("BatchResult",batch);
    if(problems.length)throw refuseLandV1("failed","result.invalid",{details:problems.slice(0,3).join("; ")});
    const stopped=batch.status==="checked"||batch.status==="held",together=batch.results.filter(result=>result.status==="landed"||result.status==="held⟨58 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…878⟩row.detail?" ("+row.detail+")":"")})).join("; "):"-"}),...(batch.reason?[batch.reason]:[])].join("\n"));
+⟨…878⟩row.detail?" ("+row.detail+")":"")})).join("; "):"-"}),...(batch.reason?[batch.reason]:[]),...new 
+  ⤷ Set(batch.results.flatMap(result=>landAfterLinesV1(result,shown)))].join("\n"));
    return batch.status==="held"?4:batch.status==="queued"?3:batch.status==="failed"||batch.results.some(result=>result.unpublished?.length)?1:batch.st⟨21 more…⟩
   }
   const verify=keyword==="verify",directory=keyword==="rollback"?undefined:verify?cwd:resolve(cwd,rest[0]??"");
   if(rest.length<1||(directory!==undefined&&!(existsSync(directory)&&statSync(directory).isDirectory())))throw directory===undefined?refuseLandV1("usa⟨77 more…⟩
-  process.once("SIGINT",abort);process.once("SIGTERM",abort);
+  if(keyword!=="rollback"&&!verify)sayNativeV1(root,[directory!],policy,shown,notice);
+  const stop=cancelling();
   let result:LandResultV1;
   const skipped:LandKeptV1[]=[];
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…154⟩keyword==="rollback"?rest[0]:undefined,options,language:shown,environment},{notice,signal:controller.signal,...(ports.run??landFleetPortsV1(root,environment,policy,
-  ⤷ !verify)),skipped:kept=>{s⟨30…⟩
+⟨…154⟩keyword==="rollback"?rest[0]:undefined,options,language:shown,environment},{notice,signal:stop.signal,...(ports.run??landFleetPortsV1(root,environment,policy,!verif
+  ⤷ y)),skipped:kept=>{s⟨30…⟩
-  finally{process.off("SIGINT",abort);process.off("SIGTERM",abort);}
+  finally{stop.close();}
   const problems=landResultProblemsV1(result);
   if(problems.length)throw refuseLandV1("failed","result.invalid",{details:problems.slice(0,3).join("; ")});
@@ live 127, new 154 @@
   notice(renderRepoErrorV1(error,language));
   return 2;
- }
+ }finally{brake.release();}
 }
 
```

### `📚️library/🏗️build/🚉️land/✋️hold/🟦️.ts` (5 lines)  · tool file

```diff
@@ live 1, new 1 @@
 import {createHash,randomBytes} from "node:crypto";
-import {existsSync,mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
+import {existsSync,mkdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
+import {landLiveTextV1} from "../📖️live-read/🟦️.ts";
 import {join} from "node:path";
 import journalPolicy from "../../📜️change-journal/🔣️.json" with {type:"json"};
@@ live 28, new 29 @@
 const markerOf=(directory:string,id:string):string=>join(directory,"held",nameOf(id)+".json");
 const releaseOf=(directory:string,id:string):string=>join(directory,"held",nameOf(id)+".release");
-const readText=(file:string):string|undefined=>{try{return readFileSync(file,"utf8");}catch{return undefined;}};
+const readText=(file:string):string|undefined=>{try{return landLiveTextV1(file);}catch{return undefined;}};
 const writeAtomic=(file:string,text:string):void=>{const temporary=file+"."+process.pid+".tmp";writeFileSync(temporary,text);renameSync(temporary,file⟨4 more…⟩
 const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};
```

### `📚️library/🏗️build/🚉️land/🎭️stage-run/🎰️pool/🟦️.ts` (30 lines)  · tool file

```diff
@@ live 1, new 1 @@
 import {randomBytes} from "node:crypto";
-import {lstatSync,readFileSync,renameSync,writeFileSync} from "node:fs";
+import {lstatSync,renameSync,writeFileSync} from "node:fs";
 import {availableParallelism,totalmem} from "node:os";
 import {join} from "node:path";
 import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
-import {STAGE_SYNC_POLICY_V1,readStageSyncManifestV1} from "../🔁️change-sync/🟦️.ts";
+import {STAGE_SYNC_POLICY_V1,stageRecordV1,stageWhyFileV1,type StageWalkReasonV1} from "../🔁️change-sync/🟦️.ts";
 import {landOverlayMarkerV1} from "../../🪟️overlay/🟦️.ts";
 import schema from "./🧬️schema/🔣️.json" with {type:"json"};
+import {landLiveTextV1} from "../../📖️live-read/🟦️.ts";
 
 /** 🎰️ The declared policy of the pool (`./🧬️schema/🔣️.json`). */
@@ live 39, new 40 @@
 
 const json=<T>(file:string,definition:unknown):T|undefined=>{
- try{const value:unknown=JSON.parse(readFileSync(file,"utf8"));return validateJsonSchemaSubset(definition as never,value,schema).length?undefined:value as T;}catch{return
-  ⤷  undefined;}
+ try{const value:unknown=JSON.parse(landLiveTextV1(file));return validateJsonSchemaSubset(definition as never,value,schema).length?undefined:value as T;}catch{return 
+  ⤷ undefined;}
 };
 const publish=(file:string,value:unknown):void=>{const temporary=file+"."+process.pid;writeFileSync(temporary,JSON.stringify(value));renameSync(tempor⟨12 more…⟩
@@ live 53, new 54 @@
 const folder=(path:string):boolean=>lstatSync(path,{throwIfNoEntry:false})?.isDirectory()===true;
 
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-/** ✅️ Whether an overlay may be refreshed in place: a real folder with no set-aside folder beside it, a marker (the build was complete) that matches its sync record, 
-  ⤷ which is closed or holds `gated`, and every real folder of the live checkout a real folder in it. */
+/** ✅️ Why an overlay may not be refreshed in place, nothing when it may: it is absent, a set-aside folder lies beside it, its marker or sync record is missing, 
+  ⤷ unreadable or of another tool version, they do not match, the record is open without `gated`, or a real folder of the live checkout is missing. */
-export function stagePoolFinishedV1(root:string,overlay:string,realFolders:readonly string[],realSuffix:string):boolean{
- if(!folder(overlay)||present(overlay+realSuffix))return false;
- const marker=json<{epoch:string;seq:number;at:number}>(join(overlay,landOverlayMarkerV1),schema.definitions.Marker),held=readStageSyncManifestV1(overlay+STAGE_SYNC_POLIC
-  ⤷ Y_V1.manifestSuffix);
- if(marker===undefined||held===undefined||held.open===true&&held.gated===undefined||marker.epoch!==held.epoch||marker.seq!==held.seq||marker.at!==held.at)return false;
- return realFolders.every(name=>!folder(join(root,name))||folder(join(overlay,name)));
+export function stagePoolUnfinishedV1(root:string,overlay:string,realFolders:readonly string[],realSuffix:string):StageWalkReasonV1|undefined{
+ if(!folder(overlay))return "cold";
+ if(present(overlay+realSuffix))return "killed-mirror";
+ const file=overlay+STAGE_SYNC_POLICY_V1.manifestSuffix,found=stageRecordV1(file),path=join(overlay,landOverlayMarkerV1);
+ if(!present(path))return found.record===undefined&&found.reason!=="record-missing"?found.reason:"marker-missing";
+ let raw:{version?:unknown}|undefined;
+ try{raw=JSON.parse(landLiveTextV1(path));}catch{return "marker-unreadable";}
+ if(typeof raw?.version==="number"&&raw.version!==1)return "marker-version";
+ const marker=json<{epoch:string;seq:number;at:number}>(path,schema.definitions.Marker),held=found.record;
+ if(marker===undefined)return "marker-unreadable";
+ if(held===undefined)return found.reason;
+ if(held.open===true&&held.gated===undefined)return "record-open";
+ if(marker.epoch!==held.epoch||marker.seq!==held.seq||marker.at!==held.at)return "marker-record";
+ return realFolders.every(name=>!folder(join(root,name))||folder(join(overlay,name)))?undefined:"folder-missing";
 }
 
@@ live 65, new 75 @@
  const at=overlay.length-overlay.split(/[\\/]/u).at(-1)!.length,aside=overlay.slice(0,at)+policy.trashPrefix+overlay.slice(at)+"-"+randomBytes(3).toSt⟨12 more…⟩
  let moved=false;
- for(const suffix of [STAGE_SYNC_POLICY_V1.manifestSuffix,realSuffix,""])if(present(overlay+suffix)){renameSync(overlay+suffix,aside+suffix);moved=true;}
+ for(const suffix of [STAGE_SYNC_POLICY_V1.manifestSuffix,stageWhyFileV1(STAGE_SYNC_POLICY_V1.manifestSuffix),realSuffix,""])if(present(overlay+suffix)){renameSync(overla
+  ⤷ y+suffix,aside+suffix);moved=true;}
  return moved?aside:undefined;
 }
```

### `📚️library/🏗️build/🚉️land/🎭️stage-run/🔁️change-sync/🟦️.ts` (40 lines)  · tool file

```diff
@@ live 1, new 1 @@
 import {validateJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
-import 
-  ⤷ {constants,copyFileSync,existsSync,lstatSync,mkdirSync,readFileSync,readdirSync,readlinkSync,realpathSync,renameSync,rmSync,symlinkSync,utimesSync,writeFileSync,type 
-  ⤷ Stats} from "node:fs";
+import {constants,copyFileSync,existsSync,lstatSync,mkdirSync,readdirSync,readlinkSync,realpathSync,renameSync,rmSync,symlinkSync,utimesSync,writeFileSync,type Stats} 
+  ⤷ from "node:fs";
 import {basename,dirname,join} from "node:path";
 import {mergeChangeRowsV1,type ChangeCursorV1,type ChangeRowV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🟦️.ts";
@@ live 6, new 6 @@
 import schema from "./🧬️schema/🔣️.json" with {type:"json"};
 import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";
+import {landLiveTextV1} from "../../📖️live-read/🟦️.ts";
 
 /** 🏷️ The declared policy of the change sync: the decision table, the manifest suffix and the age after which a full walk is due (`./🧬️schema/🔣️.json⟨6 more…⟩
@@ live 34, new 35 @@
 export function readStageSyncManifestV1(file:string):StageSyncManifestV1|undefined{
  try{
-  const value:unknown=JSON.parse(readFileSync(file,"utf8"));
+  const value:unknown=JSON.parse(landLiveTextV1(file));
   return validateJsonSchemaSubset(schema.definitions.Manifest,value,schema).length?undefined:value as StageSyncManifestV1;
  }catch{return undefined;}
 }
 
-/** 📤️ Writes the manifest of an overlay atomically (or removes it when there is no cursor, so the next run walks). */
-export function writeStageSyncManifestV1(file:string,manifest:StageSyncManifestV1|undefined):void{
+/** 🏷️ Why a run walks the whole tree instead of reading the change journal (`./🧬️schema/🔣️.json` `WalkReason`). */
+export type StageWalkReasonV1=string;
+/** 🏷️ Where the reason of a dropped record is kept: beside it. */
+export const stageWhyFileV1=(file:string):string=>file+".why";
+const reasonV1=(value:string):boolean=>(schema.definitions.WalkReason.enum as readonly string[]).includes(value);
+
+/** 🩺️ The record of an overlay, or why there is none to trust: the reason its removal was stated with, missing, unreadable, or written by another tool version. */
+export function stageRecordV1(file:string):Readonly<{record:StageSyncManifestV1;reason?:undefined}|{record?:undefined;reason:StageWalkReasonV1}>{
+ let text:string;
+ try{text=landLiveTextV1(file);}catch(error){
+  if((error as NodeJS.ErrnoException).code!=="ENOENT")return {reason:"record-unreadable"};
+  let why="";try{why=landLiveTextV1(stageWhyFileV1(file));}catch{}
+  return {reason:reasonV1(why)?why:"record-missing"};
+ }
+ try{
+  const value=JSON.parse(text) as {version?:unknown};
+  if(typeof value?.version==="number"&&value.version!==1)return {reason:"record-version"};
+  return validateJsonSchemaSubset(schema.definitions.Manifest,value,schema).length?{reason:"record-unreadable"}:{record:value as StageSyncManifestV1};
+ }catch{return {reason:"record-unreadable"};}
+}
+
+/** 📤️ Writes the manifest of an overlay atomically, or removes it so the next run walks; `why` states the reason that run will give. */
+export function writeStageSyncManifestV1(file:string,manifest:StageSyncManifestV1|undefined,why?:StageWalkReasonV1):void{
+ if(manifest!==undefined||why===undefined)rmSync(stageWhyFileV1(file),{force:true});else writeFileSync(stageWhyFileV1(file),why);
  if(manifest===undefined){rmSync(file,{force:true});return;}
  const temporary=file+"."+process.pid;
@@ live 148, new 171 @@
 
 /** 🧭️ Plans the sync of a run: the rows since the cursor of the manifest when the journal vouches for them (the paths the stage wrote last time are j⟨158 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…150⟩g[];walked:readonly string[];now:()=>number;render:(reason:string,detail?:string)=>string;signal?:AbortSignal}>):Promise<StageSyncPlanV1>{
+⟨…150⟩g[];walked:readonly string[];now:()=>number;render:(reason:string,detail?:string)=>string;cold?:StageWalkReasonV1;signal?:AbortSignal}>):Promise<StageSyncPlanV1>{
  const policy=STAGE_SYNC_POLICY_V1,excluder=input.journal?.excluder()??(()=>false),names=new Set(input.names);
  const inside=(relative:string,roots:readonly string[]):boolean=>roots.some(root=>relative===root||relative.startsWith(root+"/"));
@@ live 157, new 180 @@
  };
  if(input.journal===null)return full(input.render("disabled"));
- if(!input.warm)return full(input.render("cold"));
+ if(!input.warm)return full(input.render(input.cold??"cold"));
  if(input.resync)return full(input.render("forced"));
- const held=readStageSyncManifestV1(input.manifest);
- if(held===undefined)return full(input.render("manifest"));
+ const found=stageRecordV1(input.manifest),held=found.record;
+ if(held===undefined)return full(input.render(found.reason!));
+ if(held.epoch==="0".repeat(16))return full(input.render("no-cursor"));
  if(input.now()-held.at>policy.resyncAfterSeconds*1000)return full(input.render("aged"));
  const answer=await input.journal.since({epoch:held.epoch,seq:held.seq},[""],input.signal).catch(()=>undefined);
```

### `📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🟦️.ts` (4 lines)  · tool file

```diff
@@ live 1, new 1 @@
-import {existsSync,mkdirSync,readFileSync,renameSync,writeFileSync} from "node:fs";
+import {existsSync,mkdirSync,renameSync,writeFileSync} from "node:fs";
 import {dirname,join,posix} from "node:path";
 import {stageLockWorkspacesV1} from "./🫧️owners/🟦️.ts";
@@ live 91, new 91 @@
   const directory=request.directory,staged=new Set(readLandStageV1(directory).deletes);
   for(const workspace of locked){
-   const 
-  ⤷ path=posix.join(workspace,rule.lock),bytes=readFileSync(join(overlay,path)),held=existsSync(join(request.root,path))?landLiveBytesV1(join(request.root,path)):undefined;
+   const path=posix.join(workspace,rule.lock),bytes=landLiveBytesV1(join(overlay,path)),held=existsSync(join(request.root,path))?landLiveBytesV1(join(request.root,path)):
+  ⤷ undefined;
    if(held!==undefined&&landHashV1(held)===landHashV1(bytes)&&!existsSync(join(directory,"tree",path))){lines.push(text("lock.current",{path}));contin⟨4 more…⟩
    landCheckoutV1(request.root,directory,[path],{lane:"",title:""},request.root);atomic(join(directory,"tree",path),bytes);lines.push(text("lock.stage⟨12 more…⟩
```

### `📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts` (45 lines)  · tool file

Also changed here by **2-land-stop** (1 lines of its own change). Its lines start with: `if(policy.gates.affected)try{affected=(await (ports.affected??landAffectedTestsV`

```diff
@@ live 1, new 1 @@
+import {landAffectedLimitV1,landHubTestsV1,landTestPlanV1,landWriteOmittedV1} from "../🧮️test-parts/🟦️.ts";
 import {preparePersistentPhysicalLockV1} from "../../../../../../../🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
 import {createHash} from "node:crypto";
-import {constants,copyFileSync,existsSync,lstatSync,mkdirSync,readFileSync,realpathSync,renameSync,rmSync,statSync,unlinkSync,writeFileSync} from "node:fs";
+import {constants,copyFileSync,existsSync,lstatSync,mkdirSync,realpathSync,renameSync,rmSync,statSync,unlinkSync,writeFileSync} from "node:fs";
 import {basename,dirname,join,resolve} from "node:path";
 import {landCacheDirectoryV1,landBaseProblemsV1,landChangesetV1,landPathV1,readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
 import {landOverlayBaseV1} from "../🏠️overlay-base/🟦️.ts";
-import {landBindDependenciesV1,landBuildOverlayV1,landCloneTreeV1,landOverlayMarkerV1,landRemoveOverlayV1,landUpdateTreeV1} from "../🪟️overlay/🟦️.ts";
+import {landBuildOverlayV1,landCloneTreeV1,landOverlayMarkerV1,landRemoveOverlayV1,landUpdateTreeV1} from "../🪟️overlay/🟦️.ts";
 import {readPatchStageV1} from "./🩹️patch/🟦️.ts";
 import {connectChangeJournalV1} from "../../🏡️resident/📜️journal/🟦️.ts";
 import {STAGE_SYNC_POLICY_V1,readStageSyncManifestV1,stageBreatheV1,stagePlanSyncV1,stageSyncPaceV1,stageSyncRowsV1,stageSyncTreeV1,writeStageSyncMani⟨129 more…⟩
-import {STAGE_POOL_POLICY_V1,stagePoolCountV1,stagePoolFinishedV1,stagePoolHolderNameV1,stagePoolSetAsideV1,stagePoolTakeV1,writeStagePoolMarkerV1,type StagePoolPolicyV1}
-  ⤷  from "./🎰️pool/🟦️.ts";
+import {STAGE_POOL_POLICY_V1,stagePoolCountV1,stagePoolUnfinishedV1,stagePoolHolderNameV1,stagePoolSetAsideV1,stagePoolTakeV1,writeStagePoolMarkerV1,type 
+  ⤷ StagePoolPolicyV1} from "./🎰️pool/🟦️.ts";
 import {STAGE_CLONE_POLICY_V1,cloneTreeV1,stageCloneIndexV1,stageCloneProofV1,stageCloneStraysV1,stageCloneWholeV1,type CloneTreeV1} from "./🐑️clone/🟦⟨6 more…⟩
 import {stageProofV1,stageRestoreV1,type StageResidueV1} from "./🧽️residue/🟦️.ts";
@@ live 21, new 22 @@
 import {refuseStageRunV1,stageRunReasonV1,stageRunTextV1,type StageRunTextKeyV1} from "./📖️texts/🟦️.ts";
 import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
+import {landLiveTextV1} from "../📖️live-read/🟦️.ts";
 
 /** 🏷️ The declared protocol of a stage overlay (`./🧬️schema/🔣️.json`). */
@@ live 115, new 117 @@
 const names=new Set(STAGE_RUN_PROTOCOL_V1.mirrorSkip);
 
-/** 📌️ Binds the installed packages of every real folder to the overlay: `stageSyncTreeV1` links a nested `node_modules` to the live checkout, whose workspace packages 
-  ⤷ resolve into live sources instead of the sources of the overlay.
- * @see ../🪟️overlay/🟦️.ts `landBindDependenciesV1` */
-export function stageBindNestedDependenciesV1(root:string,overlay:string,policy:LandPolicyV1=readLandPolicyV1()):void{
- for(const folder of STAGE_RUN_PROTOCOL_V1.realFolders)if(statSync(join(root,folder,"node_modules"),{throwIfNoEntry:false})?.isDirectory()&&existsSync(join(overlay,folder
-  ⤷ )))landBindDependenciesV1(root,overlay,policy,folder);
-}
-
 /** 🫥️ Empties the left-out folders of an overlay and copies below them what `paths` and the needed exceptions name; a needed one the checkout lacks i⟨21 more…⟩
 async function stageOmittedV1(root:string,overlay:string,paths:readonly string[],rule:OmittedFoldersV1,hooks:StageSyncHooksV1,linked:(relative:string)⟨45 more…⟩
@@ live 144, new 140 @@
   if(!existsSync(join(overlay,file)))for(const path of omittedMirrorsV1([file],rule))await stageCopyOmittedV1(root,overlay,path,linked,{},signal);
   if(!statSync(join(overlay,file),{throwIfNoEntry:false})?.isFile())continue;
-  const text=readFileSync(join(overlay,file),"utf8");
+  const text=landLiveTextV1(join(overlay,file));
   for(const path of omittedNamedPathsV1(text,rule)){
    const source=statSync(join(root,path),{throwIfNoEntry:false});
@@ live 182, new 178 @@
   base,stage:directory,holder:stagePoolHolderNameV1(request.environment),count,policy:pool,now,cancelled:cancelFault,
   lock:stageOverlayLockV1,realSuffix:rule.realSuffix,busy:error=>(error as {key?:string}).key==="stage-run.overlay.busy",
-  finished:overlay=>stagePoolFinishedV1(request.root,overlay,rule.realFolders,rule.realSuffix),
+  finished:overlay=>stagePoolUnfinishedV1(request.root,overlay,rule.realFolders,rule.realSuffix)===undefined,
   report:held=>{notice(text("progress.pool.wait",{count:held.length}));for(const row of held)notice(text("progress.pool.holder",{overlay:row.overlay,h⟨126 more…⟩
   ...request.signal?{signal:request.signal}:{}
@@ live 192, new 188 @@
   const stale=landBaseProblemsV1(request.root,changeset).length;
   if(stale>0)notice(text("progress.stale",{count:stale}));
-  let warm=stagePoolFinishedV1(request.root,overlay,rule.realFolders,rule.realSuffix),held=warm?readStageSyncManifestV1(manifest):undefined,listed={files:0,folders:0};
+  let why=stagePoolUnfinishedV1(request.root,overlay,rule.realFolders,rule.realSuffix),warm=why===undefined,held=warm?readStageSyncManifestV1(manifest):undefined,listed={
+  ⤷ files:0,folders:0};
   if(held?.open===true&&held.gated!==undefined){
    const recovered=await stageRecoverRecordV1(request.root,overlay,{...held,gated:held.gated},request.language,notice,now,request.signal);
    held=recovered.record;listed=recovered;warm=held!==undefined;
+   if(!warm)why=stagePoolUnfinishedV1(request.root,overlay,rule.realFolders,rule.realSuffix);
   }
   if(!warm){const aside=stagePoolSetAsideV1(overlay,rule.realSuffix,pool);if(aside!==undefined)notice(text("progress.pool.aside",{directory:aside}));}
@@ live 205, new 202 @@
   const walked=[...new Set(staged.filter(path=>rule.realFolders.includes(path.split("/")[0]!)&&!omittedBelowV1(path,omitted)).flatMap(path=>{const par⟨189 more…⟩
   const reason=(code:string,detail?:string):string=>stageRunReasonV1(request.language,code,detail);
-  let plan=await 
-  ⤷ stagePlanSyncV1({manifest,journal,warm,resync:request.resync===true,names:rule.mirrorSkip,walked,now,render:reason,...request.signal?{signal:request.signal}:{}});
+  let plan=await stagePlanSyncV1({manifest,journal,warm,resync:request.resync===true,names:rule.mirrorSkip,walked,now,render:reason,...why===undefined?{}:{cold:why},...re
+  ⤷ quest.signal?{signal:request.signal}:{}});
   if(plan.mode==="full")notice(text("progress.sync.full",{reason:plan.reason}));
   else notice(text("progress.sync.journal",{rows:plan.rows.length}));
@@ live 232, new 229 @@
     await landUpdateTreeV1(source,target,signal,undefined,pace);
    };
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-   try{await (ports.build??landBuildOverlayV1)(request.root,overlay,real.outside,{update,warm:refresh,mark:false,clone:cloneTop,phase:(name,spent)=>{if(spent>=1)notice(te
-  ⤷ xt("progress.phase",{name,seconds:spent}));},..⟨77…⟩
+   try{await (ports.build??landBuildOverlayV1)(request.root,overlay,real.outside,{update,settle,loose:(count,link,name)=>notice(landTextV1(request.language,"overlay.membe
+  ⤷ r-loose",{count,link,name})),mirrored:new 
+  ⤷ Set(rule.realFolders),warm:refresh,mark:false,clone:cloneTop,changed:()=>plan.mode==="journal"?[...plan.rows,...[...previous,...staged].map(path=>["m",0,path] as 
+  ⤷ const)]:undefined,phase:(name,spent)=>{if(spent>=1)notice(text("progress.phase",{name,seconds:spent}));},..⟨77…⟩
-   finally{await real.restore();}
-   stageBindNestedDependenciesV1(request.root,overlay,policy);
+   let settled=false;
+   const settle=async():Promise<void>=>{settled=true;await real.restore();};
+   finally{if(!settled)await real.restore();}
    throwIfCancelled(request.signal);
   };
@@ live 331, new 329 @@
 const seconds=(begin:number,now:()=>number):number=>Math.round((now()-begin)/100)/10;
 
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-/** 🧪️ `repo stage test`: runs the named test files (without names: the declared and affected tests of the staged paths, as the land check selects them, at most the 
-  ⤷ declared maximum) one by one in the overlay with the harness of the land check (`repo test-file` of the ov⟨139…⟩
+/** 🧪️ `repo stage test`: runs the named test files (without names: every declared test of the staged paths and, as it runs on this machine only, the nearest affected 
+  ⤷ ones up to the hub's share of the land check's plan; the rest is named by why, and a selection that cannot be made leaves the run unverified) one by one in the overlay 
+  ⤷ with the harness of the land check (`repo test-file` of the ov⟨139…⟩
 export async function stageTestV1(request:StageRunRequestV1,ports:StageRunPortsV1={},now:()=>number=Date.now):Promise<StageRunResultV1>{
  const begin=now(),notice=request.notice??(()=>{}),text=(key:Parameters<typeof stageRunTextV1>[1],values:Record<string,string|number>={})=>stageRunTex⟨33 more…⟩
  return withStageOverlayV1(request,ports,async(overlay,changeset,policy)=>{
-  let files=namedFilesV1(request,overlay,policy);
+  let files=namedFilesV1(request,overlay,policy),unselected:string|undefined,omitted:readonly string[]=[],unplaced:readonly string[]=[];
   if(!files.length){
    const declared=landDeclaredTestsV1(overlay,changeset);
    let affected:readonly string[]=[];
-   if(policy.gates.affected)try{affected=(await 
-  ⤷ (ports.affected??landAffectedTestsV1)({overlay,paths:changeset.entries.map(entry=>entry.path)})).filter(file=>!declared.includes(file));}catch{}
-   const all=[...declared,...affected];files=all.slice(0,policy.gates.maximumTests);
-   if(all.length>files.length)notice(text("progress.truncated",{count:all.length,maximum:policy.gates.maximumTests}));
+   if(policy.gates.affected)try{affected=(await (ports.affected??landAffectedTestsV1)({overlay,paths:changeset.entries.map(entry=>entry.path),...request.signal?{signal:re
+  ⤷ quest.signal}:{}})).filter(file=>!declared.includes(file));}catch(error){if(!request.signal?.aborted)unselected=text("progress.unselected",{reason:String((error as 
+  ⤷ Error).message??error).split("\n",1)[0]!});if(unselected!==undefined)notice(unselected);}
+   const plan=landTestPlanV1(declared,affected,landAffectedLimitV1(),policy.gates.maximumTests);const hub=landHubTestsV1(declared,plan,policy.gates.maximumTests);files=pl
+  ⤷ an.run.filter(file=>hub.has(file));omitted=plan.omitted;unplaced=plan.run.filter(file=>!hub.has(file));
   }
   await stageProvideOmittedV1(request.root,overlay,files,ports.omitted??OMITTED_FOLDERS_V1,request.signal);
   const lines:string[]=[],run=ports.tests??landTestsV1,state=machinePathV1(realpathSync(request.root),".cache");
-  if(!files.length)return {version:1,command:"test",stage:request.directory,overlay,status:"failed",seconds:seconds(begin,now),lines:[text("none.tests")]} as 
-  ⤷ StageRunResultV1;
+  if(!files.length)return {version:1,command:"test",stage:request.directory,overlay,status:unselected===undefined?"failed":"unverified",seconds:seconds(begin,now),lines:[
+  ⤷ unselected??text("none.tests")]} as StageRunResultV1;
+  if(unselected!==undefined)lines.push(unselected);
+  for(const [why,left] of [["limit",omitted],["no-worker",unplaced]] as const)if(left.length){const line=text(why==="limit"?"progress.omitted":"progress.unplaced",{count:
+  ⤷ left.length,list:landWriteOmittedV1(landCacheDirectoryV1(request.root,request.environment,policy),changeset.stage.id,left,why)});lines.push(line);notice(line);}
   notice(text("progress.tests",{count:files.length}));
-  let failed=false,unverified=false,banned=false;
+  let failed=false,unverified=unselected!==undefined,banned=false;
   for(const [index,file] of files.entries()){
    if(request.signal?.aborted)break;
```

### `📚️library/🏗️build/🚉️land/🏷️checkout/🟦️.ts` (7 lines)  · tool file

```diff
@@ live 1, new 1 @@
-import {existsSync,readdirSync,readFileSync,renameSync,statSync,writeFileSync} from "node:fs";
+import {existsSync,readdirSync,renameSync,statSync,writeFileSync} from "node:fs";
 import {join} from "node:path";
 import schema from "./🧬️schema/🔣️.json" with {type:"json"};
+import {landLiveTextV1} from "../📖️live-read/🟦️.ts";
 
 const protocol=schema.definitions.Protocol.const;
@@ live 32, new 33 @@
 export function readLandCheckoutRecordV1(base:string):LandCheckoutRecordV1|null{
  try{
-  const text=readFileSync(landCheckoutRecordPathV1(base),"utf8");
+  const text=landLiveTextV1(landCheckoutRecordPathV1(base));
   if(text.length>protocol.maximumRecordBytes)return null;
   const row=JSON.parse(text) as Partial<LandCheckoutRecordV1>;
@@ live 49, new 50 @@
   return readdirSync(base).some(name=>{
    if(!name.endsWith(protocol.lockSuffix))return false;
-   try{const pid=Number(readFileSync(join(base,name,protocol.lockPidName),"utf8"));return Number.isSafeInteger(pid)&&pid>0&&alive(pid);}catch{return false;}
+   try{const pid=Number(landLiveTextV1(join(base,name,protocol.lockPidName)));return Number.isSafeInteger(pid)&&pid>0&&alive(pid);}catch{return false;}
   });
  }catch{return false;}
```

### `📚️library/🏗️build/🚉️land/📒️baseline/🟦️.ts` (6 lines)  · tool file

```diff
@@ live 1, new 1 @@
 import {createHash} from "node:crypto";
-import {existsSync,mkdirSync,readFileSync,readdirSync,realpathSync,renameSync,writeFileSync} from "node:fs";
+import {existsSync,mkdirSync,readdirSync,realpathSync,renameSync,writeFileSync} from "node:fs";
 import {dirname,join} from "node:path";
 import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
@@ live 7, new 7 @@
 import {detectVerdictToolchainV1,verdictReuseKeyV1} from "../../🔁️verdict-reuse/🟦️.ts";
 import type {LandChangesetV1} from "../🟦️.ts";
-import {landLiveBytesV1} from "../📖️live-read/🟦️.ts";
+import {landLiveBytesV1,landLiveTextV1} from "../📖️live-read/🟦️.ts";
 import type {LandTestFailureV1,LandTestOutcomeV1} from "../🔬️gates/🟦️.ts";
 import type {LandRemotePortV1} from "../🛰️remote/🟦️.ts";
@@ live 157, new 157 @@
 const keyOf=(root:string,file:string,toolchain:Readonly<Record<string,string>>):string|undefined=>{try{const found=verdictReuseKeyV1({file:join(root,f⟨95 more…⟩
 /** 📖️ Reads one schema-checked document (`definition` of the baseline schema) of the baseline state, `undefined` when it is missing, unreadable or vi⟨21 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…26⟩eadV1=<Value>(path:string,definition:string):Value|undefined=>{try{const value=JSON.parse(readFileSync(path,"utf8"));return 
-  ⤷ validateJsonSchemaSubset({$ref:`#/definitions/${definition}`},value,schema as ne⟨64…⟩
+⟨…26⟩eadV1=<Value>(path:string,definition:string):Value|undefined=>{try{const value=JSON.parse(landLiveTextV1(path));return 
+  ⤷ validateJsonSchemaSubset({$ref:`#/definitions/${definition}`},value,schema as ne⟨64…⟩
 /** 💾️ Writes one document of the baseline state atomically (a temporary file renamed over the target). */
 export const landBaselineWriteV1=(path:string,value:unknown):void=>{mkdirSync(dirname(path),{recursive:true});const temporary=`${path}.${process.pid}.⟨93 more…⟩
```

### `📚️library/🏗️build/🚉️land/🔁️recheck/🟦️.ts` (33 lines)  · tool file

Also changed here by **2-land-stop** (7 lines of its own change). Its lines start with: `/** 👣️ The steps of a snapshot that report themselves, and the reporter a caller`; `export type LandStepNameV1="step.closure"|"step.record";`; `export type LandStepReportV1=<Value>(name:LandStepNameV1,work:(tick:(count:numbe`; `export async function landChangesetSnapshotV1(input:Readonly<{root:string;overla`; `const step=input.step??(<Value>(_name:LandStepNameV1,work:(tick:(count:number)=>`; `const inputs=await step("step.closure",tick=>landChangesetInputsV1(input.overlay`; `return step("step.record",async()=>landSnapshotV1(input.root,input.changeset,inp`

```diff
@@ live 1, new 1 @@
 import {landBareResolverV1,landResolveSpecifierV1} from "../🧭️resolver/🟦️.ts";
+import {importKeysV1} from "../../🔬️typecheck/🟦️.ts";
 import {javascriptLockInputFilesV1} from "../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts";
 import {javascriptDependencyPatchInputFilesV1} from "../../../⚡️caching/🚀️bootstrap/📦️dependencies/🩹️patch-integrity/🟦️.ts";
-import {existsSync,readdirSync,readFileSync,realpathSync} from "node:fs";
+import {existsSync,readdirSync,realpathSync} from "node:fs";
 import {dirname,isAbsolute,relative,resolve,sep} from "node:path";
 import {landBaseProblemsV1,landHashV1,readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
 import {landSuiteLawReasonsV1} from "../⚖️suite-law/🟦️.ts";
+import {landAffectedLimitV1,landTestPlanV1} from "../🧮️test-parts/🟦️.ts";
 import {landAffectedTestsV1,landCheckedScriptsV1,landDeclaredTestsV1,landTouchedCratesV1,type LandGatePortsV1,type LandGateRowV1} from "../🔬️gates/🟦️.⟨4 more…⟩
 import {storeGateV1} from "../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
@@ live 74, new 76 @@
    reading.signal?.throwIfAborted();
    reading.tick?.(seen.size);
-   const reads=landRustReadsV1(root,path,readFileSync(resolve(root,path),"utf8"),owner);
+   const reads=landRustReadsV1(root,path,landLiveTextV1(resolve(root,path)),owner);
    for(const input of reads.inputs)inputs.add(input);
    listed&&=reads.listed;
@@ live 134, new 136 @@
 
 /** 🧮️ The inputs of the gates a changeset puts under check in an overlay (the same selection as the gates make); `affected` are the tests the import ⟨150 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…146⟩live:string=overlay,affected:readonly string[]=[],journaled=false,reading:LandReadingV1={}):Promise<Readonly<Record<string,readonly string[]>>>{
+⟨…146⟩live:string=overlay,affected:readonly string[]=[],journaled=false,reading:LandReadingV1={},stages=1):Promise<Readonly<Record<string,readonly string[]>>>{
  const law=landSuiteLawReasonsV1(changeset.entries,limits.gates.suiteLaw).length>0,rule=limits.gates.suiteLaw,crates=landTouchedCratesV1(overlay,chang⟨18 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…140⟩ule.paths.map(suffix=>"**"+suffix),"**"+rule.testSegment+"**/*"+rule.testExtension],tests:[...new 
-  ⤷ Set([...landDeclaredTestsV1(overlay,changeset),...affected])].slice(0,limits.gates.maximumTests),rust:crates.length===0?false:journaled?await 
-  ⤷ landRustInputsV1(rustGraphV1(overlay),crates⟨30…⟩
+⟨…140⟩ule.paths.map(suffix=>"**"+suffix),"**"+rule.testSegment+"**/*"+rule.testExtension],tests:landTestPlanV1(landDeclaredTestsV1(overlay,changeset),affected,landAffecte
+  ⤷ dLimitV1()*stages,limits.gates.maximumTests).run,rust:crates.length===0?false:journaled?await landRustInputsV1(rustGraphV1(overlay),crates⟨30…⟩
 }
 
@@ live 167, new 169 @@
 }
 
+/** 👣️ The steps of a snapshot that report themselves, and the reporter a caller hands in. */
+export type LandStepNameV1="step.closure"|"step.record";
+export type LandStepReportV1=<Value>(name:LandStepNameV1,work:(tick:(count:number)=>void)=>Promise<Value>,count:(value:Value)=>number)=>Promise<Value>;
+
 /** 🧾️ Takes the snapshot of one check before its gates run: the journal mark first, so a change during the check counts, then the inputs of every gat⟨36 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…135⟩g;limits:LandPolicyV1;environment:NodeJS.ProcessEnv;affected?:LandGatePortsV1["affected"];journal?:(root:string,environment:NodeJS.ProcessEnv)=>Promise<LandSnapshot
-  ⤷ V1["journal"]>;reading?:LandReadingV1}>):Promise<LandSnapshotV1>{
+⟨…135⟩g;limits:LandPolicyV1;environment:NodeJS.ProcessEnv;affected?:LandGatePortsV1["affected"];step?:LandStepReportV1;journal?:(root:string,environment:NodeJS.ProcessEnv
+  ⤷ )=>Promise<LandSnapshotV1["journal"]>;reading?:LandReadingV1;unselected?:(reason:string)=>void;stages?:number}>):Promise<LandSnapshotV1>{
  const mark=await(input.journal??landJournalMarkV1)(input.root,input.environment);
  let affected:readonly string[]=[];
- if(input.limits.gates.affected)try{affected=await(input.affected??landAffectedTestsV1)({overlay:input.overlay,paths:input.changeset.entries.map(entry=>entry.path)});}cat
-  ⤷ ch{}
- return landSnapshotV1(input.root,input.changeset,await 
-  ⤷ landChangesetInputsV1(input.overlay,input.changeset,input.cacheDirectory,input.limits,input.root,affected,mark!==undefined,input.reading),[],mark);
+ if(input.limits.gates.affected)try{affected=await(input.affected??landAffectedTestsV1)({overlay:input.overlay,paths:input.changeset.entries.map(entry=>entry.path)});}cat
+  ⤷ ch(error){input.unselected?.(String((error as Error).message??error).split("\n",1)[0]!);}
+ const step=input.step??(<Value>(_name:LandStepNameV1,work:(tick:(count:number)=>void)=>Promise<Value>)=>work(()=>{}));
+ const inputs=await step("step.closure",tick=>landChangesetInputsV1(input.overlay,input.changeset,input.cacheDirectory,input.limits,input.root,affected,mark!==undefined,{
+  ⤷ ...input.reading,tick:count=>{input.reading?.tick?.(count);tick(count);}},input.stages),found=>Object.values(found).reduce((sum,list)=>sum+list.length,0));
+ return step("step.record",async()=>landSnapshotV1(input.root,input.changeset,inputs,[],mark),snapshot=>snapshot.hashes.size);
 }
 
@@ live 190, new 198 @@
 /** 🧬️ The staged paths whose content differs from the one a snapshot recorded: what a rebase onto a moved live tree merged into them. */
 export const landChangedStagedV1=(changeset:LandChangesetV1,snapshot:Pick<LandSnapshotV1,"staged">):readonly string[]=>Object.freeze(changeset.entries⟨93 more…⟩
+
+/** 🔦️ What a landing lands on although its gates never saw it: the input files of the gates that changed on live since the snapshot, the ones that import a landed file 
+  ⤷ or are imported by one first, at most `merge.listedDrift` of them named; nothing when none changed. */
+export function 
+  ⤷ landLateChangesV1(root:string,snapshot:LandSnapshotV1,changeset:LandChangesetV1,limits:LandPolicyV1=readLandPolicyV1()):Readonly<{count:number;paths:readonly 
+  ⤷ string[]}>|undefined{
+ const ignored=limits.recheck.ignored.map(glob=>new 
+  ⤷ Bun.Glob(glob)),changed=landChangedLiveV1(root,snapshot,limits.recheck).filter(path=>!ignored.some(glob=>glob.match(path)));
+ if(!changed.length)return undefined;
+ const keyOf=(file:string):string=>file.replace(/(?:\.d\.mts|\.mts|\.mjs|\.tsx|\.ts|\.js|\.jsx|\.cjs|\.cts)$/u,""),script=(file:string):boolean=>limits.gates.scriptExtens
+  ⤷ ions.some(extension=>file.endsWith(extension)),decoder=new TextDecoder();
+ const landed=new Set(changeset.entries.map(entry=>keyOf(entry.path))),imported=new Set(changeset.entries.flatMap(entry=>{const 
+  ⤷ content=changeset.bytes.get(entry.path);return content&&script(entry.path)?importKeysV1(entry.path,decoder.decode(content)):[];}));
+ const near=(file:string):boolean=>{if(imported.has(keyOf(file)))return true;if(!script(file))return false;try{return 
+  ⤷ importKeysV1(file,decoder.decode(landLiveBytesV1(resolve(root,file)))).some(key=>landed.has(key));}catch{return false;}};
+ const beside=new Set(changed.filter(near));
+ return Object.freeze({count:changed.length,paths:Object.freeze([...beside,...changed.filter(path=>!beside.has(path))].slice(0,limits.merge.listedDrift))});
+}
 
 /** 🌊️ Whether the live tree moved under a landing since its gates ran: a staged base that is not the live file any more, or a live input file of a ga⟨111 more…⟩
```

### `📚️library/🏗️build/🚉️land/🔬️gates/🔀️order/🟦️.ts`  — new file (13 lines)

```diff
@@ live 1, new 1 @@
+/** 🔀️ The order of a landing: which red ends it early, and which test files run first.
+ * @see ../🟦️.ts `landRunGatesV1` */
+import type {LandGateIdV1,LandGateRowV1} from "../🟦️.ts";
+
+/** 🪙️ The checks that cost seconds: they all run to their end before any slow one starts. */
+export const LAND_CHEAP_GATES_V1:readonly LandGateIdV1[]=Object.freeze(["lock-sync","debug-lines","dangling-imports","tool-check","limits","rust-workspace"]);
+
+/** 🛑️ Whether a finished check settles that the landing cannot pass: a failed cheap check, or a failed slow one whose verdict is `caused` and that names the files it 
+  ⤷ blames on the stage. A thrown fault of any check, an unnamed red of a slow one, `unverified` and `live-red` settle nothing. */
+export const landGateEndsLandingV1=(row:Pick<LandGateRowV1,"id"|"status"|"verdict"|"blame">,thrown=false):boolean=>row.status==="failed"&&!thrown&&(LAND_CHEAP_GATES_V1.in
+  ⤷ cludes(row.id)||row.verdict==="caused"&&(row.blame?.length??0)>0);
+
+/** 🥇️ The same test files, the ones in `first` ahead, each part in its given order. */
+export const landTestOrderV1=(files:readonly string[],first:ReadonlySet<string>):readonly 
+  ⤷ string[]=>Object.freeze([...files.filter(file=>first.has(file)),...files.filter(file=>!first.has(file))]);
+
```

### `📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts` (199 lines)  · tool file

Also changed here by **2-land-stop** (12 lines of its own change). Its lines start with: `export type LandGateRowV1=Readonly<{id:LandGateIdV1;status:"passed"|"failed"|"sk`; `typecheck?:(overlay:string,paths:readonly string[],language:LandLanguageV1,signa`; `affected?:(request:Readonly<{overlay:string;paths:readonly string[];signal?:Abor`; `export const landAffectedTestsV1:NonNullable<LandGatePortsV1["affected"]>=reques`; `const typecheckRunV1=async(overlay:string,paths:readonly string[],language:LandL`; `return {passed:result.status==="passed",lines:renderTypecheckResultV1(result,lan`; `const stopped=new Promise<"expired"|"offloaded"|"cancelled">(accept=>{const canc`; `const timed=async(id:LandGateIdV1,skip:LandTextKeyV1|undefined,work:()=>Promise<` …

```diff
@@ live 7, new 7 @@
 import {debugProbeAlternativeV1,debugProbesOfV1,type DebugProbeHitV1} from "../../🚧️limits/🐞️probes/🟦️.ts";
 import {limitsTextFitV1,limitsTextV1} from "../../🚧️limits/📖️texts/🟦️.ts";
-import {existsSync,readFileSync,realpathSync} from "node:fs";
+import {existsSync,realpathSync} from "node:fs";
 import {availableParallelism,loadavg} from "node:os";
 import {dirname,join,resolve} from "node:path";
@@ live 25, new 25 @@
 import {landTextV1,landUnverifiedKeyV1,refuseLandV1,type LandLanguageV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";
 import {landLiveLawsV1} from "../🏝️live-laws/🟦️.ts";
+import {LAND_CHEAP_GATES_V1,landGateEndsLandingV1,landTestOrderV1} from "./🔀️order/🟦️.ts";
+import {landDanglingSplitV1,type LandDanglingV1} from "./🧵️dangling/🟦️.ts";
+import {LAND_TOOLS_ROOT_V1,LAND_TOOLS_STORE_V1,landToolRunV1,landToolVerdictV1,landToolViewV1,type LandToolPortV1,type LandToolReportV1} from "./🧰️tool-check/🟦️.ts";
+import {landAffectedLimitV1,landHubTestsV1,landTestPartsV1,landTestPlanV1,landWriteOmittedV1} from "../🧮️test-parts/🟦️.ts";
+import {landWorkspaceCargoV1,landWorkspaceCheckV1,landWorkspacesV1,type LandWorkspacePortV1} from "./🦀️workspace/🟦️.ts";
 import type {LandRemoteOutcomeV1,LandRemotePortV1} from "../🛰️remote/🟦️.ts";
 import {LAND_FLEET_CIRCUIT_REASON_V1,landFleetCircuitV1} from "../🛰️remote/🛑️circuit/🟦️.ts";
@@ live 41, new 46 @@
 
 /** 🚦️ The checks of a landing in the order they run. */
-export type LandGateIdV1="lock-sync"|"debug-lines"|"dangling-imports"|"limits"|"typecheck"|"rust"|"suite-law"|"tests"|"bench";
+export type LandGateIdV1="lock-sync"|"debug-lines"|"dangling-imports"|"tool-check"|"limits"|"rust-workspace"|"typecheck"|"rust"|"suite-law"|"tests"|"bench";
 /** 📍️ Where a gate ran: on a fleet worker (`detail` names it) or on this machine (`detail` names why no worker verified it, empty when none was asked⟨5 more…⟩
 export type LandRanV1=Readonly<{kind:"fleet"|"local";detail:string}>;
@@ live 49, new 54 @@
 export type LandGateCauseV1="capacity"|"baseline"|"fleet"|"host";
 /** 🧾️ The verdict of one check. */
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…131⟩e?:LandGateCauseV1;seconds:number;detail:readonly string[];notVerified?:readonly string[];ran?:LandRanV1;reason?:"capacity"|"too-large"|"baseline";blame?:readonly 
-  ⤷ string[];unsteady?:readonly string[]}>;
+⟨…131⟩e?:LandGateCauseV1;seconds:number;detail:readonly string[];notVerified?:readonly string[];unjudged?:readonly 
+  ⤷ string[];ran?:LandRanV1;reason?:"capacity"|"too-large"|"baseline";blame?:readonly string[];unsteady?:readonly string[];omitted?:LandOmittedV1;unplaced?:LandOmittedV1}>;
+/** 🧺️ Affected tests a gate did not run, because the selection is above its limit (`omitted`) or no worker took them and this machine runs no more (`unplaced`): how 
+  ⤷ many, and the file that lists them. */
+export type LandOmittedV1=Readonly<{count:number;list:string}>;
 /** 🧪️ The outcome of a test run: the lines to show and, per failing file, the names of its failing tests (empty when the file failed without naming o⟨125 more…⟩
 export type LandTestFailureV1=Readonly<{file:string;names:readonly string[];detail:string;bound?:boolean;timedOut?:readonly string[]}>;
 /** 🙈️ A test file that was not verified: its declared needs are unmet on the machine that ran it (`missing` says which), so it neither passed nor fai⟨7 more…⟩
-export type LandNotVerifiedV1=Readonly<{file:string;missing:string;fault?:boolean;banned?:boolean}>;
+export type LandNotVerifiedV1=Readonly<{file:string;missing:string;fault?:boolean;banned?:boolean;unanswered?:boolean}>;
 /** ⏱️ A test file that did not run because its wait for a capacity grant outlasted the declared bound (stopped by the gate, or reported not run by `r⟨119 more…⟩
 export type LandExpiredV1=Readonly<{file:string;holder:string}>;
@@ live 61, new 68 @@
 export type LandGatePortsV1=Readonly<{
  clone?:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;
- typecheck?:(overlay:string,paths:readonly string[],language:LandLanguageV1,signal?:AbortSignal)=>Promise<Readonly<{passed:boolean;lines:readonly string[];blame?:readonly
-  ⤷  string[]}>>;
+ typecheck?:(overlay:string,paths:readonly string[],language:LandLanguageV1,signal?:AbortSignal)=>Promise<Readonly<{passed:boolean;lines:readonly string[];blame?:readonly
+  ⤷  string[];unjudged?:readonly string[]}>>;
  rust?:(request:Readonly<{root:string;overlay:string;changeset:LandChangesetV1;language:LandLanguageV1;crates:readonly string[];notice:(line:string)=>⟨165 more…⟩
  tests?:(request:LandTestRequestV1)=>Promise<LandTestOutcomeV1>;
  /** 🧠️ The memory the host has available now, in megabytes; `undefined` when it cannot be read. */
  availableMegabytes?:()=>number|undefined;
+ /** 🧰️ One tool check of the changeset. */
+ tools?:LandToolPortV1;
+ /** 🗂️ One `cargo metadata` of a touched workspace. */
+ workspace?:LandWorkspacePortV1;
  bench?:(request:Readonly<{root:string;signal?:AbortSignal}>)=>Promise<Readonly<{passed:boolean;lines:readonly string[]}>>;
  remote?:LandRemotePortV1;
  remove?:(path:string)=>void;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;
- affected?:(request:Readonly<{overlay:string;paths:readonly string[]}>)=>Promise<readonly string[]>;
+ affected?:(request:Readonly<{overlay:string;paths:readonly string[];signal?:AbortSignal}>)=>Promise<readonly string[]>;
  baseline?:LandBaselinePortV1;
  host?:()=>LandBaselineHostV1;
@@ live 75, new 86 @@
  /** ⏩️ A judging run of a batch: the first red gate skips every gate after it, because the planner only needs to know that the run is red and which s⟨80 more…⟩
  failFast?:boolean;
+ /** 🧺️ How many stages this run judges together (a batch): the affected limit counts per stage. */
+ stages?:number;
  /** 🔂️ The test files this landing already ran once more; one set per landing, so no file is repeated twice. */
  repeated?:Set<string>;
@@ live 131, new 144 @@
   const bytes=changeset.bytes.get(path);
   let text:string;
-  try{text=bytes===undefined?readFileSync(join(overlay,path),"utf8"):decoder.decode(bytes);}catch{return false;}
+  try{text=bytes===undefined?landLiveTextV1(join(overlay,path)):decoder.decode(bytes);}catch{return false;}
   return landTestSourceV1(path,text,helpers,rules);
  };
@@ live 151, new 164 @@
 
 /** 🎯️ The test files the changed paths of a changeset affect, selected through the import graph and the suite tables of the overlay (the same selecti⟨139 more…⟩
-export const landAffectedTestsV1:NonNullable<LandGatePortsV1["affected"]>=request=>selectAffectedTestsV1(request.overlay,request.paths,readTestFileTablesV1(request.overla
-  ⤷ y),readTestFilePolicyV1()).then(selection=>selection.tests);
+export const landAffectedTestsV1:NonNullable<LandGatePortsV1["affected"]>=request=>selectAffectedTestsV1(request.overlay,request.paths,readTestFileTablesV1(request.overla
+  ⤷ y),readTestFilePolicyV1(),{ranked:true,...request.signal?{signal:request.signal}:{}}).then(selection=>selection.tests);
 
 /** 🛑️ A compiler run that ended in an abort nobody on this machine asked for (the host, a worker or a budget cut it) says nothing about the change, s⟨217 more…⟩
@@ live 162, new 175 @@
 };
 
-const typecheckRunV1=async(overlay:string,paths:readonly 
-  ⤷ string[],language:LandLanguageV1,noImporters:boolean,signal?:AbortSignal):Promise<Readonly<{passed:boolean;lines:readonly string[];blame:readonly string[]}>>=>{
+const typecheckRunV1=async(overlay:string,paths:readonly 
+  ⤷ string[],language:LandLanguageV1,noImporters:boolean,signal?:AbortSignal):Promise<Readonly<{passed:boolean;lines:readonly string[];blame:readonly 
+  ⤷ string[];unjudged?:readonly string[]}>>=>{
  const real=realpathSync(overlay),rules=landTypecheckPolicyV1(real),touched=resolveTypecheckPathsV1(real,real,paths,rules),result=await runTypecheckV1⟨174 more…⟩
- return {passed:result.status==="passed",lines:renderTypecheckResultV1(result,language).split("\n"),blame:[...result.diagnostics.filter(row=>row.checked).map(row=>row.fil
-  ⤷ e),...result.drift.map(row=>row.declaration)]};
+ return {passed:result.status==="passed",lines:renderTypecheckResultV1(result,language).split("\n"),blame:[...result.diagnostics.filter(row=>row.checked).map(row=>row.fil
+  ⤷ e),...result.drift.map(row=>row.declaration)],...result.unjudged?{unjudged:result.unjudged}:{}};
 };
 
@@ live 196, new 209 @@
  if(skipped!==undefined)request.notice(skipped[request.language]);
  const result=await rustGateV1({root:request.root,overlay:request.overlay,changeset:request.changeset,language:request.language},{notice:request.notic⟨87 more…⟩
- rustPublishOutcomeV1({root:request.root,environment,changeset:request.changeset,verdict:result.verdict,nowMs:Date.now()});
+ if(!request.signal?.aborted)rustPublishOutcomeV1({root:request.root,environment,changeset:request.changeset,verdict:result.verdict,nowMs:Date.now()});
  return {passed:result.passed,lines:result.lines,unverified:result.unverified,blame:result.verdict.failures.flatMap(row=>row.preexisting===true||row.e⟨99 more…⟩
 };
@@ live 261, new 274 @@
 
 /** 🧠️ Runs the gates beside each other as far as the memory allows: a gate starts when none runs, or when its declared memory fits both what the host⟨352 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-async function landSideBySideV1(gates:readonly 
-  ⤷ Readonly<{id:LandGateIdV1;busy:boolean;run:()=>Promise<void>}>[],rules:LandPolicyV1["gates"]["sideBySide"],available:()=>⟨105…⟩
+async function landSideBySideV1(gates:readonly 
+  ⤷ Readonly<{id:LandGateIdV1;busy:()=>boolean;run:()=>Promise<void>}>[],rules:LandPolicyV1["gates"]["sideBySide"],available:()=>⟨105…⟩
  const pending=[...gates],running=new Set<Promise<void>>(),said=new Set<LandGateIdV1>(),budget=(available()??0)-rules.reserveMegabytes,faults:unknown[⟨5 more…⟩
  let used=0;
- const need=(gate:(typeof gates)[number]):number=>gate.busy?(rules.megabytes as Readonly<Record<string,number>>)[gate.id]!:0;
+ const need=(gate:(typeof gates)[number]):number=>gate.busy()?(rules.megabytes as Readonly<Record<string,number>>)[gate.id]!:0;
  const fits=(gate:(typeof gates)[number]):boolean=>{const own=need(gate);if(own===0)return true;const now=available();return now!==undefined&&used+own⟨44 more…⟩
  while(pending.length>0){
@@ live 303, new 316 @@
  try{
   for(const [at,file] of request.files.entries()){
-   if(request.signal?.aborted)break;
+   if(request.signal?.aborted){red=true;break;}
    const before=landGrantWaitV1(rule,{finishedMs:finished,nowMs:now(),offloaded:false});
    if(before.expired){expired.push({file,holder:last});continue;}
@@ live 310, new 323 @@
    if(request.machineRoot!==undefined)landProvideWithheldV1(request.machineRoot,real,[file]);
    try{
-    const stopped=new 
-  ⤷ Promise<"expired"|"offloaded"|"cancelled">(accept=>{request.signal?.addEventListener("abort",()=>{own.abort();accept("cancelled");},{once:true});handle=setInterval(()=>{
+    const stopped=new Promise<"expired"|"offloaded"|"cancelled">(accept=>{const cancel=():void=>{own.abort();accept("cancelled");};request.signal?.addEventListener("abort
+  ⤷ ",cancel,{once:true});if(request.signal?.aborted)cancel();handle=setInterval(()=>{
      const held=tap.waiting();
      if(held===undefined)return;
@@ live 321, new 334 @@
     code=await Promise.race([run(real,["--json","--",file],{...process.env,...policy.gates.offloadEnvironment},line=>out.push(line),{directory:real,ba⟨373 more…⟩
     finished+=spent();
-    if(code==="cancelled"){red=true;break;}
+    if(request.signal?.aborted){red=true;break;}
     if(verdict!==undefined){
      const done=verdict as Extract<LandRemoteOutcomeV1,{kind:"verdict"}>;
@@ live 332, new 345 @@
    }finally{clearInterval(handle);tap.release();if(offered)own.abort();}
    let rows:ReturnType<typeof landTestRowsV1>;
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…126⟩EST_FILE_BANNED_EXIT_V1?landUnansweredRowsV1(file,code,[...printed,...out],policy):{lines:out.slice(-6),failures:[],notVerified:[],expired:[]};}
+⟨…126⟩EST_FILE_BANNED_EXIT_V1?landUnansweredRowsV1(file,code,[...printed,...out],policy):{lines:[],failures:[],notVerified:[{file,missing:landTextV1(language,"tests.no-re
+  ⤷ sult",{exit:String(code),lines:[...printed,...out].filter(Boolean).slice(-6).join(" | ")}),fault:true,unanswered:true}],expired:[]};}
    lines.push(...rows.lines);failures.push(...rows.failures);notVerified.push(...rows.notVerified);expired.push(...rows.expired);
   }
@@ live 345, new 358 @@
 export function landIncompleteTestLinesV1(language:LandLanguageV1,missing:readonly LandNotVerifiedV1[],deferred:readonly string[],expired:readonly Lan⟨52 more…⟩
  return [
-  ...missing.map(row=>landTextV1(language,"tests.not-verified",{file:row.file,missing:row.missing})),
+  ...missing.map(row=>landTextV1(language,row.unanswered?"tests.unanswered":"tests.not-verified",{file:row.file,missing:row.missing})),
   ...deferred.map(file=>landTextV1(language,"tests.deferred-live",{file})),
   ...expired.map(row=>deadlineMilliseconds===undefined?landTextV1(language,"tests.expired-open",{file:row.file,holder:row.holder||"-"}):landTextV1(lan⟨108 more…⟩
@@ live 351, new 364 @@
 }
 
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…57⟩nd returns one verdict per check; a check with nothing to look at is skipped, never passed. A check that fails because a module of the running implementation was 
-  ⤷ half edited by a p⟨217…⟩
+⟨…57⟩nd returns one verdict per check; a check with nothing to look at is skipped, never passed. The cheap checks all run first and to their end; a failed one ends the 
+  ⤷ landing. A slow check with a certain failure (see `landGateEndsLandingV1`) ends it too: no other slow check starts, the running ones are cancelled, and every one of them 
+  ⤷ is `skipped` with the reason, never `passed`. A check that fails because a module of the running implementation was half edited by a p⟨217…⟩
 export async function landRunGatesV1(input:Readonly<{root:string;overlay:string;cacheDirectory:string;changeset:LandChangesetV1;language:LandLanguageV⟨143 more…⟩
  const now=ports.now??Date.now,notice=ports.notice??(()=>{}),rows:LandGateRowV1[]=[],language=input.language,text=(key:LandTextKeyV1,values:Record<str⟨165 more…⟩
@@ live 357, new 370 @@
  const inTurn=<Value>(work:()=>Promise<Value>):Promise<Value>=>{const next=judging.then(work);judging=next.catch(()=>{});return next;};
  const repeated=ports.repeated??new Set<string>();
+ const halt=new 
+  ⤷ AbortController(),gateSignal=ports.signal===undefined?halt.signal:AbortSignal.any([ports.signal,halt.signal]),ending:LandGateIdV1[]=[],unrun:LandGateIdV1[]=[];
+ const halted=(error:unknown):undefined=>{if(halt.signal.aborted&&!ports.signal?.aborted)return undefined;throw error;};
  const judge=async(outcome:LandTestOutcomeV1&Readonly<{unverified?:boolean}>,repeats:boolean):Promise<LandTestOutcomeV1&Readonly<{unverified?:boolean}⟨5 more…⟩
   const laws=ports.deferred===undefined?[]:landLiveLawsV1((outcome.notVerified??[]).filter(row=>!row.fault).map(row=>row.file),readTestFilePolicyV1())⟨49 more…⟩
@@ live 362, new 377 @@
   const waiting=(fresh:readonly unknown[],open:readonly unknown[]):Readonly<{unverified?:true;reason?:"capacity"|"too-large"|"baseline"}>=>fresh.lengt⟨164 more…⟩
   const notVerified=(outcome.notVerified??[]).filter(row=>!laws.includes(row.file)),expired=outcome.expired??[],shown=landIncompleteTestLinesV1(langua⟨29 more…⟩
-  if(outcome.passed||outcome.failures===undefined)return {...outcome,notVerified,lines:[...shown,...outcome.lines]};
+  if(halt.signal.aborted||outcome.passed||outcome.failures===undefined)return {...outcome,notVerified,lines:[...shown,...outcome.lines]};
   if(outcome.failures.length===0&&notVerified.length===0&&expired.length===0)return {...outcome,notVerified,lines:[...shown,...outcome.lines.length?ou⟨42 more…⟩
   const bound=outcome.failures.filter(row=>row.bound===true&&existsSync(join(input.root,row.file))&&ports.deferred!==undefined),red=outcome.failures.f⟨33 more…⟩
   for(const row of bound)ports.deferred!.push(row.file);
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…244⟩nsteadyListV1(input.root,now()).find(row=>row.file===file)?.times.length??0,record:rows=>{try{landBaselineUnsteadyV1(input.root,rows,now());}catch(error){notice(Str
-  ⤷ ing((error as Er⟨846…⟩
-⟨…410⟩g((error as Error).message??error));}},...repeats?{retry:async(files:readonly string[])=>{const again=await 
-  ⤷ (ports.tests??landTestsV1)({overlay:input.overlay,machineRoot:input.root,state,files,signal:ports.signal,language,notice}),unrun=new 
-  ⤷ Set([...again.notVerified??[],...again.expired??[]].map(row=>⟨558…⟩
-⟨…1017⟩st];}));}}:{},host:ports.host??(()=>({load:loadavg()[0]??0,cpus:availableParallelism()})),...ports.signal?{signal:ports.signal}:{}}),fresh=split?.refused??red,open
-  ⤷ =split?.unverified??[],excused=(split?.preexisting.length?⟨32…⟩
+⟨…244⟩nsteadyListV1(input.root,now()).find(row=>row.file===file)?.times.length??0,record:rows=>{if(halt.signal.aborted)return;try{landBaselineUnsteadyV1(input.root,rows,n
+  ⤷ ow());}catch(error){notice(String((error as Er⟨874…⟩
+⟨…440⟩g((error as Error).message??error));}},...repeats?{retry:async(files:readonly string[])=>{if(gateSignal.aborted)return new Map();const again=await 
+  ⤷ (ports.tests??landTestsV1)({overlay:input.overlay,machineRoot:input.root,state,files,signal:gateSignal,language,notice}),unrun=new 
+  ⤷ Set([...again.notVerified??[],...again.expired??[]].map(row=>⟨549…⟩
+⟨…1084⟩st];}));}}:{},host:ports.host??(()=>({load:loadavg()[0]??0,cpus:availableParallelism()})),signal:gateSignal}).catch(halted),fresh=split?.refused??red,open=split?.u
+  ⤷ nverified??[],excused=(split?.preexisting.length?⟨32…⟩
   for(const line of split?.warnings??[])notice(line);
   const named=(row:LandTestFailureV1)=>{const why=split?.suffix.get(row.file)??"",missing=landMissingInputsV1(row.detail,input.overlay,input.root),hin⟨283 more…⟩
@@ live 372, new 387 @@
  };
  const judgeTypecheck=async(outcome:LandTestOutcomeV1&Readonly<{unverified?:boolean}>):Promise<LandTestOutcomeV1&Readonly<{unverified?:boolean}>>=>{
-  if(outcome.passed||outcome.unverified===true||ports.typecheckBaseline===undefined)return outcome;
-  const split=await landTypecheckSplitV1({lines:outcome.tail===undefined?outcome.lines:outcome.tail.split("\n"),root:input.root,overlay:input.overlay,port:ports.typecheck
-  ⤷ Baseline,language,notice,...ports.signal?{signal:ports.signal}:{}});
+  if(halt.signal.aborted||outcome.passed||outcome.unverified===true||ports.typecheckBaseline===undefined)return outcome;
+  const split=await landTypecheckSplitV1({lines:outcome.tail===undefined?outcome.lines:outcome.tail.split("\n"),root:input.root,overlay:input.overlay,port:ports.typecheck
+  ⤷ Baseline,language,notice,signal:gateSignal}).catch(halted);
   if(split===undefined)return {...outcome,blame:[]};
   for(const line of split.lines)notice(line);
@@ live 379, new 394 @@
  };
  const unverified=(error:unknown):boolean=>(error as {code?:string})?.code==="timeout"||landCompilerAbortedV1(error,ports.signal?.aborted===true);
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…31⟩dV1,skip:LandTextKeyV1|undefined,work:()=>Promise<{passed:boolean;lines:readonly 
-  ⤷ string[];unverified?:boolean;liveRed?:boolean;reason?:"capacity"|"too-large"|"baseline";notVerified?:readonly LandNotVerifiedV1[];ran?:⟨112…⟩
+⟨…31⟩dV1,skip:LandTextKeyV1|undefined,work:()=>Promise<{passed:boolean;lines:readonly 
+  ⤷ string[];skipped?:boolean;omitted?:LandOmittedV1;unplaced?:LandOmittedV1;kept?:readonly string[];unverified?:boolean;liveRed?:boolean;unjudged?:readonly 
+  ⤷ string[];reason?:"capacity"|"too-large"|"baseline";notVerified?:readonly LandNotVerifiedV1[];ran?:⟨112…⟩
   if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");
   if(skip!==undefined){rows.push({id,status:"skipped",seconds:0,detail:[text(skip)]});notice(text("gate.skipped",{gate:id,reason:text(skip)}));return;⟨1 more…⟩
-  if(ports.failFast===true&&rows.some(row=>row.status==="failed")){rows.push({id,status:"skipped",seconds:0,detail:[text("skip.earlier-red")]});notice(text("gate.skipped"
-  ⤷ ,{gate:id,reason:text("skip.earlier-red")}));return;}
+  if(ports.failFast===true&&!LAND_CHEAP_GATES_V1.includes(id)&&!halt.signal.aborted&&rows.some(row=>row.status==="failed")){rows.push({id,status:"skipped",seconds:0,detai
+  ⤷ l:[text("skip.earlier-red")]});notice(text("gate.skipped",{gate:id,reason:text("skip.earlier-red")}));return;}
   const before=input.scope?.previous.find(row=>row.id===id);
   if(input.scope!==undefined&&before!==undefined&&!input.scope.stale.has(key)){rows.push({...before,detail:[text("recheck.kept"),...before.detail.slic⟨86 more…⟩
+  const notRun=(key:"skip.not-run"|"skip.cancelled",seconds:number,found:readonly string[]):void=>{
+   const reason=text(key,{gates:ending.join(", ")});unrun.push(id);rows.push({id,status:"skipped",seconds,detail:[reason,...cut(found).slice(0,19)]});
+   notice(text("gate.skipped",{gate:id,reason}));for(const line of cut(found))notice("  "+line);
+  };
+  if(halt.signal.aborted){notRun("skip.not-run",0,[]);return;}
   notice(text("progress.gate",{gate:id}));
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-  const begin=now();let outcome:{passed:boolean;lines:readonly 
-  ⤷ string[];unverified?:boolean;liveRed?:boolean;reason?:"capacity"|"too-large"|"baseline";notVerified?:readonly LandNotVerifiedV1[];ran?:⟨80…⟩
+  const begin=now();let thrown=false,outcome:{passed:boolean;lines:readonly string[];skipped?:boolean;omitted?:LandOmittedV1;unplaced?:LandOmittedV1;kept?:readonly 
+  ⤷ string[];unverified?:boolean;liveRed?:boolean;unjudged?:readonly string[];reason?:"capacity"|"too-large"|"baseline";notVerified?:readonly LandNotVerifiedV1[];ran?:⟨80…⟩
-  try{outcome=await work();}catch(error){if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");if(staleImplementationOfV1(error)!==undefined)throw 
-  ⤷ error;outcome={passed:false,lines:[String((error as Error).message??error)]};}
+  try{outcome=await work();}catch(error){if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");if(staleImplementationOfV1(error)!==undefined)throw 
+  ⤷ error;thrown=true;outcome={passed:false,lines:[String((error as Error).message??error)]};}
   const seconds=Math.max(Math.round((now()-begin)/10)/100,outcome.seconds??0),files=outcome.notVerified?.map(row=>row.file)??[];
+  if(halt.signal.aborted&&!ports.signal?.aborted&&!LAND_CHEAP_GATES_V1.includes(id)){notRun("skip.cancelled",seconds,thrown?[]:outcome.lines);return;}
+  if(outcome.skipped){rows.push({id,status:"skipped",seconds,detail:cut(outcome.lines)});notice(text("gate.skipped",{gate:id,reason:outcome.lines[0]??""}));return;}
   const open=outcome.unverified===true&&outcome.reason!=="too-large",cause:LandGateCauseV1=outcome.reason==="capacity"?"capacity":outcome.reason==="ba⟨203 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…139⟩ome.passed?"caused":outcome.liveRed===true?"live-red":"passed",...open?{cause}:{},seconds,detail:cut(outcome.lines),...files.length?{notVerified:files}:{},...outcom
-  ⤷ e.unsteady?.length?{unsteady:outcome.unsteady}:{},...outcome.ran?{ran:outcome.ran}:{},...outcome.unverified&&outcome.reason!==undefined?{reason:outcome.reason}:{},...!out
-  ⤷ c⟨103…⟩
+⟨…139⟩ome.passed?"caused":outcome.liveRed===true?"live-red":"passed",...open?{cause}:{},seconds,...outcome.unjudged?.length?{unjudged:outcome.unjudged}:{},detail:[...cut(
+  ⤷ outcome.lines),...outcome.kept??[]],...files.length?{notVerified:files}:{},...outcome.unsteady?.length?{unsteady:outcome.unsteady}:{},...outcome.ran?{ran:outcome.ran}:{},
+  ⤷ ...outcome.omitted?{omitted:outcome.omitted}:{},...outcome.unplaced?{unplaced:outcome.unplaced}:{},...outcome.unverified&&outcome.reason!==undefined?{reason:outcome.reaso
+  ⤷ n}:{},...!outc⟨103…⟩
-  if(ports.failFast===true&&rows[rows.length-1]!.status==="failed")stop.abort();
+  const row=rows[rows.length-1]!;
+  if(ports.failFast===true&&row.status==="failed")stop.abort();
   notice(outcome.unverified?text(landUnverifiedKeyV1(id,outcome.reason),{gate:id,seconds,running:outcome.lines[0]??""}):text(outcome.passed?"gate.pass⟨38 more…⟩
+  if(id!=="bench"&&landGateEndsLandingV1(row,thrown)){ending.push(id);if(!LAND_CHEAP_GATES_V1.includes(id))halt.abort();}
  };
- const circuit=landFleetCircuitV1(limits.gates.fleetCircuit.infrastructureRefusals),stop=new AbortController(),refusedGates=new Set<LandGateIdV1>(),refusedFiles=new 
-  ⤷ Set<string>(),busy=limits.gates.remote.capacityReasons;
+ const circuit=landFleetCircuitV1(limits.gates.fleetCircuit),stop=new AbortController(),refusedGates=new Set<LandGateIdV1>(),refusedFiles=new 
+  ⤷ Set<string>(),busy=limits.gates.remote.capacityReasons;
  const fleet=(gate:Readonly<{kind:"typecheck"|"tests";paths:readonly string[]}>,signal:AbortSignal|undefined=ports.signal):Promise<LandRemoteOutcomeV1⟨14 more…⟩
   if(gate.kind==="tests"&&bannedOnWorkerV1(input.root,input.overlay,gate.paths,language))return Promise.resolve(undefined);
@@ live 400, new 424 @@
   if(circuit.open())return Promise.resolve({kind:"unavailable",reason:LAND_FLEET_CIRCUIT_REASON_V1,detail:text("remote.circuit",{count:circuit.streak(⟨6 more…⟩
   notice(text("remote.progress",{gate:gate.kind,files:gate.paths.length}));
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-  return ports.remote({gate,changeset:input.changeset,language,notice,signal:signal===undefined?stop.signal:AbortSignal.any([signal,stop.signal])}).catch((error:unknown):
-  ⤷ LandRemoteOutcomeV1=>({kind:"unavailable",reason:"fault",detail:String((error as 
-  ⤷ Error)?.message??error)})).then(answer=>{circuit.record(answer);if(circuit.open()&&!stop.signal.aborted){notice(text("remote.circui⟨61…⟩
+  return ports.remote({gate,changeset:input.changeset,language,notice,signal:AbortSignal.any([...signal===undefined?[]:[signal],stop.signal,halt.signal])}).catch((error:u
+  ⤷ nknown):LandRemoteOutcomeV1=>({kind:"unavailable",reason:"fault",detail:String((error as 
+  ⤷ Error)?.message??error)})).then(answer=>{if(halt.signal.aborted||signal?.aborted)return 
+  ⤷ answer;circuit.record(answer);if(circuit.open()&&!stop.signal.aborted){notice(text("remote.circui⟨61…⟩
  };
  const offloadOf=(id:LandGateIdV1):LandTestRequestV1["offload"]=>ports.remote===undefined?undefined:(file,signal)=>refusedGates.has(id)||refusedFiles.⟨143 more…⟩
@@ live 411, new 435 @@
    let here:LandTestOutcomeV1;
    try{here=await local(files);}catch(error){
-    if(!unverified(error))throw error;
+    if(!unverified(error)||halt.signal.aborted)throw error;
     notice(text("remote.retry",{gate:id}));
     const again=await fleet({kind:"tests",paths:files}),message=String((error as Error).message??error);
@@ live 421, new 445 @@
   let first=await pending;
   if(first?.kind==="verdict")return verdict(first);
+  if(halt.signal.aborted)return {passed:false,lines:[]};
   if(first?.kind==="partial")return completed(first);
   const full=first!==undefined&&first.reason==="infrastructure"&&fleetStoreRefusalV1(first.detail),reason=full?FLEET_STORE_FULL_REASON_V1:first?.reaso⟨6 more…⟩
@@ live 426, new 451 @@
   const ran:LandRanV1={kind:"local",detail:reason};
   try{return {...await local(gate.paths),ran};}catch(error){
-   if(!unverified(error))throw error;
+   if(!unverified(error)||halt.signal.aborted)throw error;
    if(first!==undefined){notice(text("remote.retry",{gate:id}));first=await fleet(gate);if(first?.kind==="verdict")return verdict(first);}
    return {passed:false,unverified:true,ran,lines:[gate.kind+": "+gate.paths.slice(0,3).join(", ")+(gate.paths.length>3?" +"+(gate.paths.length-3):"")⟨43 more…⟩
   }
  };
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…60⟩),scripts=landCheckedScriptsV1(input.overlay,input.changeset,input.cacheDirectory,limits),crates=landTouchedCratesV1(input.overlay,input.changeset,limits,input.root)
-  ⤷ ,lawReasons=landSuiteLawReasonsV1(input.changeset.entries,limits.gates.suiteLaw),law=lawRea⟨14…⟩
+⟨…60⟩),scripts=landCheckedScriptsV1(input.overlay,input.changeset,input.cacheDirectory,limits),lawReasons=landSuiteLawReasonsV1(input.changeset.entries,limits.gates.suite
+  ⤷ Law),law=lawRea⟨14…⟩
  const limitPaths=input.changeset.entries.filter(entry=>entry.op==="write").map(entry=>entry.path),limitRemoved=input.changeset.entries.filter(entry=>⟨72 more…⟩
  const declared=landDeclaredTestsV1(input.overlay,input.changeset);
- let affected:readonly string[]=[];
+ let affected:readonly string[]=[],unselected:string|undefined;
  if(limits.gates.affected)try{
-  affected=(await 
-  ⤷ (ports.affected??landAffectedTestsV1)({overlay:input.overlay,paths:input.changeset.entries.map(entry=>entry.path)})).filter(file=>!declared.includes(file));
+  affected=(await (ports.affected??landAffectedTestsV1)({overlay:input.overlay,paths:input.changeset.entries.map(entry=>entry.path),...ports.signal?{signal:ports.signal}:
+  ⤷ {}})).filter(file=>!declared.includes(file));
   if(affected.length)notice(text("tests.affected",{count:affected.length}));
- }catch(error){notice(text("tests.affected-refused",{reason:String((error as Error).message??error).split("\n",1)[0]!.slice(0,limits.limits.diagnosticCharacters)}));}
- const all=[...declared,...affected],chosen=all.slice(0,limits.gates.maximumTests),wanted=(key:string,file?:string):boolean=>input.scope===undefined||input.scope.stale.ha
-  ⤷ s(file===undefined?key:"test:"+file);
- const typecheckGate={kind:"typecheck" as const,paths:scripts},lawGate={kind:"tests" as const,paths:limits.gates.suiteLaw.tests},testsGate={kind:"tests" as 
-  ⤷ const,paths:chosen.filter(file=>wanted("tests",file))};
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
- const pendingTypecheck=scripts.length&&wanted("typecheck")?fleet(typecheckGate):Promise.resolve(undefined),pendingLaw=law&&wanted("suite-law")?fleet(lawGate):Promise.res
-  ⤷ olve(undefined),pendingTests=testsGate.paths.length?fleet(testsGate):Promise.resolve(undefined);
+ const plan=landTestPlanV1(declared,affected,landAffectedLimitV1()*(ports.stages??1),limits.gates.maximumTests),chosen=plan.run,wanted=(key:string,file?:string):boolean=>
+  ⤷ input.scope===undefined||input.scope.stale.has(file===undefined?key:"test:"+file);
+ }catch(error){if(ports.signal?.aborted)throw refuseLandV1("cancelled","cancelled");unselected=text("tests.affected-refused",{reason:String((error as 
+  ⤷ Error).message??error).split("\n",1)[0]!.slice(0,limits.limits.diagnosticCharacters)});notice(unselected);}
  const debugRoots=input.changeset.entries.some(entry=>entry.op==="write"&&limits.areas.some(rule=>entry.path.startsWith(rule.prefix+"/")));
+ const members=input.changeset.entries.map(entry=>entry.path),tooled=ports.tools!==undefined||existsSync(join(input.root,LAND_TOOLS_ROOT_V1));
+ const stored=tooled&&existsSync(join(input.root,LAND_TOOLS_STORE_V1));
+ const asked=stored&&!ports.signal?.aborted&&(input.scope===undefined||input.scope.stale.has("bench")||!input.scope.previous.some(row=>row.id==="tool-check"));
+ const toolBegin=now(),pendingTools=asked?(async()=>(ports.tools??landToolRunV1)({root:input.root,language,members,view:landToolViewV1(input.root,input.overlay,input.chan
+  ⤷ geset),...ports.signal?{signal:ports.signal}:{}}))():undefined;
+ const toolSettled=pendingTools?.then((report:LandToolReportV1)=>({report}),(error:unknown)=>({error}));
  await timed("lock-sync",undefined,async()=>{
   if(!existsSync(join(input.overlay,"package.json")))return{passed:true,lines:[]};
@@ live 455, new 483 @@
  const jsonChanged=input.changeset.entries.filter(entry=>entry.path.endsWith(".json")).map(entry=>entry.path),jsonReaders=jsonChanged.length?typecheck⟨218 more…⟩
  await timed("dangling-imports",reached.length?undefined:"skip.scripts",async()=>{
-  const reads=landJsonReachV1(input.overlay,reached),missing=landMissingJsonFilesV1(input.overlay,reached),jsonKeys=new 
-  ⤷ Set(missing.map(row=>row.file+"\0"+row.specifier));
-  const found=landDanglingImportsV1(input.overlay,scripts).filter(row=>!jsonKeys.has(row.file+"\0"+row.specifier));
-  return {passed:!found.length&&!missing.length&&!reads.length,lines:[...found.map(row=>text("dangling.row",row)),...missing.map(row=>text("dangling.json-file",row)),...r
-  ⤷ eads.map(row=>text("dangling.json",row))],blame:[...found,...missing,...reads].map(row=>row.file)};
+  const missing=landMissingJsonFilesV1(input.overlay,reached),jsonKeys=new Set(missing.map(row=>row.file+"\0"+row.specifier));
+  const found:(LandDanglingV1&Readonly<{line:string}>)[]=[
+   ...landDanglingImportsV1(input.overlay,scripts).filter(row=>!jsonKeys.has(row.file+"\0"+row.specifier)).map(row=>({...row,kind:"module" as 
+  ⤷ const,line:text("dangling.row",row)})),
+   ...missing.map(row=>({...row,kind:"json-file" as const,line:text("dangling.json-file",row)})),
+   ...landJsonReachV1(input.overlay,reached).map(row=>({...row,kind:"json-key" as const,line:text("dangling.json",row)}))
+  ];
+  const detectors={module:landDanglingImportsV1,"json-file":landMissingJsonFilesV1,"json-key":landJsonReachV1};
+  const {caused,liveRed}=landDanglingSplitV1(found,input.changeset.entries.map(entry=>entry.path),(kind,file)=>detectors[kind](input.root,[file]));
+  const excused=liveRed.map(row=>text("dangling.live-red",{row:row.line}));
+  for(const line of excused)notice(line);
+  return {passed:!caused.length,liveRed:excused.length>0,lines:caused.map(row=>row.line),kept:excused,blame:caused.map(row=>row.file)};
  });
+ if(tooled)await timed("tool-check",stored?undefined:"tool.no-tools",async()=>{
+  const speaking=setInterval(()=>notice(text("tool.progress",{seconds:Math.round((now()-toolBegin)/1000)})),10000);
+  const answer=await toolSettled!.finally(()=>clearInterval(speaking)),seconds=Math.round((now()-toolBegin)/10)/100;
+  if("error" in answer){
+   if(ports.signal?.aborted)throw answer.error;
+   return {passed:false,unverified:true,seconds,lines:[text("tool.not-run",{reason:String((answer.error as 
+  ⤷ Error)?.message??answer.error).slice(0,limits.limits.diagnosticCharacters)})]};
+  }
+  const {report}=answer,verdict=landToolVerdictV1(report,members.length),named=(row:LandToolReportV1["findings"][number])=>text("tool.finding",{kind:row.kind,path:row.pat
+  ⤷ h,line:row.line,target:row.target??"-",reason:row.reason});
+  const excused=report.findings.filter(row=>row.alreadyOnLive).map(row=>text("tool.live-red",{row:named(row)})),own=report.findings.filter(row=>!row.alreadyOnLive);
+  for(const line of excused)notice(line);
+  if(verdict==="unused")return {passed:true,skipped:true,seconds,lines:[text("tool.unused")]};
+  return {passed:verdict!=="caused",liveRed:excused.length>0,seconds,lines:own.map(named),kept:excused,blame:own.map(row=>row.path)};
+ },"bench");
  await timed("limits",limitPaths.length||limitRemoved.length?undefined:"skip.limits",async()=>{
   const {limitsRunV1,limitsFormatV1,limitsRefusalsV1,limitsTelemetryDirectoryV1}=await import("../../🚧️limits/🟦️.ts"),{limitsBudgetRefusalsV1,limitsBu⟨286 more…⟩
@@ live 471, new 520 @@
   return {passed:!lagging.length&&!long.length&&!refused.length&&!found.length,lines:[...lines,...lag],blame:[...long,...refused.map(row=>row.subject)⟨61 more…⟩
  });
+ const rustPaths=input.changeset.entries.map(entry=>entry.path).filter(path=>limits.gates.rustExtensions.some(extension=>path.endsWith(extension)));
+ let blocked:readonly string[]=[];
+ if(rustPaths.length>0)await timed("rust-workspace",undefined,async()=>{
+  const {verdict,rows:found}=await landWorkspaceCheckV1({root:input.root,overlay:input.overlay,directories:landWorkspacesV1(input.overlay,rustPaths),command:limits.gates.
+  ⤷ workspaceCheck.arguments,milliseconds:limits.gates.workspaceCheck.milliseconds,port:ports.workspace??landWorkspaceCargoV1,...ports.signal?{signal:ports.signal}:{}});
+  const red=found.filter(row=>row.verdict!=="passed"),lines=red.map(row=>text(`workspace.${row.verdict as 
+  ⤷ "caused"|"live-red"|"unverified"}`,{manifest:row.manifest,by:row.by,reason:row.reason}));
+  if(verdict==="caused")return {passed:false,lines,blame:red.filter(row=>row.verdict==="caused").map(row=>row.manifest)};
+  for(const line of lines)notice(line);
+  if(verdict==="live-red"){blocked=lines;return {passed:false,unverified:true,reason:"baseline" as const,lines};}
+  return {passed:verdict==="passed",skipped:verdict==="unverified",lines};
+ },"rust");
+ if(ending.length>0)halt.abort();
+ const recent=(()=>{try{return landBaselineUnsteadyListV1(input.root,now()).map(row=>row.file);}catch{return [];}})(),first=new 
+  ⤷ Set([...recent,...input.changeset.entries.filter(entry=>entry.op==="write").map(entry=>entry.path)]);
+ const crates=halt.signal.aborted||ending.length>0?[]:landTouchedCratesV1(input.overlay,input.changeset,limits,input.root);
+ const typecheckGate={kind:"typecheck" as const,paths:scripts},lawGate={kind:"tests" as const,paths:limits.gates.suiteLaw.tests},testsGate={kind:"tests" as 
+  ⤷ const,paths:landTestOrderV1(chosen.filter(file=>wanted("tests",file)),first)};
+ const dispatch=(wanted:boolean,gate:Parameters<typeof fleet>[0],signal?:AbortSignal)=>wanted&&!halt.signal.aborted?fleet(gate,signal):Promise.resolve(undefined);
+ const pendingTypecheck=dispatch(Boolean(scripts.length)&&wanted("typecheck"),typecheckGate),pendingLaw=dispatch(law&&wanted("suite-law"),lawGate),parts=landTestPartsV1(t
+  ⤷ estsGate.paths,limits.gates.maximumTests),hub=landHubTestsV1(declared,plan,limits.gates.maximumTests),abandoned=new AbortController(),partSignal=AbortSignal.any([...ports
+  ⤷ .signal===undefined?[]:[ports.signal],abandoned.signal]),pendingParts=parts.map(paths=>dispatch(true,{kind:"tests",paths},partSignal));
  if(law&&wanted("suite-law"))notice(text("law.selected",{reasons:lawReasons.map(reason=>text(LAW_REASON_KEYS[reason])).join(", ")}));
- if(all.length>chosen.length)notice(text("tests.truncated",{count:all.length,maximum:limits.gates.maximumTests}));
- const slow:readonly Readonly<{id:LandGateIdV1;busy:boolean;run:()=>Promise<void>}>[]=[
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-  {id:"typecheck" as const,busy:Boolean(scripts.length),run:()=>timed("typecheck",scripts.length?undefined:"skip.scripts",⟨182…⟩
-⟨…184⟩te,pendingTypecheck,()=>(ports.typecheck??landTypecheckV1)(input.overlay,scripts,language,ports.signal))),"typecheck")},
+  {id:"typecheck" as const,busy:()=>!halt.signal.aborted&&Boolean(scripts.length),run:()=>timed("typecheck",scripts.length?undefined:"skip.scripts",⟨180…⟩
+⟨…210⟩te,pendingTypecheck,()=>(ports.typecheck??landTypecheckV1)(input.overlay,scripts,language,gateSignal))),"typecheck")},
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-  {id:"rust" as const,busy:Boolean(crates.length),run:()=>timed("rust",crates.length?undefined:"skip.rust",()=>(ports.rust??landRustV1)({root:input.root,overlay:input.ove
-  ⤷ rlay,changeset:input.changeset,language,crates,notice,...ports.environment?{environment:ports.environment}:{},signal:ports.signal}))},
+  {id:"suite-law" as const,busy:()=>!halt.signal.aborted&&Boolean(law),run:()=>timed("suite-law",law?undefined:"skip.law",async()=>{const outcome=await viaFleet("suite-la
+  ⤷ w",lawGate,pendingLaw,files=>(ports.tests??landTestsV1)({overlay:input.overlay,machineRoot:input.root,state,files,signal:gateSignal,language,notice,offload:offloadOf("sui
+  ⤷ te-law")}));return inTurn(()=>judge(outcome,false));})},
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-  {id:"suite-law" as const,busy:Boolean(law),run:()=>timed("suite-law",law?undefined:"skip.law",async()=>{const outcome=await viaFleet("suite-law",lawGate,pendingLaw,file
-  ⤷ s=>(ports.tests??landTestsV1)({overlay:input.overlay,machineRoot:input.root,state,files,signal:ports.signal,language,notice,offload:offloadOf("suite-law")}));return 
-  ⤷ inTurn(()=>judge(outcome,false));})},
+  {id:"rust" as const,busy:()=>!halt.signal.aborted&&!blocked.length&&Boolean(crates.length),run:()=>timed("rust",crates.length||blocked.length||halt.signal.aborted&&rust
+  ⤷ Paths.length?undefined:"skip.rust",async()=>blocked.length?{passed:false,unverified:true,reason:"baseline" as const,lines:blocked}:(ports.rust??landRustV1)({root:input.ro
+  ⤷ ot,overlay:input.overlay,changeset:input.changeset,language,crates,notice,...ports.environment?{environment:ports.environment}:{},signal:gateSignal}))},
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-  {id:"tests" as const,busy:Boolean(chosen.length),run:()=>timed("tests",chosen.length?undefined:"skip.tests",async()=>{const outcome=await viaFleet("tests",testsGate,pen
-  ⤷ dingTests,files=>(ports.tests??landTestsV1)({overlay:input.overlay,machineRoot:input.root,state,files,signal:ports.signal,language,notice,offload:offloadOf("tests")}));re
-  ⤷ turn inTurn(()=>judge(outcome,true));})}
+  {id:"tests" as const,busy:()=>!halt.signal.aborted&&Boolean(chosen.length),run:()=>timed("tests",chosen.length||unselected!==undefined?undefined:"skip.tests",async()=>c
+  ⤷ hosen.length?testParts():{passed:false,unverified:true,lines:[unselected!]})}
+ type Judged=LandTestOutcomeV1&Readonly<{unverified?:boolean}>;
+ /** 🧩️ Asks the fleet for every part at once and judges each as it answers: what no worker takes runs here, one file at a time and only what `landHubTestsV1` allows. A 
+  ⤷ certain red ends the other parts, a part that did not run leaves the gate unverified, and what was not run is named by why. */
+ const testParts=async():Promise<Judged&Readonly<{kept?:readonly string[];omitted?:LandOmittedV1;unplaced?:LandOmittedV1}>>=>{
+  const judged:Judged[]=[],unplaced:string[]=[],begin=now(),total=testsGate.paths.length;
+  const waiting=new Map(pendingParts.map((pending,at)=>[at,pending.then(answer=>({at,answer}))]));
+  if(parts.length>1)for(const [at,paths] of parts.entries())notice(text("tests.part",{part:at+1,parts:parts.length,files:paths.length}));
+  let done=0,ran=0,finished="";
+  while(waiting.size>0&&!halt.signal.aborted){
+   const {at,answer}=await Promise.race(waiting.values());waiting.delete(at);
+   if(halt.signal.aborted)break;
+   const outcome=await viaFleet("tests",{kind:"tests",paths:parts[at]!},Promise.resolve(answer),async files=>{
+    const here=files.filter(file=>hub.has(file));unplaced.push(...files.filter(file=>!hub.has(file)));
+    return here.length===0?{passed:true,lines:[]}:(ports.tests??landTestsV1)({overlay:input.overlay,machineRoot:input.root,state,files:here,signal:gateSignal,language,not
+  ⤷ ice,offload:offloadOf("tests")});
+   });
+   const part=await inTurn(()=>judge(outcome,true));judged.push(part);done+=parts[at]!.length;ran++;
+   if(parts.length>1){
+    finished=text("tests.progress",{done:ran,parts:parts.length,files:done,total});
+    notice(ran<parts.length?finished+" "+text("tests.estimate",{seconds:Math.round((now()-begin)/done*(total-done)/1000)}):finished);
+   }
+   if(!part.passed&&!part.unverified&&part.blame?.length){abandoned.abort();break;}
+  }
+  const red=judged.filter(part=>!part.passed&&!part.unverified),open=judged.filter(part=>part.unverified),left=total-done;
+  const lines=[...[...red,...open,...judged.filter(part=>part.passed)].flatMap(part=>part.lines),...left>0&&red.length?[text("tests.unrun-after-red",{count:left})]:[],...
+  ⤷ finished?[finished]:[]];
+  const named=(files:readonly string[],why:"limit"|"no-worker"):LandOmittedV1|undefined=>files.length?{count:files.length,list:landWriteOmittedV1(input.cacheDirectory,inp
+  ⤷ ut.changeset.stage.id,files,why)}:undefined;
+  const omitted=named(plan.omitted,"limit"),absent=named(plan.run.filter(file=>unplaced.includes(file)),"no-worker");
+  const kept=[...omitted===undefined?[]:[text("tests.omitted",omitted)],...absent===undefined?[]:[text("tests.unplaced",absent)]];
+  for(const line of kept)notice(line);
+  const blame=judged.flatMap(part=>part.blame??[]),notVerified=judged.flatMap(part=>part.notVerified??[]),unsteady=judged.flatMap(part=>part.unsteady??[]),where=judged.at
+  ⤷ (-1)?.ran;
+  const whole:Judged={passed:red.length===0&&open.length===0,lines,...red.length===0&&open.length>0?{unverified:true,...open[0]!.reason===undefined?{}:{reason:open[0]!.re
+  ⤷ ason}}:{},...judged.some(part=>part.liveRed)?{liveRed:true}:{},...blame.length?{blame}:{},...notVerified.length?{notVerified}:{},...unsteady.length?{unsteady}:{},...where
+  ⤷ ===undefined?{}:{ran:where},seconds:judged.reduce((sum,part)=>sum+(part.seconds??0),0)};
+  const verdict:Judged=unselected===undefined||!whole.passed&&!whole.unverified?whole:{...whole,passed:false,unverified:true,lines:[unselected,...whole.lines]};
+  return {...verdict,...kept.length?{kept}:{},...omitted===undefined?{}:{omitted},...absent===undefined?{}:{unplaced:absent}};
+ };
+ const slow:readonly Readonly<{id:LandGateIdV1;busy:()=>boolean;run:()=>Promise<void>}>[]=[
  ];
  if(ports.failFast===true)for(const gate of slow)await gate.run();
  else{
   await landSideBySideV1(slow,limits.gates.sideBySide,ports.availableMegabytes??landAvailableMegabytesV1,(gate,available,needed)=>notice(text("gate.wa⟨91 more…⟩
-  const order=["lock-sync","debug-lines","dangling-imports","limits","typecheck","rust","suite-law","tests"];
+  const order=["lock-sync","debug-lines","dangling-imports","tool-check","limits","rust-workspace","typecheck","rust","suite-law","tests"];
   rows.sort((left,right)=>order.indexOf(left.id)-order.indexOf(right.id));
  }
  await timed("bench",input.bench?undefined:"skip.bench",()=>(ports.bench??landBenchV1)({root:input.root,signal:ports.signal}));
+ if(ending.length>0)notice(text("gates.ended",{gates:ending.join(", "),skipped:unrun.join(", ")||"-"}));
  return Object.freeze(rows);
 }
```

### `📚️library/🏗️build/🚉️land/🔬️gates/🦀️workspace/🟦️.ts`  — new file (66 lines)

```diff
@@ live 1, new 1 @@
+/** 🦀️ Asks cargo for the workspaces a stage touches before anything is compiled, and tells a manifest the stage broke from one the live tree already has broken.
+ * @see ../🟦️.ts `landRunGatesV1` */
+import {existsSync,realpathSync} from "node:fs";
+import {join,posix} from "node:path";
+import {machinePathV1,machineStateDirectoryV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
+import {CARGO_LAND_OVERLAY_VARIABLE_V1} from "../../../../🗂️workspaces/🦀️cargo/🟦️.ts";
+import {healthEnvironmentV1} from "../../../🏥️compile-health/🏠️environment/🟦️.ts";
+import rust from "../../../🦀️rust-change/🔣️.json" with {type:"json"};
+import {landSpawnWaitV1} from "../../🪟️overlay/🟦️.ts";
+import {landLiveTextV1} from "../../📖️live-read/🟦️.ts";
+
+/** 📨️ What one `cargo metadata` run answered; `status` null when it gave none. */
+export type LandWorkspaceAnswerV1=Readonly<{status:number|null;output:string}>;
+/** ⚖️ `caused` by the stage, `live-red` (the live tree fails the same way), or `unverified` (cargo gave no answer about a manifest). */
+export type LandWorkspaceVerdictV1="passed"|"caused"|"live-red"|"unverified";
+/** 🔌️ Runs `command` for the workspace manifest of `directory` in the overlay or on the live tree. */
+export type LandWorkspacePortV1=(request:Readonly<{root:string;overlay:string;tree:"overlay"|"live";directory:string;command:readonly 
+  ⤷ string[];signal:AbortSignal}>)=>Promise<LandWorkspaceAnswerV1>;
+/** 🧾️ The answer about one workspace: the missing or broken manifest and the manifest that names it (`-` when cargo names none), both tree-relative, and the last line of
+  ⤷  cargo's error. */
+export type LandWorkspaceRowV1=Readonly<{directory:string;verdict:LandWorkspaceVerdictV1;manifest:string;by:string;reason:string}>;
+
+/** 🗂️ The workspace folders (tree-relative, `""` for the root) above the written and deleted paths. */
+export function landWorkspacesV1(overlay:string,paths:readonly string[]):readonly string[]{
+ const workspace=(directory:string):boolean=>{const manifest=join(overlay,directory,"Cargo.toml");return 
+  ⤷ existsSync(manifest)&&/^\s*\[workspace[\].]/mu.test(landLiveTextV1(manifest));};
+ return Object.freeze([...new Set(paths.map(path=>{let 
+  ⤷ directory=posix.dirname(path);while(directory!=="."&&!workspace(directory))directory=posix.dirname(directory);return directory==="."?"":directory;}))].sort());
+}
+
+/** 🔎️ The manifest cargo's error names, the workspace or package that names that one, and the whole error, all free of the tree they were read in. */
+export function landWorkspaceErrorV1(output:string,trees:readonly string[]):Readonly<{manifest?:string;by?:string;reason:string;signature:string}>{
+ let text=output;
+ for(const tree of [...trees].sort((left,right)=>right.length-left.length))text=text.split(tree.replace(/\/+$/u,"")+"/").join("");
+ const lines=text.split("\n").map(line=>line.trim()).filter(Boolean),from=lines.findIndex(line=>line.startsWith("error")),error=lines.slice(Math.max(0,from)),signature=er
+  ⤷ ror.join("\n");
+ const member=/manifest for workspace member 
+  ⤷ `([^`]+)`/u.exec(signature)?.[1],manifest=[...signature.matchAll(/`([^`]*Cargo\.toml)`/gu)].at(-1)?.[1]??(member===undefined?undefined:member+"/Cargo.toml");
+ const by=/referenced by workspace at `([^`]+)`/u.exec(signature)?.[1]??/as a dependency of package `[^`]*\(([^)`]+)\)`/u.exec(signature)?.[1];
+ return {...manifest===undefined?{}:{manifest},...by===undefined?{}:{by},reason:error.at(-1)??"",signature};
+}
+
+/** ⚖️ The verdict of one workspace: a failure that names a manifest is `caused` unless the live tree answers the same error; without an answer on either side it is 
+  ⤷ `unverified`. */
+export function landWorkspaceVerdictV1(overlay:LandWorkspaceAnswerV1,live:LandWorkspaceAnswerV1|undefined,trees:Readonly<{overlay:readonly string[];live:readonly 
+  ⤷ string[]}>):LandWorkspaceVerdictV1{
+ if(overlay.status===0)return "passed";
+ const mine=landWorkspaceErrorV1(overlay.output,trees.overlay);
+ if(overlay.status===null||mine.manifest===undefined||live===undefined||live.status===null)return "unverified";
+ if(live.status===0)return "caused";
+ const theirs=landWorkspaceErrorV1(live.output,trees.live);
+ return theirs.manifest===undefined?"unverified":theirs.signature===mine.signature?"live-red":"caused";
+}
+
+/** 🚪️ Asks every touched workspace, the live tree only after a failure, each run within `milliseconds`; the worst answer is the verdict. */
+export async function landWorkspaceCheckV1(input:Readonly<{root:string;overlay:string;directories:readonly string[];command:readonly 
+  ⤷ string[];milliseconds:number;port:LandWorkspacePortV1;signal?:AbortSignal}>):Promise<Readonly<{verdict:LandWorkspaceVerdictV1;rows:readonly LandWorkspaceRowV1[]}>>{
+ const real=(path:string):readonly string[]=>{try{return [path,realpathSync(path)];}catch{return 
+  ⤷ [path];}},trees={overlay:real(input.overlay),live:real(input.root)},rows:LandWorkspaceRowV1[]=[];
+ const ask=async(tree:"overlay"|"live",directory:string):Promise<LandWorkspaceAnswerV1>=>{
+  const limit=AbortSignal.timeout(input.milliseconds),signal=input.signal===undefined?limit:AbortSignal.any([input.signal,limit]),silent=(error:unknown):LandWorkspaceAnsw
+  ⤷ erV1=>({status:null,output:String((error as Error)?.message??error)});
+  return Promise.race([input.port({root:input.root,overlay:input.overlay,tree,directory,command:input.command,signal}).catch(silent),new 
+  ⤷ Promise<LandWorkspaceAnswerV1>(accept=>signal.addEventListener("abort",()=>accept(silent(signal.reason)),{once:true}))]);
+ };
+ for(const directory of input.directories){
+  const mine=await ask("overlay",directory),live=mine.status===0||mine.status===null?undefined:await 
+  ⤷ ask("live",directory),verdict=landWorkspaceVerdictV1(mine,live,trees),error=landWorkspaceErrorV1(mine.output,trees.overlay);
+  rows.push({directory,verdict,manifest:error.manifest??posix.join(directory,"Cargo.toml"),by:error.by??"-",reason:error.reason});
+ }
+ return {verdict:(["caused","live-red","unverified"] as const).find(worst=>rows.some(row=>row.verdict===worst))??"passed",rows};
+}
+
+/** ⚙️ The default port: the command through the `repo cargo` door of the landing, no compile. */
+export const landWorkspaceCargoV1:LandWorkspacePortV1=async request=>{
+ const {rustDoorV1}=await import("../../../🦀️rust-change/🚦️gate/🟦️.ts"),tree=request.tree==="live"?request.root:request.overlay,door=rustDoorV1({root:request.root,overlay
+  ⤷ :tree}),bound=healthEnvironmentV1(process.env);
+ return landSpawnWaitV1(bound[rust.gate.binaryVariable]??"repo",[...request.command,"--manifest-path",join(tree,request.directory,"Cargo.toml")],{cwd:door.cwd,signal:requ
+  ⤷ est.signal,environment:{...bound,SEMIO_WORKSPACE_ROOT:door.root,SEMIO_MACHINE_STATE_DIRECTORY:machineStateDirectoryV1()??machinePathV1(request.root,".cache"),...door.kind
+  ⤷ ==="live"?{[CARGO_LAND_OVERLAY_VARIABLE_V1]:tree}:{}}});
+};
+
```

### `📚️library/🏗️build/🚉️land/🔬️gates/🧰️tool-check/🟦️.ts`  — new file (35 lines)

```diff
@@ live 1, new 1 @@
+/** 🧰️ The tool check of a landing: whether the repo tools still load with the changeset on top of the live tree, and what the landing makes of the answer.
+ * @see ../🟦️.ts `landRunGatesV1` @see ../../../../🤝️shared-worktree/🧩️change-group/🧰️tool-check/🏃️run/🟦️.ts `runToolCheckV1` */
+import {join} from "node:path";
+import {landLiveBytesV1} from "../../📖️live-read/🟦️.ts";
+import type {ToolRunV1} from "../../../../../🤝️shared-worktree/🧩️change-group/🧰️tool-check/🏃️run/🟦️.ts";
+import type {LandChangesetV1} from "../../🟦️.ts";
+
+/** 🔎️ One finding as the landing names it. */
+export type LandToolFindingV1=Readonly<{kind:string;path:string;line:number;target:string|null;reason:string;alreadyOnLive:boolean}>;
+/** 📋️ What the check answered. */
+export type LandToolReportV1=Readonly<{findings:readonly LandToolFindingV1[];counted:number;examined:readonly string[]}>;
+/** 🔌️ One run of the check. */
+export type LandToolPortV1=(run:Readonly<Required<Pick<ToolRunV1,"root"|"language"|"members"|"view">>&Pick<ToolRunV1,"signal">>)=>Promise<LandToolReportV1>;
+/** ⚖️ `caused` findings are the stage's own, `live-red` ones the live tree has too, `unused` means no file of the landing is used by the tools. */
+export type LandToolVerdictV1="passed"|"caused"|"live-red"|"unused";
+
+/** 📁️ The folder a checkout has when it has repo tools to check. */
+export const LAND_TOOLS_ROOT_V1="🧰️framework/🛍️products/🦑️repo";
+
+/** 🗄️ Where the last good tools are listed; a checkout without this folder has nothing to compare with. */
+export const LAND_TOOLS_STORE_V1=".🧬semio/🦑️repo/⚡️cache/implementation";
+
+/** ⚖️ What an answer means for the landing. */
+export const landToolVerdictV1=(report:LandToolReportV1,members:number):LandToolVerdictV1=>report.counted>0?"caused":report.findings.length>0?"live-red":report.examined.l
+  ⤷ ength===0&&members>0?"unused":"passed";
+
+/** 🌳️ The tree as it will be: a deleted path is gone, the overlay holds what the landing wrote, and the live tree everything the overlay does not clone. */
+export function landToolViewV1(root:string,overlay:string,changeset:Pick<LandChangesetV1,"entries">):Required<ToolRunV1>["view"]{
+ const deleted=new Set(changeset.entries.filter(entry=>entry.op==="delete").map(entry=>entry.path));
+ const bytesOf=(file:string):Uint8Array|undefined=>{try{return landLiveBytesV1(file);}catch(error){if(["ENOENT","ENOTDIR","EISDIR"].includes((error as 
+  ⤷ NodeJS.ErrnoException).code??""))return undefined;throw error;}};
+ return {read:path=>deleted.has(path)?undefined:bytesOf(join(overlay,path))??bytesOf(join(root,path))};
+}
+
+/** ⚙️ The default port: the check of the change groups, loaded when it is first asked for. */
+export const landToolRunV1:LandToolPortV1=async run=>(await import("../../../../../🤝️shared-worktree/🧩️change-group/🧰️tool-check/🏃️run/🟦️.ts")).runToolCheckV1(run);
+
```

### `📚️library/🏗️build/🚉️land/🔬️gates/🧵️dangling/🟦️.ts`  — new file (26 lines)

```diff
@@ live 1, new 1 @@
+/** 🧵️ Tells apart the dangling imports a stage causes from those the live tree already has.
+ * @see ../🟦️.ts `landRunGatesV1` */
+import {posix} from "node:path";
+
+/** 🧶️ One import that resolves to nothing: a `module`, a `json-file` (`path` is the missing file) or a `json-key` (`path` is the key the document lacks). */
+export type LandDanglingV1=Readonly<{kind:"module"|"json-file"|"json-key";file:string;specifier:string;path?:string}>;
+
+const stemV1=(path:string):string=>path.replace(/(?:\.d\.[mc]?ts|\.[mc]?[jt]sx?)$/u,"");
+
+/** 🎭️ Whether the stage touches the importer, or writes, deletes or moves what it imports. */
+export function landDanglingStagedV1(row:LandDanglingV1,staged:readonly string[]):boolean{
+ const specified=posix.join(posix.dirname(row.file),row.specifier.split(/[?#]/u,1)[0]!),targets=[specified,...row.kind==="json-file"&&row.path!==undefined?[row.path]:[]];
+ return staged.some(path=>path===row.file||targets.some(target=>path===target||path===target+".json"||path.startsWith(target+"/")||stemV1(path)===stemV1(target)));
+}
+
+/** ⚖️ Splits the dangling imports of the overlay: an untouched one (see `landDanglingStagedV1`) that `live` reports for the same importer, specifier and path is 
+  ⤷ `liveRed`, every other one `caused`; a fault of `live` counts as caused. */
+export function landDanglingSplitV1<Row extends LandDanglingV1>(rows:readonly Row[],staged:readonly string[],live:(kind:Row["kind"],file:string)=>readonly 
+  ⤷ Readonly<{specifier:string;path?:string}>[]):Readonly<{caused:readonly Row[];liveRed:readonly Row[]}>{
+ const caused:Row[]=[],liveRed:Row[]=[];
+ for(const row of rows){
+  let same=false;
+  
+  ⤷ if(!landDanglingStagedV1(row,staged))try{same=live(row.kind,row.file).some(found=>found.specifier===row.specifier&&(row.kind==="module"||found.path===row.path));}catch{}
+  (same?liveRed:caused).push(row);
+ }
+ return Object.freeze({caused:Object.freeze(caused),liveRed:Object.freeze(liveRed)});
+}
+
```

### `📚️library/🏗️build/🚉️land/🛰️remote/🛑️circuit/🟦️.ts` (24 lines)  · tool file

```diff
@@ live 1, new 1 @@
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-/** 🛑️ The fleet circuit of one gate run: after `limit` answers in a row that were an infrastructure refusal (the fleet could not even be observed or uploaded to), the 
-  ⤷ run stops asking the fleet and every gate runs here at once. Any other answer (a verdict, a busy fleet, no capable worker) shows that the fleet infrastructure works and 
-  ⤷ resets the count; a cancelled or skipped request says nothing and changes nothing; once open the circuit stays open for the rest of the run. `limit` is 
-  ⤷ `gates.fleetCircuit.infrastructureRefusals` of the land policy.
+/** 🛑️ The fleet circuit of one gate run: after `infrastructureRefusals` infrastructure refusals in a row of requests a worker could have seen, or `unsubmittedRefusals` 
+  ⤷ in a row that never left this machine (`submitted: false`: observation, session or upload failed), the run stops asking the fleet and every gate runs here at once. A 
+  ⤷ refusal that does not say whether it was submitted counts as submitted. Any other answer (a verdict, a busy fleet, no capable worker) shows that the fleet infrastructure 
+  ⤷ works and resets both counts; a cancelled or skipped request says nothing and changes nothing; once open the circuit stays open for the rest of the run. The limits are 
+  ⤷ `gates.fleetCircuit` of the land policy.
- * @see ../../🧬️schema/🔣️.json */
-export type LandFleetCircuitV1=Readonly<{open:()=>boolean;record:(answer:Readonly<{kind:string;reason?:string}>|undefined)=>void;streak:()=>number}>;
+import type {LandPolicyV1} from "../../🟦️.ts";
+
+ * @see ../../🧬️schema/🔣️.json
+ * @see ../../🧪️tests/🛑️fleet-circuit/📮️submitted/🔣️.json */
+export type LandFleetCircuitV1=Readonly<{open:()=>boolean;record:(answer:Readonly<{kind:string;reason?:string;submitted?:boolean}>|undefined)=>void;streak:()=>number}>;
 
 export const LAND_FLEET_CIRCUIT_REASON_V1="circuit-open";
 
-export function landFleetCircuitV1(limit:number):LandFleetCircuitV1{
- let streak=0;
+export function landFleetCircuitV1(limits:LandPolicyV1["gates"]["fleetCircuit"]):LandFleetCircuitV1{
+ let asked=0,early=0;
+ const open=():boolean=>asked>=limits.infrastructureRefusals||early>=limits.unsubmittedRefusals;
  return Object.freeze({
-  open:()=>streak>=limit,
-  streak:()=>streak,
+  open,
+  streak:()=>early>=limits.unsubmittedRefusals?early:asked,
   record:answer=>{
-   if(answer===undefined||streak>=limit)return;
+   if(answer===undefined||open())return;
    if(answer.kind==="unavailable"&&(answer.reason==="cancelled"||answer.reason===LAND_FLEET_CIRCUIT_REASON_V1||answer.reason==="disabled"))return;
-   streak=answer.kind==="unavailable"&&answer.reason==="infrastructure"?streak+1:0;
+   if(answer.kind!=="unavailable"||answer.reason!=="infrastructure"){asked=0;early=0;}
+   else if(answer.submitted===false)early++;
+   else asked++;
   },
  });
```

### `📚️library/🏗️build/🚉️land/🛰️remote/🟦️.ts` (28 lines)  · tool file

```diff
@@ live 17, new 17 @@
 export type LandRemoteOpenV1=Readonly<{file:string;reason:string;detail:string}>;
 
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…293⟩ never passes for the gate), or that no worker verified anything, with a reason and detail; the caller then runs the gate here. */
+⟨…293⟩ never passes for the gate), or that no worker verified anything, with a reason and detail and `submitted: false` when no request reached the scheduler; the caller 
+  ⤷ then runs the gate here. */
-export type LandRemoteOutcomeV1=LandRemoteFieldsV1&Readonly<{kind:"verdict"}>|LandRemoteFieldsV1&Readonly<{kind:"partial";open:readonly 
-  ⤷ LandRemoteOpenV1[]}>|Readonly<{kind:"unavailable";reason:string;detail:string}>;
+export type LandRemoteOutcomeV1=LandRemoteFieldsV1&Readonly<{kind:"verdict"}>|LandRemoteFieldsV1&Readonly<{kind:"partial";open:readonly 
+  ⤷ LandRemoteOpenV1[]}>|Readonly<{kind:"unavailable";reason:string;detail:string;submitted?:boolean}>;
 
 /** 🔌️ Runs one gate of a changeset on idle fleet workers; never throws. `notice` receives the progress lines of a wait for a worker. */
@@ live 32, new 32 @@
 
 type LandRemoteWhyV1="bound"|"predicted"|"attempts"|"refused";
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…203⟩et"}>}>|Readonly<{kind:"open";reason:string;detail:string;why:LandRemoteWhyV1;count:number}>;
+⟨…203⟩et"}>}>|Readonly<{kind:"open";reason:string;detail:string;why:LandRemoteWhyV1;count:number;submitted?:boolean}>;
 type LandRemoteQueueV1=Readonly<{avoid?:readonly string[];queue?:boolean;queueMilliseconds?:number;retryMilliseconds?:number}>;
 const HERE={bound:"remote.file-here-bound",predicted:"remote.file-here-predicted",attempts:"remote.file-here-attempts",refused:"remote.file-here-refus⟨62 more…⟩
 
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…1080⟩over is `open` in a partial answer. A failing test is a verdict and is never asked again. After `fleetCircuit.infrastructureRefusals` files in a row ended without 
-  ⤷ the infrastructure to reach them, the port stops asking. `notice` says for every file where it ran or why it runs here. A machine without a works⟨199…⟩
+⟨…1080⟩over is `open` in a partial answer. A failing test is a verdict and is never asked again. The port stops asking by the rule of `fleetCircuit` (see 
+  ⤷ `landFleetCircuitV1`). `notice` says for every file where it ran or why it runs here. A machine without a works⟨199…⟩
  * @see ../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🧬️schema/🔣️.json */
 export function landRemoteFleetV1(root:string,environment:NodeJS.ProcessEnv,ports:LandRemoteSeamsV1={},limits:LandPolicyV1=readLandPolicyV1()):LandRem⟨10 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…2⟩onst claim=new Set<string>(),rule=limits.gates.remote,unavailable=(reason:string,detail=""):LandRemoteOutcomeV1=>({kind:"unavailable",reason,detail:detail.slice(0,rul
-  ⤷ e.detailCharacters)}),now=ports.now??Date.now,sleep=ports.sleep??landPauseV1,fleet={...environment,SEMIO_WORK⟨51…⟩
+⟨…2⟩onst claim=new Set<string>(),rule=limits.gates.remote,unavailable=(reason:string,detail="",submitted?:boolean):LandRemoteOutcomeV1=>({kind:"unavailable",reason,detail
+  ⤷ :detail.slice(0,rule.detailCharacters),...submitted===undefined?{}:{submitted}}),now=ports.now??Date.now,sleep=ports.sleep??landPauseV1,fleet={...environment,SEMIO_WORK⟨5
+  ⤷ 1…⟩
  const attempt=async(request:Parameters<LandRemotePortV1>[0],paths:readonly string[],queue:LandRemoteQueueV1,cut?:CheckoutTestRequestV1["cut"]):Promis⟨27 more…⟩
   const entries:CheckoutTestOverlayEntryV1[]=request.changeset.entries.map(row=>({path:row.path,op:row.op,...row.base?{base:row.base}:{},...row.after?⟨59 more…⟩
@@ live 49, new 49 @@
  return async request=>{
   if(environment[rule.variable]==="never")return unavailable("disabled",rule.variable+"=never");
-  const begin=now(),circuit=landFleetCircuitV1(limits.gates.fleetCircuit.infrastructureRefusals),say=(key:LandTextKeyV1,values:Record<string,string|number>)=>request.noti
-  ⤷ ce?.(landTextV1(request.language,key,values));
+  const begin=now(),circuit=landFleetCircuitV1(limits.gates.fleetCircuit),say=(key:LandTextKeyV1,values:Record<string,string|number>)=>request.notice?.(landTextV1(request
+  ⤷ .language,key,values));
   const cut=request.measurement===true?await readCut().catch(()=>undefined):undefined;
   const short=(reason:string,detail:string)=>(detail===""?reason:reason+": "+detail).slice(0,limits.limits.diagnosticCharacters);
   let saturated=false;
   const ask=async(label:string,paths:readonly string[]):Promise<LandRemoteAskV1>=>{
-   const avoid=new Set<string>();let failed=0,until:number|undefined,queued:number|undefined,said=-Infinity;
-   const open=(reason:string,detail:string,why:LandRemoteWhyV1="refused"):LandRemoteAskV1=>({kind:"open",reason,detail,why,count:failed});
+   const avoid=new Set<string>();let failed=0,until:number|undefined,queued:number|undefined,said=-Infinity,submitted:boolean|undefined;
+   const 
+  ⤷ open=(reason:string,detail:string,why:LandRemoteWhyV1="refused"):LandRemoteAskV1=>({kind:"open",reason,detail,why,count:failed,...submitted===undefined?{}:{submitted}});
    for(;;){
     if(request.signal?.aborted)return open("cancelled","");
@@ live 69, new 69 @@
       if(request.measurement===true||rows.expired.length+rows.notVerified.length===0)return {kind:"done",done,rows};
       [reason,detail,worker]=rows.expired.length?["capacity-expired",rows.expired[0]!.holder,done.origin]:["not-verified",rows.notVerified[0]!.missing⟨14 more…⟩
-     }else [reason,detail,worker]=[done.reason,done.detail,done.worker];
-    }catch(error){done={kind:"local",reason:"infrastructure",detail:""};[reason,detail,worker]=["fault",String((error as Error)?.message??error),undefined];}
+     }else{[reason,detail,worker]=[done.reason,done.detail,done.worker];submitted=submitted===true||done.submitted;}
+    }catch(error){done={kind:"local",reason:"infrastructure",detail:"",submitted:true};submitted=true;[reason,detail,worker]=["fault",String((error as 
+  ⤷ Error)?.message??error),undefined];}
     if(request.signal?.aborted)return open("cancelled","");
     if(rule.capacityReasons.includes(reason)){
@@ live 95, new 95 @@
    if(request.gate.kind==="typecheck"){
     const found=await ask("typecheck",request.gate.paths);
-    if(found.kind==="open"){here("typecheck",found);return unavailable(found.reason,found.detail);}
+    if(found.kind==="open"){here("typecheck",found);return unavailable(found.reason,found.detail,found.submitted);}
     if(found.kind==="unmet")return unavailable("no-capable-worker",found.done.detail);
     const done=found.done,row=done.result as {exitCode?:number;tail?:string};
@@ live 102, new 102 @@
    }
    const paths=request.gate.paths,queue=[...paths],verdicts=new Map<string,LandRemoteFieldsV1>(),open=new Map<string,LandRemoteOpenV1>();
+   let reached=false;
    await Promise.all(Array.from({length:Math.min(rule.parallel,queue.length)},async()=>{
     for(let file=queue.shift();file!==undefined;file=queue.shift()){
@@ live 109, new 110 @@
       found={kind:"open",reason:"no-capable-worker",detail:found.done.detail,why:"refused",count:0};
      }
-     circuit.record(found.kind==="open"?{kind:"unavailable",reason:found.reason}:{kind:"verdict"});
+     circuit.record(found.kind==="open"?{kind:"unavailable",reason:found.reason,...found.submitted===undefined?{}:{submitted:found.submitted}}:{kind:"verdict"});
+     if(found.kind==="open"&&found.submitted!==false&&found.reason!==LAND_FLEET_CIRCUIT_REASON_V1&&found.reason!=="cancelled")reached=true;
      if(found.kind==="open"){open.set(file,{file,reason:found.reason,detail:found.detail.slice(0,rule.detailCharacters)});here(file,found);continue;}
      const done=found.done,rows=found.rows!,silent=request.measurement!==true&&done.exitCode!==0&&rows.failures.length===0,failures=silent?[{file,name⟨50 more…⟩
@@ live 117, new 119 @@
    }));
    const answered=paths.flatMap(file=>verdicts.get(file)??[]),left=paths.flatMap(file=>open.get(file)??[]);
-   if(!answered.length&&left.length){const first=left.find(row=>row.reason!=="cancelled"&&row.reason!==LAND_FLEET_CIRCUIT_REASON_V1)??left[0]!;return 
-  ⤷ unavailable(first.reason,first.detail);}
+   if(!answered.length&&left.length){const first=left.find(row=>row.reason!=="cancelled"&&row.reason!==LAND_FLEET_CIRCUIT_REASON_V1)??left[0]!;return 
+  ⤷ unavailable(first.reason,first.detail,reached);}
    const fields:LandRemoteFieldsV1={worker:[...new Set(answered.map(row=>row.worker))].join(", "),seconds:Math.max(0,...answered.map(row=>row.seconds)⟨232 more…⟩
    return left.length?{kind:"partial",...fields,open:left}:{kind:"verdict",...fields};
```

### `📚️library/🏗️build/🚉️land/🟦️.ts` (207 lines)  · tool file

Also changed here by **3-taken-back-gate** (1 lines of its own change). Its lines start with: `export type LandStageV1=Readonly<{version:1;id:string;lane:string;title:string;b`

Also changed here by **5-damaged-names-guard** (5 lines of its own change). Its lines start with: `import {damagedNameV1,escapedNameV1} from "../../../🤝️shared-worktree/🚧️boundary`; `/** 🧱️ Builds the changeset of a stage: every staged file whose content differs `; `const sound=():void=>{if(damagedNameV1(path))throw refuseLandV1("invalid","path.`; `if(!tree.has(path)){sound();if(base!==null)throw refuseLandV1("invalid","tracked`; `sound();`

```diff
@@ live 1, new 1 @@
 import {spawnSync} from "node:child_process";
 import {createHash} from "node:crypto";
-import {appendFileSync,closeSync,existsSync,fsyncSync,mkdirSync,mkdtempSync,fstatSync,openSync,readFileSync,readSync,readdirSync,renameSync,rmSync,statSync,writeFileSync,
-  ⤷ writeSync} from "node:fs";
+import {appendFileSync,closeSync,existsSync,fsyncSync,mkdirSync,mkdtempSync,fstatSync,openSync,readSync,readdirSync,renameSync,rmSync,statSync,writeFileSync,writeSync} 
+  ⤷ from "node:fs";
 import {homedir,tmpdir} from "node:os";
 import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
@@ live 9, new 9 @@
 import {importKeysV1} from "../🔬️typecheck/🟦️.ts";
 import {refuseLandV1,type LandLanguageV1} from "./📖️texts/🟦️.ts";
+import {landLiveBytesV1,landLiveTextV1} from "./📖️live-read/🟦️.ts";
+import {damagedNameV1,escapedNameV1} from "../../../🤝️shared-worktree/🚧️boundary/🧨️damaged-name/🟦️.ts";
 import {checkoutShortParentV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts";
 
@@ live 16, new 18 @@
 export type LandPolicyV1=Readonly<Omit<typeof policy,"overlay">&{overlay:Omit<typeof policy.overlay,"withheld">&{withheld:LandWithheldV1[]}}>;
 /** 📝️ The closed arguments of `repo land`. */
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…19⟩ionsV1=Readonly<{words:readonly 
-  ⤷ string[];json:boolean;dryRun:boolean;outage:boolean;rebase:boolean;noWait:boolean;bench:boolean;list:boolean;hold:boolean;awaitRelease:boolean;lane:⟨98…⟩
+⟨…19⟩ionsV1=Readonly<{words:readonly string[];json:boolean;dryRun:boolean;outage:boolean;rebase:boolean;resolveAddedLines:boolean;noWait:boolean;bench:boolean;list:boolea
+  ⤷ n;hold:boolean;awaitRelease:boolean;lane:⟨98…⟩
 /** 🗂️ A staged changeset on disk: the base hash of every path when it was staged, the paths staged for deletion (`null` base = a new file) and the id⟨73 more…⟩
-export type LandStageV1=Readonly<{version:1;id:string;lane:string;title:string;bases:Readonly<Record<string,string|null>>;deletes:readonly string[];after?:readonly 
-  ⤷ string[]}>;
+export type LandStageV1=Readonly<{version:1;id:string;lane:string;title:string;bases:Readonly<Record<string,string|null>>;deletes:readonly string[];after?:readonly 
+  ⤷ string[];takesBack?:readonly Readonly<{path:string;reason:string}>[]}>;
 /** 🧾️ One change: the content hash it was staged against and the one it leaves. */
 export type LandEntryV1=Readonly<{path:string;op:"write"|"delete";base:string|null;after:string|null;area:string}>;
-/** 📦️ A changeset: its entries and the new bytes of every write. */
-export type LandChangesetV1=Readonly<{stage:LandStageV1;entries:readonly LandEntryV1[];bytes:ReadonlyMap<string,Uint8Array>}>;
-/** 🚧️ Why a staged base no longer matches the live tree. */
-export type LandBaseProblemV1=Readonly<{path:string;kind:"stale"|"exists"|"gone"|"deleted-changed";live:string|null}>;
+/** 📦️ A changeset: its entries, the new bytes of every write and, for a path a merge moved onto a newer base, the bytes of that base (`originals`; every other base lies 
+  ⤷ in the stage as `base/<sha256>`). */
+export type LandChangesetV1=Readonly<{stage:LandStageV1;entries:readonly LandEntryV1[];bytes:ReadonlyMap<string,Uint8Array>;originals?:ReadonlyMap<string,Uint8Array>}>;
+/** 🚧️ Why a staged base no longer matches the live tree, or why it cannot be merged: the bytes of the recorded `base` are not in the stage (`original`). */
+export type LandBaseProblemV1=Readonly<{path:string;kind:"stale"|"exists"|"gone"|"deleted-changed"|"original";live:string|null;base?:string;texts?:LandConflictTextsV1}>;
+/** 📑️ The files that hold the three texts of a conflict, absolute: what the stage has, what the live tree has and the base both started from. */
+export type LandConflictTextsV1=Readonly<{stage:string;live:string;base:string}>;
+/** 🧾️ One file a landing merged: when live's other change was made (ISO time) and the landing it came from, `null` when no record names it. */
+export type LandMergedV1=Readonly<{path:string;at:string;from:string|null}>;
 /** 🎯️ The area a path belongs to and its cadence class (`undefined`: lands at any time). */
 export type LandAreaV1=Readonly<{area:string;cadence:"closure"|"fixed"|undefined}>;
@@ live 30, new 36 @@
 export type LandRollbackPointV1=Readonly<{version:1;id:string;lane:string;title:string;atMs:number;entries:readonly LandEntryV1[]}>;
 
-const rules=policy as LandPolicyV1,valued=["--lane","--title","--wave","--language"] as 
-  ⤷ const,plain=["--json","--dry-run","--outage","--rebase","--no-wait","--bench","--list","--hold","--await-release"] as const;
+const rules=policy as LandPolicyV1,valued=["--lane","--title","--wave","--language"] as 
+  ⤷ const,plain=["--json","--dry-run","--outage","--no-rebase","--resolve-added-lines","--no-wait","--bench","--list","--hold","--await-release"] as const;
 const posix=(path:string):string=>path.split(sep).join("/");
 const keyOf=(file:string):string=>file.replace(/(?:\.d\.mts|\.mts|\.mjs|\.tsx|\.ts|\.js|\.jsx|\.cjs|\.cts)$/u,"");
@@ live 65, new 71 @@
  if(language!==undefined&&language!=="en"&&language!=="de")throw refuseLandV1("usage","language.unknown",{value:language});
  if(!words.length)throw refuseLandV1("usage","usage");
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…51⟩son:flags.has("--json"),dryRun:flags.has("--dry-run"),outage:flags.has("--outage"),rebase:flags.has("--rebase"),noWait:flags.has("--no-wait"),bench:flags.has("--benc
-  ⤷ h"),list:flags.has("--list"),hold:⟨190…⟩
+⟨…51⟩son:flags.has("--json"),dryRun:flags.has("--dry-run"),outage:flags.has("--outage"),rebase:!flags.has("--no-rebase"),resolveAddedLines:flags.has("--resolve-added-line
+  ⤷ s"),noWait:flags.has("--no-wait"),bench:flags.has("--bench"),list:flags.has("--list"),hold:⟨190…⟩
 }
 
@@ live 116, new 122 @@
 }
 
-const readJson=(path:string):unknown=>JSON.parse(readFileSync(path,"utf8"));
+const readJson=(path:string):unknown=>JSON.parse(landLiveTextV1(path));
 const writeAtomic=(path:string,data:string|Uint8Array):void=>{
  mkdirSync(dirname(path),{recursive:true});
@@ live 194, new 200 @@
 };
 
-/** 🧱️ Builds the changeset of a stage: every staged file whose content differs from its base is a write, every staged deletion a delete; unchanged files drop out. */
+/** 🧱️ Builds the changeset of a stage: every staged file whose content differs from its base is a write, every staged deletion a delete; unchanged files drop out. A new 
+  ⤷ or changed path with a damaged name is refused, its deletion is not. */
 export function landChangesetV1(directory:string,limits:LandPolicyV1=rules):LandChangesetV1{
  const stage=readLandStageV1(directory),tree=new Set(treeFiles(join(directory,"tree"))),deletes=new Set(stage.deletes),entries:LandEntryV1[]=[],bytes=⟨29 more…⟩
@@ live 202, new 208 @@
   if(path.length>limits.limits.maximumPathCharacters||path.split("/").some(segment=>segment===".."||limits.refusedSegments.includes(segment)))throw re⟨44 more…⟩
   if(deletes.has(path)){entries.push({path,op:"delete",base,after:null,area});continue;}
-  if(!tree.has(path)){if(base!==null)throw refuseLandV1("invalid","tracked.missing",{path});continue;}
-  const content=readFileSync(join(directory,"tree",path)),after=landHashV1(content);
+  const sound=():void=>{if(damagedNameV1(path))throw refuseLandV1("invalid","path.damaged",{path:escapedNameV1(path)});};
+  if(!tree.has(path)){sound();if(base!==null)throw refuseLandV1("invalid","tracked.missing",{path});continue;}
+  const content=landLiveBytesV1(join(directory,"tree",path)),after=landHashV1(content);
   if(base!==null&&after===base)continue;
+  sound();
   total+=content.length;entries.push({path,op:"write",base,after,area});bytes.set(path,content);
  }
@@ live 240, new 248 @@
 }
 
-/** 🔀️ A three-way text merge: the merged bytes and the number of conflicts; `undefined` when no merge tool is available. */
-export type LandMergeV1=(base:Uint8Array,ours:Uint8Array,theirs:Uint8Array)=>Readonly<{merged:Uint8Array;conflicts:number}>|undefined;
+/** 🔀️ A three-way text merge: the merged bytes and the number of conflicts, and `beside` when every conflict is a line added beside a changed line (see `landBesideV1`); 
+  ⤷ `undefined` when no merge tool is available. */
+export type LandMergeV1=(base:Uint8Array,ours:Uint8Array,theirs:Uint8Array)=>Readonly<{merged:Uint8Array;conflicts:number;beside?:Uint8Array;places?:readonly 
+  ⤷ string[]}>|undefined;
 
-/** 🔌️ The default merge: `git merge-file -p` on three scratch files, which reads and writes nothing in any repository. */
+const besideHunk=(kept:readonly string[],base:readonly string[],changed:readonly string[]):readonly string[]|undefined=>{
+ const at=base.map(line=>kept.indexOf(line));
+ if(!base.length||new Set(base).size!==base.length||changed.length!==base.length||kept.length<=base.length)return undefined;
+ if(at.some((index,n)=>index<0||index!==kept.lastIndexOf(base[n]!)||(n>0&&index<=at[n-1]!)))return undefined;
+ if(changed.some(line=>base.includes(line))||kept.some((line,index)=>!at.includes(index)&&changed.includes(line)))return undefined;
+ return kept.map((line,index)=>at.includes(index)?changed[at.indexOf(index)]!:line);
+};
+
+/** 🤝️ Resolves a `--diff3` merge whose conflicts are all of one kind: one side kept every base line in order and only added lines, the other changed exactly those base 
+  ⤷ lines one for one; the changed lines replace the base lines and the added lines stay. Anything else, a repeated base line included, is `undefined`. `marker` is the length
+  ⤷  of the conflict markers. */
+export function landBesideV1(marked:Uint8Array,marker:number):Uint8Array|undefined{
+ const lines=Buffer.from(marked).toString("latin1").split(/(?<=\n)/u),out:string[]=[],is=(line:string,sign:string):boolean=>line.startsWith(sign.repeat(marker));
+ for(let at=0;at<lines.length;at++){
+  if(!is(lines[at]!,"<")){out.push(lines[at]!);continue;}
+  const sides:[string[],string[],string[]]=[[],[],[]];
+  let side:0|1|2=0;
+  while(++at<lines.length&&!is(lines[at]!,">")){if(is(lines[at]!,"|"))side=1;else if(is(lines[at]!,"="))side=2;else sides[side].push(lines[at]!);}
+  const [ours,base,theirs]=sides,resolved=besideHunk(theirs,base,ours)??besideHunk(ours,base,theirs);
+  if(resolved===undefined||at>=lines.length)return undefined;
+  out.push(...resolved);
+ }
+ return Buffer.from(out.join(""),"latin1");
+}
+
+const MARKER=31;
+
+/** 📍️ The lines of the conflicting places of a `--diff3` merge, all three sides, without the markers. */
+export function landConflictPlacesV1(marked:Uint8Array,marker:number):readonly string[]{
+ const out:string[]=[];
+ let inside=false;
+ for(const line of new TextDecoder().decode(marked).split("\n")){
+  if(line.startsWith("<".repeat(marker)))inside=true;
+  else if(line.startsWith(">".repeat(marker)))inside=false;
+  else if(inside&&!line.startsWith("|".repeat(marker))&&!line.startsWith("=".repeat(marker)))out.push(line);
+ }
+ return out;
+}
+
+const IMPORT_LINE=/^\s*(?:(?:import|export)\b[^;"'()=]*?\bfrom\s*(?:"[^"]*"|'[^']*')\s*;?\s*)+$/u,MEMBER_LINE=/^\s*"(?:[^"\\]|\\.)*"\s*:/u;
+
+/** 🔑️ Every key path of a JSON text (an element of an array counts by its `name` or `id`), `undefined` when the text does not parse or holds a key twice in one object. 
+  ⤷ */
+export function landJsonKeysV1(bytes:Uint8Array):ReadonlySet<string>|undefined{
+ const text=new TextDecoder().decode(bytes);
+ let value:unknown;
+ try{value=JSON.parse(text);}catch{return undefined;}
+ const open:(Set<string>|null)[]=[],tokens=text.match(/"(?:[^"\\]|\\.)*"|[{}[\]:]/gu)??[];
+ for(const [at,token] of tokens.entries()){
+  if(token==="{")open.push(new Set());
+  else if(token==="[")open.push(null);
+  else if(token==="}"||token==="]")open.pop();
+  else if(token.startsWith('"')&&tokens[at+1]===":"){const seen=open.at(-1)!,key=JSON.parse(token) as string;if(seen.has(key))return undefined;seen.add(key);}
+ }
+ const found=new Set<string>(),walk=(node:unknown,path:readonly string[]):void=>{
+  if(Array.isArray(node))for(const inner of node){const row=inner as {name?:unknown;id?:unknown}|null;walk(inner,[...path,String((typeof 
+  ⤷ row==="object"&&row!==null?row.name??row.id:undefined)??null)]);}
+  else if(typeof node==="object"&&node!==null)for(const [key,inner] of Object.entries(node)){found.add(JSON.stringify([...path,key]));walk(inner,[...path,key]);}
+ };
+ walk(value,[]);
+ return found;
+}
+
+/** 🔀️ Whether the order at the conflicting places means nothing, so that lines added beside a changed line may be resolved unasked: in a program only import and 
+  ⤷ export-from lines; in a table the policy names only object members, and the result holds every key of both sides, none twice. */
+export function landUnorderedV1(path:string,places:readonly string[],resolved:Uint8Array,ours:Uint8Array,theirs:Uint8Array,limits:LandPolicyV1=rules):boolean{
+ if(limits.gates.scriptExtensions.some(extension=>path.endsWith(extension)))return places.every(line=>IMPORT_LINE.test(line.replace(/\r$/u,"")));
+ if(!limits.merge.tables.some(table=>new Bun.Glob(table).match(path))||!places.every(line=>MEMBER_LINE.test(line)))return false;
+ const found=landJsonKeysV1(resolved),mine=landJsonKeysV1(ours),live=landJsonKeysV1(theirs);
+ if(!found||!mine||!live)return false;
+ const both=new Set([...mine,...live]);
+ return found.size===both.size&&[...both].every(key=>found.has(key));
+}
+
+/** 🕵️ When the live tree got the bytes `hash` of `path` and from which landing: a rollback point of `repo land` that left them, else the record of the landing script 
+  ⤷ (`merge.recent`) when the file was not written after it, else the time of the file and no landing. */
+export function landSourceV1(root:string,cacheDirectory:string|undefined,path:string,hash:string,limits:LandPolicyV1=rules):Readonly<{at:string;from:string|null}>{
+ const file=resolve(root,path),written=statSync(file).mtimeMs,folder=cacheDirectory===undefined?undefined:join(cacheDirectory,"rollback");
+ const read=<Value>(source:string):Value|undefined=>{try{return JSON.parse(landLiveTextV1(source)) as Value;}catch{return undefined;}};
+ const points=folder!==undefined&&existsSync(folder)?readdirSync(folder).flatMap(name=>{const point=read<LandRollbackPointV1>(join(folder,name,"rollback.json"));return 
+  ⤷ point?.entries?.some(entry=>entry.path===path&&entry.after===hash)?[point]:[];}):[];
+ const point=points.sort((left,right)=>right.atMs-left.atMs)[0];
+ if(point)return {at:new Date(point.atMs).toISOString(),from:point.id};
+ const row=read<Record<string,{at?:unknown;stage?:unknown}>>(resolve(root,limits.merge.recent))?.[path];
+ if(row&&typeof row.at==="number"&&typeof row.stage==="string"&&written<=row.at*1000+2000)return {at:new Date(row.at*1000).toISOString(),from:row.stage};
+ return {at:new Date(written).toISOString(),from:null};
+}
+
+/** 🔌️ The default merge: `git merge-file -p` on three scratch files, which reads and writes nothing in any repository. A conflicting merge is read a second time with 
+  ⤷ `--diff3` for `landBesideV1`; three files without a final newline get one for that reading, files that disagree about it are not resolved. */
 export const landMergeGitV1:LandMergeV1=(base,ours,theirs)=>{
  const directory=mkdtempSync(join(tmpdir(),"semio-land-merge-"));
+ const inputs=[["ours",ours],["base",base],["theirs",theirs]] as const,names=inputs.map(([name])=>join(directory,name));
+ const merge=(tail:string,flags:readonly string[])=>{
+  inputs.forEach(([,bytes],index)=>writeFileSync(names[index]!,Buffer.concat([bytes,Buffer.from(tail)])));
+  const run=spawnSync("git",["merge-file","-p",...flags,"--",...names],{encoding:"buffer",windowsHide:true});
+  return run.error||run.status===null||run.status<0||run.status>127?undefined:{merged:new Uint8Array(run.stdout),conflicts:run.status};
+ };
  try{
-  for(const [name,bytes] of [["ours",ours],["base",base],["theirs",theirs]] as const)writeFileSync(join(directory,name),bytes);
-  const run=spawnSync("git",["merge-file","-p","--",join(directory,"ours"),join(directory,"base"),join(directory,"theirs")],{encoding:"buffer",windowsHide:true});
-  if(run.error||run.status===null||run.status<0||run.status>127)return undefined;
-  return {merged:new Uint8Array(run.stdout),conflicts:run.status};
+  const plain=merge("",[]);
+  if(plain===undefined||plain.conflicts===0)return plain;
+  const open=inputs.filter(([,bytes])=>bytes.at(-1)!==10).length;
+  if(open!==0&&open!==inputs.length)return plain;
+  const tail=open===0?"":Buffer.from(ours).includes("\r\n")?"\r\n":"\n",marked=merge(tail,["--diff3",`--marker-size=${MARKER}`]),resolved=marked&&landBesideV1(marked.merg
+  ⤷ ed,MARKER);
+  return resolved===undefined?plain:{...plain,beside:resolved.subarray(0,resolved.length-tail.length),places:landConflictPlacesV1(marked!.merged,MARKER)};
  }finally{rmSync(directory,{recursive:true,force:true});}
 };
+
+const parsesAsNamed=(path:string,bytes:Uint8Array):boolean=>{
+ if(!path.endsWith(".json"))return true;
+ try{JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes));return true;}catch{return false;}
+};
+
+/** 🗄️ The bytes of the base an entry was staged against: what a merge of this run left in the changeset, else `base/<sha256>` of the stage; `undefined` when neither has 
+  ⤷ that digest. */
+function originalOf(directory:string,changeset:LandChangesetV1,entry:LandEntryV1):Uint8Array|undefined{
+ const file=join(directory,"base",entry.base!),held=changeset.originals?.get(entry.path);
+ if(held!==undefined&&landHashV1(held)===entry.base)return held;
+ const bytes=existsSync(file)?landLiveBytesV1(file):undefined;
+ return bytes!==undefined&&landHashV1(bytes)===entry.base?bytes:undefined;
+}
+
+/** 🕳️ Every staged path with a base whose original bytes are not in the stage: such a path cannot be merged, whatever the live tree does. */
+export function landMissingOriginalsV1(directory:string,changeset:LandChangesetV1):readonly LandBaseProblemV1[]{
+ return Object.freeze(changeset.entries.filter(entry=>entry.base!==null&&originalOf(directory,changeset,entry)===undefined).map(entry=>({path:entry.path,kind:"original" 
+  ⤷ as const,live:null,base:entry.base!})));
+}
 
 /** 🔎️ Where a three-way merge conflicts: the first conflicting hunk (1-based line of its opening marker, and how many staged and live lines it holds)⟨32 more…⟩
@@ live 278, new 393 @@
 }
 
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…181⟩`after`) that differs from the live file merges against an empty base; what merges cleanly gets the live hash as its new base, the rest stays a problem and a 
-  ⤷ conflict names its first hunk. A path in `held` (what the earlier stages of a chain leave) is merged onto those bytes i⟨27…⟩
+⟨…181⟩`after`) that differs from the live file merges against an empty base; what merges cleanly, or conflicts only by lines added beside a changed line (`beside`; a 
+  ⤷ `.json` result has to parse), gets the live hash as its new base, the rest stays a problem and a conflict names its first hunk; a stale file whose original is not in the 
+  ⤷ stage is an `original` problem. A path in `held` (what the earlier stages of a chain leave) is merged onto those bytes i⟨27…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…115⟩emV1[],merge:LandMergeV1=landMergeGitV1,held:ReadonlyMap<string,Uint8Array|null>=new Map()):Readonly<{changeset:LandChangesetV1;merged:readonly 
-  ⤷ string[];remaining:readonly LandBaseProblemV1[];unavailable:boolean;hunks:Readon⟨27…⟩
+⟨…115⟩emV1[],merge:LandMergeV1=landMergeGitV1,held:ReadonlyMap<string,Uint8Array|null>=new 
+  ⤷ Map(),merging:Readonly<{asked?:boolean;keep?:string;limits?:LandPolicyV1}>={}):Readonly<{changeset:LandChangesetV1;merged:readonly string[];beside:readonly 
+  ⤷ string[];remaining:readonly LandBaseProblemV1[];unavailable:boolean;hunks:Readon⟨27…⟩
- const entries=new Map(changeset.entries.map(entry=>[entry.path,entry])),bytes=new Map(changeset.bytes),merged:string[]=[],remaining:LandBaseProblemV1[]=[],hunks=new 
-  ⤷ Map<string,LandHunkV1>(),chained=(changeset.stage.after??[]).length>0;
+ const entries=new Map(changeset.entries.map(entry=>[entry.path,entry])),bytes=new Map(changeset.bytes),originals=new 
+  ⤷ Map(changeset.originals),merged:string[]=[],beside:string[]=[],remaining:LandBaseProblemV1[]=[],hunks=new 
+  ⤷ Map<string,LandHunkV1>(),chained=(changeset.stage.after??[]).length>0;
  let unavailable=false;
+ const holds=(file:string,content:Uint8Array):string=>{
+  if(existsSync(file)&&landHashV1(landLiveBytesV1(file))===landHashV1(content))return resolve(file);
+  const copy=resolve(merging.keep??join(tmpdir(),"semio-land-conflicts"),landHashV1(content));
+  writeAtomic(copy,content);
+  return copy;
+ };
  for(const problem of problems){
-  const entry=entries.get(problem.path)!,fresh=problem.kind==="exists"&&chained,known=entry.base!==null&&existsSync(join(directory,"base",entry.base));
-  if(!(problem.kind==="stale"||fresh)||entry.op!=="write"||problem.live===null||!(fresh||known)){remaining.push(problem);continue;}
-  const result=merge(fresh?new 
-  ⤷ Uint8Array():readFileSync(join(directory,"base",entry.base!)),bytes.get(entry.path)!,held.get(entry.path)??landReadLiveBytesV1(resolve(root,entry.path))!);
+  const entry=entries.get(problem.path)!,fresh=problem.kind==="exists"&&chained;
+  if(!(problem.kind==="stale"||fresh)||entry.op!=="write"||problem.live===null){remaining.push(problem);continue;}
+  const original=fresh?new Uint8Array():originalOf(directory,changeset,entry);
+  if(original===undefined){remaining.push({...problem,kind:"original",base:entry.base!});continue;}
+  const theirs=held.get(entry.path)??landReadLiveBytesV1(resolve(root,entry.path))!,result=merge(original,bytes.get(entry.path)!,theirs);
   if(result===undefined){unavailable=true;remaining.push(problem);continue;}
-  if(result.conflicts>0){remaining.push(problem);hunks.set(problem.path,landHunkV1(result.merged));continue;}
-  const after=landHashV1(result.merged);
-  entries.set(entry.path,{...entry,base:problem.live,after});bytes.set(entry.path,result.merged);merged.push(entry.path);
+  let content=result.merged;
+  if(result.conflicts>0){
+   const ours=bytes.get(entry.path)!;
+   if(result.beside===undefined||!parsesAsNamed(entry.path,result.beside)||!(merging.asked||landUnorderedV1(entry.path,result.places??[],result.beside,ours,theirs,merging
+  ⤷ .limits))){
+    remaining.push({...problem,texts:{stage:holds(join(directory,"tree",entry.path),ours),live:holds(resolve(root,entry.path),theirs),base:holds(join(directory,"base",ent
+  ⤷ ry.base??landHashV1(original)),original)}});hunks.set(problem.path,landHunkV1(result.merged));continue;
+   }
+   content=result.beside;beside.push(entry.path);
+  }
+  entries.set(entry.path,{...entry,base:problem.live,after:landHashV1(content)});bytes.set(entry.path,content);originals.set(entry.path,theirs);merged.push(entry.path);
  }
- return {changeset:Object.freeze({stage:changeset.stage,entries:Object.freeze([...entries.values()]),bytes}),merged,remaining,unavailable,hunks};
+ return {changeset:Object.freeze({stage:changeset.stage,entries:Object.freeze([...entries.values()]),bytes,originals}),merged,beside,remaining,unavailable,hunks};
 }
 
@@ live 313, new 442 @@
 /** 🔢️ The generation counter of an area: odd while a landing writes its files, even otherwise; a reader that needs one consistent view reads it befor⟨64 more…⟩
 export function landGenerationV1(lockRoot:string,area:string,limits:LandPolicyV1=rules):number{
- try{return Number(readFileSync(join(lockRoot,limits.locks.generationPrefix+area),"utf8").trim())||0;}catch{return 0;}
+ try{return Number(landLiveTextV1(join(lockRoot,limits.locks.generationPrefix+area)).trim())||0;}catch{return 0;}
 }
 const bumpGeneration=(lockRoot:string,area:string,limits:LandPolicyV1):void=>writeAtomic(join(lockRoot,limits.locks.generationPrefix+area),String(land⟨39 more…⟩
@@ live 361, new 490 @@
 
 const observe=(root:string,path:string):string=>{
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
- try{const file=resolve(root,path),info=statSync(file),bytes=readFileSync(file);return `${landHashV1(bytes).slice(0,12)} ${bytes.length} B, inode ${info.ino}, mtim⟨159…⟩
+ try{const file=resolve(root,path),info=statSync(file),bytes=landLiveBytesV1(file);return `${landHashV1(bytes).slice(0,12)} ${bytes.length} B, inode ${info.ino}, 
+  ⤷ mtim⟨159…⟩
 };
 /** 🔁️ Reads a landed changeset back while the landing locks are held and names every entry that is not confirmed. A read error or other bytes are rea⟨407 more…⟩
@@ live 394, new 523 @@
 
 /** 📚️ The bytes a path held before the landing, read from the rollback point `id`; `null` when the path did not exist. */
-export const landRollbackBeforeV1=(cacheDirectory:string,id:string)=>(path:string):Uint8Array|null=>{const file=join(cacheDirectory,"rollback",id,"before",path);return 
-  ⤷ existsSync(file)?readFileSync(file):null;};
+export const landRollbackBeforeV1=(cacheDirectory:string,id:string)=>(path:string):Uint8Array|null=>{const file=join(cacheDirectory,"rollback",id,"before",path);return 
+  ⤷ existsSync(file)?landLiveBytesV1(file):null;};
 
 /** 📍️ Records the rollback point of a changeset before it is applied: the manifest and the previous bytes of every path that exists. */
@@ live 415, new 544 @@
   if(liveHash(root,entry.path)!==entry.after)throw refuseLandV1("stale","rollback.diverged",{path:entry.path});
   const before=join(directory,"before",entry.path);
-  if(existsSync(before)){const 
-  ⤷ content=readFileSync(before);entries.push({path:entry.path,op:"write",base:entry.after,after:landHashV1(content),area:entry.area});bytes.set(entry.path,content);}
+  if(existsSync(before)){const 
+  ⤷ content=landLiveBytesV1(before);entries.push({path:entry.path,op:"write",base:entry.after,after:landHashV1(content),area:entry.area});bytes.set(entry.path,content);}
   else entries.push({path:entry.path,op:"delete",base:entry.after,after:null,area:entry.area});
  }
@@ live 437, new 566 @@
      if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;
      let holder="?",age=0;
-     try{holder=readFileSync(join(directory(area),limits.locks.ownerFile),"utf8").trim();age=now()-statSync(directory(area)).mtimeMs;}catch{}
+     try{holder=landLiveTextV1(join(directory(area),limits.locks.ownerFile)).trim();age=now()-statSync(directory(area)).mtimeMs;}catch{}
      if(age>limits.locks.staleMinutes*60000)throw refuseLandV1("stale","lock.stale",{area,owner:holder,minutes:limits.locks.staleMinutes});
      if(!queued){appendFileSync(join(lockRoot,limits.locks.queuePrefix+area),owner+" "+new Date(now()).toTimeString().slice(0,8)+" waiting for "+holde⟨21 more…⟩
@@ live 452, new 581 @@
 
 /** 🗒️ Appends the landing entry to the landings file (append-only, never a rewrite). */
-export function landAppendLandingV1(root:string,wave:string,changeset:LandChangesetV1,summary:Readonly<{rollback:string;areas:readonly string[];gates:readonly 
-  ⤷ string[];heldMilliseconds:number;atMs:number}>,limits:LandPolicyV1=rules):string{
+export function landAppendLandingV1(root:string,wave:string,changeset:LandChangesetV1,summary:Readonly<{rollback:string;areas:readonly string[];gates:readonly 
+  ⤷ string[];heldMilliseconds:number;atMs:number;note?:string}>,limits:LandPolicyV1=rules):string{
  const file=resolve(root,limits.locks.root,limits.landings.file),stamp=new Date(summary.atMs),time=String(stamp.getHours()).padStart(2,"0")+":"+String⟨167 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…363⟩ ")}. Rollback point \`${summary.rollback}\` (\`repo land rollback ${summary.rollback}\`).\n`;
+⟨…363⟩ ")}. Rollback point \`${summary.rollback}\` (\`repo land rollback ${summary.rollback}\`).${summary.note===undefined?"":" "+summary.note+"."}\n`;
  appendFileSync(file,text);
  return file;
```

### `📚️library/🏗️build/🚉️land/🧬️native/🟦️.ts`  — new file (76 lines)

```diff
@@ live 1, new 1 @@
+/** 🧬️ Which files of a landing are built into the native `repo` program: the module folders of the closure manifest and its path dependencies (as the reinstall flight 
+  ⤷ reads them), the declared extra folders, and what the Rust sources of those crates include.
+ * @see ../../⌨️command/🛂️admission/🔁️reinstall/✈️flight/🦀️.rs `closure` @see ../🧾️unlisted/🟦️.ts `landRustReadsV1` */
+import {readdirSync} from "node:fs";
+import {join,posix} from "node:path";
+import {bindCatalogV1,textV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
+import reinstall from "../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json" with {type:"json"};
+import {landLiveTextV1} from "../📖️live-read/🟦️.ts";
+import {landRustReadsV1} from "../🧾️unlisted/🟦️.ts";
+import texts from "./📖️texts/🔣️.json" with {type:"json"};
+
+/** 📜️ The lists of the reinstall policy this reads. */
+export type LandNativeRulesV1=Readonly<{closureManifest:string;closureExtra:readonly string[];closureMaximumManifestBytes:number}>;
+
+const PACKAGES="📦️packages",MANIFEST="Cargo.toml",UNBUILT=new Set(["target","node_modules",".cache","🗑️generated","🧪️tests"]);
+const CATALOG=bindCatalogV1("land-native",texts);
+const below=(path:string,folder:string):boolean=>path===folder||path.startsWith(folder+"/");
+
+/** 🧩️ The crates of the closure: the manifest folder of each and the module folder above its `📦️packages`, found by following every `path = "…"` line that names a folder
+  ⤷  with a manifest. */
+export function landNativeCratesV1(read:(path:string)=>string|undefined,rules:LandNativeRulesV1=reinstall):readonly Readonly<{crate:string;scope:string}>[]{
+ const found:{crate:string;scope:string}[]=[],seen=new Set<string>(),pending=[posix.dirname(rules.closureManifest)];
+ while(pending.length>0){
+  const crate=pending.pop()!;
+  if(seen.has(crate))continue;
+  seen.add(crate);
+  const body=read(posix.join(crate,MANIFEST));
+  if(body===undefined||Buffer.byteLength(body,"utf8")>rules.closureMaximumManifestBytes)continue;
+  const parts=crate.split("/"),at=parts.indexOf(PACKAGES);
+  found.push({crate,scope:at<0?crate:parts.slice(0,at).join("/")});
+  for(const line of body.split("\n")){
+   const path=/path = "([^"]*)"/u.exec(line)?.[1];
+   if(path!==undefined&&read(posix.join(crate,path,MANIFEST))!==undefined)pending.push(posix.join(crate,path));
+  }
+ }
+ return found;
+}
+
+/** 🏗️ The paths among `changed` that are built into the native program, sorted. `read` answers a path as it will be after the landing; test folders are never built. */
+export function landNativeBuiltV1(root:string,changed:readonly string[],read:(path:string)=>string|undefined,rules:LandNativeRulesV1=reinstall):readonly string[]{
+ const candidates=changed.filter(path=>!path.split("/").includes("🧪️tests"));
+ if(candidates.length===0)return [];
+ const crates=landNativeCratesV1(read,rules),built=new Set<string>();
+ const owner=(path:string)=>crates.filter(row=>below(path,row.scope)).sort((left,right)=>right.scope.length-left.scope.length)[0];
+ for(const path of candidates)if(owner(path)!==undefined&&(path.endsWith(".rs")||posix.basename(path)===MANIFEST)||rules.closureExtra.some(folder=>below(path,folder))&&!p
+  ⤷ ath.endsWith(".md"))built.add(path);
+ const open=candidates.filter(path=>!built.has(path));
+ if(open.length>0){
+  const sources=new Set<string>(candidates.filter(path=>path.endsWith(".rs")&&owner(path)!==undefined));
+  const walk=(folder:string):void=>{
+   let rows;try{rows=readdirSync(join(root,folder),{withFileTypes:true});}catch{return;}
+   for(const row of rows)if(row.isDirectory()){if(!UNBUILT.has(row.name))walk(folder+"/"+row.name);}else if(row.name.endsWith(".rs"))sources.add(folder+"/"+row.name);
+  };
+  for(const scope of new Set(crates.map(row=>row.scope)))walk(scope);
+  for(const file of sources){
+   const text=read(file);
+   if(text===undefined)continue;
+   for(const input of landRustReadsV1(root,file,text,owner(file)!.crate).inputs)for(const path of 
+  ⤷ open)if(input.endsWith("/**")?below(path,input.slice(0,-3)):path===input)built.add(path);
+  }
+ }
+ return Object.freeze([...built].sort());
+}
+
+/** 🗣️ The warning of a landing that outdates the installed `repo`, or nothing. */
+export function landNativeNoticeV1(language:"en"|"de",built:readonly string[],shown=5):string|undefined{
+ return built.length===0?undefined:textV1(CATALOG.catalog,"stale",language,{count:built.length,files:built.slice(0,shown).join(", ")+(built.length>shown?" 
+  ⤷ +"+(built.length-shown):"")});
+}
+
+/** 🌳️ A path as it will be: the bytes the landing writes, nothing for a path it deletes, else the live file. */
+export const landNativeViewV1=(root:string,entries:readonly 
+  ⤷ Readonly<{path:string;op:"write"|"delete"}>[],bytes:ReadonlyMap<string,Uint8Array>):((path:string)=>string|undefined)=>{
+ const staged=new Map(entries.map(entry=>[entry.path,entry.op]));
+ return path=>{
+  if(staged.get(path)==="delete")return undefined;
+  const written=bytes.get(path);
+  if(written!==undefined)return Buffer.from(written).toString("utf8");
+  try{return landLiveTextV1(join(root,path));}catch{return undefined;}
+ };
+};
+
```

### `📚️library/🏗️build/🚉️land/🧭️flow/🟦️.ts` (81 lines)  · tool file

Also changed here by **2-land-stop** (9 lines of its own change). Its lines start with: `import {landGraphRoundV1,landStepV1,landSelectAffectedV1,landSourceProgressV1} f`; `async function landWaitHealthyV1(root:string,environment:NodeJS.ProcessEnv,paths`; `return waitForHealthyTreeV1({root,environment,operation:"land",paths,languages:[`; `await(ports.healthy??((paths,say,signal)=>landWaitHealthyV1(root,request.environ`; `ports.signal?.throwIfAborted();`; `const affected:typeof landAffectedTestsV1=asked=>selection??=landStepV1({languag`; `const recorded=await landChangesetSnapshotV1({root,overlay,changeset,cacheDirect`; `const cancelledRefusal=isRepoErrorV1(error)&&(error as {code?:string}).code==="c` …

Also changed here by **3-taken-back-gate** (4 lines of its own change). Its lines start with: `import {landTakenBackGateV1} from "../🕰️taken-back/🟦️.ts";`; `import {join,resolve,dirname} from "node:path";`; `const taken=await (ports.takenBack??landTakenBackGateV1)({root,changeset,...requ`; `if(taken.length)return done("refused",{reason:taken.join("\n")});`

```diff
@@ live 1, new 1 @@
 import {snapshotRetireBaseV1} from "../../📸️snapshot/🪨️lane-store/🟦️.ts";
+import {landTakenBackGateV1} from "../🕰️taken-back/🟦️.ts";
 import {appendFileSync} from "node:fs";
-import {join,resolve} from "node:path";
+import {join,resolve,dirname} from "node:path";
 import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…161⟩backBeforeV1,landVerifyAppliedV1,landVerifyRefusalV1,landVerifyChangesetV1,landMergeGitV1,landPresentV1,landRebaseV1,landRecordRollbackV1,landRollbackChangesetV1,re
-  ⤷ adLandPolicyV1,validateLandDo⟨194…⟩
+⟨…161⟩backBeforeV1,landVerifyAppliedV1,landVerifyRefusalV1,landVerifyChangesetV1,landMergeGitV1,landMissingOriginalsV1,landPresentV1,landSourceV1,type 
+  ⤷ LandConflictTextsV1,type LandMergedV1,landRebaseV1,landRecordRollbackV1,landRollbackChangesetV1,readLandPolicyV1,validateLandDo⟨194…⟩
 import {landOverlayBaseV1} from "../🏠️overlay-base/🟦️.ts";
 import {landGroupedApplyV1} from "../🧩️group/🟦️.ts";
@@ live 9, new 10 @@
 import {announceLandingReadyV1,landingReadyDirectoryV1,refreshYieldPolicyV1,withdrawLandingReadyV1} from "../../🪪️graph-state/🙋️wanted/🚦️yield/🟦️.ts";
 import {landShadowRuleV1} from "../🪞️shadow/🟦️.ts";
-import {landChangedLiveV1,landChangedStagedV1,landChangesetSnapshotV1,landDriftedV1,landKeptV1,landRecheckScopeV1,landSettleSnapshotV1,type LandRecheckScopeV1,type 
-  ⤷ LandSnapshotV1} from "../🔁️recheck/🟦️.ts";
-import {landGraphRoundV1,landSelectAffectedV1,landSourceProgressV1} from "../🕸️round/🟦️.ts";
+import {landChangedLiveV1,landChangedStagedV1,landLateChangesV1,landChangesetSnapshotV1,landDriftedV1,landKeptV1,landRecheckScopeV1,landSettleSnapshotV1,type 
+  ⤷ LandRecheckScopeV1,type LandSnapshotV1} from "../🔁️recheck/🟦️.ts";
+import {landLiveGapsV1} from "../🩺️live-gaps/🟦️.ts";
+import {landGraphRoundV1,landStepV1,landSelectAffectedV1,landSourceProgressV1} from "../🕸️round/🟦️.ts";
 import {landAdmitV1,landAwaitAdmissionV1,landRunningReadsV1,type LandCadencePathsV1,type LandRunningV1,type LandVerdictV1} from "../🚦️admission/🟦️.ts"⟨1 more…⟩
 import {landRemoveOverlayV1,landPauseV1} from "../🪟️overlay/🟦️.ts";
@@ live 23, new 25 @@
 
 /** 📤️ The structured result of one run. */
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…460⟩efusal?:"caused"|"infrastructure";causes?:readonly string[];unpublished?:readonly string[]}>;
+⟨…460⟩efusal?:"caused"|"infrastructure";causes?:readonly string[];unpublished?:readonly string[];conflicts?:readonly 
+  ⤷ Readonly<{path:string}&LandConflictTextsV1>[];merged?:readonly LandMergedV1[];drifted?:Readonly<{count:number;paths:readonly string[]}>}>;
 /** 🚦️ What the result says about admission: whether a path is bound to a cadence, whether it may apply, the next fixed opening (`now` when open) and ⟨31 more…⟩
 export type LandAdmissionInfoV1=Readonly<{bound:boolean;open:boolean;next:string;waiting:readonly Readonly<{id:string;command:string;paths:number;etaM⟨20 more…⟩
 /** 🔌️ The seams of a run; tests replace the clock, the waits, the merge, the gates and the apply. */
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-export type LandFlowPortsV1=LandGatePortsV1&Readonly<{skipped?:(kept:import("../🔁️recheck/🟦️.ts").LandKeptV1)=>void;cacheDirectory?:string;merge⟨447…⟩
-⟨…376⟩efined>;claims?:LandClaimsPortV1;healthy?:(paths:readonly 
-  ⤷ string[],say:(line:string)=>void)=>Promise<unknown>;journal?:StageSyncJournalV1|null;journalMark?:Parameters<typeof landCh⟨35…⟩
+export type LandFlowPortsV1=LandGatePortsV1&Readonly<{takenBack?:typeof landTakenBackGateV1;snapshot?:(snapshot:LandSnapshotV1)=>void;liveGaps?:typeof 
+  ⤷ landLiveGapsV1;skipped?:(kept:import("../🔁️recheck/🟦️.ts").LandKeptV1)=>void;cacheDirectory?:string;merge⟨467…⟩
+⟨…488⟩efined>;claims?:LandClaimsPortV1;healthy?:(paths:readonly 
+  ⤷ string[],say:(line:string)=>void,signal?:AbortSignal)=>Promise<unknown>;journal?:StageSyncJournalV1|null;journalMark?:Parameters<typeof landCh⟨35…⟩
 /** 🎬️ What one run is asked to do; `paths` (with `directory` as their base) verifies live files instead of a stage: only a check, nothing is applied;⟨111 more…⟩
 export type LandRequestV1=Readonly<{mode:"land"|"check"|"rollback";directory?:string;paths?:readonly string[];changeset?:LandChangesetV1;id?:string;op⟨76 more…⟩
@@ live 52, new 54 @@
 
 /** 📝️ One line per moved base, in the chosen language. */
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…25⟩inesV1=(problems:readonly LandBaseProblemV1[],language:LandLanguageV1):string[]=>problems.map(problem=>landTextV1(language,problem.kind==="stale"?"base.stale":proble
-  ⤷ m.kind==="exists"?"base.exis⟨83…⟩
-⟨…209⟩base.exists":problem.kind==="gone"?"base.gone":"base.deleted-changed",{path:problem.path}));
+⟨…25⟩inesV1=(problems:readonly LandBaseProblemV1[],language:LandLanguageV1):string[]=>problems.flatMap(problem=>problem.texts?[landTextV1(language,"base.stale",{path:prob
+  ⤷ lem.path}),...(["stage","live","base"]as const).map(side=>landTextV1(language,`conflict.${side}`,{path:problem.texts![side]}))]:[problem.kind==="original"?landTextV1(lang
+  ⤷ uage,"base.original",{path:problem.path,base:problem.base!}):landTextV1(language,problem.kind==="stale"?"base.stale":problem.kind==="exists"?"base.exis⟨84…⟩
+⟨…502⟩base.exists":problem.kind==="gone"?"base.gone":"base.deleted-changed",{path:problem.path})]);
 
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-/** 🔁️ Compares the bases of a changeset with the live tree and, with `rebase`, merges every stale file three-way onto the live version (the staged `directory` holds the 
-  ⤷ bases); the one implementation of a single landing and of every changeset of a batch. A merge th⟨290…⟩
+/** 🔁️ Compares the bases of a changeset with the live tree and, with `rebase`, first names every original missing in the staged `directory` and then merges every stale 
+  ⤷ file three-way onto the live version; the one implementation of a single landing and of every changeset of a batch. A merge th⟨290…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…143⟩e:string)=>void,language:LandLanguageV1,held:ReadonlyMap<string,Uint8Array|null>=new Map()):Readonly<{changeset:LandChangesetV1;problems:readonly 
-  ⤷ LandBaseProblemV1[]}>{
+⟨…143⟩e:string)=>void,language:LandLanguageV1,held:ReadonlyMap<string,Uint8Array|null>=new 
+  ⤷ Map(),merging:Readonly<{asked?:boolean;keep?:string;records?:string;limits?:LandPolicyV1}>={}):Readonly<{changeset:LandChangesetV1;problems:readonly 
+  ⤷ LandBaseProblemV1[];merged:readonly LandMergedV1[]}>{
+ const missing=rebase&&directory!==undefined?landMissingOriginalsV1(directory,changeset):[];
+ if(missing.length)return {changeset,problems:missing,merged:[]};
+ const merged:LandMergedV1[]=[];
  const present=landPresentV1(changeset,landBaseProblemsV1(root,changeset,new Map([...held].map(([path,bytes])=>[path,bytes===null?null:landHashV1(byte⟨8 more…⟩
  let problems=present.remaining,settled=present.changeset;
  for(const path of present.present)notice(landTextV1(language,"base.present",{path}));
  if(problems.length&&rebase&&directory!==undefined){
-  const rebased=landRebaseV1(root,directory,settled,problems,merge,held);
+  const rebased=landRebaseV1(root,directory,settled,problems,merge,held,merging);
+  for(const path of rebased.merged)merged.push({path,...held.has(path)?{at:new 
+  ⤷ Date().toISOString(),from:null}:landSourceV1(root,merging.records,path,rebased.changeset.entries.find(entry=>entry.path===path)!.base!,merging.limits)});
   settled=rebased.changeset;problems=rebased.remaining;
-  for(const path of rebased.merged)notice(landTextV1(language,"rebase.merged",{path}));
+  for(const path of rebased.merged)notice(landTextV1(language,rebased.beside.includes(path)?"rebase.beside":"rebase.merged",{path}));
   if(rebased.unavailable)notice(landTextV1(language,"rebase.unavailable",{reason:"git merge-file"}));
   for(const problem of problems){
@@ live 70, new 76 @@
   }
  }
- return {changeset:settled,problems};
+ return {changeset:settled,problems,merged};
 }
 
 /** 🩸 Before the overlay of a landing is built: waits, bounded, while a record of the fleet store states a broken tree (typed wait naming the breaking⟨86 more…⟩
  * @see ../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts */
-async function landWaitHealthyV1(root:string,environment:NodeJS.ProcessEnv,paths:readonly string[],language:LandLanguageV1,say:(line:string)=>void):Promise<unknown>{
+async function landWaitHealthyV1(root:string,environment:NodeJS.ProcessEnv,paths:readonly 
+  ⤷ string[],language:LandLanguageV1,say:(line:string)=>void,signal?:AbortSignal):Promise<unknown>{
  const{waitForHealthyTreeV1}=await import("../../../../🤝️shared-worktree/🔁️replica/🚒️edit-health/⏳️wait/🟦️.ts");
- return waitForHealthyTreeV1({root,environment,operation:"land",paths,languages:[language],say}).catch(()=>undefined);
+ return waitForHealthyTreeV1({root,environment,operation:"land",paths,languages:[language],say,...signal?{signal}:{}}).catch(()=>undefined);
 }
 
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…15⟩ landing: stale-base check (or 3-way rebase), overlay build, the gates against the overlay, the slot wait, the area locks, the atomic apply, the rollback point and 
-  ⤷ the landings entry. Refusa⟨125…⟩
+⟨…15⟩ landing: stale-base check (or 3-way rebase), overlay build, the gates against the overlay (the admission wait of a running operation starts beside them), the rest 
+  ⤷ of that wait, the area locks, the atomic apply, the rollback point and the landings entry. Refusa⟨125…⟩
 export async function landRunV1(root:string,request:LandRequestV1,ports:LandFlowPortsV1={},limits:LandPolicyV1=readLandPolicyV1()):Promise<LandResultV⟨3 more…⟩
  const now=ports.now??Date.now,begin=now(),language=request.language,notice=ports.notice??(()=>{}),sleep=ports.sleep??landPauseV1,text=(key:LandTextKe⟨209 more…⟩
+ const merged=new Map<string,LandMergedV1>();
  let changeset:LandChangesetV1,gates:readonly LandGateRowV1[]=[],id="",lane=request.options.lane??request.environment.SEMIO_LAND_LANE??"agent";
  const done=(status:LandResultV1["status"],extra:Partial<LandResultV1>={}):LandResultV1=>({version:1,mode:request.mode,status,id,lane,seconds:Math.rou⟨271 more…⟩
@@ live 105, new 112 @@
   if(request.mode==="rollback")return undefined;
   notice(text("progress.bases",{count:changeset.entries.length}));
-  const settled=request.changeset===undefined?landSettleBasesV1(root,request.directory,changeset,request.options.rebase,ports.merge??landMergeGitV1,notice,language):{chan
-  ⤷ geset,problems:[]},problems=settled.problems;
+  const settled=request.changeset===undefined?landSettleBasesV1(root,request.paths===undefined?request.directory:undefined,changeset,request.options.rebase,ports.merge??l
+  ⤷ andMergeGitV1,notice,language,new Map(),{asked:request.options.resolveAddedLines,keep:join(cacheDirectory,"conflicts"),records:cacheDirectory,limits}):{changeset,problems
+  ⤷ :[],merged:[]},problems=settled.problems;
   changeset=settled.changeset;
-  if(problems.length)return done("refused",{reason:problemLines(problems).join("\n")});
+  for(const row of settled.merged)merged.set(row.path,row);
+  const conflicts=problems.flatMap(problem=>problem.texts?[{path:problem.path,...problem.texts}]:[]);
+  if(problems.length)return done("refused",{reason:problemLines(problems).join("\n"),...conflicts.length?{conflicts}:{}});
   for(const line of await landClaimLinesV1(root,request.environment,lane,changeset.entries.map(entry=>entry.path),language,now(),ports.claims))notice(⟨6 more…⟩
-  await(ports.healthy??((paths,say)=>landWaitHealthyV1(root,request.environment,paths,language,say)))(changeset.entries.map(entry=>entry.path),line=>{notice(line);});
+  await(ports.healthy??((paths,say,signal)=>landWaitHealthyV1(root,request.environment,paths,language,say,signal)))(changeset.entries.map(entry=>entry.path),line=>{notice
+  ⤷ (line);},ports.signal);
+  ports.signal?.throwIfAborted();
+  const taken=await (ports.takenBack??landTakenBackGateV1)({root,changeset,...request.directory===undefined?{}:{stages:dirname(resolve(request.directory))},cacheDirectory
+  ⤷ ,now:now(),language,notice,limits});
+  if(taken.length)return done("refused",{reason:taken.join("\n")});
+  const gaps=await (ports.liveGaps??landLiveGapsV1)({root,changeset,environment:request.environment??process.env,language,notice,log:join(cacheDirectory,"live-gaps",chang
+  ⤷ eset.stage.id+".txt"),...ports.signal?{signal:ports.signal}:{}});
+  if(gaps.length)return done("refused",{reason:gaps.join("\n")});
   let scope:LandRecheckScopeV1|undefined;
   if(memo!==undefined){
@@ live 127, new 141 @@
    gated=landMarkGatesV1(overlay);
    let selection:ReturnType<typeof landAffectedTestsV1>|undefined;
-   const affected:typeof landAffectedTestsV1=asked=>selection??=(async()=>ports.affected?ports.affected(asked):landSelectAffectedV1(asked,{language,notice}))();
+   const affected:typeof landAffectedTestsV1=asked=>selection??=landStepV1({language,notice},"step.affected",async()=>ports.affected?ports.affected(asked):landSelectAffec
+  ⤷ tedV1(asked,{language,notice}),files=>files.length);
    await landGraphRoundV1({root,overlay,changeset,limits,environment:request.environment??process.env,language,notice,...ports.signal?{signal:ports.si⟨20 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…58⟩rlay,changeset,cacheDirectory,limits,environment:request.environment??process.env,affected,...ports.journalMark?{journal:ports.journalMark}:{},reading:{...ports.sign
-  ⤷ al?{signal:ports.signal}:{},tick:landSourceProgressV1({language,notice})}});
+⟨…58⟩rlay,changeset,cacheDirectory,limits,environment:request.environment??process.env,affected,step:(name,work,count)=>landStepV1({language,notice},name,work,count),...p
+  ⤷ orts.journalMark?{journal:ports.journalMark}:{},reading:{...ports.signal?{signal:ports.signal}:{},tick:landSourceProgressV1({language,notice})},unselected:reason=>notice(
+  ⤷ text("tests.affected-unrecorded",{reason})),...ports.stages===undefined?{}:{stages:ports.stages}});
+    if(request.mode==="land"&&bound&&waitStart===undefined&&!(request.options.outage||request.options.dryRun||request.options.hold||request.options.awaitRelease)&&(await 
+  ⤷ judge()).reason==="busy")waitStart=now();
     gates=await landRunGatesV1({root,overlay,cacheDirectory,changeset,language,bench:request.options.bench,...scope?{scope}:{}},{...ports,affected,not⟨31 more…⟩
     memo={...recorded,rows:gates};
+    ports.snapshot?.(memo);
    });
   }finally{try{if(gated!==undefined&&limits.overlay.retain)landRecordGateWritesV1(overlay,gated,{journal:ports.journal??null,text,notice,...ports.sign⟨339 more…⟩
@@ live 170, new 186 @@
    rechecks=0;
   }
-  if(bound&&!request.options.outage){
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…46⟩dge,now,sleep,signal:ports.signal,noWait:request.options.noWait,guard,begin:()=>{waitStart=now();},report:row=>{if(row.reason==="busy")announceLandingReadyV1(landing
-  ⤷ ReadyDirectoryV⟨214…⟩
+⟨…46⟩dge,now,sleep,signal:ports.signal,noWait:request.options.noWait,guard,begin:()=>{waitStart??=now();},report:row=>{if(row.reason==="busy")announceLandingReadyV1(landi
+  ⤷ ngReadyDirectoryV⟨214…⟩
+  const admit=async():Promise<LandResultV1|undefined>=>{
    if(!judged.open){
     const what=landWaitingTextV1(judged,language);
@@ live 180, new 196 @@
    }
    notice(text("progress.admitted",{reason:text(`reason.${judged.reason}` as LandTextKeyV1)}));
-  }
+   return undefined;
+  };
+  if(bound&&!request.options.outage){const queued=await admit();if(queued)return queued;}
   let locks:Awaited<ReturnType<typeof landLockV1>>;
   for(;;){
@@ live 186, new 204 @@
    if(settled)return settled;
    guard();
+   if(bound&&!request.options.outage&&!(await judge()).open){const queued=await admit();if(queued)return queued;continue;}
    notice(text("progress.lock",{areas:[...new Set(changeset.entries.map(entry=>entry.area))].sort().join(", ")}));
    locks=await landLockV1(lockRoot,changeset.entries.map(entry=>entry.area),lane+" land",{now,sleep,signal:ports.signal,notice:(_key,values)=>notice(t⟨37 more…⟩
@@ live 191, new 210 @@
    locks.release();
   }
-  let rollback="",unreadable:readonly LandVerifyProblemV1[]|undefined,mark:LandPublishMarkV1|undefined;
+  let rollback="",unreadable:readonly LandVerifyProblemV1[]|undefined,mark:LandPublishMarkV1|undefined,drifted:LandResultV1["drifted"];
   try{
    if(request.mode==="land"){const late=landBaseProblemsV1(root,changeset,new Map(),true);if(late.length)return done("refused",{reason:problemLines(la⟨18 more…⟩
    guard();
+   if(request.mode==="land"&&memo!==undefined){await landSettleSnapshotV1(memo);drifted=landLateChangesV1(root,memo,changeset,limits);}
    rollback=landRecordRollbackV1(root,changeset,cacheDirectory,now());
    notice(text("progress.apply",{count:changeset.entries.length}));
@@ live 211, new 231 @@
   notice(text("rollback.recorded",{id:rollback}));
   const wave=request.options.wave??request.environment.SEMIO_LAND_WAVE??limits.landings.defaultWave;
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…229⟩fied?.length?" ("+text("landings.not-verified",{files:row.notVerified.join(", ")})+")":"")),heldMilliseconds:locks.heldMilliseconds(),atMs:now()},limits);
+⟨…229⟩fied?.length?" ("+text("landings.not-verified",{files:row.notVerified.join(", ")})+")":"")+(row.omitted?" 
+  ⤷ ("+text("tests.omitted",row.omitted)+")":"")+(row.unplaced?" ("+text("tests.unplaced",row.unplaced)+")":"")),heldMilliseconds:locks.heldMilliseconds(),atMs:now(),...drift
+  ⤷ ed?{note:landTextV1("en","totals.drifted",{count:drifted.count,paths:drifted.paths.join(", ")+(drifted.count>drifted.paths.length?", …":"")})}:{}},limits);
   notice(text("landings.appended",{file}));
   if(deferred.length&&request.mode==="land"){
@@ live 222, new 242 @@
   }
   const unpublished=await landConfirmPublishedV1(root,changeset.entries,mark,ports.signal,notice,language,limits);
-  return done(request.mode==="rollback"?"rolled-back":"landed",{rollback,landings:true,areas:[...locks.areas],...unpublished.length?{unpublished}:{}});
+  return done(request.mode==="rollback"?"rolled-back":"landed",{rollback,landings:true,areas:[...locks.areas],...unpublished.length?{unpublished}:{},...merged.size?{merge
+  ⤷ d:[...merged.values()]}:{},...drifted?{drifted}:{}});
  }catch(error){
-  if(isRepoErrorV1(error)&&(error as {code?:string}).code==="cancelled"){notice(renderRepoErrorV1(error,language));return done("refused",{reason:text("cancelled")});}
+  const cancelledRefusal=isRepoErrorV1(error)&&(error as {code?:string}).code==="cancelled";
+  if(cancelledRefusal||ports.signal?.aborted){notice(cancelledRefusal?renderRepoErrorV1(error as never,language):text("cancelled"));return 
+  ⤷ done("refused",{reason:text("cancelled")});}
   throw error;
  }finally{holding(applied);}
```

### `📚️library/🏗️build/🚉️land/🧭️resolver/🟦️.ts` (5 lines)  · tool file

```diff
@@ live 1, new 1 @@
-import {existsSync,readFileSync,realpathSync,statSync} from "node:fs";
+import {existsSync,realpathSync,statSync} from "node:fs";
 import {basename,dirname,isAbsolute,join,normalize,relative,resolve,sep} from "node:path";
 import {resolveModuleV1} from "../../../../../../../🔨️modules/⚙️runtime/🪶️portable/🧭️resolve/🟦️.ts";
+import {landLiveTextV1} from "../📖️live-read/🟦️.ts";
 
 /** 📄️ Source extensions considered by the landing resolver. */
@@ live 25, new 26 @@
 
 const readJsoncV1=(file:string):Record<string,any>|undefined=>{
- try{return JSON.parse(readFileSync(file,"utf8").replace(/"(?:\\.|[^"\\])*"|\/\/[^\n]*|\/\*[\s\S]*?\*\//gu,part=>part.startsWith('"')?part:"").replace(/,(\s*[}\]])/gu,"$1
-  ⤷ "));}catch{return undefined;}
+ try{return 
+  ⤷ JSON.parse(landLiveTextV1(file).replace(/"(?:\\.|[^"\\])*"|\/\/[^\n]*|\/\*[\s\S]*?\*\//gu,part=>part.startsWith('"')?part:"").replace(/,(\s*[}\]])/gu,"$1"));}catch{return
+  ⤷  undefined;}
 };
 
```

### `📚️library/🏗️build/🚉️land/🧮️test-parts/🟦️.ts`  — new file (32 lines)

```diff
@@ live 1, new 1 @@
+/** 🧮️ Which tests a landing runs and in what portions: every declared one, the nearest affected ones up to the limit of one selection, in parts; the rest is named, never
+  ⤷  silently left out.
+ * @see ../🔬️gates/🟦️.ts @see ../🔁️recheck/🟦️.ts @see ../🎭️stage-run/🟦️.ts */
+import {mkdirSync,writeFileSync} from "node:fs";
+import {join} from "node:path";
+import {readTestFilePolicyV1} from "../../🔬️test-file/🟦️.ts";
+
+/** 🧾️ `run` in order (declared first, then the affected ones nearest first), cut into `parts`; `omitted` are the affected tests above the limit, in the same order. */
+export type LandTestPlanV1=Readonly<{run:readonly string[];parts:readonly (readonly string[])[];omitted:readonly string[]}>;
+
+/** 🚧️ How many affected tests one landing runs: the limit of one affected selection. */
+export const landAffectedLimitV1=():number=>readTestFilePolicyV1().affected.maximumTests;
+
+/** ✂️ The files in parts of at most `size`. */
+export const landTestPartsV1=(files:readonly string[],size:number):readonly (readonly 
+  ⤷ string[])[]=>Object.freeze(Array.from({length:Math.ceil(files.length/size)},(_,at)=>Object.freeze(files.slice(at*size,(at+1)*size))));
+
+/** 🧮️ The plan of one landing: `declared` all of them; of `ranked` (affected tests, nearest first) those not declared, up to `limit`. The gate, the recheck and `repo 
+  ⤷ stage test` all ask here, so a verdict covers exactly what ran. */
+export function landTestPlanV1(declared:readonly string[],ranked:readonly string[],limit:number,size:number):LandTestPlanV1{
+ const own=new Set(declared),affected=ranked.filter(file=>!own.has(file)),run=Object.freeze([...declared,...affected.slice(0,limit)]);
+ return Object.freeze({run,parts:landTestPartsV1(run,size),omitted:Object.freeze(affected.slice(limit))});
+}
+
+/** 🖥️ What of a plan this machine runs when no worker takes it: every declared test, and affected ones only until `size` tests in total. */
+export const landHubTestsV1=(declared:readonly string[],plan:LandTestPlanV1,size:number):ReadonlySet<string>=>new 
+  ⤷ Set([...declared,...plan.run.slice(declared.length,Math.max(declared.length,size))]);
+
+/** 🗒️ Writes the tests a landing did not run below its cache and answers the file; `why` names the list. */
+export function landWriteOmittedV1(cacheDirectory:string,id:string,omitted:readonly string[],why:"limit"|"no-worker"="limit"):string{
+ const file=join(cacheDirectory,"omitted-tests",id+(why==="limit"?"":"-no-worker")+".txt");
+ mkdirSync(join(cacheDirectory,"omitted-tests"),{recursive:true});
+ writeFileSync(file,omitted.join("\n")+"\n");
+ return file;
+}
+
```

### `📚️library/🏗️build/🚉️land/🧯️brake/🟦️.ts`  — new file (16 lines)

```diff
@@ live 1, new 1 @@
+/** 🧯️ The self-reinstall brake where the environment of `repo land` and `repo stage` enters: while the hold `self-reinstall` or `native` is held, every child starts with
+  ⤷  the heal of the installed binary switched off.
+ * @see ../../✋️holds/🟦️.ts `selfReinstallBrakeForRootV1` */
+import {buildHoldRowsForRootV1,selfReinstallBrakeForRootV1,selfReinstallBrakeOwnedV1,selfReinstallBrakeV1} from "../../✋️holds/🟦️.ts";
+
+/** 🧯️ The braked environment and the way back for this process. */
+export type LandBrakeV1=Readonly<{environment:NodeJS.ProcessEnv;release:()=>void}>;
+
+/** 🧯️ Reads the two holds once and returns the environment to hand on; while held it also brakes `process.env` until `release`, for the code that starts children from 
+  ⤷ it. Bun hands a synchronous spawn without `env` the environment the process started with, so a synchronous spawn of `repo` names its `env`. */
+export function landBrakeV1(root:string,environment:NodeJS.ProcessEnv):LandBrakeV1{
+ const native=buildHoldRowsForRootV1(root,["native"])[0]!.held;
+ const braked=native?selfReinstallBrakeV1(true,environment):selfReinstallBrakeForRootV1(root,environment);
+ const owned=selfReinstallBrakeOwnedV1(braked),before=owned.map(name=>[name,process.env[name]] as const);
+ for(const name of owned)process.env[name]=braked[name];
+ return {environment:braked,release:()=>{for(const [name,value] of before)if(value===undefined)delete process.env[name];else process.env[name]=value;}};
+}
+
```

### `📚️library/🏗️build/🚉️land/🧺️batch/🟦️.ts` (40 lines)  · tool file

Also changed here by **3-taken-back-gate** (6 lines of its own change). Its lines start with: `import {basename,dirname,join,resolve} from "node:path";`; `import {landTakenBackGateV1} from "../🕰️taken-back/🟦️.ts";`; `const takesBack=changesets.flatMap(changeset=>changeset.stage.takesBack??[]);`; `return {stage:{version:1,id,...takesBack.length?{takesBack}:{},lane:changesets[0`; `const taken=await (ports.takenBack??landTakenBackGateV1)({root,changeset,stages:`; `if(taken.length){const detail=taken.join("\n");leave(index,id,"stale",detail,bla`

```diff
@@ live 1, new 1 @@
 import {appendFileSync} from "node:fs";
-import {basename,join,resolve} from "node:path";
+import {landLateChangesV1,landSettleSnapshotV1,type LandSnapshotV1} from "../🔁️recheck/🟦️.ts";
+import type {LandMergedV1} from "../🟦️.ts";
+import {basename,dirname,join,resolve} from "node:path";
+import {landTakenBackGateV1} from "../🕰️taken-back/🟦️.ts";
 import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/🚨️error/🟦️.ts";
 import {landAppendLandingV1,landBaseProblemsV1,landCacheDirectoryV1,landCadencePathsV1,landChangesetV1,landLockV1,landRollbackBeforeV1,landVerifyAppli⟨134 more…⟩
@@ live 120, new 123 @@
  }
  const rows=[...entries.values()].filter(entry=>!(entry.op==="delete"&&entry.base===null)&&!(entry.op==="write"&&entry.base===entry.after));
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
- return {stage:{version:1,id,lane:changesets[0]!.stage.lane,title:"",bases:Object.fromEntries(rows.map(entry=>[entry.p⟨212…⟩
+ return {stage:{version:1,id,...takesBack.length?{takesBack}:{},lane:changesets[0]!.stage.lane,title:"",bases:Object.fromEntries(rows.map(entry=>[entry.p⟨212…⟩
+ const takesBack=changesets.flatMap(changeset=>changeset.stage.takesBack??[]);
 }
 
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…301⟩on in both languages) and its bases are settled exactly as a single landing settles them (`--rebase` merges stale files three-way), except that a base on a path 
-  ⤷ that a stage it needs (directly or through others) writes ⟨1174…⟩
-⟨…514⟩rites is compared with that stage's output instead of the live file and, when it differs, `--rebase` merges it against that output: a chain of stages that build on 
-  ⤷ each other is stale only where it tr⟨980…⟩
-⟨…867⟩overlay by `landBatchPlanV1` (every gate of a single landing, on the union of the stages, the test cap scaled by their number). Then the union of the areas is 
-  ⤷ admitted and locked once and each changeset is applied a⟨612…⟩
+⟨…301⟩on in both languages) and its bases are settled exactly as a single landing settles them (stale files are merged three-way unless `--no-rebase`), except that a base
+  ⤷  on a path that a stage it needs (directly or through others) writes ⟨1152…⟩
+⟨…528⟩rites is compared with that stage's output instead of the live file and, when it differs, merged against that output: a chain of stages that build on each other is 
+  ⤷ stale only where it tr⟨972…⟩
+⟨…867⟩overlay by `landBatchPlanV1` (every gate of a single landing, on the union of the stages, every declared test of each). Then the union of the areas is admitted and 
+  ⤷ locked once and each changeset is applied a⟨612…⟩
  * @see ../🧭️flow/🟦️.ts one landing */
 export async function landBatchV1(root:string,request:LandBatchRequestV1,ports:LandFlowPortsV1={},limits:LandPolicyV1=readLandPolicyV1()):Promise<Land⟨15 more…⟩
@@ live 147, new 151 @@
   }
  }
+ const mergedOf=new Map<number,readonly LandMergedV1[]>(),snapshots=new Map<string,LandSnapshotV1>();
  const chain=landChainOrderV1(ids,read.map(row=>typeof row==="string"?[]:row.stage.after??[])),rank=new Map(chain.order.map((index,position)=>[index,p⟨40 more…⟩
  for(const index of [...chain.order,...chain.cyclic]){
@@ live 159, new 164 @@
   const held=new Map<string,Uint8Array|null>();
   for(const entry of loaded.entries)if(touched.has(entry.path))held.set(entry.path,written.get(entry.path) as Uint8Array|null);
-  const settled=landSettleBasesV1(root,directory,loaded,options.rebase,ports.merge??landMergeGitV1,notice,language,held),changeset=settled.changeset;
-  if(settled.problems.length){const 
-  ⤷ detail=landProblemLinesV1(settled.problems,language).join("\n");leave(index,id,"stale",detail,blank(id,"refused",detail,changeset));continue;}
+  const settled=landSettleBasesV1(root,directory,loaded,options.rebase,ports.merge??landMergeGitV1,notice,language,held,{asked:options.resolveAddedLines,keep:join(cacheDi
+  ⤷ rectory,"conflicts"),records:cacheDirectory,limits}),changeset=settled.changeset;
+  mergedOf.set(index,settled.merged);
+  if(settled.problems.length){const detail=landProblemLinesV1(settled.problems,language).join("\n"),conflicts=settled.problems.flatMap(problem=>problem.texts?[{path:probl
+  ⤷ em.path,...problem.texts}]:[]);leave(index,id,"stale",detail,{...blank(id,"refused",detail,changeset),...conflicts.length?{conflicts}:{}});continue;}
+  const taken=await (ports.takenBack??landTakenBackGateV1)({root,changeset,stages:dirname(resolve(directory)),cacheDirectory,now:now(),language,notice,limits});
+  if(taken.length){const detail=taken.join("\n");leave(index,id,"stale",detail,blank(id,"refused",detail,changeset));continue;}
   if(candidates.length>=limits.cadence.batch.maximumChangesets){leave(index,id,"limit",undefined,blank(id,"refused",text("batch.left.limit"),changeset⟨13 more…⟩
   for(const entry of changeset.entries){written.set(entry.path,changeset.bytes.get(entry.path)??null);touched.set(entry.path,new Set([...touched.get(e⟨25 more…⟩
   const row={index,changeset,after:needs,ancestors};candidates.push(row);byIndex.set(index,row);
  }
+ const judgeAdmission=async():Promise<LandVerdictV1>=>{const 
+  ⤷ at=now();verdict=landAdmitV1({paths,nowMs:at,beginMs:begin,waitedMs:waitStart===undefined?0:at-waitStart,offsetMinutes:-new 
+  ⤷ Date(at).getTimezoneOffset(),running:paths.closure.length?await (ports.running??(()=>landRunningReadsV1(root)))():[]},limits);return verdict;};
+ paths=landCadencePathsV1(candidates.flatMap(row=>row.changeset.entries.map(entry=>entry.path)),limits);
+ if(!(options.outage||options.dryRun||options.hold)&&paths.closure.length&&(await judgeAdmission()).reason==="busy")waitStart=now();
+ verdict=undefined;
  const stages=candidates.map((row,position)=>({key:String(row.index),after:row.after.flatMap(name=>candidates.slice(0,position).filter(other=>other.ch⟨61 more…⟩
- const repeated=ports.repeated??new Set<string>(),judged=new 
-  ⤷ Map<string,LandResultV1>(),scaled={...limits,gates:{...limits.gates,maximumTests:limits.gates.maximumTests*Math.max(1,candidates.length)}} as 
-  ⤷ LandPolicyV1,total=limits.cadence.batch.maximumRuns;
+ const repeated=ports.repeated??new Set<string>(),judged=new Map<string,LandResultV1>(),total=limits.cadence.batch.maximumRuns;
  const judge=async(keys:readonly string[]):Promise<LandPlanVerdictV1>=>{
   const members=keys.map(key=>byIndex.get(Number(key))!),id=members.map(row=>row.changeset.stage.id).join("+");
   notice(text("batch.run",{count:members.length,run:runs.length+1,maximum:total,ids:id.length>120?id.slice(0,117)+"...":id}));
-  const result=await landRunV1(root,{...request.template,options:{...options,rebase:false},mode:"check",changeset:landChainUnionV1(members.map(row=>row.changeset),id)},{.
-  ⤷ ..ports,failFast:true,repeated},scaled);
+  const result=await landRunV1(root,{...request.template,options:{...options,rebase:false},mode:"check",changeset:landChainUnionV1(members.map(row=>row.changeset),id)},{.
+  ⤷ ..ports,failFast:true,repeated,stages:members.length,snapshot:found=>{snapshots.set(keys.join("\n"),found);}},limits);
   guard();
   judged.set(keys.join("\n"),result);
@@ live 201, new 213 @@
   return done(status);
  }
- const judgeAdmission=async():Promise<LandVerdictV1>=>{const 
-  ⤷ at=now();verdict=landAdmitV1({paths,nowMs:at,beginMs:begin,waitedMs:waitStart===undefined?0:at-waitStart,offsetMinutes:-new 
-  ⤷ Date(at).getTimezoneOffset(),running:paths.closure.length?await (ports.running??(()=>landRunningReadsV1(root)))():[]},limits);return verdict;};
  if(!options.outage&&paths.closure.length+paths.fixed.length>0){
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…54⟩geAdmission,now,sleep,signal:ports.signal,noWait:options.noWait,guard,begin:()=>{waitStart=now();},report:row=>notice(text("progress.admission-waiting",{what:landWai
-  ⤷ tingTextV1(row,⟨72…⟩
+⟨…54⟩geAdmission,now,sleep,signal:ports.signal,noWait:options.noWait,guard,begin:()=>{waitStart??=now();},report:row=>notice(text("progress.admission-waiting",{what:landW
+  ⤷ aitingTextV1(row,⟨72…⟩
   if(!admitted.open){
    const what=landWaitingTextV1(admitted,language);
@@ live 216, new 227 @@
  const locks=await landLockV1(lockRoot,accepted.flatMap(row=>row.changeset.entries.map(entry=>entry.area)),lane+" land batch",{now,sleep,signal:ports.⟨74 more…⟩
  const applied:{index:number;rollback:string;changeset:LandChangesetV1}[]=[];
+ let drifted:LandResultV1["drifted"];
  let failure:string|undefined;
  const mark=await landPublishMarkV1(root);
@@ live 230, new 242 @@
   });
   guard();
+  const seen=snapshots.get(plan.kept.join("\n"));
+  if(seen!==undefined&&ready.length){await landSettleSnapshotV1(seen);drifted=landLateChangesV1(root,seen,landChainUnionV1(ready.map(row=>row.changeset),id),limits);}
   for(const row of ready){
    const rollback=landRecordRollbackV1(root,row.changeset,cacheDirectory,now());
@@ live 257, new 271 @@
  const wave=options.wave??request.template.environment.SEMIO_LAND_WAVE??limits.landings.defaultWave;
  for(const row of applied){
-  landAppendLandingV1(root,wave,row.changeset,{rollback:row.rollback,areas:locks.areas,gates:["batch"],heldMilliseconds:locks.heldMilliseconds(),atMs:now()},limits);
-  rows[row.index]={...rows[row.index]!,status:"landed",mode:"land",rollback:row.rollback,landings:true,areas:[...locks.areas]};
+  landAppendLandingV1(root,wave,row.changeset,{rollback:row.rollback,areas:locks.areas,gates:["batch"],heldMilliseconds:locks.heldMilliseconds(),atMs:now(),...drifted?{no
+  ⤷ te:landTextV1("en","totals.drifted",{count:drifted.count,paths:drifted.paths.join(", ")+(drifted.count>drifted.paths.length?", …":"")})}:{}},limits);
+  rows[row.index]={...rows[row.index]!,status:"landed",mode:"land",rollback:row.rollback,landings:true,areas:[...locks.areas],...mergedOf.get(row.index)?.length?{merged:m
+  ⤷ ergedOf.get(row.index)!}:{},...drifted?{drifted}:{}};
  }
  const unpublished=new Set(await landConfirmPublishedV1(root,applied.flatMap(row=>row.changeset.entries),mark,ports.signal,notice,language,limits));
```

### `📚️library/🏗️build/🚉️land/🩺️live-gaps/🟦️.ts`  — new file (182 lines)

```diff
@@ live 1, new 1 @@
+/** 🩺️ Three quick checks of the live tree before a landing builds its overlay: the repo tools, the relative imports of the libraries and the manifests the Cargo 
+  ⤷ workspaces name. A gap the changeset does not close ends the landing at once.
+ * @see ../🧭️flow/🟦️.ts @see ../../../../🤝️shared-worktree/🧩️change-group/🧰️tool-check/🏃️run/🟦️.ts `runToolCheckV1` */
+import {existsSync,mkdirSync,readdirSync,statSync,writeFileSync} from "node:fs";
+import {dirname,join,posix,relative,resolve,sep} from "node:path";
+import {bindCatalogV1,textV1,type TextValuesV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
+import {runtimeParseTomlV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
+import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
+import type {ToolRunV1} from "../../../../🤝️shared-worktree/🧩️change-group/🧰️tool-check/🏃️run/🟦️.ts";
+import {rustReadManifestV1} from "../../🦀️rust-change/🧭️ownership/🟦️.ts";
+import rust from "../../🦀️rust-change/🔣️.json" with {type:"json"};
+import {readTestFilePolicyV1} from "../../🔬️test-file/🟦️.ts";
+import {affectedClosureV1,affectedDeclaredTestV1,affectedGraphV1} from "../../🔬️test-file/🎯️affected/🟦️.ts";
+import {typecheckCacheDirectoryV1} from "../../🔬️typecheck/🟦️.ts";
+import {LAND_TOOLS_ROOT_V1} from "../🔬️gates/🧰️tool-check/🟦️.ts";
+import {landResolveSpecifierV1} from "../🧭️resolver/🟦️.ts";
+import {landLiveBytesV1,landLiveTextV1} from "../📖️live-read/🟦️.ts";
+import {landSpecifiersV1} from "../🔭️scan/🟦️.ts";
+import type {LandChangesetV1} from "../🟦️.ts";
+import policy from "./🔣️.json" with {type:"json"};
+import texts from "./📖️texts/🔣️.json" with {type:"json"};
+
+/** 📏️ What the checks look at. @see ./🧬️schema/🔣️.json */
+export type LandLiveGapsPolicyV1=Readonly<typeof policy>;
+/** 🕳️ One gap of the live tree: who names it, what is missing, and for an import the specifier as written; `line` replaces the standard sentence. */
+export type LandGapV1=Readonly<{kind:"tool"|"import"|"manifest";file:string;target:string;specifier?:string;line?:string}>;
+/** 🔌️ One run of the tool check. */
+export type LandGapToolPortV1=(run:ToolRunV1)=>Promise<Readonly<{findings:readonly Readonly<{kind:string;path:string;line:number;target:string|null;reason:string}>[]}>>;
+type LanguageV1="en"|"de";
+
+const CATALOG=bindCatalogV1("land-live-gaps",texts);
+const say=(language:LanguageV1,key:keyof typeof texts.messages,values:TextValuesV1={}):string=>textV1(CATALOG.catalog,key,language,values);
+const stem=(path:string):string=>path.replace(/(?:\.d\.[mc]?ts|\.[mc]?[jt]sx?)$/u,"");
+
+/** 📥️ The imports without a target: `blocking` ones sit in a source that came or changed within `changedWithinHours` (by change time, since a replicated file keeps its 
+  ⤷ old modification time) or in one the changeset runs into, `older` ones elsewhere. */
+export type LandImportReportV1=Readonly<{blocking:readonly LandGapV1[];older:readonly LandGapV1[];files:number;checked:number}>;
+
+/** 📥️ Looks for relative imports of the live tree that resolve to nothing (one the stage itself introduces is the dangling-imports gate's to judge). Candidates come from
+  ⤷  the import index of `affectedGraphV1` (only changed sources are read again) and from the recently changed sources; each is confirmed on the live bytes. The changeset 
+  ⤷ runs into what its files, the tests they select and everything those import reach. */
+export async function landImportGapsV1(input:Readonly<{root:string;changeset:Pick<LandChangesetV1,"entries"|"bytes">;rules?:LandLiveGapsPolicyV1["imports"];cache?:string;
+  ⤷ signal?:AbortSignal;now?:number}>):Promise<LandImportReportV1>{
+ const {root,changeset,signal}=input,rules=input.rules??policy.imports,since=(input.now??Date.now())-rules.changedWithinHours*3_600_000,skipped=new Set(rules.skipped);
+ const source=(file:string):boolean=>rules.extensions.some(extension=>file.endsWith(extension))&&!file.endsWith(".d.ts")&&!file.split("/").some(part=>skipped.has(part));
+ const operations=new Map(changeset.entries.map(entry=>[entry.path,entry.op]));
+ const textOf=(file:string):string|undefined=>{if(operations.get(file)==="delete")return undefined;const staged=changeset.bytes.get(file);if(staged!==undefined)return 
+  ⤷ Buffer.from(staged).toString("utf8");try{return landLiveTextV1(join(root,file));}catch{return undefined;}};
+ const specifiersOf=(file:string):readonly string[]=>{const text=textOf(file);return text===undefined?[]:landSpecifiersV1(text);};
+ const liveSpecifiersOf=(file:string):ReadonlySet<string>=>{try{return new Set(landSpecifiersV1(landLiveTextV1(join(root,file))));}catch{return new Set();}};
+ let steps=0;const pause=async():Promise<void>=>{if(++steps%200===0){await new Promise(setImmediate);signal?.throwIfAborted();}};
+ const recent=new Set<string>(),pending=[...rules.roots];let files=0;
+ while(pending.length>0){
+  const directory=pending.pop()!;
+  let rows;try{rows=readdirSync(join(root,directory),{withFileTypes:true});}catch{continue;}
+  for(const row of rows){
+   const file=directory+"/"+row.name;
+   if(row.isDirectory()){if(!skipped.has(row.name))pending.push(file);continue;}
+   if(!row.isFile()||!source(file))continue;
+   files++;await pause();
+   try{if(statSync(join(root,file)).ctimeMs>=since)recent.add(file);}catch{}
+  }
+ }
+ const testing=readTestFilePolicyV1(),affected=testing.affected,cache=input.cache??typecheckCacheDirectoryV1(resolve(root));
+ const graphs=[affected,{...affected,scanRoots:rules.beside.roots,skipDirectories:[...affected.skipDirectories,...rules.beside.skipped],indexFile:rules.beside.indexFile}]
+  ⤷ .map(scan=>{signal?.throwIfAborted();return affectedGraphV1(root,scan,[...testing.extensions],cache,landLiveTextV1);});
+ const candidates=new Set<string>();
+ for(const graph of graphs)for(const [key,importers] of graph.importers){
+  if(graph.files.has(key)||graph.files.has(key+"/index")||["",".ts",".tsx",".mts",".mjs",".js",".json",".d.ts",".d.mts"].some(suffix=>existsSync(join(root,key+suffix))))c
+  ⤷ ontinue;
+  for(const importer of importers)if(source(importer))candidates.add(importer);
+ }
+ const reached=new Set<string>(),queue=changeset.entries.map(entry=>entry.path);
+ for(const entry of changeset.entries)for(const graph of graphs){
+  queue.push(...(await affectedClosureV1(graph,entry.path,affected.maximumDepth)).tests);
+  const beside=affectedDeclaredTestV1(graph,entry.path,affected);
+  if(beside!==undefined)queue.push(beside);
+ }
+ while(queue.length>0){
+  const file=queue.pop()!;
+  if(reached.has(file)||!source(file))continue;
+  reached.add(file);await pause();
+  for(const specifier of specifiersOf(file)){
+   const found=landResolveSpecifierV1(dirname(join(root,file)),specifier);
+   if(found!==undefined)queue.push(relative(root,found).split(sep).join("/"));
+  }
+ }
+ const blocking:LandGapV1[]=[],older:LandGapV1[]=[],scanned=new Set([...recent,...candidates,...reached]);
+ for(const file of scanned){
+  await pause();
+  const live=liveSpecifiersOf(file);
+  for(const specifier of specifiersOf(file))if(live.has(specifier)&&landResolveSpecifierV1(dirname(join(root,file)),specifier)===undefined)(recent.has(file)||reached.has(
+  ⤷ file)?blocking:older).push({kind:"import",file,specifier,target:posix.join(posix.dirname(file),specifier.split(/[?#]/u,1)[0]!)});
+ }
+ signal?.throwIfAborted();
+ const ordered=(gaps:LandGapV1[]):LandGapV1[]=>gaps.sort((left,right)=>(left.file+left.target<right.file+right.target?-1:1));
+ return {blocking:ordered(blocking),older:ordered(older),files,checked:scanned.size};
+}
+
+/** 🔗️ The manifests one manifest names: workspace members, path dependencies (also shared and patched ones). A member pattern stays a pattern; an unreadable manifest 
+  ⤷ throws. */
+export function landManifestReferencesV1(manifest:string,text:string):readonly string[]{
+ const document=runtimeParseTomlV1(text) as Record<string,any>,directory=posix.dirname(manifest),paths:string[]=[...document.workspace?.members??[]];
+ for(const tables of [document.workspace?.dependencies,...Object.values(document.patch??{})])for(const row of Object.values((tables??{}) as 
+  ⤷ Record<string,{path?:unknown}>))if(typeof row?.path==="string")paths.push(row.path);
+ for(const row of rustReadManifestV1(text).dependencies)if(row.path!==undefined)paths.push(row.path);
+ return [...new Set(paths.map(path=>posix.join(directory,path,rust.manifestName??"Cargo.toml")))];
+}
+
+/** 📦️ Follows the root workspaces and lists every manifest that is named and not on the tree, with the manifest that names it. `listed` is asked only for a member 
+  ⤷ pattern. */
+export async function landManifestGapsV1(root:string,listed:()=>Promise<readonly 
+  ⤷ string[]>,rules:LandLiveGapsPolicyV1["manifests"]=policy.manifests,signal?:AbortSignal):Promise<readonly LandGapV1[]>{
+ const gaps:LandGapV1[]=[],seen=new Set<string>(),pending=rules.roots.filter(path=>existsSync(join(root,path)));
+ while(pending.length>0){
+  signal?.throwIfAborted();
+  const manifest=pending.pop()!;
+  if(seen.has(manifest))continue;
+  seen.add(manifest);
+  for(const named of landManifestReferencesV1(manifest,landLiveTextV1(join(root,manifest)))){
+   if(named.includes("*")){const pattern=new Bun.Glob(named);pending.push(...(await listed()).filter(path=>pattern.match(path)));}
+   else if(existsSync(join(root,named)))pending.push(named);
+   else gaps.push({kind:"manifest",file:manifest,target:named});
+  }
+ }
+ return gaps.sort((left,right)=>(left.file+left.target<right.file+right.target?-1:1));
+}
+
+/** 🩹️ Whether the changeset closes a gap: it deletes who names it, writes what is missing, or rewrites the namer so that it no longer names it. */
+export function landGapClosedV1(gap:LandGapV1,entries:LandChangesetV1["entries"],bytes:LandChangesetV1["bytes"]):boolean{
+ if(entries.some(entry=>entry.op==="delete"&&entry.path===gap.file))return true;
+ if(gap.kind==="tool")return false;
+ const written=entries.filter(entry=>entry.op==="write").map(entry=>entry.path);
+ if(written.some(path=>path===gap.target||gap.kind==="import"&&(stem(path)===stem(gap.target)||stem(path)===gap.target+"/index"||path===gap.target+".json")))return true;
+ const own=bytes.get(gap.file);
+ if(own===undefined)return false;
+ const text=Buffer.from(own).toString("utf8");
+ try{return gap.kind==="import"?!landSpecifiersV1(text).includes(gap.specifier!):!landManifestReferencesV1(gap.file,text).includes(gap.target);}catch{return false;}
+}
+
+/** 🧰️ The findings of the tool check on the live tree that the tree with the changeset on top still has. */
+export async function 
+  ⤷ landToolGapsV1(input:Readonly<{root:string;language:LanguageV1;changeset:LandChangesetV1;signal?:AbortSignal}>,port:LandGapToolPortV1):Promise<readonly LandGapV1[]>{
+ const {root,language,changeset,signal}=input,run={root,language,live:true,...signal?{signal}:{}},live={read:(path:string):Uint8Array|undefined=>{try{return 
+  ⤷ landLiveBytesV1(join(root,path));}catch{return undefined;}}},found=(await port({...run,view:live})).findings;
+ if(found.length===0)return [];
+ const operations=new Map(changeset.entries.map(entry=>[entry.path,entry.op])),view={read:(path:string):Uint8Array|undefined=>operations.get(path)==="delete"?undefined:ch
+  ⤷ angeset.bytes.get(path)??live.read(path)};
+ const left=new Set((await port({...run,view})).findings.map(row=>[row.kind,row.path,row.target??""].join("\0")));
+ return found.map(row=>({kind:"tool" as const,file:row.path,target:row.target??"-",line:row.path+":"+row.line+" ("+row.kind+") "+(row.target??"-")+": 
+  ⤷ "+row.reason,...left.has([row.kind,row.path,row.target??""].join("\0"))?{}:{specifier:"closed"}}));
+}
+
+/** 🎛️ The checks and their seams; tests replace them. */
+export type LandLiveGapsPortsV1=Readonly<{tool?:LandGapToolPortV1;rules?:LandLiveGapsPolicyV1;now?:()=>number}>;
+
+/** 🚦️ Runs the three checks of the live tree beside each other, says for each what it found and how long it took (a check that cannot run says so and never passes), and 
+  ⤷ returns the lines that end the landing: every gap the changeset does not close. A checkout without the repo tools has nothing to check. */
+export async function landLiveGapsV1(input:Readonly<{root:string;changeset:LandChangesetV1;environment:NodeJS.ProcessEnv;language:LanguageV1;notice:(line:string)=>void;si
+  ⤷ gnal?:AbortSignal;log?:string}>,ports:LandLiveGapsPortsV1={}):Promise<readonly string[]>{
+ const {root,changeset,language,notice,signal}=input,rules=ports.rules??policy,now=ports.now??Date.now;
+ if(!existsSync(join(root,LAND_TOOLS_ROOT_V1)))return [];
+ const listed=async():Promise<readonly string[]>=>{
+  const [{rustManifestIndexV1},{connectChangeJournalV1},{RESIDENT_EXCLUDES_V1}]=await 
+  ⤷ Promise.all([import("../../🦀️rust-change/🗂️manifests/🟦️.ts"),import("../../🏡️resident/📜️journal/🟦️.ts"),import("../../🏡️resident/⌨️command/🟨️.mjs")]);
+  return (await rustManifestIndexV1({root,file:machinePathV1(root,".cache","land","cargo-manifests.json"),journal:connectChangeJournalV1(root,input.environment),coverage:
+  ⤷ RESIDENT_EXCLUDES_V1,...signal?{signal}:{}})).manifests;
+ };
+ let older:readonly LandGapV1[]=[];
+ const checks:readonly Readonly<{id:"tool"|"imports"|"manifests";run:(bound:AbortSignal)=>Promise<readonly LandGapV1[]>}>[]=[
+  {id:"tool",run:async bound=>landToolGapsV1({root,language,changeset,signal:bound},ports.tool??(async run=>(await 
+  ⤷ import("../../../../🤝️shared-worktree/🧩️change-group/🧰️tool-check/🏃️run/🟦️.ts")).runToolCheckV1(run)))},
+  {id:"imports",run:async bound=>{const report=await landImportGapsV1({root,changeset,rules:rules.imports,signal:bound,now:now()});older=report.older;return 
+  ⤷ report.blocking;}},
+  {id:"manifests",run:bound=>landManifestGapsV1(root,listed,rules.manifests,bound)}
+ ];
+ const found=await Promise.all(checks.map(async check=>{
+  const begin=now(),name=say(language,`check.${check.id}`),seconds=()=>Math.round((now()-begin)/100)/10,limit=AbortSignal.timeout(rules.deadlineMilliseconds),bound=signal
+  ⤷ ===undefined?limit:AbortSignal.any([signal,limit]);
+  const speaking=setInterval(()=>notice(say(language,"running",{check:name,seconds:seconds()})),rules.progressMilliseconds);
+  try{
+   const gaps=await Promise.race([check.run(bound),new Promise<never>((_accept,refuse)=>bound.addEventListener("abort",()=>refuse(bound.reason),{once:true}))]);
+   notice(say(language,gaps.length?"gaps":"passed",{check:name,count:gaps.length,seconds:seconds()}));
+   return gaps;
+  }catch(error){
+   signal?.throwIfAborted();
+   notice(say(language,"not-run",{check:name,seconds:seconds(),reason:String((error as Error)?.message??error).slice(0,200)}));
+   return [];
+  }finally{clearInterval(speaking);}
+ }));
+ const unjudged=older.filter(gap=>!landGapClosedV1(gap,changeset.entries,changeset.bytes)),named=(gap:LandGapV1)=>gap.file+" -> "+gap.specifier;
+ if(unjudged.length>0){
+  let log=input.log??"-";
+  if(input.log!==undefined)try{mkdirSync(dirname(input.log),{recursive:true});writeFileSync(input.log,unjudged.map(named).join("\n")+"\n");}catch(error){log=String((error
+  ⤷  as Error).message);}
+  notice(say(language,"older",{count:unjudged.length,names:unjudged.slice(0,rules.imports.named).map(named).join("; "),log}));
+ }
+ const open:string[]=[];
+ for(const gap of found.flat()){
+  const line=gap.line??say(language,"missing",{file:gap.file,target:gap.target});
+  if(gap.kind==="tool"&&gap.specifier==="closed"||landGapClosedV1(gap,changeset.entries,changeset.bytes))notice(say(language,"closed",{gap:line}));
+  else open.push(line);
+ }
+ for(const line of open)notice(line);
+ return open.length===0?[]:[...open,say(language,"ended",{count:open.length})];
+}
+
```

### `📚️library/🏗️build/🚉️land/🪞️shadow/📜️script.ts` (5 lines)  · tool file

```diff
@@ live 1, new 1 @@
 /** 🪞️ Runs the checks a landing kept, on workers, and records the comparison: `bun <this> <record.json> <cache-directory>` from the checkout root. */
-import {readFileSync} from "node:fs";
+import {} from "node:fs";
 import {readLandPolicyV1} from "../🟦️.ts";
 import {landShadowRunsV1,landShadowSettleV1,landShadowVerdictV1,type LandShadowRecordV1,type LandShadowRowV1} from "./🟦️.ts";
+import {landLiveTextV1} from "../📖️live-read/🟦️.ts";
 
-const [path,cacheDirectory]=process.argv.slice(2),record=JSON.parse(readFileSync(path!,"utf8")) as LandShadowRecordV1,rows:LandShadowRowV1[]=[];
+const [path,cacheDirectory]=process.argv.slice(2),record=JSON.parse(landLiveTextV1(path!)) as LandShadowRecordV1,rows:LandShadowRowV1[]=[];
 for(const run of landShadowRunsV1(record,readLandPolicyV1().gates.suiteLaw.tests)){
  const child=Bun.spawn(["repo",...run.args],{stdout:"pipe",stderr:"pipe"}),[out,problems,code]=await Promise.all([new Response(child.stdout).text(),ne⟨47 more…⟩
```

### `📚️library/🏗️build/🚉️land/🪟️overlay/🎰️slots/🟦️.ts` (69 lines)  · tool file

```diff
@@ live 1, new 1 @@
-import {existsSync,mkdirSync,readFileSync,readdirSync,rmSync,rmdirSync,statSync,writeFileSync} from "node:fs";
+import {randomBytes} from "node:crypto";
+import {existsSync,mkdirSync,readdirSync,renameSync,rmSync,rmdirSync,statSync,writeFileSync} from "node:fs";
 import {nativeStatfsSyncV1} from "../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
 import {totalmem} from "node:os";
@@ live 9, new 10 @@
 import {landOverlayMarkerV1} from "../🟦️.ts";
 import {refuseLandV1} from "../../📖️texts/🟦️.ts";
+import {landLiveTextV1} from "../../📖️live-read/🟦️.ts";
 
 /** 🎰️ The pool of warm overlays: at most `count` of them (the host lowers it, never below `minimum`), what one more costs the host, the share of memo⟨77 more…⟩
@@ live 58, new 60 @@
 }
 
+/** 🔍️ Whether the lock folder of a slot is held: its pid names a holder, or it is so young that the pid is not written yet; a lock nobody holds is removed. */
+function landSlotHeldV1(lock:string,holds:(pid:number)=>boolean):boolean{
+ if(!existsSync(lock))return false;
+ let pid=0;try{pid=Number(landLiveTextV1(join(lock,"pid")));}catch{}
+ if(pid===0&&Date.now()-statSync(lock).mtimeMs<10000||pid>0&&holds(pid))return true;
+ rmSync(lock,{recursive:true,force:true});
+ return false;
+}
+
 /** 🔒️ Tries to take one slot of the pool below `base` for this process: a slot whose lock names a live process of another run is busy, one left by a ⟨206 more…⟩
  * @see ../🧭️flow/🟦️.ts the landing that takes it */
@@ live 66, new 77 @@
  for(let attempt=0;attempt<size*2+2;attempt++){
   const states=landOverlaySlotNamesV1(limits,size).map(name=>{
-   const lock=join(base,name+".lock");let busy=held.has(name);
-   if(!busy&&existsSync(lock)){
-    let pid=0;try{pid=Number(readFileSync(join(lock,"pid"),"utf8"));}catch{}
-    const fresh=pid===0&&Date.now()-statSync(lock).mtimeMs<10000;
-    if(fresh||(pid>0&&pid!==self&&isAlive(pid)))busy=true;else rmSync(lock,{recursive:true,force:true});
-   }
+   const lock=join(base,name+".lock"),busy=held.has(name)||landSlotHeldV1(lock,pid=>pid!==self&&isAlive(pid));
    return {name,busy,warm:existsSync(join(base,name,landOverlayMarkerV1))};
   }),name=landPickOverlaySlotV1(states);
@@ live 107, new 113 @@
   let files:string[];
   try{files=readdirSync(directory);}catch(error){if((error as NodeJS.ErrnoException).code!=="ENOENT")throw error;draw();files=readdirSync(directory);}
-  for(const file of files){let pid=0;try{pid=Number(readFileSync(join(directory,file),"utf8"));}catch{}rows.push({name:file,pid});}
+  for(const file of files){let pid=0;try{pid=Number(landLiveTextV1(join(directory,file)));}catch{}rows.push({name:file,pid});}
   const live=landQueueLiveV1(rows,pid=>pid>0&&(pid===self||isAlive(pid)));
   for(const row of rows)if(!live.includes(row.name))rmSync(join(directory,row.name),{force:true});
@@ live 124, new 130 @@
 }
 
+/** 🚫️ Why a warm slot is not retired: it does not exist, a run holds it, a run waits for a slot, it is the only finished one, it was used most recently, or the caller 
+  ⤷ said no. */
+export type LandOverlayRetireRefusalV1="missing"|"in-use"|"queued"|"last-finished"|"last-used"|"declined";
+/** 🗄️ What retiring a slot answers: the path it was renamed to, or why nothing changed. */
+export type LandOverlayRetiredV1=Readonly<{retired:true;path:string}|{retired:false;reason:LandOverlayRetireRefusalV1}>;
+/** 🔌️ The seams of a retirement; `looked` runs between the look at the slot and its lock. */
+export type LandOverlayRetirePortsV1=Readonly<{alive?:(pid:number)=>boolean;pid?:number;rename?:(from:string,to:string)=>void;looked?:()=>Promise<void>}>;
+/** 🔎️ The facts a retirement is decided from, read while the lock is held. */
+export type LandOverlayRetireFactsV1=Readonly<{exists:boolean;busy:boolean;queued:boolean;finished:boolean;otherFinished:boolean;lastUsed:boolean}>;
+
+/** ⚖️ The first reason that refuses a retirement, nothing when none does.
+ * @see ./🧪️tests/🐍️slot-retire.py the Python oracle */
+export function landRetireDecisionV1(facts:LandOverlayRetireFactsV1):LandOverlayRetireRefusalV1|undefined{
+ if(!facts.exists)return "missing";
+ if(facts.busy)return "in-use";
+ if(facts.queued)return "queued";
+ if(facts.finished&&!facts.otherFinished)return "last-finished";
+ return facts.lastUsed?"last-used":undefined;
+}
+
+const usedAtV1=(overlay:string):number=>(statSync(overlay+".sync.json",{throwIfNoEntry:false})??statSync(overlay,{throwIfNoEntry:false}))?.mtimeMs??0;
+
+/** 🗄️ Retires exactly the warm slot `name` below `base`: takes its lock, refuses with a reason (`landRetireDecisionV1`, then `confirm`, asked while the lock is held), 
+  ⤷ else renames the overlay and what lies beside it (`.real`, `.sync.json`, `.packages.json`) to `trash-<name>-<6 hex>` and frees the lock. All or nothing: a failed rename 
+  ⤷ undoes the earlier ones and throws. Nothing is ever deleted. A slot was used most recently when no other slot's sync record (else folder) is newer. */
+export async function landRetireOverlaySlotV1(base:string,name:string,confirm:(overlay:string)=>boolean|Promise<boolean>,ports:LandOverlayRetirePortsV1={},limits:LandOver
+  ⤷ laySlotPolicyV1=readLandOverlaySlotPolicyV1()):Promise<LandOverlayRetiredV1>{
+ const 
+  ⤷ isAlive=ports.alive??alive,self=ports.pid??process.pid,rename=ports.rename??renameSync,names=landOverlaySlotNamesV1(limits),overlay=join(base,name),lock=overlay+".lock";
+ const refused=(reason:LandOverlayRetireRefusalV1):LandOverlayRetiredV1=>Object.freeze({retired:false,reason});
+ if(!names.includes(name)||!existsSync(overlay))return refused("missing");
+ await ports.looked?.();
+ if(landSlotHeldV1(lock,isAlive))return refused("in-use");
+ try{mkdirSync(lock);}catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;return refused("in-use");}
+ try{
+  writeFileSync(join(lock,"pid"),String(self));
+  const others=names.filter(other=>other!==name&&existsSync(join(base,other))),queue=resolve(base)+"."+limits.queue.directory;
+  const queued=existsSync(queue)&&readdirSync(queue).some(ticket=>{let pid=0;try{pid=Number(landLiveTextV1(join(queue,ticket)));}catch{}return pid>0&&isAlive(pid);});
+  const reason=landRetireDecisionV1({exists:existsSync(overlay),busy:false,queued,finished:existsSync(join(overlay,landOverlayMarkerV1)),otherFinished:others.some(other=>
+  ⤷ existsSync(join(base,other,landOverlayMarkerV1))),lastUsed:others.every(other=>usedAtV1(join(base,other))<=usedAtV1(overlay))});
+  if(reason!==undefined)return refused(reason);
+  if(!await confirm(overlay))return refused("declined");
+  const path=join(base,"trash-"+name+"-"+randomBytes(3).toString("hex")),moved:string[]=[];
+  try{
+   for(const suffix of ["",".real",".sync.json",".sync.json.why",".packages.json"])if(existsSync(overlay+suffix)){rename(overlay+suffix,path+suffix);moved.push(suffix);}
+  }catch(error){
+   for(const suffix of moved.reverse())renameSync(path+suffix,overlay+suffix);
+   throw error;
+  }
+  return Object.freeze({retired:true,path});
+ }finally{rmSync(lock,{recursive:true,force:true});}
+}
+
```

### `📚️library/🏗️build/🚉️land/🪟️overlay/🔄️refresh/🟦️.ts` (52 lines)  · tool file

```diff
@@ live 1, new 1 @@
-import {existsSync,lstatSync,readdirSync,rmSync,statSync,writeFileSync,type Dirent} from "node:fs";
-import {basename,join} from "node:path";
+import {randomBytes} from "node:crypto";
+import {existsSync,lstatSync,mkdirSync,readdirSync,renameSync,rmSync,statSync,writeFileSync,type Dirent} from "node:fs";
+import {basename,dirname,join} from "node:path";
+import {cloneTreeV1} from "../../🎭️stage-run/🐑️clone/🟦️.ts";
+import type {ChangeRowV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🟦️.ts";
 import {STAGE_SYNC_POLICY_V1,readStageSyncManifestV1,stageBreatheV1,stageKeepSyncManifestV1,stagePlanSyncV1,stageSyncPaceV1,stageSyncRowsV1,stageSyncT⟨126 more…⟩
-import {landBuildOverlayV1,landOverlayMarkerV1,landUpdateTreeV1,type LandOverlayPortsV1} from "../🟦️.ts";
+import {landBuildOverlayV1,landCloneTreeV1,landOverlayMarkerV1,landUpdateTreeV1,type LandOverlayPortsV1} from "../🟦️.ts";
 import {refuseLandV1,type LandTextKeyV1} from "../../📖️texts/🟦️.ts";
 import type {LandChangesetV1,LandPolicyV1} from "../../🟦️.ts";
@@ live 12, new 15 @@
 export type LandRefreshPortsV1=Readonly<{journal:StageSyncJournalV1|null;now:()=>number;render:(code:string,detail?:string)=>string;text:(key:LandText⟨101 more…⟩
 /** 🔄️ One prepared refresh: the `update` and `synced` ports of the overlay build and the `finish` that records the sync. */
-export type LandRefreshV1=Readonly<{update:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;synced:(name:string)=>void;finish:(seconds:number)=>void}>;
+export type LandRefreshV1=Readonly<{update:(source:string,target:string,signal?:AbortSignal)=>Promise<void>;synced:(name:string)=>void;finish:(seconds:number)=>void;chang
+  ⤷ ed:()=>readonly ChangeRowV1[]|undefined;anew?:string}>;
 
 const never=():boolean=>false;
@@ live 60, new 63 @@
  }catch(error){
   if(ports.signal?.aborted)throw error;
-  writeStageSyncManifestV1(manifest,undefined);return undefined;
+  writeStageSyncManifestV1(manifest,undefined,"listing-failed");return undefined;
  }
  ports.notice(ports.text("progress.refresh.recovered",{count:dirty.length,seconds:Math.round((ports.now()-begin)/100)/10}));
@@ live 72, new 75 @@
  if(recorded?.open===true){
   if(input.warm&&recorded.gated!==undefined)held=await landRecoverRecordV1(overlay,{...recorded,gated:recorded.gated},ports);
-  else{writeStageSyncManifestV1(manifest,undefined);ports.notice(ports.text("progress.refresh.unfinished"));}
+  else{writeStageSyncManifestV1(manifest,undefined,"record-open");ports.notice(ports.text("progress.refresh.unfinished"));}
  }
- const plan=await stagePlanSyncV1({manifest,journal:ports.journal,warm:input.warm,resync:false,names:[],walked:[],now:ports.now,render:ports.render,...ports.signal?{signa
-  ⤷ l:ports.signal}:{}});
+ const plan=await stagePlanSyncV1({manifest,journal:ports.journal,warm:input.warm,resync:false,names:[],walked:[],now:ports.now,render:ports.render,...!input.warm&&exists
+  ⤷ Sync(overlay)?{cold:"marker-missing"}:{},...ports.signal?{signal:ports.signal}:{}});
  const current=new Set<string>(),scanned=new Set<string>(),handled=new Set<string>(),previous=new Set(held?.excluded??[]),kept=stageKeepSyncManifestV1⟨25 more…⟩
  let roots:readonly string[]|undefined;
  const retain=():void=>{if(kept!==undefined&&roots!==undefined)writeStageSyncManifestV1(manifest,{...kept,roots,excluded:[...new Set([...previous,...c⟨21 more…⟩
- writeStageSyncManifestV1(manifest,kept);
+ writeStageSyncManifestV1(manifest,kept,plan.mode==="full"?"record-open":undefined);
  if(!quiet)ports.notice(plan.mode==="journal"?ports.text("progress.refresh.journal",{rows:plan.rows.length}):ports.text("progress.refresh.full",{reaso⟨17 more…⟩
  const scan=(name:string,signal?:AbortSignal):readonly string[]=>{
@@ live 111, new 114 @@
  const synced=(name:string):void=>{scan(name);handled.add(name);};
  const finish=(seconds:number):void=>{
-  writeStageSyncManifestV1(manifest,plan.cursor===undefined?undefined:{version:1,epoch:plan.cursor.epoch,seq:plan.cursor.seq,at:ports.now(),roots:[...handled].sort(),stag
-  ⤷ ed:input.staged,excluded:[...current].sort(),open:true});
+  writeStageSyncManifestV1(manifest,plan.cursor===undefined?undefined:{version:1,epoch:plan.cursor.epoch,seq:plan.cursor.seq,at:ports.now(),roots:[...handled].sort(),stag
+  ⤷ ed:input.staged,excluded:[...current].sort(),open:true},"no-cursor");
   if(!quiet)ports.notice(ports.text("progress.refresh.done",{seconds}));
  };
- return Object.freeze({update,synced,finish});
+ const changed=():readonly ChangeRowV1[]|undefined=>plan.mode!=="journal"||held===undefined?undefined:[...plan.rows,...(held.dirty??[]).map(path=>["m",0,path] as 
+  ⤷ const),...input.staged.map(path=>["m",0,path] as const),...[...current].map(path=>["a",1,path] as const)];
+ return Object.freeze({update,synced,finish,changed,...input.warm&&!quiet&&plan.mode==="full"&&plan.cursor!==undefined?{anew:plan.reason}:{}});
 }
 
@@ live 152, new 156 @@
  catch{
   if(ports.signal?.aborted)return 0;
-  writeStageSyncManifestV1(manifest,undefined);
+  writeStageSyncManifestV1(manifest,undefined,"listing-failed");
   return -1;
  }
@@ live 159, new 163 @@
 /** 📒️ Closes an open manifest with the written paths `dirty`; more than `maximumDirtyPaths` removes it and answers -1. */
 export function landCloseRecordV1(manifest:string,held:StageSyncManifestV1,dirty:readonly string[],ports:Pick<LandRefreshPortsV1,"text"|"notice">):num⟨4 more…⟩
- if(dirty.length>LAND_REFRESH_POLICY_V1.maximumDirtyPaths){writeStageSyncManifestV1(manifest,undefined);ports.notice(ports.text("progress.refresh.gate-cold",{count:dirty.
-  ⤷ length}));return -1;}
+ if(dirty.length>LAND_REFRESH_POLICY_V1.maximumDirtyPaths){writeStageSyncManifestV1(manifest,undefined,"gate-writes");ports.notice(ports.text("progress.refresh.gate-cold"
+  ⤷ ,{count:dirty.length}));return -1;}
  const {open:_,gated:__,...closed}=held;
  writeStageSyncManifestV1(manifest,{...closed,dirty});
@@ live 166, new 170 @@
 }
 
-/** 🏗️ Builds the scratch overlay of a landing with the refresh: a retained overlay is brought up to date from the change journal (or walked), a build without retention 
-  ⤷ or with its own `update` port is the plain build. */
+/** 🐑️ Copies a folder by one directory clone, else file by file. */
+const landCloneAnewV1=async(source:string,target:string,signal?:AbortSignal):Promise<void>=>{
+ mkdirSync(dirname(target),{recursive:true});
+ if(!cloneTreeV1(source,target))await landCloneTreeV1(source,target,signal);
+};
+
+/** 🗄️ Renames every top folder of a warm overlay that the live checkout holds into one `trash-<overlay>-<6 hex>` folder beside it, so it is cloned anew; nothing is 
+  ⤷ deleted. Returns that folder when anything moved. */
+export function landSetRootsAsideV1(root:string,overlay:string):string|undefined{
+ const aside=join(dirname(overlay),"trash-"+basename(overlay)+"-"+randomBytes(3).toString("hex"));
+ let moved=false;
+ for(const entry of readdirSync(overlay,{withFileTypes:true})){
+  if(!entry.isDirectory()||entry.name==="node_modules"||lstatSync(join(root,entry.name),{throwIfNoEntry:false})?.isDirectory()!==true)continue;
+  mkdirSync(aside,{recursive:true});renameSync(join(overlay,entry.name),join(aside,entry.name));moved=true;
+ }
+ return moved?aside:undefined;
+}
+
+/** 🏗️ Builds the scratch overlay of a landing with the refresh: a retained overlay is brought up to date from the change journal; where it would have to be walked and 
+  ⤷ the host can clone folders, its top folders are set aside and cloned anew (same content as a walk, the cursor taken before), a build without retention or with its own 
+  ⤷ `update` port is the plain build. */
 export async function landRefreshedBuildV1(root:string,overlay:string,changeset:LandChangesetV1,ports:LandOverlayPortsV1,limits:LandPolicyV1,refresh:L⟨33 more…⟩
  if(!limits.overlay.retain||ports.update!==undefined){await landBuildOverlayV1(root,overlay,changeset,ports,limits);return;}
  const begin=refresh.now(),prepared=await landPrepareRefreshV1({root,overlay,staged:changeset.entries.map(entry=>entry.path),warm:existsSync(join(over⟨36 more…⟩
- await landBuildOverlayV1(root,overlay,changeset,{...ports,update:prepared.update,synced:prepared.synced},limits);
+ const clone=ports.clone??(process.platform==="darwin"?landCloneAnewV1:undefined);
+ if(clone!==undefined&&prepared.anew!==undefined){const 
+  ⤷ aside=landSetRootsAsideV1(root,overlay);if(aside!==undefined)refresh.notice(refresh.text("progress.refresh.anew",{reason:prepared.anew,directory:aside}));}
+ const update=clone===undefined?prepared.update:async(source:string,target:string,signal?:AbortSignal):Promise<void>=>gone(target)&&lstatSync(source).isDirectory()?clone(
+  ⤷ source,target,signal):prepared.update(source,target,signal);
+ await landBuildOverlayV1(root,overlay,changeset,{...ports,...clone===undefined?{}:{clone},update,synced:prepared.synced,changed:prepared.changed,loose:(count,link,name)=
+  ⤷ >refresh.notice(refresh.text("overlay.member-loose",{count,link,name}))},limits);
  prepared.finish(Math.round((refresh.now()-begin)/100)/10);
 }
```

### `📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts` (142 lines)  · tool file

Also changed here by **2-land-stop** (5 lines of its own change). Its lines start with: `import {landTiedChildV1} from "../✂️child/🟦️.ts";`; `const child=spawn(command,[...args],{cwd:options.cwd,stdio:["ignore","pipe","pip`; `let output="";`; `child.on("error",error=>{tied.ended();fail(error);});`; `child.on("close",status=>{tied.ended();if(options.signal?.aborted)fail(options.s`

```diff
@@ live 3, new 3 @@
 import {spawn} from "node:child_process";
 import {createHash,randomBytes} from "node:crypto";
-import 
-  ⤷ {constants,copyFileSync,existsSync,lstatSync,mkdirSync,readdirSync,readlinkSync,realpathSync,renameSync,rmSync,statSync,symlinkSync,unlinkSync,utimesSync,writeFileSync} 
-  ⤷ from "node:fs";
+import {constants,copyFileSync,existsSync,lstatSync,mkdirSync,readdirSync,readlinkSync,realpathSync,renameSync,rmSync,statSync,symlinkSync,unlinkSync,utimesSync,writeFile
+  ⤷ Sync,type Dirent} from "node:fs";
 import {cp,rm} from "node:fs/promises";
 import {basename,dirname,isAbsolute,join,relative,resolve,sep} from "node:path";
@@ live 11, new 11 @@
 import {GlobV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🌐️glob/🟦️.ts";
 import {runtimeParseTomlV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
+import type {ChangeRowV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🟦️.ts";
+import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
+import {landTiedChildV1} from "../✂️child/🟦️.ts";
 import {landCopyInputsV1} from "../📥️inputs/🟦️.ts";
 import {stageBreatheV1,stageSyncPaceV1,type StageSyncPaceV1} from "../🎭️stage-run/🔁️change-sync/🟦️.ts";
@@ live 20, new 23 @@
 
 /** 🔌️ The dependencies of overlay creation and cleanup. */
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-export type LandOverlayPortsV1=Readonly<{phase?:(name:string,seconds:number)=>void;warm?:boolean;mark?:boolean;update?:(source:stri⟨267…⟩
+export type LandOverlayPortsV1=Readonly<{loose?:LandLooseLinksV1["notice"];settle?:()=>Promise<void>;mirrored?:ReadonlySet<string>;changed?:()=>readonly 
+  ⤷ ChangeRowV1[]|undefined;phase?:(name:string,seconds:number)=>void;warm?:boolean;mark?:boolean;update?:(source:stri⟨267…⟩
 
 /** 🏃️ Waits for a child process and collects its output. */
 export const landSpawnWaitV1=(command:string,args:readonly string[],options:Readonly<{cwd?:string;signal?:AbortSignal;environment?:NodeJS.ProcessEnv}>⟨85 more…⟩
- const child=spawn(command,[...args],{cwd:options.cwd,stdio:["ignore","pipe","pipe"],signal:options.signal,env:options.environment??process.env,windowsHide:true});
- let output="",aborted:Error|undefined;
+ const child=spawn(command,[...args],{cwd:options.cwd,stdio:["ignore","pipe","pipe"],env:options.environment??process.env,windowsHide:true,detached:process.platform!=="wi
+  ⤷ n32"}),tied=landTiedChildV1(child,options.signal);
+ let output="";
  child.stdout.on("data",chunk=>{output+=chunk;});child.stderr.on("data",chunk=>{output+=chunk;});
- child.on("error",error=>{if(options.signal?.aborted)aborted=error;else fail(error);});
- child.on("close",status=>{if(aborted)fail(aborted);else finish({status,output});});
+ child.on("error",error=>{tied.ended();fail(error);});
+ child.on("close",status=>{tied.ended();if(options.signal?.aborted)fail(options.signal.reason);else finish({status,output});});
 });
 
@@ live 152, new 155 @@
 }
 
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…893⟩folder is built under a fresh name this call alone created and swapped in by rename, so a concurrent writer that turns `node_modules` into a link cannot redirect a 
-  ⤷ write, and a fol⟨93…⟩
+⟨…893⟩folder is built under a fresh name this call alone created and swapped in by rename, so a workspace package of a top folder named in `complete`, which the overlay 
+  ⤷ holds as a whole, leads into the overlay even when the overlay lacks it (deleted or moved by the stage), so an import of it fails instead of reading the live bytes; a 
+  ⤷ concurrent writer that turns `node_modules` into a link cannot redirect a write, and a fol⟨93…⟩
-export function landBindDependenciesV1(root:string,overlay:string,limits:LandPolicyV1=readLandPolicyV1(),folder:string="",trace?:Map<string,boolean>,inventory?:LandBindin
-  ⤷ gMutationV1[],relocations?:ReadonlyMap<string,string>):void{
+export function landBindDependenciesV1(root:string,overlay:string,limits:LandPolicyV1=readLandPolicyV1(),folder:string="",trace?:Map<string,boolean>,inventory?:LandBindin
+  ⤷ gMutationV1[],relocations?:ReadonlyMap<string,string>,complete:ReadonlySet<string>=new Set()):void{
  const changes:LandBindingMutationV1[]=[],realRoot=realpathSync(root),source=realpathSync(join(root,folder,"node_modules")),relocate=landDependencyRel⟨63 more…⟩
   const offset=relative(realRoot,path),name=offset.split(/[\\/]/u)[0]!;
   if(offset===""||offset.startsWith("..")||isAbsolute(offset)||name==="node_modules"||(limits.overlay.mirrors as Record<string,number>)[name]!==undefi⟨21 more…⟩
-  const mapped=join(overlay,offset),found=existsSync(mapped);trace?.set(offset,found);return found?mapped:undefined;
+  const mapped=join(overlay,offset),found=existsSync(mapped);trace?.set(offset,found);return 
+  ⤷ found||inventory===undefined&&complete.has(name)&&lstatSync(join(overlay,name),{throwIfNoEntry:false})?.isDirectory()===true?mapped:undefined;
  },bind=(from:string,to:string):void=>{
   let real:string;
@@ live 292, new 295 @@
 }
 
+/** 🔗️ One workspace link in the dependency generation of a member folder: the link, the package name it gives and the folder of the checkout it leads to. */
+export type LandMemberLinkV1=Readonly<{link:string;name:string;folder:string}>;
+/** 🧳️ What a stage says about the member links: the paths it writes or deletes, and where the one line goes when it touches nothing they reach. */
+export type LandLooseLinksV1=Readonly<{paths:readonly string[];notice:(count:number,link:string,name:string)=>void}>;
+
+const workspaceLinksV1=(realRoot:string,modules:string,limits:LandPolicyV1):LandMemberLinkV1[]=>{
+ const entries=(folder:string):Dirent[]=>{try{return readdirSync(folder,{withFileTypes:true});}catch{return [];}},found:LandMemberLinkV1[]=[];
+ const add=(path:string,name:string):void=>{
+  let parts:string[];
+  try{parts=relative(realRoot,realpathSync(path)).split(sep);}catch{return;}
+  if(parts[0]!==".."&&parts[0]!==""&&!isAbsolute(parts[0]!)&&!parts.includes("node_modules")&&(limits.overlay.mirrors as 
+  ⤷ Record<string,number>)[parts[0]!]===undefined)found.push({link:bindingPathV1(relative(realRoot,path)),name,folder:parts.join("/")});
+ };
+ for(const entry of entries(modules)){
+  const path=join(modules,entry.name);
+  if(entry.isSymbolicLink())add(path,entry.name);
+  else if(entry.name.startsWith("@"))for(const child of entries(path))if(child.isSymbolicLink())add(join(path,child.name),entry.name+"/"+child.name);
+ }
+ return found;
+};
+const generationsV1=(realRoot:string):readonly string[]=>["",...readdirSync(realRoot,{withFileTypes:true}).filter(entry=>entry.isDirectory()&&entry.name!=="node_modules")
+  ⤷ .map(entry=>entry.name)].map(top=>join(realRoot,top,"node_modules")).filter(path=>statSync(path,{throwIfNoEntry:false})?.isDirectory()===true);
+
+/** 🕵️ The workspace links in the dependency generations of member folders (`w/<n>/node_modules` beside each root and top generation). Member folders link their 
+  ⤷ generation as it is, so such a link reads the live bytes. */
+export function landMemberLinksV1(root:string,limits:LandPolicyV1=readLandPolicyV1()):readonly LandMemberLinkV1[]{
+ const realRoot=realpathSync(root),found=new Map<string,LandMemberLinkV1>();
+ for(const generation of generationsV1(realRoot)){
+  const members=join(dirname(realpathSync(generation)),"w");
+  let names:string[];try{names=readdirSync(members);}catch{continue;}
+  for(const member of names)for(const row of workspaceLinksV1(realRoot,join(members,member,"node_modules"),limits))found.set(row.link,row);
+ }
+ return [...found.values()].sort((left,right)=>left.link<right.link?-1:1);
+}
+
+/** 🚧️ The first member link whose package, or a workspace package it depends on (directly or through others), holds one of `paths`; nothing when no path lies in anything
+  ⤷  a link reaches. */
+export function landTouchedMemberLinkV1(root:string,links:readonly LandMemberLinkV1[],paths:readonly 
+  ⤷ string[],limits:LandPolicyV1=readLandPolicyV1()):Readonly<{link:string;name:string;path:string}>|undefined{
+ const realRoot=realpathSync(root),folders=new Map<string,string>();
+ for(const row of [...generationsV1(realRoot).flatMap(generation=>workspaceLinksV1(realRoot,realpathSync(generation),limits)),...links])folders.set(row.name,row.folder);
+ for(const row of links){
+  const seen=new Set<string>(),pending=[row.folder];
+  while(pending.length){
+   const folder=pending.pop()!;
+   if(seen.has(folder))continue;
+   seen.add(folder);
+   const path=paths.find(path=>path===folder||path.startsWith(folder+"/"));
+   if(path!==undefined)return Object.freeze({link:row.link,name:row.name,path});
+   let manifest:Record<string,Record<string,string>|undefined>={};
+   try{manifest=JSON.parse(landLiveTextV1(join(realRoot,folder,"package.json")));}catch{}
+   for(const name of Object.keys({...manifest.dependencies,...manifest.peerDependencies,...manifest.optionalDependencies})){const 
+  ⤷ next=folders.get(name);if(next!==undefined)pending.push(next);}
+  }
+ }
+ return undefined;
+}
+
+/** 🧷️ The one binding of a built overlay: the root `node_modules` and every top folder's are bound to the overlay (`landBindDependenciesV1`), then the nested links are 
+  ⤷ checked. It runs when every folder holds its final content, so no workspace package link is decided before its package is there. */
+export function landBindOverlayV1(root:string,overlay:string,limits:LandPolicyV1,complete:ReadonlySet<string>,folders?:readonly 
+  ⤷ string[],seen?:(folder:string)=>void,mirrored:ReadonlySet<string>=new 
+  ⤷ Set(),phase:(name:string,seconds:number)=>void=()=>{},stage:LandLooseLinksV1={paths:[],notice:()=>{}}):void{
+ const timed=(name:string,run:()=>void):void=>{const begin=Date.now();profilePhaseV1(name,run);phase(name,Math.round((Date.now()-begin)/100)/10);};
+ const loose=landMemberLinksV1(root,limits);
+ if(loose.length){
+  const touched=landTouchedMemberLinkV1(root,loose,stage.paths,limits);
+  if(touched!==undefined)throw refuseLandV1("refused","overlay.member-link",{link:touched.link,name:touched.name,path:touched.path});
+  stage.notice(loose.length,loose[0]!.link,loose[0]!.name);
+ }
+ if(limits.overlay.links.includes("node_modules")&&existsSync(join(root,"node_modules")))timed("land.link.dependencies",()=>landBindDependenciesV1(root,overlay,limits,"",
+  ⤷ undefined,undefined,undefined,complete));
+ timed("land.link.nested-dependencies",()=>landBindNestedDependenciesV1(root,overlay,limits,folders,undefined,undefined,undefined,seen,complete,mirrored));
+}
+
 /** 🔗️ Attaches each copied top folder's dependency generation, including when a source snapshot omitted `node_modules`. Workspace packages resolve to⟨34 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…149⟩string,boolean>,inventory?:LandBindingMutationV1[],relocations?:ReadonlyMap<string,string>):void{
+⟨…149⟩string,boolean>,inventory?:LandBindingMutationV1[],relocations?:ReadonlyMap<string,string>,seen?:(folder:string)=>void,complete:ReadonlySet<string>=new 
+  ⤷ Set(),mirrored:ReadonlySet<string>=new Set()):void{
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…191⟩ectory())landBindDependenciesV1(root,overlay,limits,entry.name,trace,inventory,relocations);
+⟨…191⟩ectory())landBindDependenciesV1(root,overlay,limits,entry.name,trace,inventory,relocations,complete);
- landRelinkDependenciesV1(root,overlay,()=>{},folders,inventory,relocations);
+ landRelinkDependenciesV1(root,overlay,()=>{},folders,inventory,relocations,seen,mirrored);
 }
 
@@ live 311, new 379 @@
 }
 
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…527⟩ the opaque folders are never entered. Returns the repaired paths, relative to the overlay.
+⟨…527⟩ the opaque folders are never entered. Returns the repaired paths, relative to the overlay; `seen` is told every entered folder that holds a `package.json` or a 
+  ⤷ `node_modules`, the list a later run passes as `folders`; a walk does not enter the top folders `mirrored`, whose links the caller keeps itself.
+/** 📇️ The folders a relink of a warm overlay has to look at: the ones the last pass saw, the root and the top folders, the folder of every changed `package.json` or 
+  ⤷ `node_modules`, and, for a folder that was added, removed or renamed, every folder below it that holds one now. A folder that lost its package drops out of the list of 
+  ⤷ the next pass by itself.
+ * @see landRelinkDependenciesV1 */
+export function landPackageFoldersV1(overlay:string,held:readonly string[],changed:readonly ChangeRowV1[]):readonly string[]{
+ const opaque=new Set(["node_modules","target","dist","build",".git",".cache"]),found=new Set<string>(["",...held]),marks=new Set(["package.json","node_modules"]);
+ for(const entry of readdirSync(overlay,{withFileTypes:true}))if(entry.isDirectory()&&!opaque.has(entry.name))found.add(entry.name);
+ for(const [kind,directory,path] of changed){
+  const parts=path.split("/"),name=parts.at(-1)!;
+  if(parts.slice(0,-1).some(part=>opaque.has(part)))continue;
+  if(marks.has(name))found.add(parts.slice(0,-1).join("/"));
+  if(directory!==1||kind==="m"||opaque.has(name))continue;
+  const pending=[path];
+  while(pending.length){
+   const folder=pending.pop()!;let entries:import("node:fs").Dirent[];
+   try{entries=readdirSync(join(overlay,folder),{withFileTypes:true});}catch{continue;}
+   if(entries.some(entry=>marks.has(entry.name)))found.add(folder);
+   for(const entry of entries)if(entry.isDirectory()&&!opaque.has(entry.name))pending.push(folder+"/"+entry.name);
+  }
+ }
+ return [...found].sort();
+}
+
+/** 🗒️ Where the list of package folders of an overlay is kept: beside it. */
+export const landPackagesFileV1=(overlay:string):string=>overlay+".packages.json";
+const readPackagesV1=(overlay:string):readonly string[]|undefined=>{
+ try{const value:unknown=JSON.parse(landLiveTextV1(landPackagesFileV1(overlay)));return 
+  ⤷ validateJsonSchemaSubset(generatedDependencySchema.definitions.Packages,value,generatedDependencySchema).length?undefined:(value as {folders:readonly 
+  ⤷ string[]}).folders;}catch{return undefined;}
+};
+
  * @see ../../../../⚡️caching/🚀️bootstrap/📦️dependencies/🔗️consumers/🟦️.ts `repairDanglingDependencyLinksV1` */
-export function landRelinkDependenciesV1(root:string,overlay:string,checkpoint:()=>void=()=>{},folders?:readonly 
-  ⤷ string[],inventory?:LandBindingMutationV1[],relocations?:ReadonlyMap<string,string>):readonly string[]{
+export function landRelinkDependenciesV1(root:string,overlay:string,checkpoint:()=>void=()=>{},folders?:readonly 
+  ⤷ string[],inventory?:LandBindingMutationV1[],relocations?:ReadonlyMap<string,string>,seen?:(folder:string)=>void,mirrored:ReadonlySet<string>=new Set()):readonly string[]{
  const repaired:string[]=[],pending=folders===undefined?[""]:[...folders],opaque=new Set(["node_modules","target","dist","build",".git",".cache"]),res⟨128 more…⟩
  while(pending.length){
@@ live 319, new 414 @@
   try{entries=readdirSync(join(overlay,folder),{withFileTypes:true});}catch{continue;}
   const live=join(root,folder,"node_modules"),own=join(overlay,folder,"node_modules"),held=lstatSync(own,{throwIfNoEntry:false}),twin=lstatSync(live,{⟨64 more…⟩
+  if(held!==undefined||entries.some(entry=>entry.name==="package.json"))seen?.(folder);
   const link=held?.isSymbolicLink()===true,missing=held===undefined&&(folder===""||entries.some(entry=>entry.name==="package.json")),stale=link&&!reso⟨10 more…⟩
   const target=twin&&(missing||stale||link&&relocate!==undefined)?realpathSync(live):undefined;
@@ live 333, new 429 @@
    repaired.push(position);
   }
-  if(folders===undefined)for(const entry of entries)if(entry.isDirectory()&&!opaque.has(entry.name))pending.push(join(folder,entry.name));
+  if(folders===undefined)for(const entry of 
+  ⤷ entries)if(entry.isDirectory()&&!opaque.has(entry.name)&&!(folder===""&&mirrored.has(entry.name)))pending.push(join(folder,entry.name));
  }
  return Object.freeze(repaired.sort());
@@ live 389, new 485 @@
 
 /** 🔗️ Binds the overlay or snapshot to the current workspace dependency generation and links any missing root files, mirrors, Rust members and declar⟨108 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…262⟩readonly string[],bindings?:LandBindingsV1,phase:(name:string,seconds:number)=>void=()=>{}):Promise<void>{
+⟨…262⟩readonly string[],bindings?:LandBindingsV1,phase:(name:string,seconds:number)=>void=()=>{},seen?:(folder:string)=>void):Promise<void>{
  const timed=async(name:string,run:()=>unknown):Promise<void>=>{const begin=Date.now();await profilePhaseV1(name,run as never);phase(name,Math.round((⟨29 more…⟩
  const rootFiles=limits.overlay.rootFiles.includes("*")?readdirSync(root,{withFileTypes:true}).filter(entry=>entry.isFile()).map(entry=>entry.name):li⟨23 more…⟩
@@ live 404, new 500 @@
  await timed("land.link.inputs",()=>landCopyInputsV1(root,overlay,limits.overlay.inputs,clone,signal));
  for(const name of limits.overlay.rustRoots)if(existsSync(join(overlay,name))&&existsSync(join(root,name)))for(const child of limits.overlay.heavyMemb⟨173 more…⟩
- if(bindings?.current!==true)await timed("land.link.nested-dependencies",()=>landBindNestedDependenciesV1(root,overlay,limits,folders,bindings?.trace));
+ if(bindings?.current!==true)await 
+  ⤷ timed("land.link.nested-dependencies",()=>landBindNestedDependenciesV1(root,overlay,limits,folders,bindings?.trace,undefined,undefined,seen));
 }
 
@@ live 416, new 512 @@
 }
 
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…346⟩lone of the declared roots (and the top folder of every staged path), the root files, the dependency links, then the staged writes and deletes, then the inputs a 
-  ⤷ staged land policy declares (a staged policy is the policy of its own overlay). The live tree is only read. */
+⟨…346⟩lone of the declared roots (and the top folder of every staged path), the root files, the mirrors and inputs, then the staged writes and deletes, then the inputs a 
+  ⤷ staged land policy declares, then what `settle` puts in place and at last the dependency links (a staged policy is the policy of its own overlay). The live tree is only 
+  ⤷ read. */
 export async function landBuildOverlayV1(root:string,overlay:string,changeset:LandChangesetV1,ports:LandOverlayPortsV1={},limits:LandPolicyV1=readLand⟨26 more…⟩
  const clone=ports.clone??landCloneTreeV1,top=new Set<string>(limits.overlay.roots),rust=changeset.entries.some(entry=>limits.gates.rustExtensions.som⟨46 more…⟩
@@ live 442, new 538 @@
  }
  phase("land.roots",Math.round((Date.now()-copying)/100)/10);
- await landLinkWorkspaceV1(root,overlay,clone,ports.signal,limits,new Set(warm?limits.overlay.rustRoots.filter(name=>!staged.has(name)):[]),undefined,undefined,phase);
+ const found=new Set<string>(),folders=():readonly string[]|undefined=>{
+  const changed=warm?ports.changed?.():undefined,held=changed===undefined?undefined:readPackagesV1(overlay);
+  rmSync(landPackagesFileV1(overlay),{force:true});
+  return held===undefined?undefined:landPackageFoldersV1(overlay,held,changed!);
+ };
+ await landLinkWorkspaceV1(root,overlay,clone,ports.signal,limits,new 
+  ⤷ Set(warm?limits.overlay.rustRoots.filter(name=>!staged.has(name)):[]),undefined,{current:true,trace:new Map()},phase);
  for(const entry of changeset.entries){
   const path=resolve(overlay,entry.path);
@@ live 449, new 550 @@
  const stagedPolicy=landStagedPolicyV1(changeset);
  if(stagedPolicy!==undefined)await landCopyInputsV1(root,overlay,stagedPolicy.overlay.inputs,clone,ports.signal);
+ await ports.settle?.();
+ landBindOverlayV1(root,overlay,limits,new Set([...top,...limits.overlay.rustRoots,...ports.mirrored??[]]),folders(),folder=>{found.add(folder);},ports.mirrored,phase,{pa
+  ⤷ ths:changeset.entries.map(entry=>entry.path),notice:ports.loose??(()=>{})});
+ if(limits.overlay.retain){const temporary=landPackagesFileV1(overlay)+"."+process.pid;writeFileSync(temporary,JSON.stringify({version:1,folders:[...found].sort()}));rena
+  ⤷ meSync(temporary,landPackagesFileV1(overlay));}
  if(limits.overlay.retain&&ports.mark!==false)writeFileSync(marker,"1\n");
 }
```

### `🤝️shared-worktree/🧩️change-group/🧰️tool-check/🔌️builder/🟦️.ts` (5 lines)

```diff
@@ live 9, new 9 @@
 import {readdirSync,readFileSync,realpathSync,statSync} from "node:fs";
 import {join,posix,relative,resolve,sep} from "node:path";
+import {landLiveBytesV1,landLiveTextV1} from "../../../../📚️library/🏗️build/🚉️land/📖️live-read/🟦️.ts";
 import {TOOL_CHECK_POLICY_V1,type ToolPortsV1,type ToolReachV1,type ToolRefV1,type ToolViewV1} from "../🟦️.ts";
 
@@ live 39, new 40 @@
 /** 👓️ Live with the trees of stage folders on top, a later stage over an earlier one, each with its deletions. */
 export function toolViewV1(root:string,stages:string|readonly string[]=[]):ToolViewV1{
- const layers=[stages].flat().map(stage=>({tree:join(stage,"tree"),deleted:new Set((JSON.parse(readFileSync(join(stage,"stage.json"),"utf8")) as 
-  ⤷ {deletes?:string[]}).deletes??[])})).reverse();
- const bytesOf=(file:string):Uint8Array|undefined=>{try{return statSync(file).isFile()?readFileSync(file):undefined;}catch(error){if(["ENOENT","ENOTDIR"].includes((error 
-  ⤷ as NodeJS.ErrnoException).code??""))return undefined;throw error;}};
+ const layers=[stages].flat().map(stage=>({tree:join(stage,"tree"),deleted:new Set((JSON.parse(landLiveTextV1(join(stage,"stage.json"))) as 
+  ⤷ {deletes?:string[]}).deletes??[])})).reverse();
+ const bytesOf=(file:string):Uint8Array|undefined=>{try{return 
+  ⤷ statSync(file).isFile()?landLiveBytesV1(file):undefined;}catch(error){if(["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))return undefined;throw 
+  ⤷ error;}};
  return {read:path=>{
   for(const layer of layers){if(layer.deleted.has(path))return undefined;const bytes=bytesOf(join(layer.tree,path));if(bytes!==undefined)return bytes;⟨1 more…⟩
```

### `📚️library/🏗️build/🚉️land/🎭️stage-run/📖️texts/🔣️.json` (76 lines)  · tool file

```diff
@@ live 68, new 68 @@
       "de": "[stage] {count} vorbereitete Datei(en) beruhen auf einer älteren Live-Version; der vorbereitete Inhalt wird verwendet"
     },
+    "progress.unselected": {
+      "en": "[stage] Affected tests not selected, the run is not verified: {reason}",
+      "de": "[stage] Betroffene Tests nicht gewählt, der Lauf ist nicht verifiziert: {reason}"
+    },
+    "progress.omitted": {
+      "en": "[stage] {count} affected tests not run (limit), listed in {list}",
+      "de": "[stage] {count} betroffene Tests nicht ausgeführt (Grenze), aufgelistet in {list}"
+    },
+    "progress.unplaced": {
+      "en": "[stage] {count} affected tests not run (no worker), listed in {list}",
+      "de": "[stage] {count} betroffene Tests nicht ausgeführt (kein Worker), aufgelistet in {list}"
+    },
     "progress.tests": {
       "en": "[stage] testing {count} file(s)",
@@ live 103, new 115 @@
       "en": "[stage] cargo {arguments} in the overlay (store {store}, configuration {configuration})",
       "de": "[stage] cargo {arguments} im Overlay (Speicher {store}, Konfiguration {configuration})"
-    },
-    "progress.truncated": {
-      "en": "[stage] {count} tests selected, running the first {maximum}; name files to run others",
-      "de": "[stage] {count} Tests gewählt, die ersten {maximum} laufen; Dateien nennen, um andere auszuführen"
     },
     "progress.mirror": {
@@ live 221, new 229 @@
     },
     "sync.reason.disabled": {
-      "en": "the change journal is switched off or not used here",
-      "de": "das Änderungsjournal ist ausgeschaltet oder wird hier nicht genutzt"
+      "en": "the change journal is switched off; set SEMIO_REPO_CHANGES=on to use it",
+      "de": "das Änderungsjournal ist ausgeschaltet; SEMIO_REPO_CHANGES=on setzen, um es zu nutzen"
     },
     "sync.reason.cold": {
@@ live 231, new 239 @@
       "en": "--resync was given",
       "de": "--resync wurde angegeben"
-    },
-    "sync.reason.manifest": {
-      "en": "the overlay has no valid sync record",
-      "de": "das Overlay hat keinen gültigen Abgleichsvermerk"
     },
     "sync.reason.aged": {
@@ live 388, new 392 @@
       "en": "[stage] {name}: {seconds} s",
       "de": "[stage] {name}: {seconds} s"
+    },
+    "sync.reason.record-missing": {
+      "en": "the overlay has no sync record",
+      "de": "das Overlay hat keinen Abgleichsvermerk"
+    },
+    "sync.reason.record-unreadable": {
+      "en": "the sync record of the overlay cannot be read",
+      "de": "der Abgleichsvermerk des Overlays ist nicht lesbar"
+    },
+    "sync.reason.record-version": {
+      "en": "the sync record was written by another tool version",
+      "de": "der Abgleichsvermerk stammt von einer anderen Werkzeugversion"
+    },
+    "sync.reason.record-open": {
+      "en": "the last run ended during its build",
+      "de": "der letzte Lauf endete während des Aufbaus"
+    },
+    "sync.reason.no-cursor": {
+      "en": "the change journal gave no position when the record was written",
+      "de": "das Änderungsjournal nannte beim Schreiben des Vermerks keine Position"
+    },
+    "sync.reason.gate-writes": {
+      "en": "the last run wrote too many paths to track",
+      "de": "der letzte Lauf schrieb zu viele Pfade zum Verfolgen"
+    },
+    "sync.reason.listing-failed": {
+      "en": "what the last run wrote could not be listed",
+      "de": "die Schreibvorgänge des letzten Laufs ließen sich nicht auflisten"
+    },
+    "sync.reason.marker-missing": {
+      "en": "the overlay has no marker: its last build did not finish",
+      "de": "dem Overlay fehlt die Marke: sein letzter Aufbau wurde nicht fertig"
+    },
+    "sync.reason.marker-unreadable": {
+      "en": "the marker of the overlay cannot be read",
+      "de": "die Marke des Overlays ist nicht lesbar"
+    },
+    "sync.reason.marker-version": {
+      "en": "the marker was written by another tool version",
+      "de": "die Marke stammt von einer anderen Werkzeugversion"
+    },
+    "sync.reason.marker-record": {
+      "en": "the marker and the sync record do not match",
+      "de": "Marke und Abgleichsvermerk passen nicht zusammen"
+    },
+    "sync.reason.killed-mirror": {
+      "en": "a killed run left folders set aside beside the overlay",
+      "de": "ein beendeter Lauf ließ Ordner neben dem Overlay beiseitegelegt zurück"
+    },
+    "sync.reason.folder-missing": {
+      "en": "the overlay lacks a folder of the checkout",
+      "de": "dem Overlay fehlt ein Ordner des Checkouts"
     }
   }
```

### `📚️library/🏗️build/🚉️land/📖️texts/🔣️.json` (236 lines)  · tool file

Also changed here by **2-land-stop** (36 lines of its own change). Its lines start with: `"cancel.first": {`; `"en": "Cancelling: ending within {seconds} s; a second signal ends at once",`; `"de": "Abbruch: Ende innerhalb von {seconds} s; ein zweites Signal beendet sofor`; `"cancel.hard": {`; `"en": "Second signal: ending now",`; `"de": "Zweites Signal: Ende sofort"`; `"cancel.late": {`; `"en": "Not ended in time: ending now",` …

Also changed here by **3-taken-back-gate** (12 lines of its own change). Its lines start with: `"taken-back.refused": {`; `"en": "{path}: the stage takes back what {landing} landed: {back} removed line(s`; `"de": "{path}: die Stage nimmt zurück, was {landing} gelandet hat: {back} entfer`; `"taken-back.extended": {`; `"en": "{path}: the stage changes {missing} line(s) that {landing} added, for exa`; `"de": "{path}: die Stage ändert {missing} Zeile(n), die {landing} hinzugefügt ha`; `"taken-back.declared": {`; `"en": "{path}: taken back on purpose from {landing}: {reason}",` …

Also changed here by **5-damaged-names-guard** (3 lines of its own change). Its lines start with: `"path.damaged": {`; `"en": "{path} holds the replacement character U+FFFD: a program decoded the name`; `"de": "{path} enthält das Ersatzzeichen U+FFFD: Ein Programm hat den Namen falsc`

```diff
@@ live 59, new 59 @@
       "de": "Probelauf: {count} Änderungssätze haben gemeinsam jeden Prüfschritt bestanden, nichts wurde angewendet: {ids}"
     },
+    "path.damaged": {
+      "en": "{path} holds the replacement character U+FFFD: a program decoded the name wrongly (for example a path list read in chunks that cut an emoji in half), so it 
+  ⤷ is refused as a new or changed file. Stage the file under its correct name, and remove a damaged file with: repo land delete <dir> <path>",
+      "de": "{path} enthält das Ersatzzeichen U+FFFD: Ein Programm hat den Namen falsch dekodiert (zum Beispiel eine in Stücken gelesene Pfadliste, die ein Emoji 
+  ⤷ zerschnitten hat), darum wird er als neue oder geänderte Datei abgelehnt. Die Datei unter ihrem richtigen Namen vormerken und eine beschädigte Datei entfernen mit: repo 
+  ⤷ land delete <dir> <path>"
+    },
     "usage": {
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…165⟩e <id> | status | baseline  [--json] [--dry-run] [--hold] [--await-release] [--outage] [--rebase] [--no-wait] [--bench] [--list] [--lane <lane>] [--title <title>] 
-  ⤷ [--wave <wave>]",
+⟨…165⟩e <id> | status | baseline  [--json] [--dry-run] [--hold] [--await-release] [--outage] [--no-rebase] [--no-wait] [--bench] [--list] [--lane <lane>] [--title 
+  ⤷ <title>] [--wave <wave>]",
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…187⟩nnung> | status | baseline  [--json] [--dry-run] [--hold] [--await-release] [--outage] [--rebase] [--no-wait] [--bench] [--list] [--lane <Spur>] [--title <Titel>] 
-  ⤷ [--wave <Welle>]"
+⟨…187⟩nnung> | status | baseline  [--json] [--dry-run] [--hold] [--await-release] [--outage] [--no-rebase] [--no-wait] [--bench] [--list] [--lane <Spur>] [--title 
+  ⤷ <Titel>] [--wave <Welle>]"
     },
     "option.unknown": {
@@ live 135, new 139 @@
       "de": "{path} ist bereits im Live-Baum"
     },
+    "base.original": {
+      "en": "The original of {path} is missing in the stage: base/{base}",
+      "de": "Das Original von {path} fehlt im Änderungssatz: base/{base}"
+    },
     "rebase.hunk": {
       "en": "Rebase conflict in {path}: the first conflicting hunk starts at line {line} ({staged} staged line(s) against {live} live line(s); {count}⟨23 more…⟩
@@ live 142, new 150 @@
       "en": "Rebased {path} onto the live version (3-way merge)",
       "de": "{path} auf die Live-Version übertragen (3-Wege-Zusammenführung)"
+    },
+    "rebase.beside": {
+      "en": "Rebased {path} onto the live version (3-way merge; lines added beside a changed line)",
+      "de": "{path} auf die Live-Version übertragen (3-Wege-Zusammenführung; neben einer geänderten Zeile ergänzte Zeilen)"
     },
     "rebase.conflict": {
@@ live 182, new 194 @@
       "en": "The gates wrote {count} path(s) into the overlay, too many to track; the next refresh walks the live tree",
       "de": "Die Prüfschritte schrieben {count} Pfad(e) ins Overlay, zu viele zum Verfolgen; der nächste Abgleich durchläuft den Live-Baum"
+    },
+    "progress.refresh.anew": {
+      "en": "Cloning the live folders anew instead of walking them ({reason}); the old ones are set aside in {directory}",
+      "de": "Klone die Live-Ordner neu, statt sie zu durchlaufen ({reason}); die alten sind in {directory} beiseitegelegt"
     },
     "progress.refresh.recovered": {
@@ live 313, new 329 @@
       "de": "{gate}: übersprungen ({reason})"
     },
+    "skip.not-run": {
+      "en": "not run: {gates} failed first",
+      "de": "nicht ausgeführt: zuerst fehlgeschlagen: {gates}"
+    },
+    "skip.cancelled": {
+      "en": "cancelled: {gates} failed first",
+      "de": "abgebrochen: zuerst fehlgeschlagen: {gates}"
+    },
+    "gates.ended": {
+      "en": "The landing ended early because {gates} failed; not run or cancelled: {skipped}",
+      "de": "Die Landung endete vorzeitig, weil {gates} fehlschlug; nicht ausgeführt oder abgebrochen: {skipped}"
+    },
+    "workspace.caused": {
+      "en": "cargo cannot load the workspace: {manifest} is missing or broken, named by {by} ({reason})",
+      "de": "cargo kann den Workspace nicht laden: {manifest} fehlt oder ist defekt, genannt von {by} ({reason})"
+    },
+    "workspace.live-red": {
+      "en": "{manifest}, named by {by}, is missing or broken on the live tree too ({reason}); not caused by this stage, but no crate can be judged",
+      "de": "{manifest}, genannt von {by}, fehlt oder ist auch auf dem Live-Stand defekt ({reason}); nicht von dieser Stage verursacht, aber kein Crate kann beurteilt 
+  ⤷ werden"
+    },
+    "workspace.unverified": {
+      "en": "cargo gave no answer about {manifest}, named by {by} ({reason})",
+      "de": "cargo gab keine Antwort zu {manifest}, genannt von {by} ({reason})"
+    },
+    "tool.finding": {
+      "en": "{path}:{line} ({kind}) points at {target}: {reason}",
+      "de": "{path}:{line} ({kind}) verweist auf {target}: {reason}"
+    },
+    "tool.live-red": {
+      "en": "{row} (the live tree has this too, not caused by this stage)",
+      "de": "{row} (auch der Live-Stand hat das, nicht von dieser Stage verursacht)"
+    },
+    "tool.unused": {
+      "en": "no file of this landing is used by the repo tools",
+      "de": "keine Datei dieser Landung wird von den Repo-Werkzeugen verwendet"
+    },
+    "tool.no-tools": {
+      "en": "no last good tools on this machine, nothing to compare with",
+      "de": "auf diesem Rechner gibt es keine letzten guten Werkzeuge, nichts zu vergleichen"
+    },
+    "tool.not-run": {
+      "en": "the tool check could not run: {reason}",
+      "de": "die Werkzeugprüfung konnte nicht laufen: {reason}"
+    },
+    "tool.progress": {
+      "en": "Checking that the repo tools still load with this landing ({seconds} s)",
+      "de": "Prüfe, ob die Repo-Werkzeuge mit dieser Landung noch laden ({seconds} s)"
+    },
     "skip.scripts": {
       "en": "no script touched",
@@ live 365, new 429 @@
       "de": "{file} importiert {specifier}. Die JSON-Datei {path} fehlt im Overlay"
     },
+    "dangling.live-red": {
+      "en": "{row} (dangles the same way on the live tree, not caused by this stage)",
+      "de": "{row} (hängt auf dem Live-Stand genauso in der Luft, nicht von dieser Stage verursacht)"
+    },
     "dangling.row": {
       "en": "{file} imports {specifier}, which does not exist",
@@ live 377, new 445 @@
       "de": "{count} Tests aus den geänderten Dateien über den Importgraphen gewählt"
     },
+    "tests.part": {
+      "en": "tests: part {part} of {parts} ({files} files)",
+      "de": "tests: Teil {part} von {parts} ({files} Dateien)"
+    },
+    "tests.unrun-after-red": {
+      "en": "{count} more test file(s) not run: an earlier part is red",
+      "de": "{count} weitere Testdatei(en) nicht ausgeführt: ein früherer Teil ist rot"
+    },
+    "cancel.first": {
+      "en": "Cancelling: ending within {seconds} s; a second signal ends at once",
+      "de": "Abbruch: Ende innerhalb von {seconds} s; ein zweites Signal beendet sofort"
+    },
+    "cancel.hard": {
+      "en": "Second signal: ending now",
+      "de": "Zweites Signal: Ende sofort"
+    },
+    "cancel.late": {
+      "en": "Not ended in time: ending now",
+      "de": "Nicht rechtzeitig beendet: Ende sofort"
+    },
+    "gate.unjudged": {
+      "en": "typecheck: {count} further importer(s) not judged: {files}",
+      "de": "typecheck: {count} weitere Importeur(e) nicht beurteilt: {files}"
+    },
+    "step.start": {
+      "en": "{step}: started",
+      "de": "{step}: begonnen"
+    },
+    "step.running": {
+      "en": "{step}: running, {count} so far, {seconds} s",
+      "de": "{step}: läuft, bisher {count}, {seconds} s"
+    },
+    "step.done": {
+      "en": "{step}: done, {count} in {seconds} s",
+      "de": "{step}: fertig, {count} in {seconds} s"
+    },
+    "step.manifests": {
+      "en": "Cargo manifests",
+      "de": "Cargo-Manifeste"
+    },
+    "step.graph": {
+      "en": "Rust crate graph",
+      "de": "Rust-Crate-Graph"
+    },
+    "step.affected": {
+      "en": "Affected test selection",
+      "de": "Auswahl betroffener Tests"
+    },
+    "step.closure": {
+      "en": "Import closure and gate inputs",
+      "de": "Importhülle und Eingaben der Prüfschritte"
+    },
+    "step.record": {
+      "en": "Input record",
+      "de": "Eingabevermerk"
+    },
+    "tests.omitted": {
+      "en": "{count} affected tests not run (limit), listed in {list}; the verdict covers only what ran",
+      "de": "{count} betroffene Tests nicht ausgeführt (Grenze), aufgelistet in {list}; das Urteil gilt nur für das Ausgeführte"
+    },
+    "tests.affected-unrecorded": {
+      "en": "Affected tests not selected, the recheck cannot watch them: {reason}",
+      "de": "Betroffene Tests nicht gewählt, die Nachprüfung kann sie nicht beobachten: {reason}"
+    },
+    "tests.progress": {
+      "en": "tests: {done} of {parts} parts done, {files} of {total} files",
+      "de": "tests: {done} von {parts} Teilen fertig, {files} von {total} Dateien"
+    },
+    "tests.estimate": {
+      "en": "(about {seconds} s left, from the parts finished so far)",
+      "de": "(noch etwa {seconds} s, nach den bisher fertigen Teilen)"
+    },
+    "tests.unplaced": {
+      "en": "{count} affected tests not run (no worker), listed in {list}; the verdict covers only what ran",
+      "de": "{count} betroffene Tests nicht ausgeführt (kein Worker), aufgelistet in {list}; das Urteil gilt nur für das Ausgeführte"
+    },
     "tests.affected-refused": {
       "en": "Affected tests not selected, only the declared tests run: {reason}",
       "de": "Betroffene Tests nicht gewählt, es laufen nur die deklarierten Tests: {reason}"
-    },
-    "tests.truncated": {
-      "en": "{count} declared tests found, running the first {maximum}",
-      "de": "{count} deklarierte Tests gefunden, es laufen die ersten {maximum}"
     },
     "tests.failed": {
@@ live 396, new 536 @@
       "en": "tests: failed, but no test file reported a failure and nothing was printed; run `repo test-file` on the affected test files to see why",
       "de": "tests: fehlgeschlagen, aber keine Testdatei meldete einen Fehler und es wurde nichts ausgegeben; `repo test-file` auf den betroffenen Tes⟨25 more…⟩
+    },
+    "tests.no-result": {
+      "en": "the test command ended with exit {exit} and printed no readable result: {lines}",
+      "de": "der Testbefehl endete mit Exit {exit} und gab kein lesbares Ergebnis aus: {lines}"
+    },
+    "tests.unanswered": {
+      "en": "{file}: not verified, {missing}",
+      "de": "{file}: nicht verifiziert, {missing}"
+    },
+    "taken-back.refused": {
+      "en": "{path}: the stage takes back what {landing} landed: {back} removed line(s) are back and {missing} added line(s) are gone, for example back «{example}», gone 
+  ⤷ «{lost}»",
+      "de": "{path}: die Stage nimmt zurück, was {landing} gelandet hat: {back} entfernte Zeile(n) sind wieder da und {missing} hinzugefügte fehlen, zum Beispiel wieder 
+  ⤷ da «{example}», fehlt «{lost}»"
+    },
+    "taken-back.extended": {
+      "en": "{path}: the stage changes {missing} line(s) that {landing} added, for example «{lost}» (noted, not refused)",
+      "de": "{path}: die Stage ändert {missing} Zeile(n), die {landing} hinzugefügt hat, zum Beispiel «{lost}» (vermerkt, nicht abgelehnt)"
+    },
+    "taken-back.declared": {
+      "en": "{path}: taken back on purpose from {landing}: {reason}",
+      "de": "{path}: absichtlich von {landing} zurückgenommen: {reason}"
+    },
+    "taken-back.generated": {
+      "en": "{count} generated file(s) not compared with earlier landings: {files}",
+      "de": "{count} erzeugte Datei(en) nicht mit früheren Landungen verglichen: {files}"
+    },
+    "conflict.stage": {
+      "en": "  staged: {path}",
+      "de": "  vorbereitet: {path}"
+    },
+    "conflict.live": {
+      "en": "  live: {path}",
+      "de": "  live: {path}"
+    },
+    "conflict.base": {
+      "en": "  base: {path}",
+      "de": "  Basis: {path}"
+    },
+    "totals.drifted": {
+      "en": "Landed on {count} file(s) of the live tree that changed after the checks had read them: {paths}",
+      "de": "Gelandet auf {count} Datei(en) des Live-Stands, die sich geändert haben, nachdem die Prüfungen sie gelesen hatten: {paths}"
+    },
+    "totals.merged": {
+      "en": "Merged: {path} (the other change on live: {time}, from {from})",
+      "de": "Zusammengeführt: {path} (die andere Änderung auf Live: {time}, aus {from})"
+    },
+    "merged.unknown": {
+      "en": "unknown",
+      "de": "unbekannt"
+    },
+    "taken-back.help": {
+      "en": "{count} landed change(s) would be taken back; nothing was built. Bring the files up to date with the landed text, or name each path in stage.json takesBack 
+  ⤷ with its reason",
+      "de": "{count} gelandete Änderung(en) würden zurückgenommen; nichts wurde gebaut. Die Dateien auf den gelandeten Stand bringen oder jeden Pfad in stage.json 
+  ⤷ takesBack mit Begründung nennen"
     },
     "tests.not-verified": {
@@ live 472, new 664 @@
       "en": "Every warm overlay of the pool {lane} is in use by another run",
       "de": "Jedes warme Overlay des Pools {lane} wird von einem anderen Lauf benutzt"
+    },
+    "overlay.member-link": {
+      "en": "The stage changes {path}, which the workspace link {link} ({name}) reaches; that link in the node_modules of a member folder leads into the live checkout, so
+  ⤷  the overlay would judge live bytes",
+      "de": "Die Stage ändert {path}, das der Workspace-Link {link} ({name}) erreicht; dieser Link in den node_modules eines Mitgliedsordners führt in den Live-Checkout, 
+  ⤷ das Overlay würde also Live-Bytes beurteilen"
+    },
+    "overlay.member-loose": {
+      "en": "{count} workspace link(s) in the node_modules of member folders lead into the live checkout (first {link}, {name}); the stage touches nothing they reach",
+      "de": "{count} Workspace-Link(s) in den node_modules von Mitgliedsordnern führen in den Live-Checkout (zuerst {link}, {name}); die Stage berührt nichts, was sie 
+  ⤷ erreichen"
+    },
+    "overlay.retire.missing": {
+      "en": "There is no warm overlay of that name",
+      "de": "Es gibt kein warmes Overlay mit diesem Namen"
+    },
+    "overlay.retire.in-use": {
+      "en": "A run holds this overlay",
+      "de": "Ein Lauf hält dieses Overlay"
+    },
+    "overlay.retire.queued": {
+      "en": "A run waits for an overlay",
+      "de": "Ein Lauf wartet auf ein Overlay"
+    },
+    "overlay.retire.last-finished": {
+      "en": "This is the only finished overlay",
+      "de": "Dies ist das einzige fertige Overlay"
+    },
+    "overlay.retire.last-used": {
+      "en": "This overlay was used most recently",
+      "de": "Dieses Overlay wurde zuletzt benutzt"
+    },
+    "overlay.retire.declined": {
+      "en": "The caller declined while the overlay was locked",
+      "de": "Der Aufrufer hat abgelehnt, während das Overlay gesperrt war"
     },
     "overlay.queued": {
```

### `📚️library/🏗️build/🚉️land/🧬️native/📖️texts/🔣️.json`  — new file (14 lines)

```diff
@@ live 1, new 1 @@
+{
+ "version": 1,
+ "id": "land-native",
+ "languages": [
+  "en",
+  "de"
+ ],
+ "messages": {
+  "stale": {
+   "en": "{count} file(s) of this landing are built into the native repo program: {files}. The installed repo is out of date afterwards.",
+   "de": "{count} Datei(en) dieser Landung werden in das native Programm repo eingebaut: {files}. Die installierte repo ist danach veraltet."
+  }
+ }
+}
```

### `📚️library/🏗️build/🚉️land/🩺️live-gaps/📖️texts/🔣️.json`  — new file (54 lines)

```diff
@@ live 1, new 1 @@
+{
+ "version": 1,
+ "id": "land-live-gaps",
+ "languages": [
+  "en",
+  "de"
+ ],
+ "messages": {
+  "check.tool": {
+   "en": "tool check of the live tree",
+   "de": "Werkzeugprüfung des Live-Stands"
+  },
+  "check.imports": {
+   "en": "library imports of the live tree",
+   "de": "Bibliotheks-Importe des Live-Stands"
+  },
+  "check.manifests": {
+   "en": "Cargo manifests of the live tree",
+   "de": "Cargo-Manifeste des Live-Stands"
+  },
+  "running": {
+   "en": "{check}: still running ({seconds} s)",
+   "de": "{check}: läuft noch ({seconds} s)"
+  },
+  "passed": {
+   "en": "{check}: no gap ({seconds} s)",
+   "de": "{check}: keine Lücke ({seconds} s)"
+  },
+  "gaps": {
+   "en": "{check}: {count} gap(s) ({seconds} s)",
+   "de": "{check}: {count} Lücke(n) ({seconds} s)"
+  },
+  "not-run": {
+   "en": "{check}: NOT RUN ({seconds} s): {reason}",
+   "de": "{check}: NICHT GELAUFEN ({seconds} s): {reason}"
+  },
+  "missing": {
+   "en": "{file} names {target}, which is not on the live tree",
+   "de": "{file} nennt {target}, das auf dem Live-Stand fehlt"
+  },
+  "closed": {
+   "en": "{gap} (this landing closes it)",
+   "de": "{gap} (diese Landung schließt das)"
+  },
+  "older": {
+   "en": "older gaps, not judged: {count} ({names}); full list: {log}",
+   "de": "ältere Lücken, nicht beurteilt: {count} ({names}); vollständige Liste: {log}"
+  },
+  "ended": {
+   "en": "The live tree has {count} gap(s) that this landing does not close; nothing was built",
+   "de": "Der Live-Stand hat {count} Lücke(n), die diese Landung nicht schließt; nichts wurde gebaut"
+  }
+ }
+}
```

### `📚️library/🏗️build/⚙️operations/🔣️catalog.json` (18 lines)  · tool file

```diff
@@ live 119, new 119 @@
     },
     {
-      "name": "--rebase",
+      "name": "--no-rebase",
       "value": "none",
       "operations": ["land"],
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-      "description": { "en": "Rebase a staged file whose live version changed by a three-way merge instead of refusing; a conflict still refuses.", "de": "Überträgt eine 
-  ⤷ vorbereitete Datei, deren Live-Version sich geändert hat, per Drei-Wege-Zusammenführung statt abzulehnen; ein Konflikt lehnt weiterhin ab." }
+      "description": { "en": "Refuse a staged file whose live version changed instead of merging it three-way, which is the default.", "de": "Lehnt eine vorbereitete 
+  ⤷ Datei ab, deren Live-Version sich geändert hat, statt sie per Drei-Wege-Zusammenführung zu übertragen, was der Standard ist." }
+    },
+    {
+      "name": "--resolve-added-lines",
+      "value": "none",
+      "operations": ["land"],
+      "description": { "en": "Resolve a merge conflict by itself where one side only added lines beside the lines the other changed, also where their order may count.", 
+  ⤷ "de": "Einen Zusammenführungskonflikt selbst lösen, wo eine Seite nur Zeilen neben den von der anderen geänderten ergänzt hat, auch wo die Reihenfolge zählen kann." }
     },
     {
@@ live 1529, new 1535 @@
       "kernel": "runtime",
       "requires": "none",
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…149⟩se <id> | status | baseline [--json] [--dry-run] [--hold] [--await-release] [--outage] [--rebase] [--no-wait] [--bench] [--list] [--lane <lane>] [--title <title>] 
-  ⤷ [--wave <wave>]",
+⟨…149⟩se <id> | status | baseline [--json] [--dry-run] [--hold] [--await-release] [--outage] [--no-rebase] [--resolve-added-lines] [--no-wait] [--bench] [--list] [--lane 
+  ⤷ <lane>] [--title <title>] [--wave <wave>]",
       "summary": { "en": "Land a staged changeset only once it holds: check it against a scratch overlay of the live tree, then apply all files atomic⟨348 more…⟩
       "dryRun": true,
       "progress": true,
       "cancellable": true,
-      "flags": ["--json", "--dry-run", "--hold", "--await-release", "--outage", "--rebase", "--no-wait", "--bench", "--list", "--lane", "--title", "--wave"],
+      "flags": ["--json", "--dry-run", "--hold", "--await-release", "--outage", "--no-rebase", "--resolve-added-lines", "--no-wait", "--bench", "--list", "--lane", 
+  ⤷ "--title", "--wave"],
       "nativeHandlers": ["land_status::try_run", "land_stage::try_run"],
       "examples": [
@@ live 1568, new 1574 @@
       "notes": [
         {
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…264⟩t; the command compares every base with the live file (a changed file is a stale base and refuses, or with --rebase is merged three-way), builds a scratch overlay 
-  ⤷ (a copy-on-write clone of the framework tree with the staged f⟨1339…⟩
-⟨…1538⟩ may name the stages it needs in after, and a stage left out takes those with it. A batch honours --rebase like a single landing, leaves a stage with an invalid 
-  ⤷ stage.json out with the reason and ⟨94…⟩
+⟨…264⟩t; the command compares every base with the live file (a changed file is a stale base and is merged three-way, lines added beside a changed line included; a 
+  ⤷ conflict, or --no-rebase, refuses), builds a scratch overlay (a copy-on-write clone of the framework tree with the staged f⟨1341…⟩
+⟨…1593⟩ may name the stages it needs in after, and a stage left out takes those with it. A batch merges stale bases like a single landing, leaves a stage with an invalid 
+  ⤷ stage.json out with the reason and ⟨94…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…282⟩rgleicht jede Basis mit der Live-Datei (eine geänderte Datei ist eine veraltete Basis und lehnt ab, mit --rebase wird sie Drei-Wege-zusammengeführt), baut ein 
-  ⤷ Scratch-Overlay (einen Copy-on-Write-Klon des Framework-Baums mit den vorberei⟨1502…⟩
-⟨…1703⟩ Änderungssätze nennen, die er braucht, und ein ausgelassener nimmt diese mit. Ein Stapel beachtet --rebase wie eine einzelne Landung, lässt einen Änderungssatz 
-  ⤷ mit ungültiger stage.json mit Begründung aus und landet den Re⟨95…⟩
+⟨…282⟩rgleicht jede Basis mit der Live-Datei (eine geänderte Datei ist eine veraltete Basis und wird Drei-Wege-zusammengeführt, auch bei neben einer geänderten Zeile 
+  ⤷ ergänzten Zeilen; ein Konflikt oder --no-rebase lehnt ab), baut ein Scratch-Overlay (einen Copy-on-Write-Klon des Framework-Baums mit den vorberei⟨1515…⟩
+⟨…1772⟩ Änderungssätze nennen, die er braucht, und ein ausgelassener nimmt diese mit. Ein Stapel führt veraltete Basen wie eine einzelne Landung zusammen, lässt einen 
+  ⤷ Änderungssatz mit ungültiger stage.json mit Begründung aus und landet den Re⟨95…⟩
         },
         {
```

### `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧬️schema/🔣️.json` (8 lines)  · tool file

```diff
@@ live 298, new 298 @@
       "detail.no-ready": "no other machine of this platform is Ready",
       "detail.no-cut": "this replica has published no cut yet",
-      "detail.upload": "the upload of the request took too long",
+      "detail.upload-prepare": "the upload of the request took too long: still preparing the inputs after {seconds} s",
+      "detail.upload-missing": "the upload of the request took too long: still asking the store which of {blobs} blobs it lacks after {seconds} s",
+      "detail.upload-write": "the upload of the request took too long: still transferring {blobs} blobs after {seconds} s",
       "detail.too-large": "the result is larger than {maximum} bytes",
       "detail.log-upload-refused": "The cache rejected the full test log (HTTP {status}).",
@@ live 332, new 334 @@
       "detail.no-ready": "kein anderer Rechner dieser Plattform ist Ready",
       "detail.no-cut": "dieses Replikat hat noch keinen Schnitt veröffentlicht",
-      "detail.upload": "das Hochladen der Anfrage dauerte zu lange",
+      "detail.upload-prepare": "das Hochladen der Anfrage dauerte zu lange: nach {seconds} s wurden noch die Eingaben vorbereitet",
+      "detail.upload-missing": "das Hochladen der Anfrage dauerte zu lange: nach {seconds} s war noch offen, welche von {blobs} Blobs dem Speicher fehlen",
+      "detail.upload-write": "das Hochladen der Anfrage dauerte zu lange: nach {seconds} s wurden noch {blobs} Blobs übertragen",
       "detail.too-large": "das Ergebnis ist größer als {maximum} Bytes",
       "detail.log-upload-refused": "Der Cache hat das vollständige Testprotokoll abgelehnt (HTTP {status}).",
```

### `📚️library/🏗️build/🗂️suites/🔣️.json` (1 lines)  · tool file

```diff
@@ live 241, new 241 @@
         "🏡️resident/🧪️tests/🏛️service/🟦️.ts": "setup-sdk",
         "🏡️resident/📜️journal/🔭️world/🧪️tests/🟦️.ts": "setup-sdk",
+        "🏡️resident/📜️journal/🧪️tests/🔇️deaf-watcher/🟦️.ts": "setup-sdk",
         "🏡️resident/📜️journal/🧪️tests/🎲️fuzz/🟦️.ts": "setup-sdk",
         "🏡️resident/📜️journal/🧪️tests/🟦️.ts": "setup-sdk"
```

### `📚️library/🏗️build/🚉️land/🎭️stage-run/🔁️change-sync/🧬️schema/🔣️.json` (1 lines)  · tool file

```diff
@@ live 4, new 4 @@
   "$comment": "EN: A warm stage overlay is brought up to date from the change journal of the checkout (rows: kind a|m|r|n, directory flag, path) inste⟨3303 more…⟩
   "definitions": {
+    "WalkReason": {"enum": ["disabled", "cold", "forced", "aged", "unreachable", "root", "record-missing", "record-unreadable", "record-version", "record-open", 
+  ⤷ "no-cursor", "gate-writes", "listing-failed", "marker-missing", "marker-unreadable", "marker-version", "marker-record", "killed-mirror", "folder-missing", "no-service", 
+  ⤷ "starting", "stale", "untrusted", "excluded", "epoch", "floor", "gap", "lost", "fence-timeout", "overflow", "remote-file-system", "cancelled"]},
     "Policy": {
       "const": {
```

### `📚️library/🏗️build/🚉️land/🔣️.json` (6 lines)  · tool file

```diff
@@ live 27, new 27 @@
     "staleMinutes": 20
   },
+  "merge": {"tables": ["**/⚙️operations/🔣️catalog.json", "**/📖️texts/🔣️.json"], "recent": ".cache/f/landed-recent.json", "listedDrift": 10},
+  "merge": {"tables": ["**/⚙️operations/🔣️catalog.json", "**/📖️texts/🔣️.json"], "recent": ".cache/f/landed-recent.json", "listedDrift": 10},
+  "takenBack": {"days": 3, "leastCharacters": 8, "generated": {"contracts": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json", "member": 
+  ⤷ "generatorContracts", "also": ["bun.lock", "**/bun.lock", "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🗜️runtime/🔣️.json", 
+  ⤷ "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/📖️help/🗜️runtime/🔣️.json"]}},
   "landings": {"file": "landings.md", "defaultWave": "Landing"},
   "rechecks": {"maximum": 3},
@@ live 66, new 69 @@
     "maximumTests": 24,
     "affected": true,
-    "fleetCircuit": {"infrastructureRefusals": 2},
+    "fleetCircuit": {"infrastructureRefusals": 2, "unsubmittedRefusals": 4},
     "testBudgetMs": 600000,
     "offloadEnvironment": {"SEMIO_TEST_FILE_OFFLOAD": "never"},
@@ live 73, new 76 @@
     "grantWait": {"progressMilliseconds": 30000, "offloadAfterMilliseconds": 45000, "waiting": ["[capacity] waiting", "[capacity] wartet seit"], "repe⟨148 more…⟩
     "benchCommand": ["bench", "latency", "--strict"],
+    "workspaceCheck": {"arguments": ["cargo", "metadata", "--no-deps", "--format-version", "1"], "milliseconds": 120000},
     "remote": {"variable": "SEMIO_LAND_REMOTE", "modes": ["auto", "never"], "typecheckSeconds": 1800, "testSeconds": 900, "parallel": 4, "waitSeconds"⟨342 more…⟩
   },
```

### `📚️library/🏗️build/🚉️land/🧬️schema/🔣️.json` (20 lines)  · tool file

Also changed here by **2-land-stop** (1 lines of its own change). Its lines start with: `"unjudged": {"description": "Further importers the type check did not judge beca`

Also changed here by **3-taken-back-gate** (1 lines of its own change). Its lines start with: `"takesBack": {"description": "Paths this stage takes back on purpose from an ear`

```diff
@@ live 48, new 48 @@
       "type": "object",
       "additionalProperties": false,
-      "required": ["version", "areas", "fallbackArea", "cadence", "locks", "landings", "rechecks", "hold", "recheck", "verify", "publication", "overlay", "gates", 
-  ⤷ "limits", "refusedSegments"],
+      "required": ["version", "areas", "fallbackArea", "cadence", "locks", "landings", "rechecks", "hold", "recheck", "verify", "publication", "overlay", "gates", 
+  ⤷ "limits", "refusedSegments", "takenBack", "merge"],
       "properties": {
+        "merge": {"description": "The merge of a stale file: the JSON tables whose members have no order (globs), where the landing script of the machine keeps what it 
+  ⤷ landed lately, and how many files a landing names that it landed on unseen.", "type": "object", "additionalProperties": false, "required": ["tables", "recent", 
+  ⤷ "listedDrift"], "properties": {"tables": {"type": "array", "items": {"type": "string", "minLength": 1}}, "recent": {"type": "string", "minLength": 1}, "listedDrift": 
+  ⤷ {"type": "integer", "minimum": 1, "maximum": 100}}},
+        "takenBack": {"description": "The taken-back check: how many days of landings it reads, how long a line must be to count, and which files it leaves out because 
+  ⤷ the repository generates them.", "type": "object", "additionalProperties": false, "required": ["days", "leastCharacters", "generated"], "properties": {"days": {"type": 
+  ⤷ "integer", "minimum": 1, "maximum": 30}, "leastCharacters": {"type": "integer", "minimum": 1, "maximum": 200}, "generated": {"description": "The files the repository 
+  ⤷ generates: the output roots of the generator contracts (member `member` of the file `contracts`, a path under the checkout) and, in `also`, what no contract names (exact 
+  ⤷ paths or `**/name`). An unreadable list leaves nothing out.", "type": "object", "additionalProperties": false, "required": ["contracts", "member", "also"], "properties": 
+  ⤷ {"contracts": {"type": "string", "minLength": 1}, "member": {"type": "string", "minLength": 1}, "also": {"type": "array", "items": {"type": "string", "minLength": 
+  ⤷ 1}}}}}},
         "version": {"const": 1},
         "areas": {"type": "array", "minItems": 1, "items": {"$ref": "#/definitions/AreaRule"}},
@@ live 151, new 153 @@
           "type": "object",
           "additionalProperties": false,
-          "required": ["scriptExtensions", "rustExtensions", "suiteLaw", "maximumTests", "affected", "fleetCircuit", "testBudgetMs", "offloadEnvironment", 
-  ⤷ "workspaceBound", "grantWait", "benchCommand", "remote", "sideBySide"],
+          "required": ["scriptExtensions", "rustExtensions", "suiteLaw", "maximumTests", "affected", "fleetCircuit", "testBudgetMs", "offloadEnvironment", 
+  ⤷ "workspaceBound", "grantWait", "benchCommand", "workspaceCheck", "remote", "sideBySide"],
           "properties": {
             "sideBySide": {"type": "object", "additionalProperties": false, "required": ["reserveMegabytes", "megabytes"], "properties": {"reserveMega⟨364 more…⟩
@@ live 159, new 161 @@
             "maximumTests": {"type": "integer", "minimum": 1},
             "affected": {"type": "boolean"},
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…24⟩t": {"type": "object", "additionalProperties": false, "required": ["infrastructureRefusals"], "description": "The fleet circuit of one gate run: after 
-  ⤷ `infrastructureRefusals` answ⟨309…⟩
-⟨…420⟩ts the count.", "properties": {"infrastructureRefusals": {"type": "integer", "minimum": 1}}},
+⟨…24⟩t": {"type": "object", "additionalProperties": false, "required": ["infrastructureRefusals", "unsubmittedRefusals"], "description": "The fleet circuit of one gate 
+  ⤷ run: after `infrastructureRefusals` answ⟨529…⟩
+⟨…443⟩ts the count.", "properties": {"infrastructureRefusals": {"type": "integer", "minimum": 1}, "unsubmittedRefusals": {"type": "integer", "minimum": 1, "description": 
+  ⤷ "The same for refusals in a row that never left this machine (`submitted: false`); higher, because one slow upload does not mean a broken fleet."}}},
             "testBudgetMs": {"type": "integer", "minimum": 1000},
             "offloadEnvironment": {"type": "object", "additionalProperties": {"type": "string"}},
             "workspaceBound": {"type": "array", "items": {"type": "string", "minLength": 3}},
             "grantWait": {"type": "object", "additionalProperties": false, "description": "The capacity wait of the test files of one gate run: they q⟨846 more…⟩
+            "workspaceCheck": {"type": "object", "additionalProperties": false, "required": ["arguments", "milliseconds"], "properties": {"arguments": {"type": "array", 
+  ⤷ "minItems": 1, "items": {"type": "string", "minLength": 1}}, "milliseconds": {"type": "integer", "minimum": 1}}},
             "benchCommand": {"type": "array", "minItems": 1, "items": {"type": "string", "minLength": 1}},
             "remote": {"type": "object", "additionalProperties": false, "description": "The fleet run of a gate, one test file at a time. A file a wor⟨1325 more…⟩
@@ live 194, new 197 @@
         "bases": {"type": "object", "additionalProperties": {"oneOf": [{"$ref": "#/definitions/Sha"}, {"type": "null"}]}},
         "deletes": {"type": "array", "items": {"$ref": "#/definitions/Path"}},
+        "takesBack": {"description": "Paths this stage takes back on purpose from an earlier landing, each with its reason; the landing refuses every other one.", "type":
+  ⤷  "array", "items": {"type": "object", "additionalProperties": false, "required": ["path", "reason"], "properties": {"path": {"$ref": "#/definitions/Path"}, "reason": 
+  ⤷ {"type": "string", "minLength": 1, "maxLength": 300}}}},
         "after": {"description": "The ids of the stages of the same batch this stage needs landed before it: a batch lands them first whatever the lis⟨326 more…⟩
       }
@@ live 227, new 231 @@
       "required": ["id", "status", "seconds", "detail"],
       "properties": {
-        "id": {"enum": ["lock-sync", "debug-lines", "dangling-imports", "limits", "typecheck", "rust", "suite-law", "tests", "bench"]},
+        "id": {"enum": ["lock-sync", "debug-lines", "dangling-imports", "tool-check", "limits", "rust-workspace", "typecheck", "rust", "suite-law", "tests", "bench"]},
         "status": {"enum": ["passed", "failed", "skipped", "unverified"]},
         "seconds": {"type": "number", "minimum": 0},
@@ live 233, new 237 @@
         "verdict": {"description": "The one typed verdict of a gate that ran: passed, caused (failed because of the stage, or too large to verify), li⟨189 more…⟩
         "cause": {"description": "Why an unverified gate is unverified: capacity (test files waited past the capacity bound), baseline (the baseline o⟨210 more…⟩
+        "omitted": {"description": "The affected tests the gate did not run because the selection is above its limit: how many, and the file that lists them. The verdict 
+  ⤷ covers only what ran.", "type": "object", "additionalProperties": false, "required": ["count", "list"], "properties": {"count": {"type": "integer", "minimum": 1}, "list":
+  ⤷  {"type": "string", "minLength": 1}}},
+        "unplaced": {"description": "Affected tests no worker took and this machine does not run beyond its share: how many, and the file that lists them.", "type": 
+  ⤷ "object", "additionalProperties": false, "required": ["count", "list"], "properties": {"count": {"type": "integer", "minimum": 1}, "list": {"type": "string", "minLength":
+  ⤷  1}}},
         "unsteady": {"description": "Test files that were red once with the stage and green on their one repeat (they are green on the live tree); rec⟨117 more…⟩
         "notVerified": {"type": "array", "minItems": 1, "items": {"type": "string", "minLength": 1}},
+        "unjudged": {"description": "Further importers the type check did not judge because they lie beyond the limit (every direct importer is judged).", "type": 
+  ⤷ "array", "minItems": 1, "items": {"type": "string", "minLength": 1}},
         "blame": {"description": "The files the caused failures of a failed gate are in, typed from the check itself (never read from its text and nev⟨195 more…⟩
         "reason": {"description": "Why an unverified gate is unverified when it is not its host budget: its test files waited past the capacity bound ⟨289 more…⟩
@@ live 261, new 268 @@
         "unpublished": {"description": "Applied paths the replica of this machine did not publish within the bound (held, or never taken as an edit): ⟨121 more…⟩
         "refusal": {"description": "Why a failed landing was refused: caused (a gate failed because of the stage: restage it) or infrastructure (every⟨208 more…⟩
+        "conflicts": {"description": "The files a three-way merge could not merge, each with the absolute paths of the three texts.", "type": "array", "items": {"type": 
+  ⤷ "object", "additionalProperties": false, "required": ["path", "stage", "live", "base"], "properties": {"path": {"$ref": "#/definitions/Path"}, "stage": {"type": 
+  ⤷ "string"}, "live": {"type": "string"}, "base": {"type": "string"}}}},
+        "merged": {"description": "The files this landing merged with a change of someone else: when that change was made and the landing it came from, null when no 
+  ⤷ record names it.", "type": "array", "items": {"type": "object", "additionalProperties": false, "required": ["path", "at", "from"], "properties": {"path": {"$ref": 
+  ⤷ "#/definitions/Path"}, "at": {"type": "string"}, "from": {"type": ["string", "null"]}}}},
+        "drifted": {"description": "Files the gates read that changed on live after they had read them and that the landing landed on all the same.", "type": "object", 
+  ⤷ "additionalProperties": false, "required": ["count", "paths"], "properties": {"count": {"type": "integer", "minimum": 1}, "paths": {"type": "array", "items": {"type": 
+  ⤷ "string"}}}},
         "causes": {"description": "The causes of an infrastructure refusal, sorted, each once.", "type": "array", "items": {"enum": ["capacity", "base⟨25 more…⟩
       }
```

### `📚️library/🏗️build/🚉️land/🩺️live-gaps/🔣️.json`  — new file (45 lines)

```diff
@@ live 1, new 1 @@
+{
+ "version": 1,
+ "imports": {
+  "roots": [
+   "🧰️framework/🛍️products/🦑️repo",
+   "🧰️framework/🔨️modules/🏃️process",
+   "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"
+  ],
+  "extensions": [
+   ".ts",
+   ".tsx",
+   ".mts",
+   ".mjs"
+  ],
+  "skipped": [
+   "node_modules",
+   "dist",
+   "target",
+   ".cache",
+   "🤖️generated",
+   "🗑️generated",
+   "🧫️fixtures"
+  ],
+  "changedWithinHours": 4,
+  "named": 3,
+  "beside": {
+   "roots": [
+    "🧰️framework/🛍️products/🦑️repo",
+    "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"
+   ],
+   "skipped": [
+    "📚️library"
+   ],
+   "indexFile": "live-gap-imports.json"
+  }
+ },
+ "manifests": {
+  "roots": [
+   "🧰️framework/Cargo.toml",
+   "Cargo.toml"
+  ]
+ },
+ "deadlineMilliseconds": 150000,
+ "progressMilliseconds": 10000
+}
```

### `📚️library/🏗️build/🚉️land/🩺️live-gaps/🧬️schema/🔣️.json`  — new file (13 lines)

```diff
@@ live 1, new 1 @@
+{
+  "$schema": "http://json-schema.org/draft-07/schema#",
+  "title": "What the checks of the live tree look at before a landing builds its overlay",
+  "type": "object", "additionalProperties": false, "required": ["version", "imports", "manifests", "deadlineMilliseconds", "progressMilliseconds"],
+  "properties": {
+    "version": {"const": 1},
+    "imports": {"type": "object", "additionalProperties": false, "required": ["roots", "extensions", "skipped", "changedWithinHours", "named", "beside"], "properties": 
+  ⤷ {"named": {"type": "integer", "minimum": 1}, "beside": {"type": "object", "additionalProperties": false, "required": ["roots", "skipped", "indexFile"], "properties": 
+  ⤷ {"roots": {"type": "array", "items": {"type": "string"}}, "skipped": {"type": "array", "items": {"type": "string"}}, "indexFile": {"type": "string"}}}, 
+  ⤷ "changedWithinHours": {"type": "integer", "minimum": 1}, "roots": {"type": "array", "items": {"type": "string"}}, "extensions": {"type": "array", "items": {"type": 
+  ⤷ "string"}}, "skipped": {"type": "array", "items": {"type": "string"}}}},
+    "manifests": {"type": "object", "additionalProperties": false, "required": ["roots"], "properties": {"roots": {"type": "array", "items": {"type": "string"}}}},
+    "deadlineMilliseconds": {"type": "integer", "minimum": 1},
+    "progressMilliseconds": {"type": "integer", "minimum": 1}
+  }
+}
+
```

### `📚️library/🏗️build/🚉️land/🪟️overlay/🧬️schema/🔣️.json` (3 lines)  · tool file

```diff
@@ live 1, new 1 @@
-{"$schema":"http://json-schema.org/draft-07/schema#","definitions":{"GeneratedDependencyCache":{"enum":[".vite",".vite-temp"]}}}
+{"$schema":"http://json-schema.org/draft-07/schema#","definitions":{
+    "Packages": {"type": "object", "additionalProperties": false, "required": ["version", "folders"], "properties": {"version": {"const": 1}, "folders": {"type": "array",
+  ⤷  "items": {"type": "string"}}}},"GeneratedDependencyCache":{"enum":[".vite",".vite-temp"]}}}
 
```

## Not shown: test data, test programs, generated catalogues

| File | Kind | Lines changed |
|---|---|---|
| `📚️library/🏗️build/⚙️operations/📖️help/🗜️runtime/🔣️.json` | generated | 2 |
| `📚️library/🏗️build/⚙️operations/🗜️runtime/🔣️.json` | generated | 2 |
| `📚️library/🏗️build/⚙️operations/🧪️tests/🧫️fixtures/📖️help/🔣️.json` | test data | 82 |
| `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/📮️submitted/🔣️.json` (new) | test data | 31 |
| `📚️library/🏗️build/🚉️land/🧪️tests/⏳️beside-gates/🔣️.json` (new) | test data | 8 |
| `📚️library/🏗️build/🚉️land/🧪️tests/⏹️early-stop/🔣️.json` (new) | test data | 694 |
| `📚️library/🏗️build/🚉️land/🧪️tests/⏹️early-stop/🧬️.json` (new) | test data | 28 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🗂️workspace-check/🔣️.json` (new) | test data | 145 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🗂️workspace-check/🧬️.json` (new) | test data | 20 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🚫️unanswered-test-file/🔣️.json` | test data | 8 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🛑️fleet-circuit/📮️submitted/🔣️.json` (new) | test data | 296 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🤝️beside/🔣️.json` (new) | test data | 224 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧬️native/🔣️.json` (new) | test data | 91 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧮️test-parts/🔣️.json` (new) | test data | 111 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧮️test-parts/🧬️.json` (new) | test data | 10 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧯️brake/🔣️.json` (new) | test data | 215 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧰️tool-check/🔣️.json` (new) | test data | 123 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧰️tool-check/🧬️.json` (new) | test data | 17 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧵️live-dangling/🔣️.json` (new) | test data | 244 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧵️live-dangling/🧬️.json` (new) | test data | 19 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🩺️live-gaps/🔣️.json` (new) | test data | 135 |
| `📚️library/🏗️build/🦀️rust-change/🧪️tests/🚉️land/🔣️.json` | test data | 5 |
| `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🌐️scheduler/🟦️.ts` | test program | 2 |
| `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/📮️submitted/🐍️.py` (new) | test program | 51 |
| `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/📮️submitted/🟦️.ts` (new) | test program | 77 |
| `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🔮️need-and-wait/🟦️.ts` | test program | 4 |
| `📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🟦️.ts` | test program | 4 |
| `📚️library/🏗️build/🏡️resident/📜️journal/🧪️tests/🔇️deaf-watcher/🟦️.ts` (new) | test program | 42 |
| `📚️library/🏗️build/🏡️resident/📜️journal/🧪️tests/🟦️.ts` | test program | 16 |
| `📚️library/🏗️build/🔬️test-file/🧪️tests/🈵️store-full/🟦️.ts` | test program | 4 |
| `📚️library/🏗️build/🚉️land/✋️hold/🧪️tests/🟦️.ts` | test program | 3 |
| `📚️library/🏗️build/🚉️land/🎭️stage-run/🎰️pool/🧪️tests/👶️child.ts` | test program | 4 |
| `📚️library/🏗️build/🚉️land/🎭️stage-run/🎰️pool/🧪️tests/🧭️walk-reasons.test.ts` (new) | test program | 66 |
| `📚️library/🏗️build/🚉️land/🎭️stage-run/🔁️change-sync/🧪️tests/🟦️.ts` | test program | 5 |
| `📚️library/🏗️build/🚉️land/🎭️stage-run/🧪️tests/📌️nested-dependencies/🟦️.ts` | test program | 5 |
| `📚️library/🏗️build/🚉️land/🎭️stage-run/🧪️tests/📌️workspace-imports/🟦️.ts` (new) | test program | 84 |
| `📚️library/🏗️build/🚉️land/📒️baseline/🧪️tests/🔬️typecheck/🟦️.ts` | test program | 3 |
| `📚️library/🏗️build/🚉️land/📒️baseline/🧪️tests/🛟️unverified/🟦️.ts` | test program | 3 |
| `📚️library/🏗️build/🚉️land/📒️baseline/🧪️tests/🟦️.ts` | test program | 3 |
| `📚️library/🏗️build/🚉️land/📒️baseline/🧪️tests/🩹️retry/🟦️.ts` | test program | 3 |
| `📚️library/🏗️build/🚉️land/📖️live-read/🧪️tests/⚖️law/🟦️.ts` (new) | test program | 37 |
| `📚️library/🏗️build/🚉️land/🛎️claims/🧪️tests/🟦️.ts` | test program | 3 |
| `📚️library/🏗️build/🚉️land/🧪️tests/⏩️fail-fast/🟦️.ts` | test program | 9 |
| `📚️library/🏗️build/🚉️land/🧪️tests/⏳️beside-gates/🟦️.ts` (new) | test program | 49 |
| `📚️library/🏗️build/🚉️land/🧪️tests/⏳️health/🟦️.ts` | test program | 3 |
| `📚️library/🏗️build/🚉️land/🧪️tests/⏹️early-stop/🐍️.py` (new) | test program | 59 |
| `📚️library/🏗️build/🚉️land/🧪️tests/⏹️early-stop/🟦️.ts` (new) | test program | 156 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🌊️drift/🟦️.ts` | test program | 2 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🔁️read-back/🟦️.ts` | test program | 3 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🔁️shared-file/🟦️.ts` | test program | 3 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🗂️suite-tables/🟦️.ts` (new) | test program | 8 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🗂️workspace-check/🐍️.py` (new) | test program | 41 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🗂️workspace-check/🟦️.ts` (new) | test program | 74 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🚫️unanswered-test-file/🐍️.py` | test program | 7 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🚫️unanswered-test-file/🟦️.ts` | test program | 6 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🛑️fleet-circuit/📮️submitted/🐍️.py` (new) | test program | 12 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🛑️fleet-circuit/📮️submitted/🟦️.ts` (new) | test program | 33 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🛑️fleet-circuit/🟦️.ts` | test program | 6 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🟦️.ts` | test program | 45 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🤝️beside/🐍️.py` (new) | test program | 127 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🤝️beside/🟦️.ts` (new) | test program | 158 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧩️per-file/🟦️.ts` | test program | 2 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧬️native/🐍️.py` (new) | test program | 47 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧬️native/🟦️.ts` (new) | test program | 63 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧮️test-parts/🐍️.py` (new) | test program | 25 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧮️test-parts/🟦️.ts` (new) | test program | 174 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧯️brake/🐍️.py` (new) | test program | 34 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧯️brake/🟦️.ts` (new) | test program | 61 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧰️tool-check/🐍️.py` (new) | test program | 26 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧰️tool-check/🟦️.ts` (new) | test program | 81 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧵️live-dangling/🐍️.py` (new) | test program | 27 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🧵️live-dangling/🟦️.ts` (new) | test program | 67 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🩺️live-gaps/🐍️.py` (new) | test program | 62 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🩺️live-gaps/🟦️.ts` (new) | test program | 149 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🩺️live-gaps/🪞️sealed/🟦️.ts` (new) | test program | 33 |
| `📚️library/🏗️build/🚉️land/🪟️overlay/🎰️slots/🧪️tests/🐍️slot-retire.py` (new) | test program | 11 |
| `📚️library/🏗️build/🚉️land/🪟️overlay/🎰️slots/🧪️tests/🗄️retire.test.ts` (new) | test program | 72 |
| `📚️library/🏗️build/🚉️land/🪟️overlay/🔄️refresh/🧪️tests/🟦️.ts` | test program | 39 |
| `📚️library/🏗️build/🚉️land/🪟️overlay/🧪️tests/🗒️packages/🟦️.ts` (new) | test program | 38 |
| `📚️library/🏗️build/🦀️rust-change/🧪️tests/🚉️land/🟦️.ts` | test program | 52 |
| `📚️library/🏗️build/🩺️watchdog/🧪️tests/⚖️cancel-first/🟦️.ts` | test program | 3 |
| `🤝️shared-worktree/🧩️change-group/🧰️tool-check/🧪️tests/🪞️sealed/🟦️.ts` (new) | test program | 29 |

## This part's lines in files shown in another part

- `📚️library/🏗️build/🚉️land/🎭️stage-run/⌨️command/🟦️.ts` (4 lines of this part) is in `2-land-stop.md`
- `📚️library/🏗️build/🚉️land/🕸️round/🟦️.ts` (2 lines of this part) is in `2-land-stop.md`
