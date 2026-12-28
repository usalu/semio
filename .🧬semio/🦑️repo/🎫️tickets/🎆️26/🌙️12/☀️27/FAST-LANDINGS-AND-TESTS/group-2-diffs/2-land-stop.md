# Part 2: land-stop

**What changes for you when you land.** Ctrl-C or SIGTERM on `repo land` and `repo stage` now ends the run in an orderly way (a second signal ends at once), long silent steps report their progress, and the type check says how many importers it did not judge.

**What could go wrong.** A detached process left behind by a cancelled test keeps running, as today, and a cancel handler that does not end in 5 seconds ends the process hard.

**How it is taken back.** It lands as one stage with the other parts, so the normal way back is `repo land rollback <id>` of the whole landing, which restores the earlier bytes and refuses if a landed file changed afterwards. 

**Taken out of this group.** The sweep that ended every process carrying the run's mark is gone, because a shared service started from inside a run would have been killed with it, and with it the whole service-environment part, which only protected against that sweep. A detached process left behind by a cancelled test keeps running, as today.

**For later.** Leftovers could be ended for compilers only, but live already does that by session token (`sweepOrphanedSessionsV1`). A general sweep needs more than service records: a forgotten service has no record; a launchd-started service cannot be told from a detached leftover by its parent; and start times would have to be checked before every signal.

## Diff against live

### `🏃️process/🧪️testing/🏖️sandbox/📁️root/🟦️.ts` (2 lines)  · tool file

```diff
@@ live 87, new 87 @@
   live.set(id, sandbox);
   if (options.disposeAtTestEnd!==false) atTestEnd(() => { sandbox.dispose(); assertNoSandboxImagesAttachedV1(root); });
-  if (!exitHook) { exitHook = true; process.on("exit", disposeAll); for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"] as const) process.once(signal, () => { 
-  ⤷ disposeAll(); process.kill(process.pid, signal); }); }
+  if (!exitHook) { exitHook = true; process.on("exit", disposeAll); for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"] as const) process.once(signal, () => { 
+  ⤷ disposeAll(); if (process.listenerCount(signal) === 0) process.kill(process.pid, signal); }); }
   return sandbox;
 }
```

### `📚️library/🏗️build/⏯️steps/🟦️.ts`  — new file (20 lines)

```diff
@@ live 1, new 1 @@
+/** ⏯️ Long synchronous work as steps: one implementation, run to its end at once or with pauses in which the event loop can take a signal. */
+
+/** 🚰️ Runs stepped work to its end without pausing. */
+export function drainV1<Value>(steps:Generator<unknown,Value>):Value{
+ for(;;){const step=steps.next();if(step.done)return step.value;}
+}
+
+/** 🫁️ Runs stepped work and, every `every` milliseconds of it, gives the event loop a turn, so a signal handler runs; a cancellation then ends the work with the signal's
+  ⤷  reason. */
+export async function drainYieldingV1<Value>(steps:Generator<unknown,Value>,signal?:AbortSignal,every:number=50):Promise<Value>{
+ let since=performance.now();
+ for(;;){
+  const step=steps.next();
+  if(step.done)return step.value;
+  if(performance.now()-since<every)continue;
+  await new Promise<void>(done=>setTimeout(done,0));
+  signal?.throwIfAborted();
+  since=performance.now();
+ }
+}
+
```

### `📚️library/🏗️build/🔬️typecheck/⌨️command/🟦️.ts` (2 lines)  · tool file

```diff
@@ live 111, new 111 @@
   const touched=()=>selected??=(options.paths.length?resolveTypecheckPathsV1(root,directory,options.paths,undefined,environment.SEMIO_SOURCE_SNAPSHOT_⟨32 more…⟩
   if(options.dryRun){
-   const plan=planTypecheckV1(root,touched(),options,ports.run?.cacheDirectory??typecheckCacheDirectoryV1(realpathSync(root),environment)),{groups:_groups,found:_found,..
-  ⤷ .document}=plan,problems=validateTypecheckDocumentV1("Plan",document);
+   const plan=planTypecheckV1(root,touched(),options,ports.run?.cacheDirectory??typecheckCacheDirectoryV1(realpathSync(root),environment)),{groups:_groups,found:_found,di
+  ⤷ rect:_direct,...document}=plan,problems=validateTypecheckDocumentV1("Plan",document);
    if(problems.length)throw refuseTypecheckV1("failed","result.invalid",{details:problems.slice(0,3).join("; ")});
    write(options.json?JSON.stringify(document,null,2):renderTypecheckPlanV1(document,shown));
```

### `📚️library/🏗️build/🔬️typecheck/📇️listing/🟦️.ts` (15 lines)  · tool file

```diff
@@ live 2, new 2 @@
 import {readdirSync,readFileSync,renameSync,statSync,writeFileSync} from "node:fs";
 import {join} from "node:path";
+import {drainV1} from "../../⏯️steps/🟦️.ts";
 
 /** 📇️ What the listing touches; tests count the directory reads. */
@@ live 21, new 22 @@
  * @see ./🧪️tests/🟦️.test.ts the equality with a plain walk and the count of directory reads */
 export function listIndexedFilesV1(roots:readonly string[],rules:ListingRulesV1,indexPath?:string,ports:ListingPortsV1={},control:ListingControlV1={})⟨10 more…⟩
+ return drainV1(listIndexedFileStepsV1(roots,rules,indexPath,ports,control));
+}
+
+/** 🚶️ {@link listIndexedFilesV1} as steps, one per directory, so a driver may let the event loop run between them. */
+export function* listIndexedFileStepsV1(roots:readonly 
+  ⤷ string[],rules:ListingRulesV1,indexPath?:string,ports:ListingPortsV1={},control:ListingControlV1={}):Generator<void,string[]>{
  const signature=signatureOf(rules),known=load(indexPath,signature),next:Record<string,NodeV1>={},found:string[]=[],read=ports.readdir??readdirSync,st⟨60 more…⟩
  let visited=0,changed=false;
- const walk=(directory:string):void=>{
+ function* walk(directory:string):Generator<void,void>{
+  yield;
   control.signal?.throwIfAborted();
   let stamp:number;
@@ live 35, new 42 @@
   next[directory]=node;visited++;control.progress?.(visited);
   for(const name of node.files)found.push(join(directory,name));
-  for(const name of node.dirs)walk(join(directory,name));
- };
- for(const root of roots)walk(root);
+  for(const name of node.dirs)yield* walk(join(directory,name));
+ }
+ for(const root of roots)yield* walk(root);
  if(indexPath!==undefined&&(changed||Object.keys(known).length!==Object.keys(next).length)){
   const temporary=indexPath+"."+process.pid+".tmp";
```

