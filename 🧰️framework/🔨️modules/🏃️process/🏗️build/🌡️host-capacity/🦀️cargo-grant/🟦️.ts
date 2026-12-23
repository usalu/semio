import {createHash}from"node:crypto";
import {existsSync,mkdirSync,readFileSync,readdirSync,renameSync,writeFileSync}from"node:fs";
import {dirname,join,resolve}from"node:path";
import {readTomlStringV1}from"../../../../⚙️runtime/🪶️portable/📄️toml/🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

const policy=Object.freeze({...schema.definitions.Policy.const});

/** 📜️ The authored constants of the cargo grant. */
export const CARGO_GRANT_POLICY_V1=policy;

const clean=(text:string):string=>text.replace(/\s+/gu,"_").slice(0,policy.partMaximumLength);
const head=(args:readonly string[]):readonly string[]=>{const boundary=args.indexOf("--");return boundary<0?args:args.slice(0,boundary);};

/** 🔎️ Finds the index of the Cargo subcommand after global flags and their values. */
export function cargoSubcommandIndexV1(args:readonly string[]):number{
 const own=head(args);
 for(let index=0;index<own.length;index++){
  const argument=own[index]!;
  if(argument.startsWith("-")){const flag=argument.split("=",1)[0]!;if(policy.globalValueFlags.includes(flag)&&!argument.includes("="))index++;continue;}
  if(!argument.startsWith("+"))return index;
 }
 return -1;
}

/** 🎬️ Reads the Cargo subcommand after global flags and their values. */
export function cargoSubcommandV1(args:readonly string[]):string|undefined{return args[cargoSubcommandIndexV1(args)];}

/** 🔒️ Identifies commands that only resolve a Cargo lockfile. */
export function cargoLockCommandV1(args:readonly string[]):boolean{return policy.lockCommands.includes(cargoSubcommandV1(args)??"");}

const cargoLockFlags=(args:readonly string[]):{locked:boolean;offline:boolean}=>{
 const own=head(args);let locked=false,offline=false;
 for(let index=0;index<own.length;index++){
  const argument=own[index]!;
  if((policy.globalValueFlags.includes(argument)||argument==="--format-version"||argument==="--filter-platform")&&index+1<own.length){index++;continue;}
  if(argument==="--frozen")locked=offline=true;
  else if(argument==="--locked")locked=true;
  else if(argument==="--offline")offline=true;
 }
 return{locked,offline};
};

/** 📴️ Identifies lockfile resolution that cannot access the network. */
export function cargoOfflineLockCommandV1(args:readonly string[]):boolean{return cargoLockCommandV1(args)&&cargoLockFlags(args).offline;}

/** 🧊️ Identifies offline locked resolution, which does not compile or update the lock. */
export function cargoFrozenLockCommandV1(args:readonly string[]):boolean{
 const flags=cargoLockFlags(args);return (cargoLockCommandV1(args)||cargoSubcommandV1(args)==="metadata")&&flags.locked&&flags.offline;
}

/** 🪜️ Names the classes one Cargo invocation learns its memory under, from general to specific: `cargo`, `cargo:<subcommand>`, `cargo:<subcommand>:<package>` (`workspace` for `--workspace`/`--all`, the first package for several); a `+toolchain` selector never names a subcommand.
 * @see ./🧪️tests/🟦️.ts */
export function cargoGrantLineageV1(args:readonly string[]):readonly string[]{
 const own=head(args),subcommand=cargoSubcommandV1(args)??"",lineage=[policy.operation];
 let part:string|undefined;
 for(let index=0;index<own.length&&part===undefined;index++){
  const argument=own[index]!;
  if((argument==="-p"||argument==="--package")&&own[index+1]!==undefined)part=own[index+1];
  else if(argument.startsWith("--package="))part=argument.slice(10);
  else if(policy.workspaceFlags.includes(argument))part=policy.workspaceClass;
 }
 for(const name of[subcommand,part??""].filter(row=>row!==""))lineage.push(`${lineage[lineage.length-1]}:${clean(name)}`);
 return Object.freeze(lineage);
}

