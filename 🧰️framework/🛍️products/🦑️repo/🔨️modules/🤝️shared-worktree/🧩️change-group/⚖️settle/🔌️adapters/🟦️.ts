/** 🔌️ The settling pass on the hub: its ledger of verdicts, the agent mesh for notices and the loop.
 * @see ../🗄️pass/🟦️.ts */
import {appendFileSync,existsSync,mkdirSync,readFileSync,writeFileSync,renameSync} from "node:fs";
import {homedir} from "node:os";
import {dirname,join} from "node:path";
import {Blockers,type ReportRequest} from "../../../../🚧️blockers/🟦️.ts";
import {agentMeshPortsV1,sendKeyedAgentMessageV1} from "../../../../📮️agent-mesh/🛰️service/🟦️.ts";
import {SETTLE_POLICY_V1} from "../🟦️.ts";
import {typescriptFactsV1} from "../../../🧩️missing-half/🔌️adapters/🟦️.ts";
import {settleDefinitionsV1} from "../🔬️parser/🟦️.ts";
import {settleStateV1,settleTakesV1,settleTurnV1,type SettlePortsV1} from "../🗄️pass/🟦️.ts";

/** 📮️ The blocker report of a held save that a person has to decide. */
export const settleReportV1=(path:string,en:string,de:string):ReportRequest=>({agent:"settle",summary:`Held save needs a decision: ${path} / Zurückgehaltene Speicherung braucht eine Entscheidung: ${path}`.slice(0,300),detail:`${en} / ${de}`,category:"replica",severity:"blocking",area:SETTLE_POLICY_V1.switchPath.split("/").slice(0,-2).join("/")+"/",suggestion:{summary:"Merge the kept versions by hand and land the result before the due time / Die aufgehobenen Fassungen von Hand zusammenführen und vor der Frist landen",kind:"process",scope:"fleet"},evidence:[path]});

/** 💓️ The sign of life of the pass, written after each one, so that a quiet pass and a dead one can be told apart. */
export type SettleBeatV1=Readonly<{version:1;pid:number;startedMs:number;atMs:number;passes:number;passMs:number;mode:"observe"|"settle";error:string|null}>;

/** ♾️ Runs a pass every `tickMilliseconds` on the hub (an origin that ends in `-server`) until the signal aborts; on every other machine it returns at once. */
export async function runSettleV1(root:string,signal:AbortSignal,say:(line:Readonly<{en:string;de:string}>)=>void):Promise<void>{
 let machine:{originId?:string;storeRoot?:string}={};
 try{machine=JSON.parse(readFileSync(join(root,".cache","f","machine.json"),"utf8")) as typeof machine;}catch{}
 const{originId,storeRoot}=machine;
 if(!originId?.endsWith("-server")||!storeRoot)return;
 const logFile=join(root,"🗑️generated","settle",`${originId}.jsonl`),state=settleStateV1(root);
 const ports:SettlePortsV1={root,store:storeRoot,definitions:settleDefinitionsV1,facts:typescriptFactsV1,take:()=>settleTakesV1(root),now:Date.now,
  log:row=>{mkdirSync(dirname(logFile),{recursive:true});appendFileSync(logFile,`${JSON.stringify(row)}\n`);},
  second:(clock,files)=>{const target=join(homedir(),...SETTLE_POLICY_V1.secondFolder.split("/"),clock);mkdirSync(target,{recursive:true});for(const[name,content]of Object.entries(files))if(!existsSync(join(target,name)))writeFileSync(join(target,name),content);return target;},
  report:async(path,en,de)=>{try{new Blockers(root,originId).report(settleReportV1(path,en,de));return true;}catch{return false;}},
  notify:async(to,key,en,de)=>(await sendKeyedAgentMessageV1(agentMeshPortsV1(root,storeRoot,originId),{to,key,en,de,session:null})).state};
 const beatFile=join(root,"🗑️generated","settle",`${originId}.beat.json`),startedMs=Date.now();
 let passes=0,failed:string|null=null;
 while(!signal.aborted){
  const from=Date.now(),before:string|null=failed;
  try{await settleTurnV1(ports,state,signal);failed=null;}catch(error){if(signal.aborted)break;failed=String((error as Error).message).slice(0,300);if(failed!==before)say({en:`a pass could not run: ${failed}`,de:`ein Durchlauf konnte nicht laufen: ${failed}`});}
  const mode=settleTakesV1(root)?"settle":"observe",beat:SettleBeatV1={version:1,pid:process.pid,startedMs,atMs:Date.now(),passes:++passes,passMs:Date.now()-from,mode,error:failed};
  try{mkdirSync(dirname(beatFile),{recursive:true});writeFileSync(`${beatFile}.tmp`,JSON.stringify(beat));renameSync(`${beatFile}.tmp`,beatFile);}catch{}
  if(passes===1)say({en:`first pass done in ${beat.passMs} ms, mode ${mode}`,de:`erster Durchlauf in ${beat.passMs} ms fertig, Modus ${mode}`});
  if(signal.aborted)break;
  await new Promise<void>(done=>{const end=():void=>{clearTimeout(timer);done();},timer=setTimeout(()=>{signal.removeEventListener("abort",end);done();},SETTLE_POLICY_V1.tickMilliseconds);signal.addEventListener("abort",end,{once:true});});
 }
}