### `📚️library/🏗️build/🔬️typecheck/🟦️.ts` (64 lines)  · tool file

```diff
@@ live 1, new 1 @@
 import {spawn} from "node:child_process";
-import {listIndexedFilesV1,type ListingControlV1} from "./📇️listing/🟦️.ts";
+import {listIndexedFileStepsV1,type ListingControlV1} from "./📇️listing/🟦️.ts";
+import {drainV1,drainYieldingV1} from "../⏯️steps/🟦️.ts";
 import type {withHostCapacityV1} from "../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
 import {createHash} from "node:crypto";
@@ live 33, new 34 @@
 export type TypecheckDiagnosticV1=Readonly<{file:string;line:number;column:number;code:string;message:string;checked:boolean}>;
 /** 📤️ The structured result of one run. */
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…257⟩ostics:readonly TypecheckDiagnosticV1[];unrefreshed?:readonly string[];ran?:TypecheckRanV1}>;
+⟨…257⟩ostics:readonly TypecheckDiagnosticV1[];unrefreshed?:readonly string[];ran?:TypecheckRanV1;unjudged?:readonly string[]}>;
 /** 📍️ Where a run happened: on a fleet worker (its name and the seconds) or here with the reason. */
 export type TypecheckRanV1=Readonly<{where:"fleet"|"local";worker?:string;seconds?:number;reason:string;detail:string}>;
@@ live 153, new 154 @@
 /** 📇️ The files below the scan roots, from the stored listing of the machine cache when `cacheDirectory` is given: only directories whose stamp chang⟨18 more…⟩
  * @see ./📇️listing/🟦️.ts */
-const scanFiles=(root:string,limits:TypecheckPolicyV1,cacheDirectory?:string,control?:ListingControlV1):string[]=>{
+function* scanFileSteps(root:string,limits:TypecheckPolicyV1,cacheDirectory?:string,control?:ListingControlV1):Generator<void,string[]>{
  const roots=limits.scanRoots.map(scan=>resolve(root,scan)).filter(directory=>existsSync(directory));
  if(cacheDirectory!==undefined)try{mkdirSync(cacheDirectory,{recursive:true});}catch{}
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
- return listIndexedFilesV1(roots,{skipDirectories:limits.skipDirectories,accepts:path=>isChecked(path,limits)||isScr⟨235…⟩
+ return yield* listIndexedFileStepsV1(roots,{skipDirectories:limits.skipDirectories,accepts:path=>isChecked(path,limits)||isScr⟨235…⟩
-};
+}
+const 
+  ⤷ scanFiles=(root:string,limits:TypecheckPolicyV1,cacheDirectory?:string,control?:ListingControlV1):string[]=>drainV1(scanFileSteps(root,limits,cacheDirectory,control));
 
-/** 🧭️ Finds the files that import any of the targets, reading only the sources whose size or time changed since the last call (the index lives in the machine cache and 
-  ⤷ survives restarts). */
+/** 🧭️ Finds the files that import any of the targets (`typecheckImporterLevelsV1`, the first level). */
 export function typecheckImportersV1(root:string,targets:readonly string[],cacheDirectory:string,limits:TypecheckPolicyV1=rules):readonly string[]{
- const wanted=new Set(targets.map(keyOf)),indexPath=join(cacheDirectory,"imports.json");
+ return typecheckImporterLevelsV1(root,targets,cacheDirectory,limits)[0]??Object.freeze([]);
+}
+
+/** 🧭️ The importers of the targets by distance: the direct ones first, then those that import them, and so on, each level sorted and each file once; reads only the 
+  ⤷ sources whose size or time changed since the last call (the index lives in the machine cache and survives restarts). */
+export function typecheckImporterLevelsV1(root:string,targets:readonly string[],cacheDirectory:string,limits:TypecheckPolicyV1=rules):readonly (readonly string[])[]{
+ return drainV1(typecheckImporterLevelStepsV1(root,targets,cacheDirectory,limits));
+}
+
+/** 🚶️ {@link typecheckImporterLevelsV1} as steps, one per directory and source file. */
+export function* typecheckImporterLevelStepsV1(root:string,targets:readonly string[],cacheDirectory:string,limits:TypecheckPolicyV1=rules):Generator<void,readonly 
+  ⤷ (readonly string[])[]>{
+ const indexPath=join(cacheDirectory,"imports.json");
  let index:IndexV1={};
  try{index=JSON.parse(readFileSync(indexPath,"utf8")) as IndexV1;}catch{index={};}
- const next:IndexV1={},found:string[]=[];
+ const next:IndexV1={};
  let changed=false;
- for(const path of scanFiles(root,limits,cacheDirectory)){
+ for(const path of yield* scanFileSteps(root,limits,cacheDirectory)){
+  yield;
   if(!isChecked(path,limits)&&!isDeclaration(path,limits))continue;
   const name=posix(relative(root,path)),stat=statSync(path),known=index[name];
@@ live 172, new 185 @@
   if(known===undefined||known[0]!==stat.mtimeMs||known[1]!==stat.size){row=[stat.mtimeMs,stat.size,[...importKeysV1(name,readFileSync(path,"utf8"))]];⟨14 more…⟩
   next[name]=row!;
-  if(!wanted.has(keyOf(name))&&row![2].some(key=>wanted.has(key)))found.push(name);
  }
  if(changed||Object.keys(index).length!==Object.keys(next).length)try{writeAtomic(indexPath,JSON.stringify(next));}catch{}
- return Object.freeze(found.sort());
+ const levels:(readonly string[])[]=[],seen=new Set(targets.map(keyOf));
+ let wanted=new Set(seen);
+ while(wanted.size){
+  const found=Object.entries(next).filter(([name,row])=>!seen.has(keyOf(name))&&row![2].some(key=>wanted.has(key))).map(([name])=>name).sort();
+  if(!found.length)break;
+  levels.push(Object.freeze(found));
+  wanted=new Set(found.map(keyOf));
+  for(const key of wanted)seen.add(key);
+ }
+ return Object.freeze(levels);
 }
 
@@ live 304, new 325 @@
 
 /** 🗒️ Names the files a call checks: the touched ones and, unless refused or too many, their direct importers, grouped by the project each is checked⟨7 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…219⟩ring,Readonly<{project:{id:string;tsconfig:string};files:readonly string[]}>>;found:number}>{
+⟨…219⟩ring,Readonly<{project:{id:string;tsconfig:string};files:readonly string[]}>>;found:number;direct:number;unjudged:readonly string[]}>{
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
- const importers=options.noImporters||!touched.check.length?[]:typecheckImportersV1(root,touched.check,cacheDirectory,limits).filter(file=>!touched.check.includes(file)),
-  ⤷ truncated=importers.length>limits.limits.maximumImporters,used=truncated?[]:importers;
+export function* planTypecheckStepsV1(root:string,touched:TypecheckTouchedV1,options:Pick<TypecheckOptionsV1,"noImporters">,cacheDirectory:string,limits:TypecheckPolicyV1
+  ⤷ =rules):Generator<void,TypecheckPlanV1&Readonly<{groups:ReadonlyMap<string,Readonly<{project:{id:string;tsconfig:string};files:readonly 
+  ⤷ string[]}>>;found:number;direct:number;unjudged:readonly string[]}>>{
+ return drainV1(planTypecheckStepsV1(root,touched,options,cacheDirectory,limits));
+}
+
+/** 🚶️ {@link planTypecheckV1} as steps, so that a run can be cancelled while the importers are indexed. */
+ const levels=options.noImporters||!touched.check.length?[]:(yield* 
+  ⤷ typecheckImporterLevelStepsV1(root,touched.check,cacheDirectory,limits)).map(level=>level.filter(file=>!touched.check.includes(file)));
+ const direct=levels[0]??[],further=levels.slice(1).flat(),room=Math.max(0,limits.limits.maximumImporters-direct.length),used=[...direct,...further.slice(0,room)].sort(),
+  ⤷ unjudged=further.slice(room).sort(),truncated=unjudged.length>0;
  const files=[...new Set([...touched.check,...used])].sort(),groups=new Map<string,{project:{id:string;tsconfig:string};files:string[]}>();
  for(const file of files){const project=typecheckProjectOfV1(file,limits),row:{project:{id:string;tsconfig:string};files:string[]}=groups.get(project.⟨85 more…⟩
- return Object.freeze({version:1,touched:touched.check,importers:used,truncated,project:[...groups.keys()].join(",")||"none",files:Object.freeze(files),groups,found:impor
-  ⤷ ters.length});
+ return Object.freeze({version:1,touched:touched.check,importers:used,truncated,project:[...groups.keys()].join(",")||"none",files:Object.freeze(files),groups,found:direc
+  ⤷ t.length+further.length,direct:direct.length,unjudged:Object.freeze(unjudged)});
 }
 
@@ live 317, new 344 @@
  signalled();
  notice(typecheckTextV1(language,"progress.index",{count:touched.check.length}));
- const plan=planTypecheckV1(root,touched,options,cacheDirectory,limits);
- if(plan.truncated)notice(typecheckTextV1(language,"progress.truncated",{count:plan.found,maximum:limits.limits.maximumImporters}));
+ const plan=await drainYieldingV1(planTypecheckStepsV1(root,touched,options,cacheDirectory,limits),ports.signal);
+ if(plan.truncated)notice(typecheckTextV1(language,"progress.truncated",{count:plan.unjudged.length,direct:plan.direct,maximum:limits.limits.maximumImporters}));
  const diagnostics:TypecheckDiagnosticV1[]=[],unrefreshed:string[]=[],checked=new Set(plan.files);
  recordUsedV1(process.env,plan.files);
@@ live 404, new 431 @@
  signalled();
  const drift=typecheckDriftV1(root,options.declarations?typecheckAllPairsV1(root,limits):touched.pairs),counted=diagnostics.filter(row=>options.allErr⟨40 more…⟩
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…319⟩aximumDiagnostics)),...unrefreshed.length?{unrefreshed:Object.freeze([...unrefreshed])}:{}});
+⟨…319⟩aximumDiagnostics)),...unrefreshed.length?{unrefreshed:Object.freeze([...unrefreshed])}:{},...plan.unjudged.length?{unjudged:plan.unjudged}:{}});
 }
 
@@ live 420, new 447 @@
   else lines.push(typecheckTextV1(language,"row.drift.arity",{declaration:row.declaration,name:row.name,script:row.script,found:row.found??"",expected⟨21 more…⟩
  }
+ if(result.unjudged?.length)lines.push(typecheckTextV1(language,"row.unjudged",{count:result.unjudged.length,files:result.unjudged.slice(0,20).join(", ")}));
  for(const target of result.unrefreshed??[])lines.push(typecheckTextV1(language,"row.unrefreshed",{target}));
  const shared={files:result.files,importers:result.importers,elsewhere:result.elsewhere,seconds:result.seconds};
```