/** 🧮️ The jobs an invocation asks for: its own `-j`/`--jobs`, else `CARGO_BUILD_JOBS`, else the cores; never below one. */
export function cargoGrantJobsV1(args:readonly string[],environment:Readonly<Record<string,string|undefined>>,cores:number):number{
 const own=head(args);let value:string|undefined;
 for(let index=0;index<own.length;index++){
  const argument=own[index]!;
  if(policy.jobsFlags.includes(argument)){value=own[index+1];index++;}
  else if(argument.startsWith("--jobs="))value=argument.slice(7);
  else if(/^-j\d+$/u.test(argument))value=argument.slice(2);
 }
 const parsed=Number(value??environment[policy.jobsVariable]);
 return Number.isSafeInteger(parsed)&&parsed>0?parsed:Math.max(1,cores);
}

/** 🛰️ What a Cargo invocation books while the fleet takes its compiler units: the orchestrating process (`fixedMegabytes`), a wrapper footprint per job (`perJobMegabytes`), the jobs the fleet carries and how many units may compile here at once. */
export type CargoOffloadGrantV1=Readonly<{jobs:number;fixedMegabytes:number;perJobMegabytes:number;localSlots:number}>;

/** 🧮️ The jobs a command line names itself with `-j`/`--jobs` (never the environment: the fleet decides the width of an offloaded build); `undefined` when it names none. */
export function cargoExplicitJobsV1(args:readonly string[]):number|undefined{
 const own=head(args);let value:string|undefined;
 for(let index=0;index<own.length;index++){
  const argument=own[index]!;
  if(policy.jobsFlags.includes(argument)){value=own[index+1];index++;}
  else if(argument.startsWith("--jobs="))value=argument.slice(7);
  else if(/^-j\d+$/u.test(argument))value=argument.slice(2);
 }
 const parsed=Number(value);return Number.isSafeInteger(parsed)&&parsed>0?parsed:undefined;
}

/** 🛰️ The free fleet slots a probe exported (`offload.fleetSlotsEnvironment`); `undefined` for an absent, malformed or empty answer, which keeps the local formula. */
export function cargoFleetSlotsV1(environment:Readonly<Record<string,string|undefined>>):number|undefined{
 const parsed=Number(environment[policy.offload.fleetSlotsEnvironment]);return Number.isSafeInteger(parsed)&&parsed>0?parsed:undefined;
}

/** 🛰️ Sizes an invocation whose compiler units the fleet can take: its jobs follow the fleet (cores plus the free slots, at most `offload.jobsMaximum`, at most an explicit `-j`), and it books `fixedMegabytes` for the orchestrator plus `offload.wrapperMegabytes` per job instead of a compiler unit per job. `undefined` (the local formula applies) for a subcommand that runs a binary here or when no free fleet slot is known. Pure.
 * @see ./🧪️tests/🛰️offload-grant/🟦️.ts
 * @see ./🦀️.rs (`offload_grant`) */
export function cargoOffloadGrantV1(args:readonly string[],environment:Readonly<Record<string,string|undefined>>,cores:number,fixedMegabytes:number):CargoOffloadGrantV1|undefined{
 const rule=policy.offload,slots=cargoFleetSlotsV1(environment);
 if(slots===undefined||!rule.subcommands.includes(cargoSubcommandV1(args)??""))return undefined;
 const own=Math.max(1,cores),carried=Math.min(rule.jobsMaximum,own+slots),asked=cargoExplicitJobsV1(args),jobs=asked===undefined?carried:Math.min(asked,carried);
 return Object.freeze({jobs,fixedMegabytes,perJobMegabytes:rule.wrapperMegabytes,localSlots:Math.max(1,Math.min(jobs,Math.floor(own*rule.localSlotShareBasisPoints/10000)))});
}

/** 🛰️ The jobs an offloaded launch carries for the memory it was granted: one per wrapper above the orchestrator, at least one, at most the `asked` jobs of the whole booking (a host that gave less than the whole carries fewer jobs).
 * @see ./🦀️.rs (`offload_jobs`) */
