/** 🔌️ The arrival pass on the hub: the journal index, the tool check as a child process, its log, the blocker list, the agent mesh and the loop with its sign of life.
 * @see ../🗄️pass/🟦️.ts */
import {appendFileSync,existsSync,mkdirSync,readFileSync,renameSync,writeFileSync} from "node:fs";
import {homedir} from "node:os";
import {dirname,join} from "node:path";
import {Blockers} from "../../../../🚧️blockers/🟦️.ts";
import {agentMeshPortsV1,sendKeyedAgentMessageV1} from "../../../../📮️agent-mesh/🛰️service/🟦️.ts";
import {arrivalJournalV1} from "../📒️journal/🟦️.ts";
import {SETTLE_POLICY_V1} from "../../⚖️settle/🟦️.ts";
import {toolReadLastGoodV1} from "../../🧰️tool-check/🔌️builder/🟦️.ts";
import {ARRIVAL_POLICY_V1,arrivalTextV1} from "../🟦️.ts";
import {arrivalPassV1,arrivalStateV1,arrivalTakesV1,type ArrivalPortsV1,type ArrivalRowV1} from "../🗄️pass/🟦️.ts";

const RUNNER=join(import.meta.dir,"..","🏃️check","📜️script.ts");

/** 🙋️ Asks the runner; the signal ends the child. */
async function askV1(root:string,question:unknown,signal:AbortSignal):Promise<unknown>{
 const child=Bun.spawn([process.execPath,RUNNER],{cwd:root,stdin:new Blob([JSON.stringify(question)]),stdout:"pipe",stderr:"pipe",signal,windowsHide:true});
 const[out,error,code]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
 if(code!==0)throw new Error(error.trim()||`exit ${code}`);
 return JSON.parse(out.trim().split("\n").at(-1)!);
}

export function arrivalPortsV1(root:string,store:string,origin:string,log:(row:ArrivalRowV1)=>void):ArrivalPortsV1{
 let last:ReturnType<typeof toolReadLastGoodV1>|undefined,readAt=0;
 const ask=(question:unknown,signal:AbortSignal):Promise<unknown>=>askV1(root,question,signal);
 const journal=arrivalJournalV1(store,ARRIVAL_POLICY_V1.horizonMilliseconds);
 return{root,store,origin,log,journal,act:()=>arrivalTakesV1(root),now:Date.now,
  reaches(path){
   if(last===undefined||Date.now()-readAt>=ARRIVAL_POLICY_V1.reachMilliseconds){try{last=toolReadLastGoodV1(root);readAt=Date.now();}catch{return false;}}
   return last.has(path);
  },
  check:async(path,content,signal)=>(await ask({root,path,content:Buffer.from(content).toString("base64")},signal) as {findings:string[]}).findings,
  gone:async(path,head,put,signal)=>await ask({root,path,head:Buffer.from(head).toString("base64"),put:Buffer.from(put).toString("base64"),published:journal.scripts(),milliseconds:ARRIVAL_POLICY_V1.searchMilliseconds},signal) as {importers:Record<string,string[]>;complete:boolean},
  report:async(path,en,de)=>{try{new Blockers(root,origin).report({agent:"arrival",summary:arrivalTextV1("summary",{path}).en.slice(0,300),detail:`${en} / ${de}`,category:"replica",severity:"blocking",area:ARRIVAL_POLICY_V1.switchPath.split("/").slice(0,-2).join("/")+"/",suggestion:{summary:"Put the earlier version back or send the missing half / Die frühere Fassung zurücklegen oder die fehlende Hälfte senden",kind:"process",scope:"fleet"},evidence:[path]});return true;}catch{return false;}},
  notify:async(to,key,en,de)=>(await sendKeyedAgentMessageV1(agentMeshPortsV1(root,store,origin),{to,key,en,de,session:null})).state,
  second:(clock,files)=>{const target=join(homedir(),...SETTLE_POLICY_V1.secondFolder.split("/"),clock);mkdirSync(target,{recursive:true});for(const[name,content]of Object.entries(files))if(!existsSync(join(target,name)))writeFileSync(join(target,name),content);return target;}};
}

/** ♾️ Runs a pass every `tickMilliseconds` on the hub until the signal aborts; on every other machine it returns at once. */
export async function runArrivalV1(root:string,signal:AbortSignal,say:(line:Readonly<{en:string;de:string}>)=>void):Promise<void>{
 let machine:{originId?:string;storeRoot?:string}={};
 try{machine=JSON.parse(readFileSync(join(root,".cache","f","machine.json"),"utf8")) as typeof machine;}catch{}
 const{originId,storeRoot}=machine;
 if(!originId?.endsWith("-server")||!storeRoot)return;
 const logFile=join(root,"🗑️generated","arrival",`${originId}.jsonl`),beatFile=join(root,"🗑️generated","arrival",`${originId}.beat.json`),startedMs=Date.now();
 const ports=arrivalPortsV1(root,storeRoot,originId,row=>{mkdirSync(dirname(logFile),{recursive:true});appendFileSync(logFile,`${JSON.stringify(row)}\n`);}),state=arrivalStateV1(root,startedMs-ARRIVAL_POLICY_V1.lateMilliseconds);
 let passes=0,failed:string|null=null;
 while(!signal.aborted){
  const from=Date.now(),before:string|null=failed;
  try{await arrivalPassV1(ports,state,signal);failed=null;}catch(error){if(signal.aborted)break;failed=String((error as Error).message).slice(0,300);if(failed!==before)say(arrivalTextV1("failed",{reason:failed}));}
  const beat={version:1,pid:process.pid,startedMs,atMs:Date.now(),passes:++passes,passMs:Date.now()-from,mode:arrivalTakesV1(root)?"act":"observe",error:failed};
  try{mkdirSync(dirname(beatFile),{recursive:true});writeFileSync(`${beatFile}.tmp`,JSON.stringify(beat));renameSync(`${beatFile}.tmp`,beatFile);}catch{}
  if(passes===1)say(arrivalTextV1("firstPass",{milliseconds:String(beat.passMs),mode:beat.mode}));
  if(signal.aborted)break;
  await new Promise<void>(done=>{const end=():void=>{clearTimeout(timer);done();},timer=setTimeout(()=>{signal.removeEventListener("abort",end);done();},ARRIVAL_POLICY_V1.tickMilliseconds);signal.addEventListener("abort",end,{once:true});});
 }
}
