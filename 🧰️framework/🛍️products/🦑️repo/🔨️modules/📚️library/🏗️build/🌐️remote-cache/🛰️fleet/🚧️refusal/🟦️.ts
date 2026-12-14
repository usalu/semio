import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {fleetCredentialStampV1,fleetRegistrationPathV1,readFleetMachineV1} from "../🪪️identity/🟦️.ts";

/** 🚧️ Why a remote cache refused this machine, the closed list of `🧬️schema/🔣️.json` (`RefusalCause`): `retired` (the group store marks this origin as retired, so the server accepts nothing but cache reads of it), `credential` (the registration of this machine in the group store is missing or older than its own, so the server cannot know its key) or `unknown` (the signature is valid as far as this machine can tell). */
export type CacheRefusalCauseV1="retired"|"credential"|"unknown";

/** 🚧️ What a refusal opens: the kind of request it concerned (the roles of reads and writes differ, so a refused write never holds back reads), when the hold ends, how many refusals in a row opened it and the credential it was seen with. */
export type CacheRefusalHoldV1=Readonly<{attempts:number;sinceMs:number;untilMs:number;cause:CacheRefusalCauseV1;stamp:string}>;
export type CacheRequestClassV1="read"|"write";
export type CacheRefusalPolicyV1=Readonly<{holdBaseMilliseconds:number;holdMaximumMilliseconds:number;holdFactor:number;observeMilliseconds:number}>;

/** ⏳️ How long the n-th refusal in a row holds requests back: the base times the factor to the power n-1, never above the maximum. */
export const cacheRefusalHoldMillisecondsV1=(attempts:number,policy:CacheRefusalPolicyV1):number=>Math.min(policy.holdMaximumMilliseconds,Math.floor(policy.holdBaseMilliseconds*policy.holdFactor**Math.max(0,attempts-1)));

/** 🧭️ Which kind of request a method is. */
export const cacheRequestClassV1=(method:string):CacheRequestClassV1=>method==="GET"||method==="HEAD"?"read":"write";

const retirementOf=(root:string):Readonly<{retired:boolean;wallMs:number}>=>{
 const machine=readFleetMachineV1(root);if(machine===undefined||machine.storeRoot===undefined)return {retired:false,wallMs:0};
 try{const value=JSON.parse(readFileSync(join(machine.storeRoot,"v1","origins",machine.originId,"retired.json"),"utf8")) as {retired?:unknown;wallMs?:unknown};return {retired:value.retired===true,wallMs:typeof value.wallMs==="number"?value.wallMs:0};}catch{return {retired:false,wallMs:0};}
};
const sequenceOf=(path:string):number=>{try{const value=(JSON.parse(readFileSync(path,"utf8")) as {sequence?:unknown}).sequence;return typeof value==="number"?value:0;}catch{return 0;}};
const localSequenceOf=(root:string):number=>sequenceOf(join(machinePathV1(root,".cache","f","identity"),"registration.json"));
const publishedSequenceOf=(root:string):number=>{const machine=readFleetMachineV1(root);return machine===undefined||machine.storeRoot===undefined?0:sequenceOf(fleetRegistrationPathV1(machine.storeRoot,machine.originId));};

/** 🪪️ Names the credential of this machine as the server would see it: the stamp of its read key, the sequence of its own registration and of the one the group store holds, and whether the store retires it. A hold ends the moment any of these changes. An operator token enters as a short hash, never as itself. */
export const cacheRefusalStampV1=(root:string,token?:string):string=>{const retired=retirementOf(root);return `${fleetCredentialStampV1(root)}|${localSequenceOf(root)}|${publishedSequenceOf(root)}|${retired.retired?retired.wallMs:0}|${token===undefined?"":createHash("sha256").update(token).digest("hex").slice(0,12)}`;};

/** 🔎️ Names why this machine is refused, from what the group store says about it alone (nothing is sent). */
export function classifyCacheRefusalV1(root:string):CacheRefusalCauseV1{
 if(retirementOf(root).retired)return "retired";
 const local=localSequenceOf(root);return local===0||publishedSequenceOf(root)<local?"credential":"unknown";
}

