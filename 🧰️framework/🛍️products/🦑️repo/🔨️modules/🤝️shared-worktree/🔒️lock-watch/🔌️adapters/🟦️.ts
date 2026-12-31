/** 🔌️ The ports of the lock watch on a real machine: worker processes, the replica journals, the lock correction module, the stage folder, the one-at-a-time claim and the state files. The checkout is only read; the only processes are `git ls-files`, the workers and Cargo, each held by its own handle.
 * @see ../🟦️.ts */
import {spawn,spawnSync} from "node:child_process";
import {appendFileSync,closeSync,copyFileSync,existsSync,mkdirSync,openSync,readdirSync,readFileSync,readSync,renameSync,rmSync,statfsSync,statSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {homedir} from "node:os";
import {dirname,join,posix} from "node:path";
import {setImmediate as yielded,setTimeout as delay} from "node:timers/promises";
import {ownProcessIdentityV1,processHolderAliveV1,type ProcessIdentityV1} from "../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import {runtimeParseTomlV1} from "../../../../../../🔨️modules/⚙️runtime/📄️parse/🟦️.ts";
import {lockCorrectionV1,type LockCargoV1} from "../../🔀️lock-correction/🟦️.ts";
import type {LockJobV1} from "../👷️worker/🟦️.ts";
import {lockFetchIndexV1,lockIndexedV1,lockWantedV1} from "../🗂️index/🟦️.ts";
import {lockInventoryV1,type LockInventoryV1,type LockStampV1,type LockStatsV1} from "../🧮️inventory/🟦️.ts";
import {lockPathV1,lockWatchStateV1,type LockCorrectionV1,type LockPhaseV1,type LockPolicyV1,type LockReadV1,type LockRowV1,type LockWatchPortsV1,type LockWatchStateV1} from "../🟦️.ts";

export type LockPlacesV1=Readonly<{root:string;state:string;stage:string;store?:string}>;

/** 🗂️ Every workspace with a lock and a manifest, without the tickets: the locks git tracks and the `known` ones. A `full` listing also takes the lock beside every tracked manifest that declares a workspace, because `.gitignore` leaves out the locks below `📦️packages`; it looks beside thousands of manifests, so only the daily reading does it. */
export function lockFoldersV1(root:string,known:readonly string[],full:boolean):readonly string[]{
 const names=full?["Cargo.toml","**/Cargo.toml","Cargo.lock","**/Cargo.lock"]:["Cargo.lock","**/Cargo.lock"];
 const git=spawnSync("git",["-C",root,"ls-files","-z","--",...names],{encoding:"utf8",maxBuffer:1<<28,windowsHide:true,env:{...process.env,GIT_OPTIONAL_LOCKS:"0"}});
 if(git.status!==0)throw Error("lock-watch: git ls-files failed: "+git.stderr);
 const tracked=git.stdout.split("\0").filter(path=>path!==""&&!path.startsWith(".🧬semio/")),locked=new Set([...known,...tracked.filter(path=>posix.basename(path)==="Cargo.lock").map(path=>posix.dirname(path))]);
 const declares=(folder:string):boolean=>{try{return /^\[workspace[\].]/mu.test(readFileSync(join(root,folder,"Cargo.toml"),"utf8"));}catch{return false;}};
 for(const path of tracked){
  const folder=posix.dirname(path);
  if(posix.basename(path)==="Cargo.toml"&&!locked.has(folder)&&existsSync(join(root,folder,"Cargo.lock"))&&declares(folder))locked.add(folder);
 }
 return [...locked].filter(folder=>existsSync(join(root,folder,"Cargo.toml"))&&existsSync(join(root,folder,"Cargo.lock"))).sort();
}

/** 📒️ For each path the first journal put of the content it holds now, with the machine that made it. */
export async function lockBroughtV1(root:string,store:string,paths:ReadonlySet<string>,signal:AbortSignal):Promise<ReadonlyMap<string,{atMs:number;machine:string}>>{
 const content=new Map([...paths].flatMap(path=>existsSync(join(root,path))?[[path,createHash("sha256").update(readFileSync(join(root,path))).digest("hex")] as const]:[]));
 const found=new Map<string,{atMs:number;machine:string}>(),buffer=Buffer.allocUnsafe(1<<20),origins=join(store,"v1","origins");
 const take=(line:string):void=>{
  if(!line.includes("Cargo."))return;
  let event:{operation?:string;path?:string;sha256?:string;hlc?:string};
  try{event=JSON.parse(line);}catch{return;}
  if(event.operation!=="put"||!content.has(event.path!)||event.sha256!==content.get(event.path!))return;
  const atMs=Number(event.hlc!.slice(0,13));
  if(atMs<(found.get(event.path!)?.atMs??Infinity))found.set(event.path!,{atMs,machine:event.hlc!.split("-").slice(2).join("-")});
 };
 for(const machine of existsSync(origins)?readdirSync(origins):[]){
  const folder=join(origins,machine,"segments");
  for(const segment of existsSync(folder)?readdirSync(folder).filter(name=>name.endsWith(".jsonl")):[]){
   const file=openSync(join(folder,segment),"r"),decoder=new TextDecoder();
   try{
    let rest="";
    for(let size=readSync(file,buffer);size>0;size=readSync(file,buffer)){
     const lines=(rest+decoder.decode(buffer.subarray(0,size),{stream:true})).split("\n");
     rest=lines.pop()!;
     lines.forEach(take);
     await yielded();
     signal.throwIfAborted();
    }
   }finally{closeSync(file);}
  }
 }
 return found;
}

const textOf=(file:string):string=>readFileSync(file,"utf8");

/** 🧑‍⚖️ Asks the lock correction module about the locks of `folders` as they are now; a corrected lock that Cargo accepts is kept in `offers` under its sum. */
export async function lockOffersV1(root:string,state:string,folders:readonly string[],signal:AbortSignal,milliseconds:number,progress:(done:number)=>void,homes?:readonly string[],tools?:LockCargoV1):Promise<ReadonlyMap<string,LockCorrectionV1>>{
 const offers=join(state,"offers"),before=new Map(folders.map(folder=>[folder,textOf(join(root,lockPathV1(folder)))]));
 const answers=await lockCorrectionV1({root,workspaces:folders,signal,milliseconds,keep:state,progress:step=>progress(step.done),...homes?{homes}:{},...tools?{tools}:{}});
 return new Map([...answers].map(([folder,answer])=>{
  const base=sumOf(before.get(folder)!),sum=sumOf(answer.lock);
  const verdict=answer.verdict!=="fits"?answer.verdict:sum===base?"unchanged":"accepted";
  if(verdict==="accepted"){mkdirSync(offers,{recursive:true});writeFileSync(join(offers,sum),answer.lock);}
  const detail=answer.verdict==="outside"?answer.outside.slice(0,8).join(", "):answer.detail;
  return [folder,{verdict,base,sum,...detail?{detail}:{}}] as const;
 }));
}

const atomic=(file:string,text:string):void=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file+".new",text);renameSync(file+".new",file);};
const sumOf=(data:string|Buffer):string=>createHash("sha256").update(data).digest("hex");

