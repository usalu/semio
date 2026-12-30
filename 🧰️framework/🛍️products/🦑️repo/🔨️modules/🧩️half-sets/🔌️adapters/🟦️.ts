/** 🔌️ The look for half-sent changes on the hub: the journals, the contents of the store, the names on the sender's disk, the agent mesh and the loop with its sign of life. No service imports this file, so a change here restarts nothing on any machine.
 * @see ../🏃️run/📜️script.ts */
import {appendFileSync,existsSync,mkdirSync,readFileSync,renameSync,statSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {agentMeshPortsV1,sendKeyedAgentMessageV1} from "../../📮️agent-mesh/🛰️service/🟦️.ts";
import {arrivalJournalV1} from "../../🤝️shared-worktree/🧩️change-group/🛬️arrival/📒️journal/🟦️.ts";
import {blobPathV1} from "../../🤝️shared-worktree/📒️journal/🟦️.ts";
import {HALF_POLICY_V1,halfPassV1,halfTakeV1,type HalfOpenV1,type HalfPortsV1,type HalfRowV1,type HalfStateV1} from "../🟦️.ts";
import texts from "../📖️texts/🔣️.json";

const textOf=(file:string):string|undefined=>{try{return statSync(file).size<=HALF_POLICY_V1.maximumFileBytes?readFileSync(file,"utf8"):undefined;}catch{return undefined;}};

/** 📂️ Which of the paths a machine has, by the names in their folders (mesh verb `listing`); a folder that is not there has none of them, one without an answer is left out. */
export async function halfHasV1(root:string,machine:string,paths:readonly string[],signal?:AbortSignal,command:readonly string[]=["repo","fleet","mesh","call",machine,"listing","--input=-","--json","--language=en"]):Promise<ReadonlyMap<string,boolean>>{
 const found=new Map<string,boolean>(),folders=[...new Set(paths.map(path=>dirname(path)))].slice(0,HALF_POLICY_V1.askedFolders),plain=(text:string):string=>{try{return decodeURIComponent(text);}catch{return text;}};
 try{
  const child=Bun.spawn([...command],{cwd:root,stdin:new Blob([JSON.stringify({dirs:folders})]),stdout:"pipe",stderr:"ignore",signal:AbortSignal.any([AbortSignal.timeout(HALF_POLICY_V1.askMilliseconds),...signal?[signal]:[]]),windowsHide:true});
  const[text,code]=await Promise.all([new Response(child.stdout).text(),child.exited]);
  if(code!==0)return found;
  const answer=(JSON.parse(text.slice(text.indexOf("{"))) as {result?:{rows?:{dir:string;error?:string;entries?:[string,...unknown[]][]}[];truncated?:string[]}}).result,cut=new Set((answer?.truncated??[]).map(plain));
  const names=new Map((answer?.rows??[]).flatMap(row=>row.entries===undefined&&row.error!=="missing"||cut.has(plain(row.dir))?[]:[[plain(row.dir),new Set((row.entries??[]).map(entry=>plain(entry[0])))] as const]));
  for(const path of paths){const held=names.get(dirname(path));if(held!==undefined)found.set(path,held.has(path.slice(path.lastIndexOf("/")+1)));}
 }catch{}
 return found;
}

/** 🧩️ The look for half-sent changes bound to this checkout and store: live answers what is there, whole texts are read of manifests only. */
export function halfPortsV1(root:string,store:string,origin:string,log:(row:HalfRowV1)=>void):HalfPortsV1{
 return{hub:origin,now:Date.now,log,content:sha256=>textOf(blobPathV1(store,sha256)),ignoreText:()=>textOf(join(root,".gitignore"))??"",
  tells(){try{return (JSON.parse(readFileSync(join(root,HALF_POLICY_V1.switchPath),"utf8")) as {mode?:string}).mode==="tell";}catch{return false;}},
  view:{text:path=>path.endsWith("Cargo.toml")?textOf(join(root,path)):existsSync(join(root,path))?"":undefined},
  has:(machine,paths,signal)=>halfHasV1(root,machine,paths,signal),
  notify:async(to,key,en,de)=>(await sendKeyedAgentMessageV1(agentMeshPortsV1(root,store,origin),{to,key,en,de,session:null})).state};
}

export type HalfEndV1="stopped"|"not-the-hub"|"already-running";

/** ♾️ Runs a look every `tickMilliseconds` on the hub until the signal aborts; ends at once on every other machine and while another process of it gives a fresh sign of life. */
export async function runHalfSetsV1(root:string,signal:AbortSignal,say:(line:Readonly<{en:string;de:string}>)=>void,ports?:HalfPortsV1):Promise<HalfEndV1>{
 let machine:{originId?:string;storeRoot?:string}={};
 try{machine=JSON.parse(readFileSync(join(root,".cache","f","machine.json"),"utf8")) as typeof machine;}catch{}
 const{originId,storeRoot}=machine;
 if(!originId?.endsWith("-server")||!storeRoot)return "not-the-hub";
 const folder=join(root,"🗑️generated","half-sets"),logFile=join(folder,`${originId}.jsonl`),beatFile=join(folder,`${originId}.beat.json`),stateFile=join(root,".cache","f","groups","half-sets.json"),startedMs=Date.now();
 try{const beat=JSON.parse(readFileSync(beatFile,"utf8")) as {pid?:number;atMs?:number};if(beat.pid!==process.pid&&startedMs-(beat.atMs??0)<HALF_POLICY_V1.staleMilliseconds)return "already-running";}catch{}
 const write=(file:string,value:unknown):void=>{try{mkdirSync(dirname(file),{recursive:true});writeFileSync(`${file}.tmp`,JSON.stringify(value));renameSync(`${file}.tmp`,file);}catch{}};
 const bound=ports??halfPortsV1(root,storeRoot,originId,row=>{mkdirSync(folder,{recursive:true});appendFileSync(logFile,`${JSON.stringify(row)}\n`);}),journal=arrivalJournalV1(storeRoot,HALF_POLICY_V1.horizonMilliseconds),halves:HalfStateV1=new Map();
 try{for(const open of JSON.parse(readFileSync(stateFile,"utf8")) as HalfOpenV1[])halves.set(open.path,open);}catch{}
 let passes=0,failed:string|null=null;
 while(!signal.aborted){
  const from=Date.now(),before:string|null=failed;
  try{halfTakeV1(halves,await journal.read(startedMs-HALF_POLICY_V1.lateMilliseconds,signal),bound);await halfPassV1(bound,halves,signal);failed=null;}
  catch(error){if(signal.aborted)break;failed=String((error as Error).message).slice(0,300);if(failed!==before)say({en:texts.failed.en.replace("{reason}",failed),de:texts.failed.de.replace("{reason}",failed)});}
  write(stateFile,[...halves.values()]);
  write(beatFile,{version:1,pid:process.pid,startedMs,atMs:Date.now(),passes:++passes,passMs:Date.now()-from,mode:bound.tells()?"tell":"observe",error:failed,halves:[...halves.values()].filter(open=>open.judged).length});
  if(signal.aborted)break;
  await new Promise<void>(done=>{const end=():void=>{clearTimeout(timer);signal.removeEventListener("abort",end);done();},timer=setTimeout(end,HALF_POLICY_V1.tickMilliseconds);signal.addEventListener("abort",end,{once:true});});
 }
 return "stopped";
}
