import {gitQuietEnvironmentV1} from "../../../../../../../🔨️modules/🏃️process/🧰️tools/🌿️git/🔕️monitor/🟦️.ts";
import {execFile,spawn} from "node:child_process";
import {mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync,existsSync,type Dirent} from "node:fs";
import {nativeStatfsSyncV1} from "../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts";
import {readdir} from "node:fs/promises";
import {promisify} from "node:util";
import {homedir,tmpdir} from "node:os";
import {hostAvailableOrFreeBytesV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {dirname,join,resolve} from "node:path";
import {toolDiskNeedV1} from "../../🧰️tool-setup/💽️disk-preflight/🟦️.ts";
import {readFreeSpaceV1} from "../../../../../../../🔨️modules/🏃️process/🆓️free-space/🟦️.ts";
import {type TestFileNeedV1,type TestFilePolicyV1,type TestFileUnmetV1} from "../🟦️.ts";
import {machineKeptToolsV1,type KeptToolsV1} from "./🧾️kept/🟦️.ts";
import toolPolicy from "../🔣️.json" with {type:"json"};
import snapshotPolicy from "../../📸️snapshot/🔣️.json" with {type:"json"};

type Conditions=TestFilePolicyV1["needs"]["conditions"];
type Condition=Conditions[keyof Conditions];
type Platform="darwin"|"linux"|"win32";

/** 🔌️ The seams of a machine's answer to the needs of a test file: which managed tools match their pin (`present`), the repository tool setup that provisions missing ones (`provision`), a system tool (`system`) and a condition of the machine (`condition`). Tests replace them with a fake fleet; production asks the machine itself. `unusable` names why the machine cannot answer at all (its `repo` tool could not run, which is not the same as a tool that is missing): then nothing is provisioned and every managed need is unmet at once. */
export type TestFileNeedsPortsV1=Readonly<{platform:NodeJS.Platform;present:(ids:readonly string[],signal:AbortSignal)=>Promise<readonly string[]>;provision:(ids:readonly string[],signal:AbortSignal)=>Promise<void>;system:(name:string,args:readonly string[],signal?:AbortSignal)=>Promise<boolean>;condition:(name:string,rule:Condition,signal?:AbortSignal)=>Promise<boolean>;unusable?:()=>string|undefined;room?:(id:string)=>string|undefined}>;

export type ManagedToolProgressV1=Readonly<{phase:"verify"|"provision";state:"started"|"waiting"|"unusable"|"no-room";tools:readonly string[];detail?:string}>;
export type ManagedToolProgressPortV1=Readonly<{report:(event:ManagedToolProgressV1)=>void;intervalMilliseconds?:number}>;

async function managedToolPhaseV1<T>(phase:ManagedToolProgressV1["phase"],tools:readonly string[],port:ManagedToolProgressPortV1|undefined,work:()=>Promise<T>):Promise<T>{
 if(!port)return work();
 port.report({phase,state:"started",tools});let count=0;
 const timer=setInterval(()=>{if(++count<=8)port.report({phase,state:"waiting",tools});if(count>=8)clearInterval(timer);},port.intervalMilliseconds??15000);
 try{return await work();}finally{clearInterval(timer);}
}

/** 🏁️ Whether a machine meets the needs of a file: `met` with the managed tools it provisioned first, or the needs it cannot meet (a typed answer, never a guess). */
export type TestFileNeedsOutcomeV1=Readonly<{met:true;provisioned:readonly string[]}>|Readonly<{met:false;unmet:readonly TestFileUnmetV1[];provisioned:readonly string[]}>;

/** ✅️ Checks the needs of one test file on a machine through `ports`: a system tool or a condition that is absent (or not applicable on this platform) is unmet and never provisioned; a managed tool that does not match its pin is provisioned through the repository tool setup, then checked again; every need that still fails is named. The order of the answer follows the declaration, so it is deterministic.
 * @see ../🧬️schema/🔣️.json */
export async function ensureTestFileNeedsV1(need:TestFileNeedV1,ports:TestFileNeedsPortsV1,signal:AbortSignal,rules:TestFilePolicyV1=toolPolicy as TestFilePolicyV1,progress?:ManagedToolProgressPortV1):Promise<TestFileNeedsOutcomeV1>{
 signal.throwIfAborted();
 const unmet:TestFileUnmetV1[]=[],applies=(platforms:readonly string[]|undefined):boolean=>platforms===undefined||platforms.includes(ports.platform),provisioned:string[]=[];
 for(const name of need.system??[]){
  const rule=(rules.needs.system as Readonly<Record<string,{arguments:readonly string[];platforms?:readonly Platform[]}>>)[name];
  if(rule===undefined||!applies(rule.platforms)||!await ports.system(name,rule.arguments,signal))unmet.push({kind:"system",id:name});
  signal.throwIfAborted();
 }
 for(const name of need.conditions??[]){
  const rule=(rules.needs.conditions as Readonly<Record<string,Condition>>)[name];
  if(rule===undefined||!applies((rule as {platforms?:readonly string[]}).platforms)||!await ports.condition(name,rule,signal))unmet.push({kind:"condition",id:name});
  signal.throwIfAborted();
 }
 const wanted=need.managed??[];
 if(wanted.length>0){
  const have=new Set(await managedToolPhaseV1("verify",wanted,progress,()=>ports.present(wanted,signal))),missing=wanted.filter(id=>!have.has(id));
  signal.throwIfAborted();
  const broken=missing.length>0?ports.unusable?.():undefined;
  if(broken!==undefined){
   progress?.report({phase:"verify",state:"unusable",tools:missing,detail:broken});
   for(const id of missing)unmet.push({kind:"managed",id});
  }else if(missing.length>0){
   const fitting=missing.filter(id=>{const short=ports.room?.(id);if(short!==undefined){progress?.report({phase:"provision",state:"no-room",tools:[id],detail:short});unmet.push({kind:"managed",id});}return short===undefined;});
   if(fitting.length>0){
    await managedToolPhaseV1("provision",fitting,progress,()=>ports.provision(fitting,signal)).catch(()=>undefined);
    signal.throwIfAborted();
    const after=new Set(await managedToolPhaseV1("verify",fitting,progress,()=>ports.present(fitting,signal)));
    signal.throwIfAborted();
    for(const id of fitting){if(after.has(id))provisioned.push(id);else unmet.push({kind:"managed",id});}
   }
  }
 }
 return unmet.length===0?{met:true,provisioned}:{met:false,unmet,provisioned};
}

/** 🔌️ How a git command is run for the checkout condition: its arguments, the folder, the environment; the exit status and the text it printed. */
export type TrackedCheckoutRunV1=(args:readonly string[],cwd:string,environment:Readonly<Record<string,string>>,signal?:AbortSignal)=>Promise<Readonly<{status:number|null;stdout:string}>>;

const executeFile=promisify(execFile);
const runGitV1:TrackedCheckoutRunV1=async(args,cwd,environment,signal)=>{
 try{
  const {stdout}=await executeFile("git",[...args],{cwd,env:gitQuietEnvironmentV1(environment),encoding:"utf8",timeout:30000,maxBuffer:1<<20,signal});
  return {status:0,stdout};
 }catch{signal?.throwIfAborted();return {status:null,stdout:""};}
};

/** 🌿️ Whether `root` is a git checkout of its own that tracks its files: git, searching no folder above `root`, names `root` the top of a work tree and its index tracks the policy file of the test-file tool. A land overlay and the replica of a worker carry no index, so only the live checkout meets it: the laws that read the tracked file set of the checkout (`git ls-files`, `git grep`) ask for it. */
export async function trackedCheckoutV1(root:string,home:string=toolPolicy.home,environment:Readonly<Record<string,string|undefined>>=process.env,run:TrackedCheckoutRunV1=runGitV1,signal?:AbortSignal):Promise<boolean>{
 signal?.throwIfAborted();
 let real:string;
 try{real=realpathSync(root);}catch{return false;}
 const env=Object.fromEntries(Object.entries(environment).filter((row):row is [string,string]=>row[1]!==undefined&&!row[0].startsWith("GIT_")));
 const guarded={...env,GIT_CEILING_DIRECTORIES:dirname(real)},top=await run(["rev-parse","--show-toplevel"],real,guarded,signal);
 signal?.throwIfAborted();
 if(top.status!==0)return false;
 try{if(realpathSync(top.stdout.trim())!==real)return false;}catch{return false;}
 return (await run(["ls-files","--error-unmatch","--",home],real,guarded,signal)).status===0;
}

/** 🏠️ The needs ports of this machine with its own `repo` binary (the one of the account, as the worker finds it). The binary runs in `toolRoot`, else in the live checkout a run reads through a source snapshot (the front door's `liveRoot`), with that checkout as its workspace root: the runtime registry refuses a handoff whose workspace is the snapshot. */
export async function localTestFileNeedsPortsV1(root:string,environment:Readonly<Record<string,string|undefined>>,toolRoot?:string):Promise<TestFileNeedsPortsV1>{
 const ready=await import("../../🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts"),folder=toolRoot??environment[snapshotPolicy.environment.liveRoot];
 return machineTestFileNeedsPortsV1({root,repo:ready.readyRepoBinaryV1(homedir(),environment),environment:folder===undefined?environment:{...environment,SEMIO_WORKSPACE_ROOT:folder},...folder===undefined?{}:{toolRoot:folder}});
}

/** 🧠️ Whether the memory a machine has free covers a declared headroom: the megabytes the file asks for on top of the floor the host keeps for itself, the measure the Cargo admission of the checkout applies before it grants a compile job. */
export function memoryHeadroomMetV1(availableBytes:number,rule:Readonly<{megabytes:number;floorMegabytes?:number}>):boolean{
 return availableBytes>=(rule.megabytes+(rule.floorMegabytes??0))*1048576;
}

/** 📍️ Reads a JSON document of the checkout at a JSON pointer, `undefined` when anything on the way is absent. */
function pointedV1(root:string,file:string,pointer:string):unknown{
 let value:unknown;
 try{value=JSON.parse(readFileSync(resolve(root,file),"utf8"));}catch{return undefined;}
 for(const key of pointer.split("/").slice(1))value=value!==null&&typeof value==="object"?(value as Record<string,unknown>)[key]:undefined;
 return value;
}

/** 🗂️ Whether a directory holds TypeScript source at any depth (the first file found ends the walk): a root that exists but holds nothing, like the manifest-only folders of a land overlay, does not count. */
export async function holdsTypeScriptV1(directory:string,signal?:AbortSignal):Promise<boolean>{
 const pending=[directory];
 while(pending.length){
  signal?.throwIfAborted();
  const current=pending.pop()!;
  let entries:Dirent[];
  try{entries=await readdir(current,{withFileTypes:true});}catch{continue;}
  signal?.throwIfAborted();
  for(const entry of entries){
   if(entry.isFile()&&/\.m?ts$/u.test(entry.name))return true;
   if(entry.isDirectory()&&entry.name!=="node_modules")pending.push(join(current,entry.name));
  }
 }
 signal?.throwIfAborted();
 return false;
}

/** 🔧️ The managed tools `repo tools setup` installs under their own name, not as a toolchain. */
const SETUP_BY_NAME:ReadonlySet<string>=new Set(["nx","bazel","semio"]);

/** 🏭️ The needs ports of this machine: managed tools are verified and provisioned by the `repo` binary (`repo tools verify <id>`, `repo tools setup toolchains <ids>`; a tool whose last good check still holds is not asked again, {@link machineKeptToolsV1}), system tools by running them, the conditions by looking at the temporary volume of the machine and at the source roots the checkout declares. Without a `repo` binary no managed tool is present and none can be provisioned. */
export function machineTestFileNeedsPortsV1(input:Readonly<{root:string;toolRoot?:string;repo:string|undefined;environment:Readonly<Record<string,string|undefined>>;platform?:NodeJS.Platform;kept?:()=>Promise<KeptToolsV1|undefined>}>):TestFileNeedsPortsV1{
 const environment=Object.fromEntries(Object.entries(input.environment).filter((row):row is [string,string]=>row[1]!==undefined));
 async function status(program:string|undefined,args:readonly string[],folder:string,signal?:AbortSignal,timeout?:number):Promise<number|null>{
  signal?.throwIfAborted();
  if(program===undefined)return null;
  const code=await new Promise<number|null>(done=>{
   const child=spawn(program,[...args],{cwd:folder,env:environment,stdio:"ignore",signal,timeout});
   child.on("error",()=>undefined);
   child.once("close",done);
  });
  signal?.throwIfAborted();
  return code;
 }
 const command=async(program:string|undefined,args:readonly string[],signal?:AbortSignal,timeout?:number):Promise<boolean>=>await status(program,args,input.root,signal,timeout)===0,toolFolder=input.toolRoot??input.root;
 let broken:string|undefined;
 return Object.freeze({
  platform:input.platform??process.platform,
  async present(ids,signal){
   const present:string[]=[],kept=input.repo===undefined||ids.length===0?undefined:await(input.kept??(()=>machineKeptToolsV1(toolFolder,input.environment)))();
   for(const id of ids){
    if(kept?.current(id)===true){present.push(id);continue;}
    const code=await status(input.repo,["tools","verify",id],toolFolder,signal);
    if(code===0){present.push(id);kept?.remember(id);}
    else if(code!==1){broken=input.repo===undefined?"no repo binary":"exit "+String(code);break;}
   }
   return present;
  },
  async provision(ids,signal){
   signal?.throwIfAborted();
   if(broken!==undefined)return;
   const direct=ids.filter(id=>SETUP_BY_NAME.has(id)),chained=ids.filter(id=>!SETUP_BY_NAME.has(id));
   for(const id of direct)await status(input.repo,["tools","setup",id],toolFolder,signal);
   if(chained.length>0)await status(input.repo,["tools","setup","toolchains",...chained],toolFolder,signal);
  },
  unusable(){return broken;},
  room(id){
   const disk=toolDiskNeedV1(id),volume=readFreeSpaceV1(toolFolder,{nearest:true}),memory=(toolPolicy as TestFilePolicyV1).needs.provisioning;
   if(volume.known&&volume.availableBytes<disk.needed*1048576)return `disk ${Math.floor(volume.availableBytes/1048576)}/${disk.needed} MB`;
   const free=hostAvailableOrFreeBytesV1();
   return memoryHeadroomMetV1(free,memory)?undefined:`memory ${Math.floor(free/1048576)}/${memory.megabytes+memory.floorMegabytes} MB`;
  },
  async system(name,args,signal){return command(name,args,signal,10000);},
  async condition(_name,rule,signal){
   signal?.throwIfAborted();
   if(rule.kind==="case-sensitive-file-system"){
    const directory=mkdtempSync(join(tmpdir(),"semio-case-"));
    try{writeFileSync(join(directory,"a"),"");return !existsSync(join(directory,"A"));}finally{rmSync(directory,{recursive:true,force:true});}
   }
   if(rule.kind==="source-roots"){
    const reference=(rule as {reference?:{file:string;pointer:string}}).reference,roots=reference===undefined?undefined:pointedV1(input.root,reference.file,reference.pointer);
    if(!Array.isArray(roots)||!roots.length)return false;
    for(const name of roots)if(typeof name!=="string"||!await holdsTypeScriptV1(join(input.root,name),signal))return false;
    return true;
   }
   if(rule.kind==="tracked-checkout")return trackedCheckoutV1(input.root,toolPolicy.home,input.environment,runGitV1,signal);
   if(rule.kind==="memory-headroom")return memoryHeadroomMetV1(hostAvailableOrFreeBytesV1(),rule as unknown as {megabytes:number;floorMegabytes?:number});
   const reference=(rule as {reference?:{file:string;pointer:string}}).reference,needed=reference===undefined?0:pointedV1(input.root,reference.file,reference.pointer);
   if(typeof needed!=="number")return false;
   const volume=nativeStatfsSyncV1(tmpdir());
   return volume.bavail*volume.bsize>=needed+((rule as {extraGibibytes?:number}).extraGibibytes??0)*1073741824;
  },
 });
}
