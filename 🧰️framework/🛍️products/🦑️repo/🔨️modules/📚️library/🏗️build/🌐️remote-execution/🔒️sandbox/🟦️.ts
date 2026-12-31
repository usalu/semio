import {spawn,spawnSync} from "node:child_process";
import {accessSync,constants,lstatSync,readlinkSync,realpathSync} from "node:fs";
import {cp,symlink} from "node:fs/promises";
import {tmpdir} from "node:os";
import {dirname,isAbsolute,posix,relative,resolve,sep,win32} from "node:path";
import {HERMETIC_TABLE_V1} from "../../🏃️execution/🔒️hermetic/🟦️.ts";
import type {RemoteExecutionSandboxV1} from "../🟦️.ts";
import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";
import {sleepUnlessAborted} from "../../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🧱️ What a sandbox must confine: the command, its exact environment, where it runs, the one tree it may write (the private input root with its scratch directory) and whether it may use the network. */
export type RemoteExecutionSandboxSpecV1=Readonly<{argv:readonly string[];env:Readonly<Record<string,string>>;cwd:string;root:string;network:boolean;readable?:readonly string[]}>;

/** 🔒️ The command line a sandbox turns a spec into. */
export type RemoteExecutionSandboxedCommandV1=Readonly<{argv:readonly string[];env:Readonly<Record<string,string>>;cwd:string}>;

/** 🛡️ One confinement strategy of the hermetic table, with the same names the table uses for builds. */
export interface RemoteExecutionSandboxStrategyV1{
 readonly name:RemoteExecutionSandboxV1;
 available():boolean;
 wrap(spec:RemoteExecutionSandboxSpecV1):RemoteExecutionSandboxedCommandV1;
}

const DARWIN_HIDDEN=["/Users","/Volumes","/private/tmp","/private/var/folders","/private/var/tmp","/private/etc/semio","/private/var/lib","/private/var/root","/private/var/db","/private/var/at","/private/etc/ssh","/Library/Keychains","/System/Volumes/Data/Users","/System/Volumes/Data/Volumes","/System/Volumes/Data/private/etc/semio","/System/Volumes/Data/private/var/lib","/System/Volumes/Data/private/var/root","/System/Volumes/Data/private/var/db"];
const LINUX_DIRECTORIES=["/usr","/bin","/sbin","/lib","/lib32","/lib64","/libx32","/etc/alternatives","/etc/ld.so.conf.d"],LINUX_FILES=["/etc/ld.so.cache","/etc/ld.so.conf","/etc/passwd","/etc/group"];

/** 🗺️ What the host has at one path: a directory, a file, a symbolic link (with its target) or nothing. */
export type RemoteExecutionHostEntryV1=Readonly<{kind:"directory"|"file"}|{kind:"symlink";target:string}>|undefined;

const hostEntry=(path:string):RemoteExecutionHostEntryV1=>{try{const info=lstatSync(path);return info.isSymbolicLink()?{kind:"symlink",target:readlinkSync(path)}:{kind:info.isDirectory()?"directory":"file"};}catch{return undefined;}};

const quote=(value:string):string=>`"${value.replace(/\\/gu,"\\\\").replace(/"/gu,'\\"')}"`;

/** 📜️ The macOS sandbox profile: everything stays allowed except network access (unless asked for), writes outside the input root and the system temporary locations, and reading file contents under the home directories and volumes except the input root. */
export function remoteExecutionDarwinProfileV1(root:string,network:boolean,readable:readonly string[]=[]):string{
 return [
  "(version 1)","(allow default)",
  ...(network?[]:["(deny network*)"]),
  "(deny file-write*)",
  `(allow file-write* (subpath ${quote(root)}) (subpath "/dev") (literal "/private/var/run/utmpx"))`,
  `(deny file-read-data ${DARWIN_HIDDEN.map(path=>`(subpath "${path}")`).join(" ")})`,
  `(allow file-read-data (subpath ${quote(root)}))`,
  ...readable.map(path=>`(allow file-read-data (subpath ${quote(path)}))`),
 ].join("\n");
}