### `📚️library/🏗️build/🚉️land/✂️child/🟦️.ts`  — new file (35 lines)

```diff
@@ live 1, new 1 @@
+import type {ChildProcess} from "node:child_process";
+import policy from "./🔣️.json" with {type:"json"};
+import {landTextV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";
+
+const live=new Set<ChildProcess>();
+const signalGroup=(child:ChildProcess,signal:"SIGTERM"|"SIGKILL"):void=>{try{if(process.platform==="win32"||child.pid===undefined)child.kill(signal);else 
+  ⤷ process.kill(-child.pid,signal);}catch{try{child.kill(signal);}catch{}}};
+let guarding=false;
+
+/** ✂️ Ties a child that was spawned in its own process group to a cancellation: the group is asked to end and killed after the declared grace, and it is killed when this
+  ⤷  process ends first. `ended` takes the ties away once the child has closed.
+ * @see ./🧬️schema/🔣️.json */
+export function landTiedChildV1(child:ChildProcess,signal?:AbortSignal,graceMilliseconds:number=policy.stopGraceMilliseconds):Readonly<{stop:()=>void;ended:()=>void}>{
+ if(!guarding){guarding=true;process.on("exit",()=>{for(const held of live)signalGroup(held,"SIGKILL");});}
+ let hard:ReturnType<typeof setTimeout>|undefined;
+ const stop=():void=>{signalGroup(child,"SIGTERM");hard??=setTimeout(()=>signalGroup(child,"SIGKILL"),graceMilliseconds);};
+ live.add(child);
+ signal?.addEventListener("abort",stop,{once:true});
+ if(signal?.aborted)stop();
+ return Object.freeze({stop,ended:()=>{clearTimeout(hard);signal?.removeEventListener("abort",stop);live.delete(child);}});
+}
+
+/** 🛑️ The cancellation of a command: the first SIGINT or SIGTERM says at once that it ends and aborts; a second one, or `graceMilliseconds` without an end, ends the 
+  ⤷ process. `close` takes the handlers away. */
+export function landCancelV1(say:(key:LandTextKeyV1,values?:Record<string,string|number>)=>void,ports:Readonly<{exit?:(code:number)=>void;graceMilliseconds?:number;on?:(s
+  ⤷ ignal:NodeJS.Signals,listener:()=>void)=>void;off?:(signal:NodeJS.Signals,listener:()=>void)=>void}>={}):Readonly<{signal:AbortSignal;close:()=>void}>{
+ const controller=new AbortController(),grace=ports.graceMilliseconds??policy.cancelGraceMilliseconds,exit=ports.exit??((code:number)=>process.exit(code)),on=ports.on??((
+  ⤷ signal,listener)=>{process.on(signal,listener);}),off=ports.off??((signal,listener)=>{process.off(signal,listener);});
+ let timer:ReturnType<typeof setTimeout>|undefined;
+ const hard=(key:LandTextKeyV1):void=>{say(key);exit(130);};
+ const listener=():void=>{
+  if(controller.signal.aborted)return hard("cancel.hard");
+  say("cancel.first",{seconds:grace/1000});
+  timer=setTimeout(()=>hard("cancel.late"),grace);timer.unref?.();
+  controller.abort();
+ };
+ on("SIGINT",listener);on("SIGTERM",listener);
+ return {signal:controller.signal,close:()=>{clearTimeout(timer);off("SIGINT",listener);off("SIGTERM",listener);}};
+}
+
```