export function cargoOffloadJobsV1(asked:number,orchestrationMegabytes:number,wrapperMegabytes:number,reservedMegabytes:number):number{
 return Math.max(1,Math.min(Math.max(1,asked),Math.floor(Math.max(0,reservedMegabytes-orchestrationMegabytes)/Math.max(1,wrapperMegabytes))));
}

/** 🛰️ The whole memory an offloaded grant asks for and the least it starts with: the orchestrator plus a wrapper for every job, and the orchestrator plus the wrappers of `offload.minimumJobs`.
 * @see ./🦀️.rs (`offloaded_cargo`) */
export function cargoOffloadBookingV1(grant:CargoOffloadGrantV1):Readonly<{wholeMegabytes:number;leastMegabytes:number}>{
 return Object.freeze({wholeMegabytes:grant.fixedMegabytes+grant.jobs*grant.perJobMegabytes,leastMegabytes:grant.fixedMegabytes+Math.min(grant.jobs,policy.offload.minimumJobs)*grant.perJobMegabytes});
}

/** 🔒️ Caps the jobs a command line names itself at the granted jobs, so an explicit flag can never exceed the grant; a line without such a flag is limited through the environment alone. */
export function capCargoGrantJobsV1(args:readonly string[],jobs:number):string[]{
 const result=[...args],end=head(args).length,cap=(text:string|undefined):string=>String(Math.min(jobs,Number.isSafeInteger(Number(text))&&Number(text)>0?Number(text):jobs));
 for(let index=0;index<end;index++){
  const argument=result[index]!;
  if(policy.jobsFlags.includes(argument)&&index+1<end){result[index+1]=cap(result[index+1]);index++;}
  else if(argument.startsWith("--jobs="))result[index]=`--jobs=${cap(argument.slice(7))}`;
  else if(/^-j\d+$/u.test(argument))result[index]=`-j${cap(argument.slice(2))}`;
 }
 return result;
}

export type CargoMemoryTargetV1=Readonly<{packageName:string;name:string;kind:string}>;

/** 🧱️ Fits the largest concurrent targets of an admitted Cargo graph into its reservation. An unobserved graph uses every authored peak class. */
export function cargoUnitsFittingV1(megabytes:number,targets?:readonly CargoMemoryTargetV1[]):number{
 const typical=policy.typicalUnitMegabytes;
 const scoped=targets!==undefined&&targets.length>0;
 const peaks=scoped?targets.map(target=>policy.unitPeakClasses.find(row=>
  row.packageName===target.packageName&&row.kind===target.kind&&row.name===target.name.replaceAll("-","_")
 )?.megabytes??typical):policy.unitPeakClasses.map(row=>row.megabytes);
 peaks.sort((left,right)=>right-left);
 let sum=0,count=0;
 for(const peak of peaks){
  if(sum+peak>megabytes)return Math.max(1,count);
  sum+=peak;
  count++;
 }
 return Math.max(1,scoped?count:count+Math.floor((megabytes-sum)/typical));
}

/** 📏️ The authored peak class of a compiled unit in megabytes (`unitPeakClasses`): the measured size of a known library or binary, which a cold forecast must not exceed with a generic final-link budget; `undefined` for an unlisted unit and for a crate type of no class.
 * @see ../🧪️tests/🦀️cargo-grant/🧫️fixtures/🔣️.json (`recordedPeaks`) */
export function cargoRecordedPeakMegabytesV1(packageName:string,crate:string,crateTypes:readonly string[]):number|undefined{
 const kind=crateTypes.includes("bin")?"binary":crateTypes.some(type=>type==="lib"||type==="rlib")?"library":undefined;
 return kind===undefined?undefined:policy.unitPeakClasses.find(row=>row.packageName===packageName&&row.name===crate.replaceAll("-","_")&&row.kind===kind)?.megabytes;
}

/** 🧮️ The jobs a grant carries: the jobs the admission granted, at most the rustc units that fit the memory of the grant above its fixed block (`cargoUnitsFittingV1`); never below one. */
export function cargoMemoryJobsV1(jobs:number,reservedMegabytes:number,fixedMegabytes:number):number{
 return Math.max(1,Math.min(jobs,cargoUnitsFittingV1(Math.max(0,reservedMegabytes-fixedMegabytes))));
}