/** 🧊️ The bubblewrap command line of the Linux sandbox: NOT the host. Only the system directories and libraries a toolchain needs (read-only, symbolic links such as `/bin` kept as links), the directories the action's tools declare readable, a private `/tmp`, fresh devices and process table, the input root writable, no network unless asked for, and everything dies with the parent. Home directories, `~/.ssh`, the worktree, the store and every credential file simply do not exist inside. */
export function remoteExecutionBubblewrapArgumentsV1(spec:RemoteExecutionSandboxSpecV1,host:(path:string)=>RemoteExecutionHostEntryV1=hostEntry):string[]{
 const system=[...LINUX_DIRECTORIES,...LINUX_FILES].flatMap(path=>{const entry=host(path);return entry===undefined?[]:entry.kind==="symlink"?["--symlink",entry.target,path]:["--ro-bind",path,path];});
 return ["bwrap",...(spec.network?[]:["--unshare-net"]),"--unshare-pid","--unshare-ipc","--die-with-parent","--new-session",...system,"--dev","/dev","--proc","/proc","--tmpfs","/tmp",...(spec.readable??[]).flatMap(path=>["--ro-bind",path,path]),"--bind",spec.root,spec.root,"--chdir",spec.cwd,"--clearenv",...Object.entries(spec.env).flatMap(([name,value])=>["--setenv",name,value]),"--",...spec.argv];
}

/** 🩺️ The command line that proves a Linux host can run the real sandbox: exactly the namespaces, devices and `/proc` mount of {@link remoteExecutionBubblewrapArgumentsV1} around `/bin/true`, so a container that allows a bare `bwrap --ro-bind / /` but refuses a new `/proc` or process namespace is not mistaken for a host that confines (the worker then takes no work from others, see {@link awaitRemoteExecutionSandboxV1}). */
export function remoteExecutionBubblewrapProbeArgumentsV1(root:string):string[]{
 return remoteExecutionBubblewrapArgumentsV1({argv:["/bin/true"],env:{},cwd:root,root,network:false}).slice(1);
}

/** 🧰️ The file operations that place one input link: a test injects a host that refuses symbolic links, as an unprivileged Windows account does. */
export type RemoteExecutionLinkOperationsV1=Readonly<{symlink:(target:string,path:string)=>Promise<void>;copy:(from:string,to:string)=>Promise<void>}>;

const LINK_OPERATIONS:RemoteExecutionLinkOperationsV1={symlink:(target,path)=>symlink(target,path),copy:(from,to)=>cp(from,to,{recursive:true,dereference:true,force:true})};

/** 🧭️ The path functions that decide where a link leads; `path.posix` and `path.win32` qualify, so a test can run either on any host. */
export type RemoteExecutionLinkFlavourV1=Pick<typeof posix,"resolve"|"relative"|"dirname"|"isAbsolute"|"sep">;

/** 🚧️ Whether the symbolic link at `path` (below `root`) leads out of the input root: an absolute or drive-led target in either spelling, or one that resolves outside `root`. Input trees come from other machines, so a link never gets to name a host file. */
export function remoteExecutionLinkEscapesV1(root:string,path:string,target:string,flavour:RemoteExecutionLinkFlavourV1={resolve,relative,dirname,isAbsolute,sep}):boolean{
 if(target===""||posix.isAbsolute(target)||win32.isAbsolute(target)||target.startsWith("/")||target.startsWith("\\"))return true;
 const inside=flavour.relative(root,flavour.resolve(flavour.dirname(path),target));
 return inside===".."||inside.startsWith(".."+flavour.sep)||flavour.isAbsolute(inside);
}

/** 🔗️ Places one symbolic link of an input tree at `path` below `root`: a real link where the host allows it, otherwise a copy of what the link names (resolved against the link's own directory), so an input root never needs the privilege to create symbolic links. A link that leaves the root is refused before anything is placed. Answers which one it did. */
export async function placeRemoteExecutionLinkV1(target:string,path:string,root:string,operations:RemoteExecutionLinkOperationsV1=LINK_OPERATIONS):Promise<"link"|"copy">{
 if(remoteExecutionLinkEscapesV1(root,path,target))throw Error(`Input link leaves the input root: ${path} -> ${target}`);
 try{await operations.symlink(target,path);return "link";}
 catch{await operations.copy(resolve(dirname(path),target),path);return "copy";}
}

const probe=(command:string,args:readonly string[]):boolean=>{
 try{return spawnSync(command,args,{windowsHide:true,stdio:"ignore",timeout:10000}).status===0;}catch{return false;}
};
const executable=(path:string):boolean=>{try{accessSync(path,constants.X_OK);return true;}catch{return false;}};