### `📚️library/🏗️build/🚉️land/🎭️stage-run/⌨️command/🟦️.ts` (16 lines)  · tool file

Also changed here by **1-landings-day** (3 lines of its own change). Its lines start with: `import {landBrakeV1} from "../../🧯️brake/🟦️.ts";`; `const brake=landBrakeV1(root,environment);environment=brake.environment;`; `}finally{brake.release();}`

```diff
@@ live 5, new 5 @@
 import {STAGE_RUN_PROTOCOL_V1,stageTestV1,stageTypecheckV1,type StageRunCommandV1,type StageRunLanguageV1,type StageRunResultV1} from "../🟦️.ts";
 import {stageLockV1} from "../🔒️lock/🟦️.ts";
+import {landBrakeV1} from "../../🧯️brake/🟦️.ts";
 import {stageCargoV1,type StageCargoPortsV1} from "../🦀️cargo/🟦️.ts";
 import {stageQuickCheckV1} from "../⚡️quickcheck/🟦️.ts";
 import {refuseStageRunV1,stageRunTextV1} from "../📖️texts/🟦️.ts";
+import {landCancelV1} from "../../✂️child/🟦️.ts";
+import {landTextV1} from "../../📖️texts/🟦️.ts";
 
 /** 🔌️ What the command touches besides the checkout; tests replace them. */
@@ live 47, new 50 @@
 export const renderStageResultV1=(result:StageRunResultV1,language:StageRunLanguageV1):string=>[...result.lines,stageRunTextV1(language,`verdict.${res⟨94 more…⟩
 
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…112⟩ the compilers it spawns run in the build class (`🪜️priority`); Ctrl-C and SIGTERM cancel between files. Exit code: 0 passed, 1 failed, 2 refused, 3 not verified, 
-  ⤷ 130 cancelled. */
+⟨…112⟩ the compilers it spawns run in the build class (`🪜️priority`); Ctrl-C and SIGTERM cancel as a landing does (`landCancelV1`): the running test and its own process 
+  ⤷ tree end (a process that left the tree is never signalled), a second signal or the grace ends the command at once. Exit code: 0 passed, 1 failed, 2 refused, 3 not 
+  ⤷ verified, 130 cancelled. */
 export async function runStageCliV1(root:string,args:readonly string[],environment:NodeJS.ProcessEnv,write:(line:string)=>void=writeResultLineV1,ports⟨41 more…⟩
- const language=resolveLanguageV1(["en","de"] as const,args,environment).language as StageRunLanguageV1,notice=ports.notice??writeDiagnosticLineV1,controller=new 
-  ⤷ AbortController(),abort=():void=>controller.abort();
+ const language=resolveLanguageV1(["en","de"] as const,args,environment).language as StageRunLanguageV1,notice=ports.notice??writeDiagnosticLineV1;
+ const brake=landBrakeV1(root,environment);environment=brake.environment;
  try{
   const options=stageArgumentsV1(args),shown=options.language??language;
-  process.once("SIGINT",abort);process.once("SIGTERM",abort);
+  const cancel=landCancelV1((key,values)=>notice(landTextV1(shown,key,values)));
   let result:StageRunResultV1;
   try{
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…93⟩options.files,language:shown,environment,cwd:ports.directory??process.cwd(),notice,signal:controller.signal,resync:options.resync,...options.stale?{stale:options.sta
-  ⤷ le}:{},...options.store==⟨115…⟩
+⟨…93⟩options.files,language:shown,environment,cwd:ports.directory??process.cwd(),notice,signal:cancel.signal,resync:options.resync,...options.stale?{stale:options.stale}:
+  ⤷ {},...options.store==⟨115…⟩
    result=await ({test:stageTestV1,typecheck:stageTypecheckV1,lock:stageLockV1,cargo:stageCargoV1,quickcheck:(input:Parameters<typeof stageQuickCheckV⟨71 more…⟩
-  }finally{process.off("SIGINT",abort);process.off("SIGTERM",abort);}
+  }finally{cancel.close();}
   write(options.json?JSON.stringify(result,null,2):renderStageResultV1(result,shown));
   return result.status==="passed"?0:result.status==="failed"?1:result.status==="unverified"?3:result.status==="banned"?5:130;
@@ live 64, new 68 @@
   notice(renderRepoErrorV1(error,language));
   return error.code==="cancelled"?130:2;
- }
+ }finally{brake.release();}
 }
 
```

### `📚️library/🏗️build/🚉️land/🕸️round/🟦️.ts` (30 lines)  · tool file

```diff
@@ live 4, new 4 @@
 import {connectChangeJournalV1} from "../../🏡️resident/📜️journal/🟦️.ts";
 import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
-import {rustGraphRoundV1} from "../../🦀️rust-change/🟦️.ts";
+import {rustGraphRoundV1,rustGraphYieldingV1} from "../../🦀️rust-change/🟦️.ts";
 import {rustManifestIndexV1,rustOverlayManifestsV1,rustSlowStepV1} from "../../🦀️rust-change/🗂️manifests/🟦️.ts";
 import {rustTextV1} from "../../🦀️rust-change/📖️texts/🟦️.ts";
@@ live 10, new 10 @@
 import {selectAffectedTestsV1} from "../../🔬️test-file/🎯️affected/🟦️.ts";
 import type {LandChangesetV1,LandPolicyV1} from "../🟦️.ts";
-import type {LandLanguageV1} from "../📖️texts/🟦️.ts";
+import {landTextV1,type LandLanguageV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";
 
 type SayV1=Readonly<{language:LandLanguageV1;notice:(line:string)=>void}>;
+
+/** 👣️ One named step before the gates: a line when it starts, one at least every `every` milliseconds while it runs (from its own `tick`, and from a timer while it 
+  ⤷ yields), and one with its count and seconds when it ends. */
+export async function landStepV1<Value>({language,notice}:SayV1,step:LandTextKeyV1,work:(tick:(count:number)=>void)=>Promise<Value>,count:(value:Value)=>number,now:()=>nu
+  ⤷ mber=Date.now,every:number=10000):Promise<Value>{
+ const begin=now(),name=landTextV1(language,step);
+ let last=begin,seen=0;
+ const say=():void=>{last=now();notice(landTextV1(language,"step.running",{step:name,count:seen,seconds:Math.round((last-begin)/1000)}));};
+ notice(landTextV1(language,"step.start",{step:name}));
+ const timer=setInterval(say,every);
+ try{
+  const value=await work(done=>{seen=done;if(now()-last>=every)say();});
+  notice(landTextV1(language,"step.done",{step:name,count:count(value),seconds:Math.round((now()-begin)/100)/10}));
+  return value;
+ }finally{clearInterval(timer);}
+}
 
 /** 🔂️ Runs one round of a landing under one graph per tree; a changeset without Rust prepares nothing. */
@@ live 19, new 33 @@
  if(!changeset.entries.some(entry=>input.limits.gates.rustExtensions.some(extension=>entry.path.endsWith(extension))))return work();
  const {RESIDENT_EXCLUDES_V1}=await import("../../🏡️resident/⌨️command/🟨️.mjs");
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
- const {manifests}=await rustManifestIndexV1({root,file:machinePathV1(root,".cache","land","cargo-manifests.json"),⟨243…⟩
-⟨…155⟩t.environment),coverage:RESIDENT_EXCLUDES_V1,...input.signal?{signal:input.signal}:{},tick:rustSlowStepV1((seconds,folders:number)=>notice(rustTextV1(language,"prog
-  ⤷ ress.manifests",{folders,seconds})))});
+ const {manifests}=await landStepV1(input,"step.manifests",tick=>rustManifestIndexV1({root,file:machinePathV1(root,".cache","land","cargo-manifests.json"),⟨164…⟩
+⟨…195⟩t.environment),coverage:RESIDENT_EXCLUDES_V1,...input.signal?{signal:input.signal}:{},tick}),index=>index.manifests.length);
- return rustGraphRoundV1({manifests:new Map([[resolve(root),manifests],[resolve(overlay),rustOverlayManifestsV1(manifests,overlay,changeset.entries)]]),tick:rustSlowStepV
-  ⤷ 1((seconds,done:number,total:number)=>notice(rustTextV1(language,"progress.crates",{done,total,seconds})))},work);
+ const lists=new Map([[resolve(root),manifests],[resolve(overlay),rustOverlayManifestsV1(manifests,overlay,changeset.entries)]]);
+ const graphs=await landStepV1(input,"step.graph",async tick=>{
+  const found=new Map<string,Awaited<ReturnType<typeof rustGraphYieldingV1>>>();
+  for(const [tree,list] of lists)found.set(tree,await rustGraphYieldingV1(tree,{manifests:list,tick:done=>tick(done),...input.signal?{signal:input.signal}:{}}));
+  return found;
+ },found=>[...found.values()].reduce((sum,graph)=>sum+graph.directories.size,0));
+ return rustGraphRoundV1({manifests:lists,graphs},work);
 }
 
@@ live 27, new 47 @@
 
 /** 🎯️ The affected tests of a changeset in its overlay, saying how far the selection is when it takes long. */
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…1⟩xport const landSelectAffectedV1=(request:Readonly<{overlay:string;paths:readonly string[]}>,{language,notice}:SayV1):Promise<readonly 
-  ⤷ string[]>=>selectAffectedTestsV1(request.over⟨265…⟩
-⟨…171⟩quest.overlay,request.paths,readTestFileTablesV1(request.overlay),readTestFilePolicyV1(),{progress:rustSlowStepV1((seconds,done:number,total:number,tests:number)=>n
-  ⤷ otice(rustTextV1⟨95…⟩
+⟨…1⟩xport const landSelectAffectedV1=(request:Readonly<{overlay:string;paths:readonly string[];signal?:AbortSignal}>,{language,notice}:SayV1):Promise<readonly 
+  ⤷ string[]>=>selectAffectedTestsV1(request.over⟨322…⟩
+⟨…191⟩quest.overlay,request.paths,readTestFileTablesV1(request.overlay),readTestFilePolicyV1(),{ranked:true,...request.signal?{signal:request.signal}:{},progress:rustSlow
+  ⤷ StepV1((seconds,done:number,total:number,tests:number)=>notice(rustTextV1⟨95…⟩
 
```

### `📚️library/🏗️build/🦀️rust-change/🗂️manifests/🟦️.ts` (5 lines)  · tool file

```diff
@@ live 6, new 6 @@
 import type {ChangeCursorV1,ChangeRowV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/🟦️.ts";
 import type {ChangeCoverageV1} from "../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📜️changes/coverage.ts";
-import {rustFindManifestsV1} from "../🧭️ownership/🟦️.ts";
+import {rustFindManifestStepsV1,rustFindManifestsV1} from "../🧭️ownership/🟦️.ts";
+import {drainYieldingV1} from "../../⏯️steps/🟦️.ts";
 import policy from "../🔣️.json" with {type:"json"};
 
@@ live 55, new 56 @@
  }
  const cursor=await journal.cursorCovered?.([""],coverage,signal).catch(quiet);
- const found=rustFindManifestsV1(root,limits,"",input.tick);
+ const found=await drainYieldingV1(rustFindManifestStepsV1(root,limits,"",input.tick),signal);
  if(cursor!==undefined&&!("exact" in cursor))save(cursor,found);
  return {manifests:[...found].sort(),walked:true};
```

### `📚️library/🏗️build/🦀️rust-change/🚦️gate/🟦️.ts` (9 lines)  · tool file

```diff
@@ live 1, new 1 @@
 import {spawn} from "node:child_process";
+import {landTiedChildV1} from "../../🚉️land/✂️child/🟦️.ts";
 import {CARGO_LAND_OVERLAY_VARIABLE_V1} from "../../../🗂️workspaces/🦀️cargo/🟦️.ts";
 import {existsSync,readFileSync,readdirSync,statSync} from "node:fs";
@@ live 126, new 127 @@
 export const rustSpawnV1:RustLocalPortV1=request=>new Promise((resolve,reject)=>{
  const door=request.door??rustDoorV1(request),rule=rules.gate.cores,pattern=new RegExp(rule.admission,"u"),bound=healthEnvironmentV1(process.env);
@@ long line, only the changed parts (⟨…n⟩ = n characters left out) @@
-⟨…466⟩1]:request.overlay}:{}},stdio:["ignore","pipe","pipe"],detached:process.platform!=="win32",...request.signal?{signal:request.signal}:{}});
+⟨…466⟩1]:request.overlay}:{}},stdio:["ignore","pipe","pipe"],detached:process.platform!=="win32"});
  const out:Buffer[]=[];let size=0,text="",decided=request.admitted===undefined;
- const stop=():void=>{try{if(process.platform==="win32"||child.pid===undefined)child.kill();else process.kill(-child.pid,"SIGTERM");}catch{try{child.kill();}catch{}}};
+ const tied=landTiedChildV1(child);
+ const stop=tied.stop;
  const take=(chunk:Buffer):void=>{if(size<rules.affected.maximumBytes){out.push(chunk);size+=chunk.length;}};
  const watch=(chunk:Buffer):void=>{
@@ live 141, new 143 @@
  child.stdout?.on("data",take);child.stderr?.on("data",watch);
  request.signal?.addEventListener("abort",stop,{once:true});
+ if(request.signal?.aborted)stop();
  child.on("error",reject);
- child.on("close",(code,signal)=>resolve({exitCode:code??1,...signal===null?{}:{signal},output:Buffer.concat(out).toString("utf8")}));
+ child.on("close",(code,signal)=>{tied.ended();request.signal?.removeEventListener("abort",stop);if(request.signal?.aborted)return 
+  ⤷ reject(request.signal.reason);resolve({exitCode:code??1,...signal===null?{}:{signal},output:Buffer.concat(out).toString("utf8")});});
 });
 
```

### `📚️library/🏗️build/🦀️rust-change/🟦️.ts` (17 lines)  · tool file

```diff
@@ live 5, new 5 @@
 import schema from "./🧬️schema/🔣️.json" with {type:"json"};
 import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
-import {rustOwnerOfPathV1,rustOwnersV1,rustReadCratesV1,rustReadManifestV1,type RustCrateRowV1} from "./🧭️ownership/🟦️.ts";
+import {rustFindManifestStepsV1,rustOwnerOfPathV1,rustOwnersV1,rustReadCrateStepsV1,rustReadCratesV1,rustReadManifestV1,type RustCrateRowV1} from "./🧭️ownership/🟦️.ts";
+import {drainYieldingV1} from "../⏯️steps/🟦️.ts";
 import {rustLockSelectionV1,rustWorkspaceSelectionV1} from "./🔒️lock/🟦️.ts";
 import {rustManifestObservableV1} from "./📜️manifest/🟦️.ts";
@@ live 65, new 66 @@
 
 /** 🔂️ What one round of a landing shares: the manifest list per tree, the reader and the progress of a graph read. */
-export type RustGraphRoundV1=Readonly<{manifests?:ReadonlyMap<string,readonly string[]>;read?:typeof rustReadCratesV1;tick?:(done:number,total:number)=>void}>;
+export type RustGraphRoundV1=Readonly<{graphs?:ReadonlyMap<string,RustGraphV1>;manifests?:ReadonlyMap<string,readonly string[]>;read?:typeof 
+  ⤷ rustReadCratesV1;tick?:(done:number,total:number)=>void}>;
 const round=new AsyncLocalStorage<RustGraphRoundV1&Readonly<{graphs:Map<string,RustGraphV1>}>>();
 /** 🔂️ Runs one round: inside it each tree's graph is read once and handed to every later asker; the next round reads again, so no graph outlives the ⟨74 more…⟩
-export const rustGraphRoundV1=<Value>(input:RustGraphRoundV1,work:()=>Value):Value=>round.run({...input,graphs:new Map()},work);
+export const rustGraphRoundV1=<Value>(input:RustGraphRoundV1,work:()=>Value):Value=>round.run({...input,graphs:new Map(input.graphs)},work);
+
+const graphOfCratesV1=(crates:ReadonlyMap<string,RustCrateRowV1>):RustGraphV1=>rustGraphOfIndexV1({byDirectory:new 
+  ⤷ Map([...crates].map(([directory,row])=>[directory,row.name] as const)),dependencies:new Map([...crates.values()].map(row=>[row.name,row.needs] as const)),workspaces:new 
+  ⤷ Map([...crates.values()].map(row=>[row.name,row.workspace] as const)),owners:rustOwnersV1(crates)});
+
+/** 🫁️ The graph of {@link rustGraphV1} read in steps that let the event loop run, for a round that hands it to every later asker. */
+export async function rustGraphYieldingV1(root:string,input:Readonly<{manifests?:readonly 
+  ⤷ string[];tick?:(done:number,total:number)=>void;signal?:AbortSignal}>={}):Promise<RustGraphV1>{
+ const manifests=input.manifests??await drainYieldingV1(rustFindManifestStepsV1(root,rules),input.signal);
+ return graphOfCratesV1(await drainYieldingV1(rustReadCrateStepsV1(root,rules,manifests,input.tick),input.signal) as ReadonlyMap<string,RustCrateRowV1>);
+}
 
 /** 🗺️ The graph of the crates below the policy roots of a checkout: manifests read as TOML, each crate linked to its Cargo workspace and to the sourc⟨48 more…⟩
@@ live 75, new 84 @@
  if(known!==undefined)return known;
  const crates=(held?.read??rustReadCratesV1)(root,rules,held?.manifests?.get(key),held?.tick) as ReadonlyMap<string,RustCrateRowV1>;
- const graph=rustGraphOfIndexV1({byDirectory:new Map([...crates].map(([directory,row])=>[directory,row.name] as const)),dependencies:new 
-  ⤷ Map([...crates.values()].map(row=>[row.name,row.needs] as const)),workspaces:new Map([...crates.values()].map(row=>[row.name,row.workspace] as 
-  ⤷ const)),owners:rustOwnersV1(crates)});
+ const graph=graphOfCratesV1(crates);
  held?.graphs.set(key,graph);
  return graph;
```

### `📚️library/🏗️build/🦀️rust-change/🧭️ownership/🟦️.ts` (30 lines)  · tool file

```diff
@@ live 1, new 1 @@
 import {closeSync,constants,fstatSync,openSync,opendirSync,readSync,type Stats} from "node:fs";
+import {drainV1} from "../../⏯️steps/🟦️.ts";
 import {join,posix} from "node:path";
 import {runtimeParseTomlV1} from "../../../../../../../📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
@@ live 124, new 125 @@
 /** 🔎️ The manifests (tree-relative paths, packages and workspaces alike) below the policy roots, or below the folder `from`; folders of the policy ex⟨91 more…⟩
 export function rustFindManifestsV1(root:string,limits:RustLimitsV1=policy,from="",tick:(folders:number)=>void=()=>{}):readonly string[]{
+ return drainV1(rustFindManifestStepsV1(root,limits,from,tick));
+}
+
+/** 🚶️ The walk of {@link rustFindManifestsV1} as steps, one per folder, so a driver may let the event loop run between them. */
+export function* rustFindManifestStepsV1(root:string,limits:RustLimitsV1=policy,from="",tick:(folders:number)=>void=()=>{}):Generator<void,readonly string[]>{
  const bound=limits.limits??policy.limits,excluded=new Set(limits.excludedSegments),found:string[]=[];
  let entries=0,folders=0;
- const walk=(directory:string,depth:number):void=>{
+ function* walk(directory:string,depth:number):Generator<void,void>{
   if(depth>bound.maximumDepth)throw Error("rust-graph-depth");
   let dir;
   try{dir=opendirSync(join(root,directory));}catch(error){if(absent(error))return;throw error;}
   tick(++folders);
+  yield;
   try{
    for(let entry=dir.readSync();entry!==null;entry=dir.readSync()){
     if(++entries>bound.maximumEntries)throw Error("rust-graph-entries");
     if(excluded.has(entry.name))continue;
-    if(entry.isDirectory())walk(posix.join(directory,entry.name),depth+1);
+    if(entry.isDirectory())yield* walk(posix.join(directory,entry.name),depth+1);
     else if(entry.name===limits.manifestName)found.push(posix.join(directory,entry.name));
    }
   }finally{dir.closeSync();}
- };
- if(from==="")for(const name of limits.roots)walk(name,0);
- else walk(from,from.split("/").length);
+ }
+ if(from==="")for(const name of limits.roots)yield* walk(name,0);
+ else yield* walk(from,from.split("/").length);
  return found;
 }
@@ live 147, new 154 @@
 /** 🗺️ The crates of the given manifests (by default those `rustFindManifestsV1` finds): every manifest with a `[package]`, linked to its workspace (t⟨188 more…⟩
 export function rustReadCratesV1(root:string,limits:RustLimitsV1=policy,manifests:readonly string[]=rustFindManifestsV1(root,limits),tick:(done:number⟨64 more…⟩
+ return drainV1(rustReadCrateStepsV1(root,limits,manifests,tick));
+}
+
+/** 🚶️ The reading of {@link rustReadCratesV1} as steps, one per manifest and per crate. */
+export function* rustReadCrateStepsV1(root:string,limits:RustLimitsV1,manifests:readonly 
+  ⤷ string[],tick:(done:number,total:number)=>void=()=>{}):Generator<void,ReadonlyMap<string,RustCrateRowV1>>{
  const bound=limits.limits??policy.limits,{manifestOf,workspaceOf,mountedOf}=reader(root,limits);
- const found=manifests.map(path=>posix.dirname(path)).map(directory=>directory==="."?"":directory).filter(directory=>manifestOf(directory)?.name!==undefined);
+ const found:string[]=[];
+ for(const path of manifests){
+  const directory=posix.dirname(path)==="."?"":posix.dirname(path);
+  if(manifestOf(directory)?.name!==undefined)found.push(directory);
+  yield;
+ }
  const byDirectory=new Map(found.map(directory=>[directory,manifestOf(directory)!.name!] as const)),crates=new Map<string,RustCrateRowV1>();
  for(const directory of [...found].sort()){
   tick(crates.size,found.length);
+  yield;
   const manifest=manifestOf(directory)!,workspace=workspaceOf(directory),home=posix.dirname(workspace),shared=manifestOf(home==="."?"":home)?.workspac⟨40 more…⟩
   const roots=[...new Set([...manifest.targets.map(path=>posix.dirname(flat(posix.join(directory,path)))),...rustMountedDirectoriesV1(directory,manife⟨102 more…⟩
```

### `📚️library/🏗️build/🔬️typecheck/📖️texts/🔣️.json` (8 lines)  · tool file

```diff
@@ live 137, new 137 @@
     },
     "progress.truncated": {
-      "en": "typecheck: {count} importers found, only the touched files are checked (limit {maximum})",
-      "de": "typecheck: {count} Importeure gefunden, nur die geänderten Dateien werden geprüft (Grenze {maximum})"
+      "en": "typecheck: all {direct} direct importers are checked; {count} further importers are not judged (limit {maximum})",
+      "de": "typecheck: alle {direct} direkten Importeure werden geprüft; {count} weitere Importeure werden nicht beurteilt (Grenze {maximum})"
+    },
+    "row.unjudged": {
+      "en": "typecheck: {count} further importer(s) not judged: {files}",
+      "de": "typecheck: {count} weitere Importeur(e) nicht beurteilt: {files}"
     },
     "row.error": {
```

### `📚️library/🏗️build/🔬️typecheck/🧬️schema/🔣️.json` (5 lines)  · tool file

```diff
@@ live 138, new 138 @@
       "type": "object",
       "additionalProperties": false,
-      "required": ["version", "touched", "importers", "truncated", "project", "files"],
+      "required": ["version", "touched", "importers", "truncated", "project", "files", "unjudged"],
       "properties": {
         "version": {"const": 1},
         "touched": {"type": "array", "items": {"type": "string"}},
         "importers": {"type": "array", "items": {"type": "string"}},
-        "truncated": {"type": "boolean"},
+        "unjudged": {"type": "array", "items": {"type": "string"}}, "truncated": {"type": "boolean"},
         "project": {"type": "string"},
         "files": {"type": "array", "items": {"type": "string"}}
@@ live 168, new 168 @@
       "required": ["version", "status", "seconds", "files", "importers", "truncated", "errors", "elsewhere", "drift", "diagnostics"],
       "properties": {
+        "unjudged": {"type": "array", "items": {"type": "string"}},
         "version": {"const": 1},
         "status": {"enum": ["passed", "failed"]},
```

### `📚️library/🏗️build/🚉️land/✂️child/🔣️.json`  — new file (2 lines)

```diff
@@ live 1, new 1 @@
+{"version":1,"stopGraceMilliseconds":2000,"cancelGraceMilliseconds":5000}
+
```

### `📚️library/🏗️build/🚉️land/✂️child/🧬️schema/🔣️.json`  — new file (9 lines)

```diff
@@ live 1, new 1 @@
+{
+  "$schema": "http://json-schema.org/draft-07/schema#",
+  "title": "Ending a child of a landing / Ende eines Kindprozesses einer Landung",
+  "$comment": "EN: A child of a landing runs in its own process group. A cancellation asks the group to end and kills it after `stopGraceMilliseconds`; when the landing 
+  ⤷ itself ends, every group still alive is killed. DE: Ein Kindprozess einer Landung läuft in einer eigenen Prozessgruppe. Ein Abbruch bittet die Gruppe zu enden und beendet
+  ⤷  sie nach `stopGraceMilliseconds` hart; endet die Landung selbst, wird jede noch lebende Gruppe beendet. EN: What a run starts carries the run mark (see the service 
+  ⤷ environment of the process modules), so a cancellation also ends what left the process tree. The command itself ends `cancelGraceMilliseconds` after the first signal at 
+  ⤷ the latest. DE: Was ein Lauf startet, trägt die Laufmarke in seiner Umgebung (siehe die Dienstumgebung der Prozessmodule), sodass ein Abbruch auch beendet, was den 
+  ⤷ Prozessbaum verlassen hat. Der Befehl selbst endet spätestens `cancelGraceMilliseconds` nach dem ersten Signal.",
+  "definitions": {
+    "Policy": {"type": "object", "additionalProperties": false, "required": ["version", "stopGraceMilliseconds", "cancelGraceMilliseconds"], "properties": {"version": 
+  ⤷ {"const": 1}, "stopGraceMilliseconds": {"type": "integer", "minimum": 1}, "cancelGraceMilliseconds": {"type": "integer", "minimum": 1}}}
+  }
+}
+
```

## Not shown: test data, test programs, generated catalogues

| File | Kind | Lines changed |
|---|---|---|
| `📚️library/🏗️build/🔬️typecheck/🧪️tests/🧫️fixtures/native-plan.json` | test data | 8 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🛑️stop/👶️cargo.sh` (new) | test data | 7 |
| `📚️library/🏗️build/🔬️typecheck/🧪️tests/🟦️.ts` | test program | 31 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🛑️stop/🐍️stop-proof.py` (new) | test program | 130 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🛑️stop/👶️graph.ts` (new) | test program | 13 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🛑️stop/👶️hang/🟦️.ts` (new) | test program | 18 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🛑️stop/👶️land.ts` (new) | test program | 31 |
| `📚️library/🏗️build/🚉️land/🧪️tests/🛑️stop/🟦️.ts` (new) | test program | 157 |

## This part's lines in files shown in another part

- `📚️library/🏗️build/🏡️resident/📜️journal/🟦️.ts` (0 lines of this part) is in `1-landings-day.md`
- `📚️library/🏗️build/🔬️test-file/🎯️affected/🟦️.ts` (27 lines of this part) is in `1-landings-day.md`
- `📚️library/🏗️build/🚉️land/⌨️command/🟦️.ts` (22 lines of this part) is in `1-landings-day.md`
- `📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts` (2 lines of this part) is in `1-landings-day.md`
- `📚️library/🏗️build/🚉️land/📖️texts/🔣️.json` (48 lines of this part) is in `1-landings-day.md`
- `📚️library/🏗️build/🚉️land/🔁️recheck/🟦️.ts` (10 lines of this part) is in `1-landings-day.md`
- `📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts` (31 lines of this part) is in `1-landings-day.md`
- `📚️library/🏗️build/🚉️land/🧬️schema/🔣️.json` (1 lines of this part) is in `1-landings-day.md`
- `📚️library/🏗️build/🚉️land/🧭️flow/🟦️.ts` (18 lines of this part) is in `1-landings-day.md`
- `📚️library/🏗️build/🚉️land/🪟️overlay/🟦️.ts` (9 lines of this part) is in `1-landings-day.md`
