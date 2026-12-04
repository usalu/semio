import {spawn} from "node:child_process";
import {existsSync,readFileSync,readdirSync,statSync} from "node:fs";
import {join,posix} from "node:path";
import {BUILD_HOST_CAPACITY_POLICY_V1} from "../../🌡️host-capacity/🎛️control/🟦️.ts";
import {buildCapacityAskV1} from "../../🌡️host-capacity/🟦️.ts";
import {parseBuildInvocationV1} from "../../🧭️invocation/🟦️.ts";
import {readCargoUnitsHintV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts";
import {hostCapacityDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts";
import {machineStateDirectoryV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {brokenParseCargoV1,brokenReadBoardsV1,brokenSectionV1} from "../../💥️broken/🟦️.ts";
import {journalMachineV1} from "../../📜️change-journal/🟦️.ts";
import {createTestFileCapacityV1,TestFileCapacityExpiredV1,type TestFileCapacityV1} from "../../🔬️test-file/🛂️capacity/🟦️.ts";
import {checkoutTestMemoRootV1,offloadCheckoutTestV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts";
import type {CheckoutTestOverlayEntryV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import type {LandChangesetV1} from "../../🚉️land/🟦️.ts";
import {rustArgumentsV1,rustClassifyV1,rustGraphUnionV1,rustGraphV1,rustPlanV1,rustScopeV1,rustSelectionsV1,rustVerdictV1,type RustChangeV1,type RustErrorV1,type RustGraphV1,type RustGroupV1,type RustPolicyV1,type RustScopeV1,type RustSourcePortV1,type RustVerdictV1,readRustPolicyV1} from "../🟦️.ts";
import {rustSurfaceV1,type RustItemV1} from "../🔭️surface/🟦️.ts";
import {rustTextV1,type RustLanguageV1} from "../📖️texts/🟦️.ts";

/** 🛰️ What a group of crates asks of a worker: the group, the phase (`check` is the cheap gate, `suites` the expensive one on request) and the changeset whose delta the worker applies to its replica. */
export type RustFleetRequestV1=Readonly<{group:RustGroupV1;phase:"check"|"suites";changeset:LandChangesetV1;language:RustLanguageV1;signal?:AbortSignal}>;
/** 🏁️ How the fleet answered: a finished run (worker, seconds, exit code, first error per crate, crates built, output tail) or that no worker took it. */
export type RustFleetOutcomeV1=Readonly<{kind:"done";worker:string;seconds:number;exitCode:number;errors:Readonly<Record<string,RustErrorV1>>;built:readonly string[];tail:string}>|Readonly<{kind:"unavailable";reason:string;detail:string}>;
/** 🔌️ Runs one group on an idle fleet worker; never throws. */
export type RustFleetPortV1=(request:RustFleetRequestV1)=>Promise<RustFleetOutcomeV1>;
/** 🚪️ The door a local run starts `repo` from: `live` is the warm door of the checkout (its sealed implementation, memoised graph and caches; `--manifest-path` points into the overlay, so the sources compiled are the overlay's), `overlay` the cold boot of the tool inside the overlay root. `identity` names the sealed implementation digests the live door runs (empty for the overlay). */
export type RustDoorV1=Readonly<{kind:"live"|"overlay";cwd:string;root:string;identity:string}>;
/** 🎛️ What the nested admission of `repo cargo` granted: `jobs` of the `planned` cores. */
export type RustAdmissionV1=Readonly<{jobs:number;planned:number}>;
/** 🔌️ Runs one group here, over the sources of the overlay (the fallback when the fleet cannot). `admitted` is asked once, when the nested `repo cargo` reports its admission: `false` ends the run at once (nothing was compiled yet) and the caller queues again; `waiting` reports the wait for a capacity grant. */
export type RustLocalPortV1=(request:Readonly<{root:string;overlay:string;group:RustGroupV1;phase:"check"|"suites";signal?:AbortSignal;environment?:Readonly<Record<string,string>>;waiting?:(seconds:number)=>void;admitted?:(row:RustAdmissionV1)=>boolean;holding?:(row:Readonly<{jobs:number;planned:number;units:number;expected:number;seconds:number}>)=>void;door?:RustDoorV1}>)=>Promise<Readonly<{exitCode:number;output:string;signal?:string}>>;
/** 🔌️ The seams of the gate; tests replace them, the defaults run the real tools. */
export type RustGatePortsV1=Readonly<{fleet?:RustFleetPortV1;local?:RustLocalPortV1;source?:(overlay:string,graph:RustGraphV1)=>RustSourcePortV1;known?:()=>ReadonlyMap<string,RustErrorV1>|Promise<ReadonlyMap<string,RustErrorV1>>;freeMegabytes?:()=>number|undefined;notice?:(line:string)=>void;now?:()=>number;signal?:AbortSignal;environment?:NodeJS.ProcessEnv}>;
/** 📋️ The result of the gate: the verdict and the lines to show. */
export type RustGateResultV1=Readonly<{verdict:RustVerdictV1;lines:readonly string[];passed:boolean;unverified:boolean;reason?:"too-large"}>;

const rules=readRustPolicyV1();
const unavailable=(reason:string,detail=""):RustFleetOutcomeV1=>({kind:"unavailable",reason,detail:detail.slice(0,300)});
const faultCrate="(cargo)";
const progress=/^\s*(Compiling|Checking|Fresh|Finished|Downloaded|Downloading|Locking|Updating|Blocking|Building)\b/u;
const skipped=(name:string,limits:RustPolicyV1):boolean=>limits.excludedSegments.includes(name);

/** 📚️ Reads the Rust sources of the crates of a checkout lazily: the text of all files of a crate (target folders skipped), the items and glob re-exports of the files dependants can see (not `tests`, `benches`, `examples`); each crate once. */
export function rustSourcePortV1(root:string,graph:RustGraphV1,limits:RustPolicyV1=rules):RustSourcePortV1{
 const files=new Map<string,readonly Readonly<{relative:string;text:string}>[]>(),surfaces=new Map<string,Readonly<{items:readonly RustItemV1[];globs:readonly string[]}>>();
 const load=(crate:string):readonly Readonly<{relative:string;text:string}>[]=>{
  const cached=files.get(crate);
  if(cached!==undefined)return cached;
  const dir=graph.directories.get(crate),rows:{relative:string;text:string}[]=[],seen=new Set<string>();
  const walk=(start:string,path:string):void=>{
   let names:string[];try{names=readdirSync(join(root,path));}catch{return;}
   for(const name of names.sort()){
    if(skipped(name,limits))continue;
    const next=posix.join(path,name),owner=graph.owners.get(next);
    let stat;try{stat=statSync(join(root,next));}catch{continue;}
    if(stat.isDirectory()){if(owner===undefined||owner===crate)walk(start,next);}
    else if(name.endsWith(limits.rustExtension)&&stat.size<=limits.affected.maximumBytes&&!seen.has(next))try{seen.add(next);rows.push({relative:posix.relative(start,next),text:readFileSync(join(root,next),"utf8")});}catch{}
   }
  };
  if(dir!==undefined)for(const start of [dir,...[...graph.owners].filter(([directory,owner])=>owner===crate&&directory!==dir).map(([directory])=>directory).sort()])walk(start,start);
  files.set(crate,rows);
  return rows;
 };
 const surface=(crate:string)=>{
  const cached=surfaces.get(crate);
  if(cached!==undefined)return cached;
  const items:RustItemV1[]=[],globs:string[]=[];
  for(const row of load(crate)){
   if((limits.observableExclusions as readonly string[]).includes(row.relative.split("/")[0]!))continue;
   const read=rustSurfaceV1(row.text);items.push(...read.items);globs.push(...read.globs);
  }
  const value={items,globs:[...new Set(globs)].sort()};
  surfaces.set(crate,value);
  return value;
 };
 return {text:crate=>load(crate).map(row=>row.text).join("\n"),items:crate=>surface(crate).items,globs:crate=>surface(crate).globs};
}

/** 🧾️ The words behind a cargo run that failed without naming a crate: the last plain lines cargo itself printed (progress lines left out; a long diagnostic never hides them), then the first compiler messages of an error level, each cut to `gate.tailLineCharacters`. */
export function rustTailV1(output:string,limits:RustPolicyV1=rules):string{
 const plain:string[]=[],compiler:string[]=[];
 for(const raw of output.split("\n")){
  if(raw.startsWith("{")){
   try{const row=JSON.parse(raw) as {reason?:string;message?:{level?:string;message?:string}};if(row.reason==="compiler-message"&&row.message?.level?.startsWith("error")===true&&(row.message.message??"")!=="")compiler.push(row.message.message!);}catch{}
   continue;
  }
  const line=raw.trim();
  if(line!==""&&!progress.test(line))plain.push(line);
 }
 return [...plain.slice(-limits.gate.tailPlainLines),...compiler.slice(0,limits.gate.tailCompilerLines)].map(line=>line.slice(0,limits.gate.tailLineCharacters)).join(" | ");
}

/** 🚪️ Chooses the door of a local run: the warm `live` door of `root` when its sealed implementation store exists and the overlay is another folder, else the `overlay` itself (cold boot of the tool in the overlay root, 10+ minutes on a loaded host); `SEMIO_LAND_RUST_DOOR=overlay` forces the latter. The identity is the list of the digests of the sealed snapshots the door runs, so a verdict says which tool judged which sources. */
export function rustDoorV1(input:Readonly<{root:string;overlay:string}>,environment:NodeJS.ProcessEnv=process.env,limits:RustPolicyV1=rules):RustDoorV1{
 const rule=limits.gate.door,store=join(input.root,...rule.store);
 if(environment[rule.variable]==="overlay"||input.root===input.overlay||!existsSync(store))return {kind:"overlay",cwd:input.overlay,root:input.overlay,identity:""};
 const digests:string[]=[];
 try{for(const name of readdirSync(store).sort())try{const row=JSON.parse(readFileSync(join(store,name,rule.pointer),"utf8")) as {digest?:string};if(typeof row.digest==="string")digests.push(row.digest.slice(0,rule.digestCharacters));}catch{}}catch{}
 return {kind:"live",cwd:input.root,root:input.root,identity:digests.join(",")||"unsealed"};
}

/** 🧭️ The `repo` arguments of a group for the live door: the plain arguments with the workspace manifest named by an absolute `--manifest-path` into the overlay (the live door's own root holds other sources). */
export function rustDoorArgumentsV1(group:RustGroupV1,phase:"check"|"suites",overlay:string,limits:RustPolicyV1=rules):readonly string[]{
 const args=[...rustArgumentsV1(group,phase,limits)],at=args.indexOf(limits.manifestArgument);
 if(at>=0)args[at+1]=join(overlay,args[at+1]!);
 else{const jobs=args.lastIndexOf("--jobs");args.splice(jobs<0?args.length:jobs,0,limits.manifestArgument,join(overlay,limits.rootManifest));}
 return args;
}

/** 🧮️ The units the nested `repo cargo` last planned for this group's request class (the hint its admission writes), undefined when none was remembered. */
export function rustUnitsHintV1(request:Readonly<{group:RustGroupV1;phase:"check"|"suites"}>,environment:NodeJS.ProcessEnv=process.env,limits:RustPolicyV1=rules):number|undefined{
 try{
  const ask=buildCapacityAskV1(parseBuildInvocationV1([...rustArgumentsV1(request.group,request.phase,limits)],environment).args,environment,BUILD_HOST_CAPACITY_POLICY_V1);
  return ask===undefined?undefined:readCargoUnitsHintV1(hostCapacityDirectoryV1(environment),ask.lineage);
 }catch{return undefined;}
}

/** ⚙️ The bare local run: `repo cargo ... --manifest-path <overlay workspace> -p crate` from the door chosen by {@link rustDoorV1}, output collected up to a cap, cancellable (its own process group ends together); `environment` (the grant of the caller) reaches the child so its nested `repo cargo` books inside it; the machine state (stores, caches) stays that of the checkout the overlay was cut from, as for every gate that runs in an overlay. The child speaks English so its admission line (`gate.cores.admission`) can be read: when `admitted` answers `false` the run ends before anything compiled. */
export const rustSpawnV1:RustLocalPortV1=request=>new Promise((resolve,reject)=>{
 const door=request.door??rustDoorV1(request),rule=rules.gate.cores,pattern=new RegExp(rule.admission,"u");
 const child=spawn(process.env[rules.gate.binaryVariable]??"repo",door.kind==="live"?[...rustDoorArgumentsV1(request.group,request.phase,request.overlay)]:[...rustArgumentsV1(request.group,request.phase)],{cwd:door.cwd,env:{...process.env,...request.environment,[rule.languageVariable]:rule.language,SEMIO_WORKSPACE_ROOT:door.root,SEMIO_MACHINE_STATE_DIRECTORY:machineStateDirectoryV1()??join(request.root,".cache")},stdio:["ignore","pipe","pipe"],detached:process.platform!=="win32",...request.signal?{signal:request.signal}:{}});
 const out:Buffer[]=[];let size=0,text="",decided=request.admitted===undefined;
 const stop=():void=>{try{if(process.platform==="win32"||child.pid===undefined)child.kill();else process.kill(-child.pid,"SIGTERM");}catch{try{child.kill();}catch{}}};
 const take=(chunk:Buffer):void=>{if(size<rules.affected.maximumBytes){out.push(chunk);size+=chunk.length;}};
 const watch=(chunk:Buffer):void=>{
  take(chunk);
  if(decided)return;
  text+=chunk.toString("utf8");
  const found=pattern.exec(text);
  if(found===null){if(text.length>65536)text=text.slice(-4096);return;}
  decided=true;
  if(!request.admitted!({jobs:Number(found[1]),planned:Number(found[2])}))stop();
 };
 child.stdout?.on("data",take);child.stderr?.on("data",watch);
 request.signal?.addEventListener("abort",stop,{once:true});
 child.on("error",reject);
 child.on("close",(code,signal)=>resolve({exitCode:code??1,...signal===null?{}:{signal},output:Buffer.concat(out).toString("utf8")}));
});

/** 🛂️ The local run under a capacity grant of this process (the pattern of a cargo-routed test file): the wait for the grant is bounded by `gate.grantWaitMilliseconds` and reported every `gate.grantPollMilliseconds` as typed progress, grow, wait and alone are the decisions of the host gate itself; the child inherits the grant so its nested `repo cargo` never queues behind the gate that started it. A wait that outlasts the bound throws {@link TestFileCapacityExpiredV1} and nothing runs, so the gate never idles without a process. */
export function rustLocalGrantedV1(ports:Readonly<{capacity?:TestFileCapacityV1;spawn?:RustLocalPortV1;environment?:NodeJS.ProcessEnv;now?:()=>number;pollMilliseconds?:number;boundMilliseconds?:number}>={},limits:RustPolicyV1=rules):RustLocalPortV1{
 return async request=>{
  const capacity=ports.capacity??createTestFileCapacityV1(),bound=ports.boundMilliseconds??limits.gate.grantWaitMilliseconds,poll=ports.pollMilliseconds??limits.gate.grantPollMilliseconds,now=ports.now??Date.now,began=now();
  const timer=request.waiting===undefined?undefined:setInterval(()=>request.waiting!(Math.round((now()-began)/1000)),poll);
  try{
   return await capacity("rust-gate:"+request.phase,ports.environment??process.env,async grant=>{clearInterval(timer);return (ports.spawn??rustSpawnV1)({...request,environment:grant.environment});},[...rustArgumentsV1(request.group,request.phase,limits)],{milliseconds:bound});
  }finally{clearInterval(timer);}
 };
}

/** 🧱️ Never starts a long cargo on a sliver of the machine: the nested admission may grant 1 of 10 cores when the host is loaded, and a crate of hundreds of units then takes 40 minutes (measured 12 units/min on one core). When the admission names fewer cores than planned and the units the request class last planned (`units`) at `gate.cores.secondsPerUnit` per unit and core exceed `gate.cores.maximumSeconds` at that many cores, the run ends before it compiled anything, `holding` reports it, and the request waits `gate.cores.pollMilliseconds` and queues again (the grant of `inner` is released meanwhile, so nobody is held up); after `gate.cores.waitMilliseconds` it runs with whatever is admitted, so the gate never starves. Without a hint it never holds (nothing measured, nothing to bound). */
export function rustLocalCoresV1(inner:RustLocalPortV1,ports:Readonly<{units?:(request:Readonly<{group:RustGroupV1;phase:"check"|"suites"}>)=>number|undefined;now?:()=>number;sleep?:(milliseconds:number)=>Promise<void>}>={},limits:RustPolicyV1=rules):RustLocalPortV1{
 const rule=limits.gate.cores;
 return async request=>{
  const now=ports.now??Date.now,sleep=ports.sleep??(milliseconds=>new Promise<void>(done=>{setTimeout(done,milliseconds);})),began=now(),units=(ports.units??(row=>rustUnitsHintV1(row,process.env,limits)))(request);
  for(;;){
   const state:{held?:Parameters<NonNullable<typeof request.holding>>[0]}={};
   const run=await inner({...request,admitted:row=>{
    const seconds=Math.round((now()-began)/1000);
    if(units===undefined||row.jobs>=row.planned||now()-began>=rule.waitMilliseconds)return true;
    const expected=Math.ceil(units*rule.secondsPerUnit/Math.max(1,row.jobs));
    if(expected<=rule.maximumSeconds)return true;
    state.held={...row,units,expected,seconds};return false;
   }});
   if(state.held===undefined)return run;
   request.holding?.(state.held);
   if(request.signal?.aborted)throw Object.assign(Error("cancelled"),{code:"cancelled"});
   await sleep(rule.pollMilliseconds);
   if(request.signal?.aborted)throw Object.assign(Error("cancelled"),{code:"cancelled"});
  }
 };
}

/** ⚙️ The default local run: {@link rustLocalGrantedV1} over the real tools, with {@link rustLocalCoresV1} around it. */
export const rustLocalV1:RustLocalPortV1=request=>rustLocalCoresV1(rustLocalGrantedV1())(request);

/** 📋️ The crates the fleet board lists as broken right now with their first error (empty when this machine has no fleet store or no board): what a landing must not be blamed for. */
export async function rustKnownBrokenV1(root:string,environment:NodeJS.ProcessEnv,nowMs:number):Promise<ReadonlyMap<string,RustErrorV1>>{
 const machine=journalMachineV1(root,environment);
 if(machine===undefined)return new Map();
 const section=brokenSectionV1(await brokenReadBoardsV1(machine.store),nowMs);
 return new Map(section.rows.flatMap(row=>row.status==="broken"&&row.firstError!==undefined?[[row.crate,row.firstError] as const]:[]));
}

/** 🛰️ The default fleet port: ships the changeset as a digest-addressed delta (`overlay` of the checkout-test offload) and asks one idle worker to run the group's `cargo check --tests` (gate kind `cargo`, the paths name the crates); the worker answers with the first error per crate. `SEMIO_LAND_RUST_REMOTE=never` and every fleet fault answer `unavailable`.
 * @see ../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🧬️schema/🔣️.json */
export function rustFleetPortV1(root:string,environment:NodeJS.ProcessEnv,graph:RustGraphV1,ports:Readonly<{offload?:typeof offloadCheckoutTestV1}>={},limits:RustPolicyV1=rules):RustFleetPortV1{
 const claim=new Set<string>();
 return async request=>{
  if(environment[limits.gate.remoteVariable]==="never")return unavailable("disabled",limits.gate.remoteVariable+"=never");
  if(request.phase!=="check")return unavailable("phase","suites run here");
  try{
   const entries:CheckoutTestOverlayEntryV1[]=request.changeset.entries.map(row=>({path:row.path,op:row.op,...row.base?{base:row.base}:{},...row.after?{after:row.after}:{}})),bytes=new Map<string,Uint8Array>();
   for(const row of request.changeset.entries)if(row.after&&request.changeset.bytes.has(row.path))bytes.set(row.after,request.changeset.bytes.get(row.path)!);
   const manifests=request.group.crates.map(crate=>posix.join(graph.directories.get(crate)??crate,limits.manifestName)),file=manifests[0]!;
   const done=await (ports.offload??offloadCheckoutTestV1)({root,memoRoot:checkoutTestMemoRootV1(root),environment,file,overlay:{value:{entries,gate:{kind:"cargo",paths:manifests,...request.group.family===undefined?{}:{family:request.group.family}}},bytes},needMegabytes:request.group.jobs*limits.gate.memory.ceilingMegabytes,budgetSeconds:limits.gate.budgetSeconds,language:request.language,claim,...request.signal?{signal:request.signal}:{}});
   if(done.kind==="local")return unavailable(done.reason,done.detail);
   if(done.kind==="unmet")return unavailable("unmet",done.detail);
   const row=done.result as {errors?:Record<string,RustErrorV1>;built?:string[];tail?:string;exitCode?:number};
   return {kind:"done",worker:done.origin,seconds:done.seconds,exitCode:row.exitCode??done.exitCode,errors:row.errors??{},built:row.built??[],tail:row.tail??""};
  }catch(error){return unavailable("fault",String((error as Error)?.message??error));}
 };
}

/** 🎯️ The scope of a set of entries against two trees: the checkout before (`root`) and the overlay with the entries applied. The graph is the union of both, the changes are classified from the bytes before and after, and the dependents follow the changed names (see `rustScopeV1`). */
export function rustScopeOfV1(input:Readonly<{root:string;overlay:string;entries:readonly Readonly<{path:string;op:"write"|"delete"}>[];bytes:ReadonlyMap<string,Uint8Array>}>,source?:RustGatePortsV1["source"],limits:RustPolicyV1=rules):Readonly<{graph:RustGraphV1;changes:readonly RustChangeV1[];scope:RustScopeV1;source:RustSourcePortV1}>{
 const graph=rustGraphUnionV1(rustGraphV1(input.root),rustGraphV1(input.overlay)),port=(source??((overlay,value)=>rustSourcePortV1(overlay,value,limits)))(input.overlay,graph),removed=new Set(input.entries.filter(row=>row.op==="delete").map(row=>row.path));
 const read=(root:string,path:string):Uint8Array|null=>{try{return readFileSync(join(root,path));}catch{return null;}};
 const paths=input.entries.map(row=>row.path),selections=rustSelectionsV1(graph,paths,{before:input.root,after:input.overlay},limits);
 const changes=rustClassifyV1({graph,paths,selections,before:path=>read(input.root,path),after:path=>removed.has(path)?null:input.bytes.get(path)??null,items:crate=>port.items(crate)},limits);
 return {graph,changes,scope:rustScopeV1(graph,changes,port,limits),source:port};
}

/** 🧪️ The crates and the changed names behind a verdict as lines of text in the chosen language: the scope, then every failing crate with its first error, place and the touched crate it depends on, pre-existing ones marked, then the blocked crates. */
export function rustLinesV1(language:RustLanguageV1,scope:RustScopeV1,verdict:RustVerdictV1,limits:RustPolicyV1=rules):readonly string[]{
 const text=(key:Parameters<typeof rustTextV1>[1],values:Record<string,string|number>={})=>rustTextV1(language,key,values),lines:string[]=[];
 lines.push(text("scope.line",{mode:scope.mode,touched:verdict.touched.length,dependents:verdict.dependents.length}));
 if(scope.families?.length)lines.push(text("families.line",{passes:scope.families.map(pass=>pass.family).join(", "),crates:new Set(scope.families.flatMap(pass=>[...pass.touched,...pass.dependents])).size}));
 if(verdict.status==="unverified"){lines.push(text("scope.unverified",{reason:verdict.reason??""}),text("scope.advice"));return lines;}
 const shown=verdict.failures.slice(0,limits.gate.listedFailures);
 for(const row of shown){
  const error=row.error,place=error.file===undefined?"-":error.file+(error.line===undefined?"":":"+error.line),what=(error.family===undefined?"":"["+error.family+"] ")+(error.code===undefined?"":error.code+" ")+error.message.split("\n")[0]!.slice(0,limits.gate.diagnosticCharacters);
  const base={crate:row.crate,error:what,where:place};
  lines.push(row.crate===faultCrate?text("failure.fault",{error:error.message}):row.preexisting===true?text("failure.preexisting",base):row.role==="touched"?text("failure.touched",base):text("failure.dependent",{...base,via:(row.via??[]).join(", ")}));
 }
 if(verdict.failures.length>shown.length)lines.push(text("failure.more",{count:verdict.failures.length-shown.length}));
 if(verdict.blocked.length)lines.push(text("blocked.line",{count:verdict.blocked.length,crates:verdict.blocked.slice(0,limits.gate.listedFailures).join(", ")}));
 return lines;
}

/** 🚦️ The Rust gate of a landing: the crates the changeset touches and the dependents it can break (see `rustScopeV1`), checked as `cargo check --tests` in groups fanned out over fleet workers with the changeset delta (a group the fleet cannot take runs here), the touched crates first so a failure there stops the rest, every failing dependent named with its first error. The suites of the touched crates run only on request (`SEMIO_LAND_RUST_SUITES=1`) and only after the check passed. Cancellable; every group reports progress. */
export async function rustGateV1(input:Readonly<{root:string;overlay:string;changeset:LandChangesetV1;language:RustLanguageV1}>,ports:RustGatePortsV1={},limits:RustPolicyV1=rules):Promise<RustGateResultV1>{
 const notice=ports.notice??(()=>{}),now=ports.now??Date.now,environment=ports.environment??process.env,text=(key:Parameters<typeof rustTextV1>[1],values:Record<string,string|number>={})=>rustTextV1(input.language,key,values);
 const cancelled=():never=>{throw Object.assign(Error("cancelled"),{code:"cancelled"});};
 const {graph,scope}=rustScopeOfV1({root:input.root,overlay:input.overlay,entries:input.changeset.entries,bytes:input.changeset.bytes},ports.source,limits),errors=new Map<string,RustErrorV1>(),built=new Set<string>(),faults:string[]=[],stats:{crates:number;worker:string;seconds:number}[]=[];
 const finish=(verdict:RustVerdictV1):RustGateResultV1=>({verdict,lines:rustLinesV1(input.language,scope,verdict,limits),passed:verdict.status==="passed",unverified:verdict.status==="unverified",...scope.unverified===undefined?{}:{reason:"too-large" as const}});
 const known=await (ports.known??(()=>rustKnownBrokenV1(input.root,environment,now())))();
 const verdictOf=():RustVerdictV1=>rustVerdictV1({scope,errors,built,faults,groups:stats,known},limits);
 if(scope.unverified!==undefined)return finish(verdictOf());
 const fleet=ports.fleet??rustFleetPortV1(input.root,environment,graph,{},limits),local=ports.local??rustLocalV1;
 const runGroup=async(group:RustGroupV1,phase:"check"|"suites"):Promise<void>=>{
  if(ports.signal?.aborted)cancelled();
  notice(text("group.start",{id:group.id+1,crates:group.crates.length,phase}));
  const begin=now(),answer=await fleet({group,phase,changeset:input.changeset,language:input.language,...ports.signal?{signal:ports.signal}:{}});
  let worker:string,exitCode:number,stopped:string|undefined,found:ReadonlyMap<string,RustErrorV1>,ok:readonly string[],tail:string;
  if(answer.kind==="done"){worker=answer.worker;exitCode=answer.exitCode;stopped=undefined;found=new Map(Object.entries(answer.errors));ok=answer.built;tail=answer.tail;}
  else{
   notice(text("group.local",{id:group.id+1,reason:answer.reason+(answer.detail===""?"":": "+answer.detail)}));
   if(ports.signal?.aborted)cancelled();
   let run:Readonly<{exitCode:number;output:string;signal?:string}>;
   const door=rustDoorV1({root:input.root,overlay:input.overlay},environment,limits);
   notice(text("group.door",{id:group.id+1,kind:door.kind,root:door.root,identity:door.identity||"-",overlay:input.overlay}));
   try{run=await local({root:input.root,overlay:input.overlay,group,phase,door,waiting:seconds=>notice(text("group.capacity-wait",{id:group.id+1,seconds,bound:Math.round(limits.gate.grantWaitMilliseconds/1000),holder:"-"})),holding:row=>notice(text("group.cores-wait",{id:group.id+1,jobs:row.jobs,planned:row.planned,expected:row.expected,units:row.units,bound:limits.gate.cores.maximumSeconds,seconds:row.seconds,limit:Math.round(limits.gate.cores.waitMilliseconds/1000)})),...ports.signal?{signal:ports.signal}:{}});}
   catch(error){
    if(!(error instanceof TestFileCapacityExpiredV1))throw error;
    notice(text("group.capacity-expired",{id:group.id+1,bound:Math.round(limits.gate.grantWaitMilliseconds/1000),holder:error.holder||"-"}));
    faults.push(`${group.crates[0]}${group.crates.length>1?" +"+(group.crates.length-1):""}: capacity ${error.holder}`);
    stats.push({crates:group.crates.length,worker:"none",seconds:Math.round((now()-begin)/10)/100});
    return;
   }
   const parsed=brokenParseCargoV1(run.output,[input.overlay]);
   worker="local";exitCode=run.exitCode;stopped=run.signal;found=parsed.errors;ok=[...parsed.built];tail=rustTailV1(run.output,limits);
  }
  for(const [crate,error] of found)if(!errors.has(crate))errors.set(crate,group.family===undefined?error:{...error,family:group.family});
  for(const crate of ok)built.add(crate);
  if(exitCode!==0&&found.size===0)faults.push(`${group.crates[0]}${group.crates.length>1?" +"+(group.crates.length-1):""}: exit ${exitCode}${stopped===undefined?"":" ("+stopped+")"} ${tail}`);
  stats.push({crates:group.crates.length,worker,seconds:Math.round((now()-begin)/10)/100});
  const seconds=stats[stats.length-1]!.seconds;
  notice(exitCode!==0&&found.size===0?text("group.faulted",{id:group.id+1,worker,seconds,exit:exitCode+(stopped===undefined?"":" ("+stopped+")"),tail}):text("group.done",{id:group.id+1,worker,seconds,failed:found.size}));
 };
 const pool=async(groups:readonly RustGroupV1[],phase:"check"|"suites"):Promise<void>=>{
  const queue=[...groups];
  await Promise.all(Array.from({length:Math.min(limits.gate.parallel,queue.length)},async()=>{for(let group=queue.shift();group!==undefined;group=queue.shift())await runGroup(group,phase);}));
 };
 const groups=rustPlanV1(graph,scope,ports.freeMegabytes?.(),limits),touchedGroups=groups.filter(group=>group.crates.every(crate=>scope.touched.includes(crate))),dependentGroups=groups.filter(group=>!touchedGroups.includes(group));
 await pool(touchedGroups,"check");
 if(errors.size===0&&faults.length===0)await pool(dependentGroups,"check");
 else notice(text(faults.length>0&&errors.size===0?"dependents.skipped.fault":"dependents.skipped"));
 if(errors.size===0&&faults.length===0&&environment[limits.gate.suitesVariable]==="1")await pool(touchedGroups,"suites");
 return finish(verdictOf());
}