const STRATEGIES:Readonly<Record<RemoteExecutionSandboxV1,RemoteExecutionSandboxStrategyV1>>=Object.freeze({
 "darwin-sandbox":{
  name:"darwin-sandbox",
  available:()=>process.platform==="darwin"&&executable("/usr/bin/sandbox-exec")&&probe("/usr/bin/sandbox-exec",["-p","(version 1)(allow default)","/usr/bin/true"]),
  wrap:spec=>({argv:["/usr/bin/sandbox-exec","-p",remoteExecutionDarwinProfileV1(realpathSync(spec.root),spec.network,(spec.readable??[]).map(path=>realpathSync(path))),...spec.argv],env:spec.env,cwd:spec.cwd}),
 },
 "linux-sandbox":{
  name:"linux-sandbox",
  available:()=>process.platform==="linux"&&probe("bwrap",remoteExecutionBubblewrapProbeArgumentsV1(realpathSync(tmpdir()))),
  wrap:spec=>({argv:remoteExecutionBubblewrapArgumentsV1(spec),env:{PATH:spec.env.PATH??"/usr/bin:/bin"},cwd:spec.root}),
 },
 "isolated-root":{
  name:"isolated-root",
  available:()=>true,
  wrap:spec=>({argv:spec.argv,env:spec.env,cwd:spec.cwd}),
 },
});

/** 🧭️ The strategies of a host in the order the hermetic table lists them (`sandboxed` becomes the host's own sandbox; `remote` is the scheduler's business and is skipped). */
export function remoteExecutionSandboxOrderV1(platform:string=process.platform):readonly RemoteExecutionSandboxV1[]{
 const row=(HERMETIC_TABLE_V1.strategies as Record<string,readonly string[]>)[platform];
 if(!row)throw Error(`Hermetic strategies required for platform: ${platform}`);
 const sandbox:RemoteExecutionSandboxV1|undefined=platform==="darwin"?"darwin-sandbox":platform==="linux"?"linux-sandbox":undefined;
 return row.flatMap(name=>name==="sandboxed"&&sandbox?[sandbox]:name==="isolated-root"?["isolated-root" as const]:[]);
}

/** 🎛️ Picks the strategy for a worker: an explicit name must be available; `auto` takes the host's own sandbox and refuses when it does not work, and the private root only on a host that has none of its own. */
export function selectRemoteExecutionSandboxV1(requested:"auto"|RemoteExecutionSandboxV1,platform:string=process.platform):RemoteExecutionSandboxStrategyV1{
 const name=requested==="auto"?remoteExecutionSandboxOrderV1(platform)[0]!:requested,strategy=STRATEGIES[name];
 if(!strategy.available())throw refuseBuildV1("invalid","remote-execution.sandbox-strategy-not-available-on-this-host",{requested:String(name)});
 return strategy;
}

/** 🏠️ The sandbox of its own a host has, `undefined` on a host that has only the private root. */
export function remoteExecutionOwnSandboxV1(platform:string=process.platform):RemoteExecutionSandboxV1|undefined{
 const first=remoteExecutionSandboxOrderV1(platform)[0];
 return first==="isolated-root"?undefined:first;
}

/** ⏲️ The pauses and the time limit of the probe (`Probe` of the schema). */
export const REMOTE_EXECUTION_SANDBOX_PROBE_V1=schema.definitions.Probe.const;

/** 📨️ What a probe found: the sandbox confines, it refused, or it gave no answer in time. */
export type RemoteExecutionSandboxAnswerV1=Readonly<{kind:"confines"}|{kind:"refused"|"slow";detail:string}>;

/** 🧪️ Runs one probe command line under a time limit. */
export type RemoteExecutionSandboxProofV1=(argv:readonly string[],milliseconds:number,signal?:AbortSignal)=>Promise<RemoteExecutionSandboxAnswerV1>;

/** 📏️ The command line that proves the sandbox `name` works on this host. */
export function remoteExecutionSandboxProofArgumentsV1(name:RemoteExecutionSandboxV1):readonly string[]{
 return name==="darwin-sandbox"?["/usr/bin/sandbox-exec","-p","(version 1)(allow default)","/usr/bin/true"]:["bwrap",...remoteExecutionBubblewrapProbeArgumentsV1(realpathSync(tmpdir()))];
}

