import {readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";

/** 🛌️ The numbers of the replica wait of a sidecar launcher: how fresh an attestation must be to count, how long the launcher waits between two tries while the replica applies its backlog, and the record it leaves in the store. */
export type SidecarCatchUpPolicyV1=Readonly<{freshMilliseconds:number;pollMilliseconds:number;file:string}>;
/** 🛌️ The committed numbers: an attestation of the last two minutes, a try every 30 s (a role that cannot load its modules from a torn checkout fails within a second, so a try costs nothing), the record `sidecar-catching-up-<role>.json` of the origin. */
export const SIDECAR_CATCH_UP_POLICY_V1:SidecarCatchUpPolicyV1=Object.freeze({freshMilliseconds:120_000,pollMilliseconds:30_000,file:"sidecar-catching-up"});
/** 🛌️ What a launcher knows when it waits for the replica: the events the replica still has to apply and the pause before the next try. */
export type SidecarCatchUpV1=Readonly<{code:"replica-catching-up";events:number;waitMilliseconds:number}>;
/** 🛌️ The record of the roles that wait for the replica, as `repo fleet status` reads it: typed (`code`), with the events left, since when the role waits and the text in both languages. */
export type SidecarCatchUpPublicationV1=Readonly<{version:1;atMs:number;roles:readonly Readonly<{role:string;code:"replica-catching-up";events:number;sinceMs:number;en:string;de:string}>[]}>;

const TORN=/Cannot find (?:module|package)|Export named .+ not found|is not defined|Unexpected end of (?:JSON|file)|undefined \(reading|ENOENT: no such file/iu;

/** 🧩️ Whether the message a child left when it ended is what a checkout leaves that the replica is still applying (a module that is not there yet, an export of a half-written file); an empty message counts, since a failed static import ends the child before it can write one. */
export const sidecarTornRefusalV1=(refusal:string):boolean=>refusal.trim()===""||TORN.test(refusal);

/** 🔁️ The events that change the checkout (`queue.checkout`, none below `.git/`) which the replica of this machine has queued and not applied, read from its attestation text: `null` when there is none, it is unreadable or older than `freshMilliseconds`, or the queue is empty. The `sync` flag is not read: a replica whose full record is refused attests `sync` false whatever its state. */
export function sidecarReplicaBacklogV1(attestation:string|undefined,nowMs:number,policy:SidecarCatchUpPolicyV1=SIDECAR_CATCH_UP_POLICY_V1):number|null{
 if(attestation===undefined)return null;
 try{
  const value=JSON.parse(attestation) as {wallMs?:unknown;queue?:{checkout?:unknown}},incoming=value.queue?.checkout;
  if(typeof value.wallMs!=="number"||nowMs-value.wallMs>policy.freshMilliseconds||typeof incoming!=="number"||!Number.isFinite(incoming))return null;
  return incoming>0?incoming:null;
 }catch{return null;}
}

/** 🛌️ Decides what the launcher does after a child ended: wait for the replica (`replica-catching-up`) when the child ended on a torn checkout and the replica still has a backlog, so the crash ladder (up to 5 minutes) never grows for a cause that goes away by itself; `null` for every other end. */
export function sidecarCatchUpV1(refusal:string,attestation:string|undefined,nowMs:number,policy:SidecarCatchUpPolicyV1=SIDECAR_CATCH_UP_POLICY_V1):SidecarCatchUpV1|null{
 const events=sidecarReplicaBacklogV1(attestation,nowMs,policy);
 return events===null||!sidecarTornRefusalV1(refusal)?null:Object.freeze({code:"replica-catching-up",events,waitMilliseconds:policy.pollMilliseconds});
}

/** 📢️ The publication of one waiting role. */
export function sidecarCatchUpPublicationV1(role:string,events:number,sinceMs:number,nowMs:number):SidecarCatchUpPublicationV1{
 return Object.freeze({version:1,atMs:nowMs,roles:[Object.freeze({role,code:"replica-catching-up" as const,events,sinceMs,en:`Role ${role} waits: the replica still has ${events} fleet events to apply, so the checkout is incomplete.`,de:`Rolle ${role} wartet: das Replikat hat noch ${events} Flottenereignisse anzuwenden, die Arbeitskopie ist daher unvollständig.`})]});
}

/** 📥️ The attestation file of this machine in its fleet store (`v1/origins/<origin>/attest.json`), for a machine that joined a store; nothing otherwise. */
export function sidecarAttestationFileV1(root:string):string|undefined{
 try{const machine=JSON.parse(readFileSync(join(root,".cache","f","machine.json"),"utf8")) as {originId?:unknown;storeRoot?:unknown};return typeof machine.originId==="string"&&typeof machine.storeRoot==="string"?join(machine.storeRoot,"v1","origins",machine.originId,"attest.json"):undefined;}catch{return undefined;}
}

/** 📥️ Reads the attestation text of this machine; nothing when there is none. */
export function readSidecarAttestationV1(root:string):string|undefined{
 const file=sidecarAttestationFileV1(root);
 try{return file===undefined?undefined:readFileSync(file,"utf8");}catch{return undefined;}
}

const recordFile=(root:string,role:string,policy:SidecarCatchUpPolicyV1):string|undefined=>{const file=sidecarAttestationFileV1(root);return file===undefined?undefined:join(file,"..",`${policy.file}-${role}.json`);};

/** 📢️ Writes the record of a waiting role atomically; never throws. */
export function publishSidecarCatchUpV1(root:string,role:string,events:number,sinceMs:number,nowMs:number,policy:SidecarCatchUpPolicyV1=SIDECAR_CATCH_UP_POLICY_V1):void{
 const file=recordFile(root,role,policy);
 if(file===undefined)return;
 try{writeFileSync(file+".tmp",JSON.stringify(sidecarCatchUpPublicationV1(role,events,sinceMs,nowMs)));renameSync(file+".tmp",file);}catch{}
}

/** 🧹️ Forgets the record of a role that serves again; never throws. */
export function clearSidecarCatchUpV1(root:string,role:string,policy:SidecarCatchUpPolicyV1=SIDECAR_CATCH_UP_POLICY_V1):void{
 const file=recordFile(root,role,policy);
 try{if(file!==undefined)rmSync(file,{force:true});}catch{}
}
