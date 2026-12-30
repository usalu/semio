import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {fleetCredentialStampV1,fleetRegistrationPathV1,readFleetMachineV1} from "../🪪️identity/🟦️.ts";
import {readStoreFilesV1} from "./🪞️store-read/🟦️.ts";

/** 🚧️ Why a remote cache refused this machine, the closed list of `🧬️schema/🔣️.json` (`RefusalCause`): `retired` (the group store marks this origin as retired, so the server accepts nothing but cache reads of it), `credential` (the registration of this machine in the group store is missing or older than its own, so the server cannot know its key) or `unknown` (the signature is valid as far as this machine can tell). */
export type CacheRefusalCauseV1="retired"|"credential"|"unknown"|"unreachable";

/** 🚧️ What a refusal opens, under the key of {@link cacheRefusalKeyV1} or {@link cacheOutageKeyV1}: when the hold ends, how many rounds of refusals in a row opened it, the credential it was seen with and, while a probe of an unreachable server is out, when it was let through.
 * @see ./🧬️schema/🔣️.json */
export type CacheRefusalHoldV1=Readonly<{attempts:number;sinceMs:number;untilMs:number;cause:CacheRefusalCauseV1;stamp:string;probeMs?:number}>;
export type CacheRequestClassV1="read"|"write";
export type CacheRefusalPolicyV1=Readonly<{holdBaseMilliseconds:number;holdMaximumMilliseconds:number;holdFactor:number;observeMilliseconds:number}>;

/** ⏳️ How long the n-th round of refusals in a row holds requests back: the base times the factor to the power n-1, never above the maximum. */
export const cacheRefusalHoldMillisecondsV1=(attempts:number,policy:CacheRefusalPolicyV1):number=>Math.min(policy.holdMaximumMilliseconds,Math.floor(policy.holdBaseMilliseconds*policy.holdFactor**Math.max(0,attempts-1)));

/** 🧭️ Which kind of request a method is. */
export const cacheRequestClassV1=(method:string):CacheRequestClassV1=>method==="GET"||method==="HEAD"?"read":"write";

/** 🔑️ What a refused credential holds back: the requests of one kind to one server. The roles of reads and writes differ, so a refused write never holds back reads; the cache and the scheduler are different servers with their own keys, so what one refuses is still asked of the other.
 * @see ./../🧪️tests/🔑️hold-keys/🐍️.py */
export const cacheRefusalKeyV1=(method:string,url:string):string=>`${cacheRequestClassV1(method.toUpperCase())}:${new URL(url).origin}`;

/** 📵️ What an unreachable server holds back: every request to it, of any kind. */
export const cacheOutageKeyV1=(url:string):string=>`unreachable:${new URL(url).origin}`;

type StoreFactsV1=Readonly<{retired:boolean;wallMs:number;published:number}>;

const parsed=(text:string|null):{retired?:unknown;wallMs?:unknown;sequence?:unknown}=>{try{return text===null?{}:JSON.parse(text) as Record<string,unknown>;}catch{return {};}};
const sequenceOf=(value:{sequence?:unknown}):number=>typeof value.sequence==="number"?value.sequence:0;
const localSequenceOf=(root:string):number=>{try{return sequenceOf(parsed(readFileSync(join(machinePathV1(root,".cache","f","identity"),"registration.json"),"utf8")));}catch{return 0;}};

/** 🗃️ What the group store says about this machine, `undefined` while the store does not answer. */
function storeFactsOf(root:string):StoreFactsV1|undefined{
 const machine=readFleetMachineV1(root);if(machine===undefined||machine.storeRoot===undefined)return {retired:false,wallMs:0,published:0};
 const texts=readStoreFilesV1(root,[join(machine.storeRoot,"v1","origins",machine.originId,"retired.json"),fleetRegistrationPathV1(machine.storeRoot,machine.originId)]);
 if(texts===undefined)return undefined;
 const retired=parsed(texts[0]!);
 return {retired:retired.retired===true,wallMs:typeof retired.wallMs==="number"?retired.wallMs:0,published:sequenceOf(parsed(texts[1]!))};
}

/** 🪪️ Names the credential of this machine as the server would see it: the stamp of its read key, the sequence of its own registration and of the one the group store holds, and whether the store retires it. A hold ends the moment any of these changes. An operator token enters as a short hash, never itself. What the store does not answer is `?`, which never counts as a change. */
export const cacheRefusalStampV1=(root:string,token?:string):string=>{const facts=storeFactsOf(root);return `${fleetCredentialStampV1(root)}|${localSequenceOf(root)}|${facts===undefined?"?":facts.published}|${facts===undefined?"?":facts.retired?facts.wallMs:0}|${token===undefined?"":createHash("sha256").update(token).digest("hex").slice(0,16)}`;};

/** 🟰️ Whether two stamps name the same credential: a part either of them could not read is not a change. */
export const cacheRefusalStampSameV1=(left:string,right:string):boolean=>{const other=right.split("|"),parts=left.split("|");return parts.length===other.length&&parts.every((part,index)=>part===other[index]||part==="?"||other[index]==="?");};

/** 🔎️ Names why this machine is refused, from what the group store says about it alone (nothing is sent). */
export function classifyCacheRefusalV1(root:string):CacheRefusalCauseV1{
 const facts=storeFactsOf(root);if(facts===undefined)return "unknown";
 if(facts.retired)return "retired";
 const local=localSequenceOf(root);return local===0||facts.published<local?"credential":"unknown";
}