export const cacheRefusalPathV1=(root:string):string=>machinePathV1(root,".cache","f","remote-cache-client","refusal.json");

/** 🚧️ The holds of this machine, shared by every process of it through one small file: a refusal opens a bounded back-off for its kind of request, a request that arrives during the hold is answered without being sent, a hold ends early when the credential changes, and one answer that is not a refusal clears it. */
export interface CacheRefusalHoldsV1{
 held(kind:CacheRequestClassV1):CacheRefusalHoldV1|undefined;
 stamp():string;
 refuse(kind:CacheRequestClassV1,stamp:string,cause:CacheRefusalCauseV1):CacheRefusalHoldV1;
 clear(kind:CacheRequestClassV1):void;
}

export function createCacheRefusalHoldsV1(options:Readonly<{root:string;policy:CacheRefusalPolicyV1;token?:string;now?:()=>number}>):CacheRefusalHoldsV1{
 const clock=options.now??Date.now,path=cacheRefusalPathV1(options.root);
 let seen:{at:number;rows:Record<string,CacheRefusalHoldV1>}|undefined,named:{at:number;stamp:string}|undefined;
 const stamp=():string=>{const now=clock();if(named===undefined||now-named.at>=options.policy.observeMilliseconds||named.at>now)named={at:now,stamp:cacheRefusalStampV1(options.root,options.token)};return named.stamp;};
 const load=():Record<string,CacheRefusalHoldV1>=>{
  const now=clock();if(seen!==undefined&&now-seen.at<options.policy.observeMilliseconds&&seen.at<=now)return seen.rows;
  let rows:Record<string,CacheRefusalHoldV1>={};
  try{const value=JSON.parse(readFileSync(path,"utf8")) as {version?:unknown;holds?:unknown};if(value.version===1&&typeof value.holds==="object"&&value.holds!==null)rows=value.holds as Record<string,CacheRefusalHoldV1>;}catch{}
  seen={at:now,rows};return rows;
 };
 const save=(rows:Record<string,CacheRefusalHoldV1>):void=>{
  seen={at:clock(),rows};
  try{
   mkdirSync(dirname(path),{recursive:true});
   if(Object.keys(rows).length===0){rmSync(path,{force:true});return;}
   const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,JSON.stringify({version:1,holds:rows})+"\n",{mode:0o600});renameSync(temporary,path);
  }catch{}
 };
 return Object.freeze<CacheRefusalHoldsV1>({
  stamp,
  held:kind=>{
   const row=load()[kind];if(row===undefined||clock()>=row.untilMs)return undefined;
   if(row.stamp!==stamp()){const rows={...load()};delete rows[kind];save(rows);return undefined;}
   return row;
  },
  refuse:(kind,stamp,cause)=>{
   const rows={...load()},before=rows[kind],now=clock(),attempts=before!==undefined&&before.stamp===stamp?before.attempts+1:1;
   const row:CacheRefusalHoldV1={attempts,sinceMs:before!==undefined&&before.stamp===stamp?before.sinceMs:now,untilMs:now+cacheRefusalHoldMillisecondsV1(attempts,options.policy),cause,stamp};
   rows[kind]=row;named={at:now,stamp};save(rows);return row;
  },
  clear:kind=>{if(load()[kind]===undefined)return;const rows={...load()};if(rows[kind]===undefined)return;delete rows[kind];save(rows);},
 });
}

/** 🚫️ The answer of a request that was held back instead of sent: a 401 that names itself (`x-semio-refusal: held`), its cause and when to ask again, so a client treats it like the refusal that opened the hold. It is not counted as a refusal of the server. */
export const heldCacheRefusalResponseV1=(hold:CacheRefusalHoldV1,now:number=Date.now()):Response=>new Response("Held back after a refused credential\n",{status:401,headers:{"content-type":"text/plain","x-semio-refusal":"held","x-semio-refusal-cause":hold.cause,"retry-after":String(Math.max(1,Math.ceil((hold.untilMs-now)/1000)))}});