/** 🪣️ A cargo request as the memory carries it: every job is charged at least the typical rustc unit and the peak hint of its package (a learned share of the default must not price a job below what rustc takes), and the jobs it prefers are at most the units that fit the most a request may ask for (`ceilingMegabytes` above its fixed block). Pure; the envelope per job stays the default. The request also carries `unitPeakMegabytes`, the larger of the subcommand unit and the peak hint of its package (the Rust twin sets the same in `size_cargo`): with `memory.unitPeak` the ledger never charges the grant below it plus the margin.
 * @see cargoUnitsFittingV1
 * @see ../📏️decision/🟦️.ts (`unitPeakHostMegabytesV1`) */
export function boundCargoRequestV1<T extends Readonly<{fixedMegabytes:number;perJobMegabytes:number;preferredJobs:number;minimumJobs:number}>>(request:T,ceilingMegabytes:number,peakHintMegabytes?:number,subcommand?:string):T&Readonly<{unitPeakMegabytes:number;minimumMegabytes?:number;floorMegabytes?:number}>{
 const perJobMegabytes=Math.max(request.perJobMegabytes,cargoUnitMegabytesV1(subcommand),peakHintMegabytes??0),minimumMegabytes=request.fixedMegabytes+request.minimumJobs*perJobMegabytes,floorMegabytes=cargoReducedStartMegabytesV1(subcommand);
 return Object.freeze({...request,perJobMegabytes,unitPeakMegabytes:Math.max(cargoUnitMegabytesV1(subcommand),peakHintMegabytes??0),preferredJobs:Math.max(request.minimumJobs,Math.min(request.preferredJobs,cargoUnitsFittingV1(Math.max(0,ceilingMegabytes-request.fixedMegabytes)))),...minimumMegabytes>floorMegabytes?{minimumMegabytes,floorMegabytes}:{}});
}

/** 🪫️ The least a cargo build starts with: its orchestrating process and one rustc unit. A learned class reserves what the largest build of its class peaked at, which a host with other memory in use may never be able to give; a build that waited longer than the head-of-line time, or whose class reserves more than every holder released could ever free, is admitted with what is free when that is at least this reduced start (one job) instead of queueing for ever, and grows afterwards.
 * @see boundCargoRequestV1 */
export function cargoReducedStartMegabytesV1(subcommand?:string):number{return policy.orchestration.floorMegabytes+cargoUnitMegabytesV1(subcommand);}

/** 💶 What one compiler unit of a Cargo subcommand is charged: the learned unit of that subcommand, else the typical one.
 * @see ./🧬️schema/🔣️.json (`Policy.subcommandUnitMegabytes`) */
export function cargoUnitMegabytesV1(subcommand?:string):number{return (policy as unknown as {subcommandUnitMegabytes:Readonly<Record<string,number>>}).subcommandUnitMegabytes[subcommand??""]??policy.typicalUnitMegabytes;}

/** 🌐️ The Rust target triple of a host: the platform and the architecture of the process. */
export function cargoHostTripleV1(platform:NodeJS.Platform=process.platform,arch:string=process.arch):string{
 const cpu=arch==="arm64"?"aarch64":"x86_64";
 return platform==="darwin"?`${cpu}-apple-darwin`:platform==="win32"?`${cpu}-pc-windows-msvc`:`${cpu}-unknown-linux-gnu`;
}

/** 📌️ The toolchain a `rust-toolchain.toml` pins, named for rustup (`<channel>-<triple>`; a channel that already names a triple, or a version channel without one, is used as written plus the triple only when it is a dated or named channel); `null` when the file pins none. */
export function cargoPinnedToolchainV1(file:string,triple:string):string|null{
 const channel=readTomlStringV1(file,["toolchain","channel"]);
 if(channel===null||channel==="")return null;
 return /-(?:apple|pc|unknown)-/u.test(channel)?channel:/^(?:nightly|beta|stable)(?:-\d{4}-\d{2}-\d{2})?$/u.test(channel)?`${channel}-${triple}`:channel;
}