export const cacheRefusalPathV1=(root:string):string=>machinePathV1(root,".cache","f","remote-cache-client","refusal.json");

/** 🚧️ The holds of this machine, shared by every process of it through one small file: a refusal opens a bounded back-off for its kind of request to that server, a request that arrives during the hold is answered without being sent, a hold ends early when the credential changes, and one answer that is not a refusal clears it. The back-off grows by rounds, not by requests: only a refusal of a request sent after the hold ended (for an unreachable server: after its probe was let through) makes it longer. `held` is the question of a request about to be sent and lets one through as the probe of an ended outage; `peek` only looks.
 * @see ./../🧪️tests/🔁️hold-rounds/🐍️.py */
export interface CacheRefusalHoldsV1{
 held(key:string):CacheRefusalHoldV1|undefined;
 peek(key:string):CacheRefusalHoldV1|undefined;
 stamp():string;
 refuse(key:string,stamp:string,cause:CacheRefusalCauseV1,sentMs?:number):CacheRefusalHoldV1;
 clear(key:string):void;
}

export function createCacheRefusalHoldsV1(options:Readonly<{root:string;policy:CacheRefusalPolicyV1;token?:string;now?:()=>number}>):CacheRefusalHoldsV1{
 const clock=options.now??Date.now,path=cacheRefusalPathV1(options.root);
 let seen:{at:number;rows:Record<string,CacheRefusalHoldV1>}|undefined,named:{at:number;stamp:string}|undefined;
 const stamp=():string=>{const now=clock();if(named===undefined||now-named.at>=options.policy.observeMilliseconds||named.at>now)named={at:now,stamp:cacheRefusalStampV1(options.root,options.token)};return named.stamp;};
 const load=(fresh=false):Record<string,CacheRefusalHoldV1>=>{
  const now=clock();if(!fresh&&seen!==undefined&&now-seen.at<options.policy.observeMilliseconds&&seen.at<=now)return seen.rows;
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
   const row=load()[kind];if(row===undefined)return undefined;
   if(clock()>=row.untilMs){
    if(row.cause!=="unreachable")return undefined;
    const rows=load(true),current=rows[kind],now=clock();if(current===undefined)return undefined;if(now<current.untilMs)return current;
    save({...rows,[kind]:{...current,probeMs:now,untilMs:now+cacheRefusalHoldMillisecondsV1(current.attempts,options.policy)}});
    return undefined;
   }
   if(row.cause!=="unreachable"&&!cacheRefusalStampSameV1(row.stamp,stamp())){const rows={...load()};delete rows[kind];save(rows);return undefined;}
   return row;
  },
  peek:kind=>{const row=load()[kind];return row!==undefined&&clock()<row.untilMs&&(row.cause==="unreachable"||cacheRefusalStampSameV1(row.stamp,stamp()))?row:undefined;},
  refuse:(kind,stamp,cause,sentMs)=>{
   const rows={...load(true)},before=rows[kind],now=clock(),same=before!==undefined&&(cause==="unreachable"||cacheRefusalStampSameV1(before.stamp,stamp));
   if(same&&(sentMs??now)<(before.probeMs??before.untilMs))return before;
   const attempts=same?before.attempts+1:1;
   const row:CacheRefusalHoldV1={attempts,sinceMs:same?before.sinceMs:now,untilMs:now+cacheRefusalHoldMillisecondsV1(attempts,options.policy),cause,stamp};
   rows[kind]=row;named={at:now,stamp};save(rows);return row;
  },
  clear:kind=>{if(load()[kind]===undefined)return;const rows={...load(true)};if(rows[kind]===undefined)return;delete rows[kind];save(rows);},
 });
}

/** 🚫️ The answer of a request that was held back instead of sent: a 401 that names itself (`x-semio-refusal: held`), its cause and when to ask again, so a client treats it like the refusal that opened the hold. It is not counted as a refusal of the server. */
export const heldCacheRefusalResponseV1=(hold:CacheRefusalHoldV1,now:number=Date.now()):Response=>new Response(hold.cause==="unreachable"?"Held back after an unreachable cache\n":"Held back after a refused credential\n",{status:hold.cause==="unreachable"?503:401,headers:{"content-type":"text/plain","x-semio-refusal":"held","x-semio-refusal-cause":hold.cause,"retry-after":String(Math.max(1,Math.ceil((hold.untilMs-now)/1000)))}});

/** 🚪️ The refusal of a write while the volume of the host store is not mounted: a 503 whose `x-semio-refusal` header says `volume-healing` and whose `retry-after` says when the volume is back; a client waits that long (at most `maximumWaitMilliseconds`) and asks again up to `maximumRetries` times, like it does for a held refusal, and counts the request as refused only when the last answer refuses too. */
export const CACHE_VOLUME_HEALING_V1=Object.freeze({header:"x-semio-refusal",value:"volume-healing",maximumRetries:4,maximumWaitMilliseconds:5000});

/** 🚪️ How long to wait before asking again after a volume-healing refusal, or `undefined` when the answer is no such refusal. */
export function cacheVolumeHealingWaitV1(response:Pick<Response,"status"|"headers">):number|undefined{
 if(response.status!==503||response.headers.get(CACHE_VOLUME_HEALING_V1.header)!==CACHE_VOLUME_HEALING_V1.value)return undefined;
 const seconds=Number(response.headers.get("retry-after"));
 return Math.min(CACHE_VOLUME_HEALING_V1.maximumWaitMilliseconds,Math.max(0,Number.isFinite(seconds)?Math.ceil(seconds*1000):0));
}
