import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {lstatSync,mkdirSync,readdirSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {homedir} from "node:os";
import {basename,dirname,isAbsolute,join,normalize,sep} from "node:path";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🏠️ The authored protocol of the machine state root. @see ./🧬️schema/🔣️.json */
export const MACHINE_STATE_PROTOCOL_V1=schema.definitions.Protocol.const;
const P=MACHINE_STATE_PROTOCOL_V1;

/** 🗂️ The directory a machine keeps its own state in when it declares one (`SEMIO_MACHINE_STATE_DIRECTORY`: an absolute path that stands for `<checkout>/.cache`), else `undefined`: the state stays in the checkout. A relative, empty or overlong declaration is no declaration. */
export function machineStateDirectoryV1(environment:Readonly<Record<string,string|undefined>>=process.env):string|undefined{
 const named=environment[P.environment];
 return named!==undefined&&named!==""&&isAbsolute(named)&&named.length<=P.maximumDirectoryCharacters?normalize(named):undefined;
}

/** 🏛️ The root a machine-wide store lives under: inside a snapshot lane (a link farm whose stores are symbolic links) the live root it was cut from (`shared.liveRootEnvironment`, absolute and canonical) for a path below one of the `shared.prefixes` (the lease store), else `root` itself, so every nested command shares the one machine-wide store and the symbolic-link refusal of the stores never has to relax. @see ./🧬️schema/🔣️.json */
export function machineSharedRootV1(root:string,segments:readonly string[],environment:Readonly<Record<string,string|undefined>>=process.env):string{
 const live=environment[P.shared.liveRootEnvironment],path=join(".",...segments).split(sep).join("/");
 return live!==undefined&&isAbsolute(live)&&normalize(live)===live&&P.shared.prefixes.some(prefix=>path===prefix||path.startsWith(prefix+"/"))?live:root;
}

/** 🧭️ `join(root,...segments)` with the machine state moved (a root inside the declared directory, such as a private test repository, or whose own `.cache` is the declared directory keeps its own state): a path below `<root>/.cache` (or `<root>/.nx`) goes below the declared state directory instead, every other path stays below the root. It is the only place that knows where a machine keeps what it writes; without a declaration it is exactly `join`. @see https://nodejs.org/api/path.html#pathjoinpaths */
export function machinePathV1(root:string,...segments:string[]):string{
 const path=machineResolvedPathV1(root,segments);
 requireMachineImageMountedBelowV1(path,segments);
 return path;
}

/** 🚧️ Refuses a path below the mount point of a cache image (`.cache/b/<partition>/m/<more>`) while the image is not mounted there: the partition directory holds its `fixed.dmg` but the mount point is missing or on the device of its parent, so a write would land on the host volume under a bare mount point and be hidden by the next mount. The mount point itself, partitions without an image and every other path pass. The refusal carries the code `image-not-mounted` and a bilingual message.
 * @see ../../📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/📂️mount/🟦️.ts */
export function requireMachineImageMountedBelowV1(path:string,segments:readonly string[]):void{
 const parts=join(".",...segments).split(sep);
 if(parts[0]!==".cache"||parts[1]!=="b"||parts[3]!=="m"||parts.length<=4)return;
 let mount=path;for(let index=4;index<parts.length;index++)mount=dirname(mount);
 const directory=dirname(mount);
 try{lstatSync(join(directory,"fixed.dmg"));}catch{return;}
 let mounted=false;try{const row=lstatSync(mount);mounted=row.isDirectory()&&row.dev!==lstatSync(directory).dev;}catch{mounted=false;}
 if(!mounted)throw Object.assign(new Error(`Refusing to write below ${mount}: the image is not mounted there / Schreiben unterhalb von ${mount} abgelehnt: das Abbild ist dort nicht eingehängt`),{code:"image-not-mounted",mountPoint:mount});
}

function machineResolvedPathV1(root:string,segments:string[]):string{
 const live=machineSharedRootV1(root,segments);if(live!==root)return machineResolvedPathV1(live,segments);
 const directory=machineStateDirectoryV1();
 if(directory===undefined)return join(root,...segments);
 const base=directory.replace(/[\\/]+$/,""),own=normalize(root);
 if(own===base||base===join(own,".cache")||own.startsWith(base+sep))return join(root,...segments);
 const parts=join(".",...segments).split(sep),moved=P.moved.find(row=>row.prefix===parts[0]);
 return moved===undefined?join(root,...segments):join(directory,...moved.to,...parts.slice(1));
}

/** 🛸️ Keeps Spotlight out of one machine-local root: on the platforms of the protocol (macOS) it creates the directory when absent and an empty `.metadata_never_index` in it, idempotently and without ever failing the caller (`false` when the marker is not there). Elsewhere it does nothing. @see https://nodejs.org/api/fs.html#fswritefilesyncfile-data-options */
export function machineStateUnindexedV1(directory:string,platform:string=process.platform):boolean{
 if(!P.spotlightPlatforms.includes(platform))return false;
 try{mkdirSync(directory,{recursive:true});writeFileSync(join(directory,P.spotlightMarker),"",{flag:"wx"});return true;}
 catch(error){return (error as NodeJS.ErrnoException).code==="EEXIST";}
}

/** 🛡️ The authored protection protocol: folders in which macOS withholds execution from image volumes mounted there. @see ./🧬️schema/🔣️.json */
export const MACHINE_STATE_PROTECTION_V1=schema.definitions.Protection.const;
const Q=MACHINE_STATE_PROTECTION_V1,lower=(path:string):string=>normalize(path).toLowerCase();

/** 🛡️ Tells whether `path` lies in a folder that macOS privacy protection (TCC) guards: the home folders Documents, Desktop, Downloads, iCloud Drive and cloud storage, and the removable or network volumes below /Volumes. Mounting a disk image there makes every program on it hang at exec until a consent prompt nobody can answer is dismissed. Pure; other platforms have no such folders. Pass a canonical path.
 * @see https://developer.apple.com/documentation/bundleresources/protecting-the-user-s-privacy */
export function machineStateProtectedV1(path:string,platform:string=process.platform,home:string=homedir()):boolean{
 if(!Q.platforms.includes(platform))return false;
 const target=lower(path),inside=(folder:string):boolean=>{const base=lower(folder).replace(/\/+$/,"");return target===base||target.startsWith(base+"/");};
 return Q.absoluteFolders.some(inside)||Q.homeFolders.some(folder=>inside(join(home,folder)));
}

/** 🏠️ The unprotected state directory of a checkout in a protected folder (`~/Library/Caches/semio/state/<hash of the canonical checkout>`), else `undefined`: the checkout keeps its own `.cache`. Pure and deterministic. */
export function machineStateDefaultDirectoryV1(root:string,platform:string=process.platform,home:string=homedir()):string|undefined{
 const canonical=normalize(root);
 return machineStateProtectedV1(canonical,platform,home)?join(home,Q.stateFolder,createHash("sha256").update(canonical).digest("hex").slice(0,Q.identityCharacters)):undefined;
}

/** 🧱️ Whether the checkout already holds provisioned state of its own (the directory `Protection.provisioned` below the root, `<checkout>/.cache/b`): such a machine keeps it, since nothing moves images, stores and leases and a second copy would not fit. @see ./🧬️schema/🔣️.json */
export function machineStateProvisionedV1(root:string):boolean{
 try{const row=lstatSync(join(root,...Q.provisioned));return row.isDirectory()&&!row.isSymbolicLink();}catch{return false;}
}

/** 🏷️ Declares the default state directory in `environment` when the checkout is protected, holds no provisioned state of its own and the machine declared none, so that every child process and the Rust tools inherit it; returns the effective declaration. A declaration of the machine is never overridden. */
export function machineStateDeclareV1(root:string,environment:Record<string,string|undefined>=process.env,platform:string=process.platform,home:string=homedir()):string|undefined{
 const declared=machineStateDirectoryV1(environment);
 if(declared!==undefined)return declared;
 let canonical=root;try{canonical=realpathSync(root);}catch{canonical=root;}
 if(machineStateProvisionedV1(canonical))return undefined;
 const chosen=machineStateDefaultDirectoryV1(canonical,platform,home);
 if(chosen!==undefined)environment[P.environment]=chosen;
 return chosen;
}

/** 🩺️ The first pinned bun of the tools image below the state directory, the tiny known program the exec probe starts; `undefined` when none is provisioned. */
export function machineStateProbeProgramV1(state:string,platform:string=process.platform):string|undefined{
 const tools=join(state,"b","t","m","bun"),name=platform==="win32"?"bun.exe":"bun";
 try{const hash=readdirSync(tools).sort()[0];return hash===undefined?undefined:join(tools,hash,name);}catch{return undefined;}
}

export type MachineStateProbeV1=Readonly<{ok:true}|{ok:false;reason:"hung"|"failed";message:string}>;

/** 🗨️ One probe text of the protocol in `language` (both languages, English first, when unspecified) with its `{name}` placeholders filled. */
export function machineStateProbeTextV1(key:"hung"|"failed"|"switched",values:Readonly<Record<string,string>>,language?:"en"|"de"|"both"):string{
 const texts=schema.definitions.ProbeTexts.const;
 return (language==="en"?["en"]:language==="de"?["de"]:["en","de"] as const).map(lang=>texts[lang as "en"|"de"][key].replace(/\{(\w+)\}/gu,(_,name:string)=>values[name]??"")).join("\n");
}

/** 🩺️ Starts `program --version` and settles within `milliseconds` whatever the kernel does: a program that has not exited by then (macOS blocking exec on an image volume in a protected folder) is a bilingual `hung` diagnostic instead of a hang, a spawn error or non-zero exit a `failed` one. Never rejects. @see https://nodejs.org/api/child_process.html */
export function machineStateExecProbeV1(program:string,options:Readonly<{milliseconds?:number;language?:"en"|"de"|"both";folder?:string;state?:string;spawnProgram?:typeof spawn}>={}):Promise<MachineStateProbeV1>{
 const milliseconds=options.milliseconds??Q.probeMilliseconds,directory=normalize(join(program,"..")),fill=(key:"hung"|"failed",values:Record<string,string>):string=>machineStateProbeTextV1(key,values,options.language);
 return new Promise(resolve=>{
  const settle=(value:MachineStateProbeV1):void=>{clearTimeout(timer);resolve(value);},
   timer=setTimeout(()=>{try{child?.kill("SIGKILL");}catch{}resolve(Object.freeze({ok:false,reason:"hung",message:fill("hung",{directory,seconds:String(Math.ceil(milliseconds/1000)),folder:options.folder??directory,state:options.state??join(homedir(),Q.stateFolder)})}));},milliseconds);
  let child:ReturnType<typeof spawn>|undefined;
  try{child=(options.spawnProgram??spawn)(program,[...Q.probeArguments],{stdio:"ignore",windowsHide:true});}catch(error){return settle(Object.freeze({ok:false,reason:"failed",message:fill("failed",{directory,reason:String((error as Error).message)})}));}
  child.once("error",error=>settle(Object.freeze({ok:false,reason:"failed",message:fill("failed",{directory,reason:error.message})})));
  child.once("exit",code=>settle(code===0?Object.freeze({ok:true}):Object.freeze({ok:false,reason:"failed",message:fill("failed",{directory,reason:"exit "+String(code)})})));
 });
}

export type MachineStateFactsV1=Readonly<{declared:boolean;protected:boolean;provisioned:boolean;marker:"none"|"fresh"|"stale";probe:"unprobed"|"ok"|"hung"|"failed"}>;
export type MachineStateChoiceV1=Readonly<{directory:"declared"|"checkout"|"default";probe:boolean;marker:"none"|"keep"|"write"|"clear";notice:boolean;fail:boolean}>;

/** 🧮️ The pure decision of where a machine keeps its state: a declaration always wins; an unprotected checkout stays; a protected one without provisioned state takes the default directory; a protected provisioned one takes it while a fresh marker says so, else it probes exec of the tools image in the checkout (`probe: true` until the result is given): `ok` stays and drops a stale marker, `hung` takes the default directory, writes the marker and gives one notice, `failed` stays and fails. Decided by the language-agnostic cases of `./🧪️tests/🧫️fixtures/decision.json`. @see ./🧬️schema/🔣️.json */
export function machineStateChooseV1(facts:MachineStateFactsV1):MachineStateChoiceV1{
 const choose=(directory:MachineStateChoiceV1["directory"],marker:MachineStateChoiceV1["marker"]="none",rest:Partial<MachineStateChoiceV1>={}):MachineStateChoiceV1=>Object.freeze({directory,probe:false,marker,notice:false,fail:false,...rest});
 if(facts.declared)return choose("declared");
 if(!facts.protected)return choose("checkout");
 if(!facts.provisioned)return choose("default");
 if(facts.marker==="fresh")return choose("default","keep");
 if(facts.probe==="unprobed")return choose("checkout","none",{probe:true});
 if(facts.probe==="hung")return choose("default","write",{notice:true});
 if(facts.probe==="failed")return choose("checkout","none",{fail:true});
 return choose("checkout",facts.marker==="stale"?"clear":"none");
}

/** 📌️ The machine-local file that remembers the default directory was chosen for a checkout (`~/Library/Caches/semio/state-choice/<hash>.json`, next to but outside the state directories); `undefined` for a checkout outside a protected folder. */
export function machineStateMarkerPathV1(root:string,platform:string=process.platform,home:string=homedir()):string|undefined{
 const chosen=machineStateDefaultDirectoryV1(root,platform,home);
 return chosen===undefined?undefined:join(home,Q.marker.folder,basename(chosen)+Q.marker.extension);
}

/** 📌️ Classifies the content of a marker (`undefined` when the file is absent): `fresh` when it names the default choice and is at most a day old, never from the future, `stale` for anything else that exists, else `none`. Pure; decided by `markers` of `./🧪️tests/🧫️fixtures/decision.json`. */
export function machineStateMarkerClassifyV1(text:string|undefined,now:number=Date.now()):"none"|"fresh"|"stale"{
 if(text===undefined)return "none";
 try{const row=JSON.parse(text) as {choice?:unknown;checkedMilliseconds?:unknown};return row?.choice===Q.marker.choice&&typeof row.checkedMilliseconds==="number"&&now>=row.checkedMilliseconds&&now-row.checkedMilliseconds<=Q.marker.maximumAgeMilliseconds?"fresh":"stale";}
 catch{return "stale";}
}

/** 📌️ Classifies the marker file at `path` with `machineStateMarkerClassifyV1`. Never throws. */
export function machineStateMarkerReadV1(path:string,now:number=Date.now()):"none"|"fresh"|"stale"{
 let text:string|undefined;try{text=readFileSync(path,"utf8");}catch{text=undefined;}
 return machineStateMarkerClassifyV1(text,now);
}

/** 🚦️ Resolves, once per launch, where this machine keeps its state and declares it in `environment` for this and every child process: see `machineStateChooseV1`. On `hung` it neither moves nor detaches anything of the checkout's state; it declares the default directory, remembers that in the marker so the next launches skip the probe, and re-probes once the marker is a day old. Returns the notice to show (both languages) or the failure of a broken program; never throws.
 * @see https://developer.apple.com/documentation/bundleresources/protecting-the-user-s-privacy */
export async function machineStateResolveV1(root:string,options:Readonly<{environment?:Record<string,string|undefined>;platform?:string;home?:string;now?:number;language?:"en"|"de"|"both";probe?:typeof machineStateExecProbeV1}>={}):Promise<Readonly<{directory:string|undefined;notice?:string;failure?:string}>>{
 const environment=options.environment??process.env,platform=options.platform??process.platform,home=options.home??homedir(),now=options.now??Date.now(),language=options.language??"both";
 let canonical=root;try{canonical=realpathSync(root);}catch{canonical=root;}
 const declared=machineStateDirectoryV1(environment);
 if(declared!==undefined)return {directory:declared};
 const chosen=machineStateDefaultDirectoryV1(canonical,platform,home),marker=machineStateMarkerPathV1(canonical,platform,home),provisioned=machineStateProvisionedV1(canonical),known=marker===undefined?"none":machineStateMarkerReadV1(marker,now);
 const facts={declared:false,protected:chosen!==undefined,provisioned,marker:known,probe:"unprobed"} as {-readonly [K in keyof MachineStateFactsV1]:MachineStateFactsV1[K]};
 let plan=machineStateChooseV1(facts),failure:string|undefined;
 if(plan.probe){
  const state=join(canonical,Q.provisioned[0]),program=machineStateProbeProgramV1(state,platform),result=program===undefined?{ok:true as const}:await (options.probe??machineStateExecProbeV1)(program,{folder:canonical,state:chosen,language});
  facts.probe=result.ok?"ok":result.reason;if(!result.ok)failure=result.message;
  plan=machineStateChooseV1(facts);
 }
 if(plan.directory==="default"&&chosen!==undefined)environment[P.environment]=chosen;
 if(marker!==undefined){
  if(plan.marker==="write"){try{mkdirSync(dirname(marker),{recursive:true});writeFileSync(marker,JSON.stringify({choice:Q.marker.choice,checkedMilliseconds:now})+"\n");}catch{}}
  if(plan.marker==="clear"){try{rmSync(marker,{force:true});}catch{}}
 }
 const notice=plan.notice?machineStateProbeTextV1("switched",{directory:join(canonical,Q.provisioned[0]),seconds:String(Math.ceil(Q.probeMilliseconds/1000)),folder:canonical,state:chosen??"",hours:String(Math.round(Q.marker.maximumAgeMilliseconds/3600000))},language):undefined;
 return {directory:plan.directory==="default"?chosen:undefined,...(notice===undefined?{}:{notice}),...(plan.fail&&failure!==undefined?{failure}:{})};
}