/** 🔬️ The probe as a process of its own that does not block this one. */
export const proveRemoteExecutionSandboxV1:RemoteExecutionSandboxProofV1=(argv,milliseconds,signal)=>new Promise(resolve=>{
 let child:ReturnType<typeof spawn>;
 try{child=spawn(argv[0]!,argv.slice(1),{stdio:["ignore","ignore","pipe"],windowsHide:true});}
 catch(error){resolve({kind:"refused",detail:(error as Error).message});return;}
 let said="",late=false;
 const stop=():void=>{child.kill("SIGKILL");},timer=setTimeout(()=>{late=true;stop();},milliseconds);
 const done=(answer:RemoteExecutionSandboxAnswerV1):void=>{clearTimeout(timer);signal?.removeEventListener("abort",stop);resolve(answer);};
 signal?.addEventListener("abort",stop,{once:true});
 child.stderr!.on("data",chunk=>{if(said.length<512)said+=String(chunk);});
 child.on("error",error=>{done({kind:"refused",detail:error.message});});
 child.on("close",(code,received)=>{done(late?{kind:"slow",detail:`${milliseconds/1000} s`}:code===0?{kind:"confines"}:{kind:"refused",detail:`${code===null?String(received):`exit ${code}`} ${said.split("\n")[0]}`.trim()});});
});

/** 🪡️ The seams of the waiting: a test injects the host, the probe, the pause and the strategy. */
export type RemoteExecutionSandboxSeamsV1=Readonly<{platform?:string;prove?:RemoteExecutionSandboxProofV1;pause?:(milliseconds:number,signal:AbortSignal)=>Promise<unknown>;strategy?:(name:RemoteExecutionSandboxV1)=>RemoteExecutionSandboxStrategyV1}>;

/** ⏳️ The strategy a worker may run with. In `auto` on a host with a sandbox of its own it is that sandbox and nothing else: while the probe fails `refused` hears why and for how long, and the probe runs again after a growing pause; `undefined` once `signal` aborts. An explicit name and a host without a sandbox answer as {@link selectRemoteExecutionSandboxV1} does. */
export async function awaitRemoteExecutionSandboxV1(input:Readonly<{requested:"auto"|RemoteExecutionSandboxV1;signal:AbortSignal;seams?:RemoteExecutionSandboxSeamsV1|undefined;refused:(kind:"refused"|"slow",detail:string,seconds:number)=>void}>):Promise<RemoteExecutionSandboxStrategyV1|undefined>{
 const {seams,signal}=input,platform=seams?.platform??process.platform,own=remoteExecutionOwnSandboxV1(platform),probe=REMOTE_EXECUTION_SANDBOX_PROBE_V1;
 if(input.requested!=="auto"||own===undefined)return selectRemoteExecutionSandboxV1(input.requested,platform);
 for(let pause=probe.firstPauseMilliseconds;!signal.aborted;pause=Math.min(pause*probe.factor,probe.maximumPauseMilliseconds)){
  const answer=await (seams?.prove??proveRemoteExecutionSandboxV1)(remoteExecutionSandboxProofArgumentsV1(own),probe.timeoutMilliseconds,signal);
  if(signal.aborted)break;
  if(answer.kind==="confines")return seams?.strategy?.(own)??STRATEGIES[own];
  input.refused(answer.kind,answer.detail,pause/1000);
  await (seams?.pause??sleepUnlessAborted)(pause,signal);
 }
 return undefined;
}

/** 🕳️ The first line of the sandbox launcher when it, and not the action inside it, ended a run: it could not be started or could not set the sandbox up; `undefined` for every end of the action itself. */
export function remoteExecutionSandboxLostV1(name:RemoteExecutionSandboxV1,launcher:string,exitCode:number,stderr:Uint8Array):string|undefined{
 if(name==="isolated-root"||exitCode===0)return undefined;
 const line=new TextDecoder().decode(stderr.subarray(0,512)).split("\n")[0]!;
 return line.startsWith(name==="darwin-sandbox"?"sandbox-exec: ":"bwrap: ")||line.startsWith(`Cannot start ${launcher}:`)?line:undefined;
}

/** 🗣️ Why the unit whose sandbox did not start was not run, in both languages. */
export const remoteExecutionSandboxUnitTextV1=(detail:string):string=>`${schema.texts.unit.en} / ${schema.texts.unit.de}`.replace(/\{detail\}/gu,()=>detail.slice(0,160));
