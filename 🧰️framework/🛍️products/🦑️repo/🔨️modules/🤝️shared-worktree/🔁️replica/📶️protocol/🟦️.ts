import {mkdir,readdir,readFile,rename,stat,writeFile} from "node:fs/promises";
import {join} from "node:path";

/** 📶️ The journal protocol this code reads: 1 is the event shape without `kind`, 2 reads `kind` on puts and deletes, 3 reads the republish marker `reassert` of a put. */
export const REPLICA_PROTOCOL_V1=3;

/** ⏳️ An origin whose attestation is older than this no longer holds the fleet back. */
export const PROTOCOL_LIVE_MILLISECONDS_V1=7*24*3600*1000;

/** ⏱️ How long a publisher trusts an answer of `fleetProtocolV1`. */
export const PROTOCOL_CACHE_MILLISECONDS_V1=30_000;

/** 🚦️ Whether publishers may write the closed `reassert` marker now: only when the whole live fleet advertises protocol 3. Warms the answer `fleetReadsReassertCachedV1` reads. */
export async function fleetReadsReassertV1(storeRoot:string,own:string,now:number=Date.now()):Promise<boolean>{
 return await answerV1(storeRoot,own,now)>=3;
}

/** 🚦️ The last answer of `fleetReadsReassertV1` or `fleetReadsKindV1` without waiting (false until one was asked): a holder re-asserts a head only while the whole fleet reads the marker, because an unmarked republish is held like any blind re-put and would start a round of holds. */
export function fleetReadsReassertCachedV1(storeRoot:string,own:string):boolean{
 return (answers.get(`${storeRoot}\0${own}`)?.protocol??0)>=3;
}

/** 📣️ Writes `origins/<origin>/protocol.json` (temporary name + rename, only when it differs) so that every publisher of the fleet learns what this reader parses; readers of older code ignore the file. */
export async function advertiseProtocolV1(storeRoot:string,originId:string):Promise<boolean>{
 const directory=join(storeRoot,"v1","origins",originId),target=join(directory,"protocol.json"),body=JSON.stringify({version:1,protocol:REPLICA_PROTOCOL_V1});
 if(await readFile(target,"utf8").catch(()=>"")===body)return false;
 await mkdir(directory,{recursive:true});
 const temporary=`${target}.${process.pid}.tmp`;
 await writeFile(temporary,body);await rename(temporary,target);return true;
}

/** 🔎️ The lowest protocol that every live origin advertises: an origin without `protocol.json` reads protocol 1; origins without a recent attestation are retired and ignored; `own` is this reader. */
export async function fleetProtocolV1(storeRoot:string,own:string,now:number=Date.now()):Promise<number>{
 const base=join(storeRoot,"v1","origins");let lowest=REPLICA_PROTOCOL_V1;
 const origins=(await readdir(base).catch(()=>[] as string[])).filter(origin=>origin!==own&&!origin.startsWith("."));
 const advertised=await Promise.all(origins.map(async origin=>{
  const seen=await stat(join(base,origin,"attest.json")).then(info=>info.mtimeMs,()=>undefined);
  if(seen===undefined||now-seen>PROTOCOL_LIVE_MILLISECONDS_V1)return undefined;
  const value=await readFile(join(base,origin,"protocol.json"),"utf8").then(text=>(JSON.parse(text) as {protocol?:unknown}).protocol,()=>undefined);
  return typeof value==="number"&&Number.isInteger(value)&&value>=1?value:1;
 }));
 for(const value of advertised)if(value!==undefined)lowest=Math.min(lowest,value);
 return lowest;
}

const answers=new Map<string,{readonly at:number;readonly protocol:number}>();
const renewals=new Map<string,Promise<void>>();

/** 🔁️ The cached fleet protocol of `own`: a fresh answer at once, a stale one at once while exactly one background read renews it, and only the very first question waits for the store. */
async function answerV1(storeRoot:string,own:string,now:number):Promise<number>{
 const key=`${storeRoot}\0${own}`,held=answers.get(key);
 const renew=async():Promise<number>=>{
  await advertiseProtocolV1(storeRoot,own).catch(()=>false);
  const protocol=await fleetProtocolV1(storeRoot,own,now).catch(()=>1);
  answers.set(key,{at:now,protocol});return protocol;
 };
 if(held===undefined)return renew();
 if(now-held.at>=PROTOCOL_CACHE_MILLISECONDS_V1&&!renewals.has(key))renewals.set(key,renew().then(()=>undefined,()=>undefined).finally(()=>renewals.delete(key)));
 return held.protocol;
}

/** 🚦️ Whether publishers may write the closed `kind` field now: only when the whole live fleet advertises protocol 2, so no old reader meets an event it must refuse. Cached for `PROTOCOL_CACHE_MILLISECONDS_V1`; a stale answer is returned at once while one background read renews it. */
export async function fleetReadsKindV1(storeRoot:string,own:string,now:number=Date.now()):Promise<boolean>{
 return await answerV1(storeRoot,own,now)>=2;
}