/** 📏️ Size, time and sum of the checkout's paths; a directory's sum is over the names of its subdirectories. */
export function lockStatsV1(root:string):LockStatsV1{
 return {
  stat(path){const found=statSync(join(root,path),{throwIfNoEntry:false});return found?{size:found.size,mtimeMs:found.mtimeMs}:undefined;},
  sum(path){
   try{return sumOf(path.endsWith("/")?readdirSync(join(root,path),{withFileTypes:true}).filter(entry=>entry.isDirectory()).map(entry=>entry.name).sort().join("\0"):readFileSync(join(root,path)));}
   catch{return undefined;}
  },
 };
}

/** 🗜️ The inventory as one file that names every path once. */
export function lockInventoryTextV1(inventory:LockInventoryV1):string{
 const paths=Object.keys(inventory.files).sort(),at=new Map(paths.map((path,index)=>[path,index]));
 return JSON.stringify({version:1,fullMs:inventory.fullMs,paths,stamps:paths.map(path=>inventory.files[path]),reach:Object.fromEntries(Object.keys(inventory.reach).sort().map(folder=>[folder,inventory.reach[folder]!.flatMap(path=>at.get(path)??[]).sort((a,b)=>a-b)]))});
}
export function lockInventoryOfV1(text:string):LockInventoryV1{
 const{fullMs,paths,stamps,reach}=JSON.parse(text) as {fullMs:number;paths:string[];stamps:LockStampV1[];reach:Record<string,number[]>};
 return {fullMs,files:Object.fromEntries(paths.map((path,index)=>[path,stamps[index]!])),reach:Object.fromEntries(Object.entries(reach).map(([folder,list])=>[folder,list.map(index=>paths[index]!)]))};
}

