/** 🤐️ Machines whose replica publishes nothing (`publishGround` of their own attestation): what their people changed exists only there, and a crash under the memory of foreign jobs could lose it or send it over newer texts. They get no work of others.
 * @see ../../../../../../🤝️shared-worktree/🩺️attest/🟦️.ts `FleetAttestationV1` */
import {readFileSync,readdirSync} from "node:fs";
import {join} from "node:path";

/** 📏️ How old an attestation may be and still say something, and how many machines one request may name (the scheduler takes 16 and the ones that failed the file need room). */
export const SILENT_POLICY_V1=Object.freeze({freshMilliseconds:86_400_000,maximum:12});

/** ⚖️ Whether an attestation says that its machine publishes nothing. Pure. */
export function attestedSilentV1(value:unknown,nowMs:number,policy=SILENT_POLICY_V1):boolean{
 if(typeof value!=="object"||value===null)return false;
 const {publishGround:ground,wallMs}=value as {publishGround?:unknown;wallMs?:unknown};
 return typeof ground==="string"&&ground!=="ok"&&typeof wallMs==="number"&&nowMs-wallMs<=policy.freshMilliseconds;
}

/** 🔭️ The silent machines of the fleet store at `storeRoot`, sorted; none without a store. A machine whose attestation cannot be read is not judged here: its readiness record decides. */
export function silentOriginsV1(storeRoot:string|undefined,nowMs:number=Date.now(),policy=SILENT_POLICY_V1):readonly string[]{
 if(storeRoot===undefined)return [];
 const origins=join(storeRoot,"v1","origins");let names:string[];
 try{names=readdirSync(origins);}catch{return [];}
 return Object.freeze(names.filter(name=>{try{return attestedSilentV1(JSON.parse(readFileSync(join(origins,name,"attest.json"),"utf8")),nowMs,policy);}catch{return false;}}).sort().slice(0,policy.maximum));
}
