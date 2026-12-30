import {createHash,randomBytes} from "node:crypto";
import {existsSync,mkdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {landLiveTextV1} from "../📖️live-read/🟦️.ts";
import {join} from "node:path";
import journalPolicy from "../../📜️change-journal/🔣️.json" with {type:"json"};
import {storeGateV1} from "../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import type {LandPolicyV1} from "../🟦️.ts";
import type {LandSnapshotV1} from "../🔁️recheck/🟦️.ts";
import {landTextV1,refuseLandV1,type LandLanguageV1} from "../📖️texts/🟦️.ts";

/** ✋️ A landing whose gates passed and that waits for its release: who it is, the process that holds it and until when. */
export type LandHeldV1=Readonly<{version:1;id:string;nonce:string;pid:number;sinceMs:number;untilMs:number}>;
/** 🚶️ What a held landing does next. */
export type LandHoldStepV1="apply"|"wait"|"expired";

/** ⏱️ A release counts only for the nonce of this hold and before its deadline.
 * @see ./🧪️tests/🔣️.json */
export const landHoldStepV1=(input:Readonly<{nonce:string;released:string|undefined;nowMs:number;untilMs:number}>):LandHoldStepV1=>input.nowMs>=input.untilMs?"expired":input.released===input.nonce?"apply":"wait";

/** 🙈️ Whether the change journal cannot vouch for the time a landing was held, so every gate has to run again: there is none, its store does not answer, it knew no origin, or a segment the recorded cursor stands in is gone (changes may have been pruned with it).
 * @see ./🧪️tests/🔣️.json */
export function landHoldBlindV1(journal:LandSnapshotV1["journal"],open:(store:string)=>boolean=store=>storeGateV1.open(store),exists:(file:string)=>boolean=existsSync):boolean{
 if(journal===undefined||!open(journal.store))return true;
 const rows=Object.entries(journal.cursor);
 return rows.length===0||rows.some(([origin,position])=>!exists(join(journal.store,...journalPolicy.store.directory,origin,journalPolicy.journal.segmentsDirectory,String(position.segment).padStart(12,"0")+journalPolicy.journal.extension)));
}

const nameOf=(id:string):string=>/^[A-Za-z0-9._-]{1,64}$/u.test(id)?id:createHash("sha256").update(id).digest("hex").slice(0,32);
const markerOf=(directory:string,id:string):string=>join(directory,"held",nameOf(id)+".json");
const releaseOf=(directory:string,id:string):string=>join(directory,"held",nameOf(id)+".release");
const readText=(file:string):string|undefined=>{try{return landLiveTextV1(file);}catch{return undefined;}};
const writeAtomic=(file:string,text:string):void=>{const temporary=file+"."+process.pid+".tmp";writeFileSync(temporary,text);renameSync(temporary,file);};
const alive=(pid:number):boolean=>{try{process.kill(pid,0);return true;}catch(error){return (error as NodeJS.ErrnoException).code==="EPERM";}};

/** 📖️ The live hold of an id: recorded, before its deadline and its process still there. */
export function landHeldV1(directory:string,id:string,nowMs:number):LandHeldV1|undefined{
 try{
  const held=JSON.parse(readText(markerOf(directory,id))!) as LandHeldV1;
  return held.id===id&&nowMs<held.untilMs&&alive(held.pid)?held:undefined;
 }catch{return undefined;}
}

/** 📤️ Releases the live hold of an id; the process that holds it applies. Refused when none waits. */
export function landReleaseV1(directory:string,id:string,nowMs:number):void{
 const held=landHeldV1(directory,id,nowMs);
 if(held===undefined)throw refuseLandV1("missing","hold.none",{id});
 writeAtomic(releaseOf(directory,id),held.nonce);
}

/** ✋️ Waits, holding no landing lock, until the landing is released (`true`) or the declared maximum passed (`false`); says how to release and how long it still waits, and ends at once when cancelled. One hold per id. */
export async function landHoldAwaitV1(input:Readonly<{directory:string;id:string;rule:LandPolicyV1["hold"];language:LandLanguageV1;now:()=>number;sleep:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;signal?:AbortSignal;notice:(line:string)=>void}>):Promise<boolean>{
 const {directory,id,rule,language,now,signal,notice}=input,since=now(),until=since+rule.maximumMinutes*60000,nonce=randomBytes(16).toString("hex");
 if(landHeldV1(directory,id,since)!==undefined)throw refuseLandV1("refused","hold.taken",{id});
 mkdirSync(join(directory,"held"),{recursive:true});
 rmSync(releaseOf(directory,id),{force:true});
 writeAtomic(markerOf(directory,id),JSON.stringify({version:1,id,nonce,pid:process.pid,sinceMs:since,untilMs:until} satisfies LandHeldV1));
 let said=-Infinity;
 try{
  for(;;){
   if(signal?.aborted)throw refuseLandV1("cancelled","cancelled");
   const at=now(),step=landHoldStepV1({nonce,released:readText(releaseOf(directory,id)),nowMs:at,untilMs:until});
   if(step!=="wait"){if(step==="expired")notice(landTextV1(language,"hold.expired",{id,minutes:rule.maximumMinutes}));return step==="apply";}
   if(at-said>=rule.noticeMinutes*60000){said=at;notice(landTextV1(language,"hold.waiting",{id,minutes:Math.ceil((until-at)/60000)}));}
   try{await input.sleep(rule.pollMilliseconds,signal);}catch(error){if(!signal?.aborted)throw error;}
  }
 }finally{rmSync(markerOf(directory,id),{force:true});rmSync(releaseOf(directory,id),{force:true});}
}