/** 🔎️ Reads the pinned toolchain from the nearest `rust-toolchain.toml` at or above a directory. */
export function readCargoPinnedToolchainV1(directory:string,triple:string=cargoHostTripleV1()):string|null{
 for(let current=directory;;current=dirname(current)){
  const file=join(current,"rust-toolchain.toml");
  if(existsSync(file))return cargoPinnedToolchainV1(readFileSync(file,"utf8"),triple);
  if(dirname(current)===current)return null;
 }
}

/** 🌱️ The environment a Cargo grant hands over: the granted jobs, and the pinned toolchain unless the caller already chose one, so a toolchain binary called directly resolves its sibling tools like the rustup proxy would. */
export function cargoGrantEnvironmentV1(jobs:number,environment:Readonly<Record<string,string|undefined>>,directory:string,triple:string=cargoHostTripleV1()):Readonly<Record<string,string>>{
 const pinned=environment.RUSTUP_TOOLCHAIN===undefined?readCargoPinnedToolchainV1(directory,triple):null;
 return Object.freeze({[policy.jobsVariable]:String(jobs),...pinned===null?{}:{RUSTUP_TOOLCHAIN:pinned}});
}

/** 🧮️ The memory the process that orchestrates a Cargo build holds for a graph of `units` compilation units: the measured base plus the measured share per unit, with the margin, never under the declared floor (`orchestration.floorMegabytes`, at most `fixedMegabytes`): the flat reservation of a small or unknown graph.
 * @see ./🧪️tests/🟦️.ts */
export function cargoOrchestrationMegabytesV1(fixedMegabytes:number,units:number|undefined):number{
 const rule=policy.orchestration,floor=Math.min(fixedMegabytes,rule.floorMegabytes);
 return units===undefined||!(units>0)?floor:Math.max(floor,Math.ceil((rule.baseMegabytes+units*rule.perUnitKilobytes/1024)*(10000+rule.marginBasisPoints)/10000));
}

const hintPath=(directory:string,lineage:readonly string[]):string=>join(directory,policy.orchestration.hintDirectory,createHash("sha256").update(lineage.join("\n")).digest("hex").slice(0,32)+".json");
/** 📝️ Remembers the unit count of the graph an invocation class just planned, so the next admission of the class reserves what the graph needs; best effort, never fails a build. */
export function writeCargoUnitsHintV1(directory:string,lineage:readonly string[],units:number):void{
 try{const path=hintPath(directory,lineage),temporary=`${path}.${process.pid}.tmp`;mkdirSync(dirname(path),{recursive:true});writeFileSync(temporary,JSON.stringify({version:1,units}));renameSync(temporary,path);}catch{}
}
/** 🔎️ The unit count the last plan of an invocation class had, undefined when none was remembered. */
export function readCargoUnitsHintV1(directory:string,lineage:readonly string[]):number|undefined{
 try{const value=JSON.parse(readFileSync(hintPath(directory,lineage),"utf8")) as {version?:number;units?:number};return value.version===1&&Number.isSafeInteger(value.units)&&value.units!>0?value.units:undefined;}catch{return undefined;}
}

/** 🧱️ The kind of unit a peak was measured on: a metadata unit (`check`, `clippy`) peaks far below a linked one, so their records are kept apart.
 * @see ./🧬️schema/🔣️.json (`Policy.peakHints`) */
export type CargoUnitKindV1="metadata"|"linked";
const unitKinds:readonly CargoUnitKindV1[]=["metadata","linked"];
const peakHintPath=(directory:string,kind:CargoUnitKindV1,packageName:string):string|undefined=>new RegExp(policy.peakHints.packagePattern,"u").test(packageName)?join(directory,policy.peakHints.directory,kind,`${packageName}.json`):undefined;
/** 🔎️ The package a Cargo invocation class names (`cargo:<subcommand>:<package>`), undefined for a class of no single package. */
export function cargoLineagePackageV1(lineage:readonly string[]):string|undefined{
 const parts=(lineage[lineage.length-1]??"").split(":");
 return parts.length===3&&parts[2]!==""&&parts[2]!==policy.workspaceClass?parts[2]:undefined;
}
/** 📝️ Remembers the predicted peak of a unit a broker grew its grant for or refused, per package and unit kind (the largest wins), so the next sizing of an invocation naming the package covers it; best effort, never fails a build.
 * @see ./🧬️schema/🔣️.json (`Policy.peakHints`) */
