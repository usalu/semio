import {spawn} from "node:child_process";
import {createHash} from "node:crypto";
import {lstatSync,mkdirSync,readdirSync,realpathSync,writeFileSync} from "node:fs";
import {homedir} from "node:os";
import {isAbsolute,join,normalize,sep} from "node:path";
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
 const live=machineSharedRootV1(root,segments);if(live!==root)return machinePathV1(live,...segments);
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

/** 🩺️ Starts `program --version` and settles within `milliseconds` whatever the kernel does: a program that has not exited by then (macOS blocking exec on an image volume in a protected folder) is a bilingual `hung` diagnostic instead of a hang, a spawn error or non-zero exit a `failed` one. Never rejects. @see https://nodejs.org/api/child_process.html */
export function machineStateExecProbeV1(program:string,options:Readonly<{milliseconds?:number;language?:"en"|"de"|"both";folder?:string;state?:string;spawnProgram?:typeof spawn}>={}):Promise<MachineStateProbeV1>{
 const milliseconds=options.milliseconds??Q.probeMilliseconds,texts=schema.definitions.ProbeTexts.const,directory=normalize(join(program,"..")),fill=(key:"hung"|"failed",values:Record<string,string>):string=>(options.language==="en"?["en"]:options.language==="de"?["de"]:["en","de"] as const).map(lang=>texts[lang as "en"|"de"][key].replace(/\{(\w+)\}/gu,(_,name:string)=>values[name]??"")).join("\n");
 return new Promise(resolve=>{
  const settle=(value:MachineStateProbeV1):void=>{clearTimeout(timer);resolve(value);},
   timer=setTimeout(()=>{try{child?.kill("SIGKILL");}catch{}resolve(Object.freeze({ok:false,reason:"hung",message:fill("hung",{directory,seconds:String(Math.ceil(milliseconds/1000)),folder:options.folder??directory,state:options.state??join(homedir(),Q.stateFolder)})}));},milliseconds);
  let child:ReturnType<typeof spawn>|undefined;
  try{child=(options.spawnProgram??spawn)(program,[...Q.probeArguments],{stdio:"ignore",windowsHide:true});}catch(error){return settle(Object.freeze({ok:false,reason:"failed",message:fill("failed",{directory,reason:String((error as Error).message)})}));}
  child.once("error",error=>settle(Object.freeze({ok:false,reason:"failed",message:fill("failed",{directory,reason:error.message})})));
  child.once("exit",code=>settle(code===0?Object.freeze({ok:true}):Object.freeze({ok:false,reason:"failed",message:fill("failed",{directory,reason:"exit "+String(code)})})));
 });
}