/** 🔐️ Claims `file` for this process: `undefined` when it is ours now, else the living process that holds it. A claim whose holder is gone is taken over. */
export function lockClaimV1(file:string):ProcessIdentityV1|undefined{
 mkdirSync(dirname(file),{recursive:true});
 const mine=ownProcessIdentityV1();
 for(let attempt=0;attempt<3;attempt++){
  try{writeFileSync(file,JSON.stringify(mine),{flag:"wx"});return undefined;}
  catch(error){if((error as NodeJS.ErrnoException).code!=="EEXIST")throw error;}
  let holder:ProcessIdentityV1|undefined;
  try{holder=JSON.parse(readFileSync(file,"utf8")) as ProcessIdentityV1;}catch{}
  if(holder&&processHolderAliveV1(holder))return holder;
  const stale=`${file}.${mine.pid}`;
  try{renameSync(file,stale);rmSync(stale);}catch{}
 }
 return mine;
}

/** 📦️ The one stage folder of the role, replaced as a whole; its files are copies of the offered locks. */
export function lockStageFolderV1(directory:string,offers:string):LockWatchPortsV1["stage"]{
 return {
  directory,
  held(){
   try{
    const{bases}=JSON.parse(readFileSync(join(directory,"stage.json"),"utf8")) as {bases:Record<string,string>};
    return {bases,sums:Object.fromEntries(Object.keys(bases).map(path=>[path,existsSync(join(directory,"tree",path))?sumOf(readFileSync(join(directory,"tree",path))):""]))};
   }catch{return undefined;}
  },
  write(stage,files){
   const next=directory+".new";
   rmSync(next,{recursive:true,force:true});
   for(const[path,sum]of files){mkdirSync(dirname(join(next,"tree",path)),{recursive:true});copyFileSync(join(offers,sum),join(next,"tree",path));}
   writeFileSync(join(next,"stage.json"),JSON.stringify(stage,null,1));
   rmSync(directory,{recursive:true,force:true});
   renameSync(next,directory);
  },
  remove(){rmSync(directory,{recursive:true,force:true});},
 };
}

/** 👷️ Runs a job in worker processes, one after the other; a worker that dies without an answer leaves its first workspace unanswered. */
export async function lockWorkersV1<Answer>(command:readonly string[],job:LockJobV1,signal:AbortSignal,progress:(done:number,total:number)=>void):Promise<ReadonlyMap<string,Answer>>{
 const found=new Map<string,Answer>(),rest=[...job.folders],names=new Map<string,string>();
 const once=(path:string):string=>names.get(path)??(names.set(path,path),path);
 while(rest.length){
  signal.throwIfAborted();
  const child=spawn(command[0]!,command.slice(1),{stdio:["pipe","pipe","inherit"],windowsHide:true}),end=():void=>{child.kill("SIGKILL");};
  signal.addEventListener("abort",end,{once:true});
  const answered=rest.length,closed=new Promise<void>(done=>{child.once("error",()=>done());child.once("close",()=>done());});
  child.stdin!.on("error",()=>{});
  child.stdin!.end(JSON.stringify({folders:rest}));
  let buffer="";
  child.stdout!.setEncoding("utf8");
  child.stdout!.on("data",(chunk:string)=>{
   const lines=(buffer+chunk).split("\n");
   buffer=lines.pop()!;
   for(const line of lines){
    const{folder,answer}=JSON.parse(line) as {folder:string;answer:Answer};
    const reach=(answer as {reach?:string[]}).reach;
    found.set(folder,reach?{...answer,reach:reach.map(once)}:answer);
    rest.splice(rest.indexOf(folder),1);
    progress(found.size,job.folders.length);
   }
  });
  await closed;
  signal.removeEventListener("abort",end);
  signal.throwIfAborted();
  if(rest.length===answered)rest.shift();
 }
 return found;
}