export function writeCargoPeakHintV1(directory:string,kind:CargoUnitKindV1,packageName:string,megabytes:number):void{
 try{
  const path=peakHintPath(directory,kind,packageName);
  if(path===undefined||!Number.isSafeInteger(megabytes)||megabytes<=0)return;
  const known=readCargoPeakHintV1(directory,kind,packageName);
  if(known!==undefined&&known>=megabytes)return;
  const temporary=`${path}.${process.pid}.tmp`;mkdirSync(dirname(path),{recursive:true});writeFileSync(temporary,JSON.stringify({version:policy.peakHints.version,megabytes}));renameSync(temporary,path);
 }catch{}
}
/** 🔎️ The largest peak a broker left for a package and unit kind, undefined when none was remembered. */
export function readCargoPeakHintV1(directory:string,kind:CargoUnitKindV1,packageName:string):number|undefined{
 try{const path=peakHintPath(directory,kind,packageName);if(path===undefined)return undefined;const value=JSON.parse(readFileSync(path,"utf8")) as {version?:number;megabytes?:number};return value.version===policy.peakHints.version&&Number.isSafeInteger(value.megabytes)&&value.megabytes!>0?value.megabytes:undefined;}catch{return undefined;}
}
/** 🏔️ The largest peak any broker left in `directory`, undefined when none was remembered: the one measured size of the biggest unit this machine met, which the readiness stage start reads beside the peaks of its own runs, so stage admission and broker sizing price from one record.
 * @see ./🧬️schema/🔣️.json (`Policy.peakHints`) */
export function cargoLargestPeakHintV1(directory:string):number|undefined{
 const suffix=".json",peaks=unitKinds.flatMap(kind=>{
  try{return readdirSync(join(directory,policy.peakHints.directory,kind)).filter(name=>name.endsWith(suffix)).map(name=>readCargoPeakHintV1(directory,kind,name.slice(0,-suffix.length))).filter((value):value is number=>value!==undefined);}catch{return [];}
 });
 return peaks.length===0?undefined:Math.max(...peaks);
}
/** 🔗️ The dependency edges of a `Cargo.lock` text: package name to the names it depends on (versions and sources dropped).
 * @see ./🧬️schema/🔣️.json (`Policy.peakHints.namedPackage`) */
export function cargoLockEdgesV1(lock:string):ReadonlyMap<string,readonly string[]>{
 const edges=new Map<string,string[]>();let name:string|undefined,inside=false;
 for(const raw of lock.split("\n")){
  const line=raw.trim();
  if(line==="[[package]]"){name=undefined;inside=false;continue;}
  const named=/^name = "([^"]+)"$/u.exec(line);if(named){name=named[1];if(!edges.has(name))edges.set(name,[]);continue;}
  if(line.startsWith("dependencies = [")){inside=!line.endsWith("]");continue;}
  if(inside){if(line==="]"){inside=false;continue;}const dependency=/^"([^" ]+)/u.exec(line);if(dependency&&name!==undefined)edges.get(name)!.push(dependency[1]);}
 }
 return edges;
}
/** 🔗️ The nearest `Cargo.lock` at or above `directory`, undefined when none. */
export function readCargoLockV1(directory:string):string|undefined{
 for(let at=directory;;at=dirname(at)){try{return readFileSync(join(at,"Cargo.lock"),"utf8");}catch{if(dirname(at)===at)return undefined;}}
}
/** 📂️ The directory of the workspace a Cargo command line compiles: that of its `--manifest-path`, else the working directory.
 * @see ../🧪️tests/🦀️cargo-grant/🧫️fixtures/peak-hint-lineage.json (`manifests`) */
