import{createHash}from"node:crypto";
import{readFileSync,readdirSync}from"node:fs";
import{join}from"node:path";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 📐️ The numbers of the fleet single-flight of a readiness stage: which stages it covers, which peer states may build, how fresh a peer record is and how long a machine waits at most.
 * @see ./🧬️schema/🔣️.json */
export const READY_HERD_POLICY_V1=schema.definitions.Policy.const;
const P=READY_HERD_POLICY_V1;

/** 👥️ What one peer says about itself in its `ready.json`. */
export type ReadyHerdPeerV1=Readonly<{origin:string;digest:string;state:string;ready:boolean;stage:string|null;refusal:string|null;updatedMs:number}>;

/** 🚥️ Whether this machine starts the stage (`go`) or waits for the machine that builds it (`wait`), why, and who builds. */
export type ReadyHerdVerdictV1=Readonly<{action:"go"|"wait";reason:"not-herded"|"patience"|"published"|"building"|"leader"|"follower";builder:string|null}>;

/** 🎲️ The rank of a machine for one digest: a hash prefix, so the leader differs per digest and no machine is always first. The lowest rank leads. */
export const readyHerdRankV1=(digest:string,origin:string,policy:typeof P=P):number=>parseInt(createHash("sha256").update(`${digest}\n${origin}`).digest("hex").slice(0,policy.rankHexDigits),16);

/** 🦬️ The fleet builds a new key once: of the workers that want the same stage of the same digest, one builds (the one already running, else the lowest rank) and the others wait until it is ready, then restore its published units from the fleet cache; a failed or silent builder drops out of the candidates, so the next rank takes over, and no machine waits longer than `patienceMilliseconds`. A pure function.
 * @see ./🧪️tests/🐍️.py */
export function readyHerdV1(input:Readonly<{stage:string;digest:string;origin:string;peers:readonly ReadyHerdPeerV1[];nowMs:number;waitedMilliseconds:number}>,policy:typeof P=P):ReadyHerdVerdictV1{
 const verdict=(action:"go"|"wait",reason:ReadyHerdVerdictV1["reason"],builder:string|null=null):ReadyHerdVerdictV1=>Object.freeze({action,reason,builder});
 if(!policy.stages.includes(input.stage))return verdict("go","not-herded");
 if(input.waitedMilliseconds>=policy.patienceMilliseconds)return verdict("go","patience");
 const live=input.peers.filter(peer=>peer.origin!==input.origin&&peer.digest===input.digest&&input.nowMs-peer.updatedMs<=policy.freshMilliseconds);
 if(live.some(peer=>peer.ready))return verdict("go","published");
 const order=(a:string,b:string):number=>readyHerdRankV1(input.digest,a,policy)-readyHerdRankV1(input.digest,b,policy)||(a<b?-1:a>b?1:0);
 const building=live.filter(peer=>peer.state==="running"&&peer.stage===input.stage).map(peer=>peer.origin).sort(order);
 if(building.length>0)return verdict("wait","building",building[0]!);
 const candidates=[input.origin,...live.filter(peer=>peer.stage===input.stage&&policy.candidateStates.includes(peer.state)&&(peer.refusal===null||peer.refusal==="fleet-building")).map(peer=>peer.origin)].sort(order);
 return candidates[0]===input.origin?verdict("go","leader",input.origin):verdict("wait","follower",candidates[0]!);
}

/** 📖️ The peers of the fleet store (`<store>/v1/origins/<origin>/ready.json`); a missing store, an unreadable or malformed record is no peer. */
export function readReadyHerdPeersV1(store:string|undefined,statusName:string="ready.json"):readonly ReadyHerdPeerV1[]{
 if(store===undefined||store==="")return[];
 const root=join(store,"v1","origins"),rows:ReadyHerdPeerV1[]=[];
 let names:string[];
 try{names=readdirSync(root);}catch{return[];}
 for(const name of names.sort()){
  try{
   const value=JSON.parse(readFileSync(join(root,name,statusName),"utf8")) as Record<string,unknown>;
   if(typeof value.digest!=="string"||typeof value.state!=="string"||typeof value.updatedMs!=="number")continue;
   const refusal=value.refusal as {code?:unknown}|null|undefined;
   rows.push({origin:typeof value.origin==="string"?value.origin:name,digest:value.digest,state:value.state,ready:value.ready===true,stage:typeof value.stage==="string"?value.stage:null,refusal:typeof refusal?.code==="string"?refusal.code:null,updatedMs:value.updatedMs});
  }catch{}
 }
 return rows;
}