/** 🧷️ The ports of one round on this machine; `worker` is the command of a worker process, rows go to `log.jsonl`, the progress to `progress.json` of the state folder. */
export function lockWatchPortsV1(places:LockPlacesV1,policy:LockPolicyV1,worker:readonly string[],signal:AbortSignal,tell:(row:LockRowV1)=>void,report:(phase:LockPhaseV1,done:number,total:number)=>void):LockWatchPortsV1&Readonly<{load():{state:LockWatchStateV1;inventory:LockInventoryV1}}>{
 const{root,state}=places,stateFile=join(state,"state.json"),inventoryFile=join(state,"inventory.json"),logFile=join(state,"log.jsonl"),offers=join(state,"offers");
 const written=new Map<string,string>();
 const read=(file:string):string|undefined=>{try{const text=readFileSync(file,"utf8");written.set(file,text);return text;}catch(error){if((error as NodeJS.ErrnoException).code==="ENOENT")return undefined;throw error;}};
 const keep=(file:string,text:string):void=>{if(written.get(file)!==text){atomic(file,text);written.set(file,text);}};
 const progress=(phase:LockPhaseV1,done:number,total:number):void=>{atomic(join(state,"progress.json"),JSON.stringify({version:1,phase,done,total,atMs:Date.now(),pid:process.pid}));report(phase,done,total);};
 const stats=lockStatsV1(root),fetched=join(state,"fetched"),homes=[join(root,".cache","b","r","m","cargo","home"),join(homedir(),".cargo"),fetched];
 return {
  ...stats,signal,
  load(){
   const stored=read(stateFile),listed=read(inventoryFile);
   return {state:stored===undefined?lockWatchStateV1():JSON.parse(stored) as LockWatchStateV1,inventory:listed===undefined?lockInventoryV1():lockInventoryOfV1(listed)};
  },
  save(value,inventory){
   keep(stateFile,JSON.stringify(value,null,1));
   keep(inventoryFile,lockInventoryTextV1(inventory));
   const used=new Set(Object.values(value.workspaces).flatMap(entry=>entry.judged?.verdict==="accepted"?[entry.judged.sum]:[]));
   if(!value.unproposed.length&&existsSync(offers))for(const name of readdirSync(offers))if(!used.has(name))rmSync(join(offers,name),{force:true});
   progress("done",0,0);
  },
  log(row){
   mkdirSync(state,{recursive:true});
   if((statSync(logFile,{throwIfNoEntry:false})?.size??0)>4*1048576)renameSync(logFile,logFile+".1");
   appendFileSync(logFile,JSON.stringify({wallMs:Date.now(),...row})+"\n");
   tell(row);
  },
  folders:(known,full)=>lockFoldersV1(root,known,full),
  read:(folders,phase)=>lockWorkersV1<LockReadV1>(worker,{folders},signal,(done,total)=>progress(phase,done,total)),
  correct:folders=>lockOffersV1(root,state,folders,signal,policy.cargoSeconds*1000,done=>progress("correcting",done,folders.length),homes),
  missing:folders=>new Map(folders.map(folder=>[folder,lockWantedV1(textOf(join(root,lockPathV1(folder))),(name,version)=>lockIndexedV1(homes,name,version))])),
  fetch:name=>lockFetchIndexV1(fetched,policy.indexUrl,name,AbortSignal.any([signal,AbortSignal.timeout(policy.fetchSeconds*1000)])).catch(error=>{signal.throwIfAborted();if(error.name!=="TimeoutError")throw error;return false;}),
  brought:async paths=>places.store?lockBroughtV1(root,places.store,paths,signal):new Map(),
  freeBytes:()=>{const found=statfsSync(root);return found.bavail*found.bsize;},
  stage:lockStageFolderV1(places.stage,offers),
  now:Date.now,
  sleep:async milliseconds=>{await delay(milliseconds,undefined,{signal});},
 };
}