export function cargoManifestDirectoryV1(args:readonly string[],cwd:string):string{
 const end=args.indexOf("--"),head=end<0?args:args.slice(0,end);
 for(const [index,word] of head.entries()){
  const path=word==="--manifest-path"?head[index+1]:word.startsWith("--manifest-path=")?word.slice("--manifest-path=".length):undefined;
  if(path!==undefined)return dirname(resolve(cwd,path));
 }
 return resolve(cwd);
}
/** 🔎️ The peak hint an invocation class is priced at, over records of its own unit kind: for a named package the largest over it and its dependency closure, else the largest over the packages of the lock of its own workspace; undefined (the default unit applies) when none was remembered.
 * @see ./🧬️schema/🔣️.json (`Policy.peakHints`) */
export function cargoPeakHintOfLineageV1(directory:string,lineage:readonly string[],lock:string|undefined=readCargoLockV1(process.cwd())):number|undefined{
 const subcommand=lineage[1]?.split(":")[1],kind:CargoUnitKindV1=(policy.peakHints.metadataSubcommands as readonly string[]).includes(subcommand??"")?"metadata":"linked";
 const name=cargoLineagePackageV1(lineage),edges=lock===undefined?new Map<string,readonly string[]>():cargoLockEdgesV1(lock),queue=name===undefined?[...edges.keys()]:[name],seen=new Set<string>(queue);let best:number|undefined;
 for(let at=queue.pop();at!==undefined;at=queue.pop()){
  const hint=readCargoPeakHintV1(directory,kind,at);if(hint!==undefined&&(best===undefined||hint>best))best=hint;
  for(const next of edges.get(at)??[])if(!seen.has(next)){seen.add(next);queue.push(next);}
 }
 return best;
}

/** 🎯️ The peak a Cargo selection is priced at: the dependency-closure peak hint, never more than the peak the exact selection class (`cargo:<subcommand>:<package>`, or `workspace`) measured over its own runs plus the estimate margin (`measuredHostPeakV1`), because a run of the class has peaked at no more than that whatever unit of its closure was the largest; the closure hint alone while the class is unmeasured, undefined when neither exists. A run that outgrows the grant it was priced for still re-quotes through the broker growth path, which also records the larger hint.
 * @see ../📐️estimates/🟦️.ts (`measuredHostPeakV1`)
 * @see ./🦀️.rs (`selection_peak_hint`) */
export function cargoSelectionPeakHintV1(hintMegabytes:number|undefined,measuredMegabytes:number|undefined):number|undefined{
 return hintMegabytes===undefined||measuredMegabytes===undefined?hintMegabytes:Math.min(hintMegabytes,measuredMegabytes);
}

/** 🧱️ The one floor of a Cargo orchestration grant: the memory the orchestrating process of the invocation class needs (`cargoOrchestrationMegabytesV1` of the unit count the class last planned). Every side that sizes, books, advises or checks a grant reads this and nothing else, so a caller can never hold a number the check does not know.
 * @see ./🧪️tests/🎻️orchestration/🟦️.ts */
export function cargoGrantFloorV1(fixedMegabytes:number,directory:string,lineage:readonly string[]):number{
 return cargoOrchestrationMegabytesV1(fixedMegabytes,readCargoUnitsHintV1(directory,lineage));
}

/** 🏷️ The text a grant carries for the floor it was admitted for: `<grant id>:<megabytes>`, set by the door that admitted it and read by the commands it starts. */
export function cargoAdmittedFloorV1(grantId:string,megabytes:number):string{return `${grantId}:${megabytes}`;}

/** 🔒️ The floor a nested command checks an inherited grant against: the floor that grant was admitted for when the environment carries one for exactly this grant (the unit count hint is moved by other runs of the class between the admission and the child, and the grant must not be judged by a number it was not asked with), else the floor of the moment; never under the declared floor. */
export function cargoGrantCheckFloorV1(environment:Readonly<Record<string,string|undefined>>,grantId:string|undefined,current:number,fixedMegabytes:number):number{
 const carried=environment[policy.orchestration.floorEnvironment],at=carried===undefined?-1:carried.lastIndexOf(":"),admitted=grantId!==undefined&&at>0&&carried!.slice(0,at)===grantId?Number(carried!.slice(at+1)):NaN;
 return Number.isSafeInteger(admitted)&&admitted>0?Math.max(cargoOrchestrationMegabytesV1(fixedMegabytes,undefined),admitted):current;
}
