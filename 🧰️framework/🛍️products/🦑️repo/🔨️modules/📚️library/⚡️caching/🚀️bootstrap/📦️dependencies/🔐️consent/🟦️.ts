import {consentStallRefusalV1,type ConsentStallCheckV1,type ConsentStallVerdictV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️execution/🟦️.ts";
/** 🔌️ The consent probe a native dependency command runs: the state of the macOS Files & Folders consent of a checkout. */
export type NativeConsentProbeV1=(root:string)=>Promise<Readonly<{state:string;folder:string;place?:string}>>;
const REMEMBER_MILLISECONDS_V1=30_000,remembered=new Map<string,number>();
const defaultProbeV1:NativeConsentProbeV1=async root=>(await import("../../../../🏗️build/🏡️resident/🔐️consent/🟨️.mjs")).probeStallConsentV1(root);
const verdictOfV1=(answer:Readonly<{state:string;folder:string;place?:string}>):ConsentStallVerdictV1|undefined=>answer.state==="waiting"||answer.state==="denied"?{state:answer.state,folder:answer.folder,...answer.place===undefined?{}:{place:answer.place}}:undefined;
/** 🔎️ The consent check of a running native command tree: the same probe, never throws, so a failing probe keeps the command running. */
export function nativeConsentCheckV1(root:string,probe:NativeConsentProbeV1=defaultProbeV1):ConsentStallCheckV1{
 return async()=>{try{return verdictOfV1(await probe(root));}catch{return undefined;}};
}
/** 🚦️ Runs the consent probe before a native command starts and refuses with the retryable `consent` refusal when macOS waits for an answer or refused the folder; a healthy answer is remembered for 30 seconds per checkout so the commands of one step probe once, and a checkout outside Documents, Desktop and Downloads (or any other system) is never touched. */
export async function requireNativeConsentV1(label:string,root:string,probe:NativeConsentProbeV1=defaultProbeV1,now:()=>number=Date.now):Promise<void>{
 const at=now(),known=remembered.get(root);
 if(known!==undefined&&at-known<REMEMBER_MILLISECONDS_V1)return;
 let verdict:ConsentStallVerdictV1|undefined;
 try{verdict=verdictOfV1(await probe(root));}catch{verdict=undefined;}
 if(verdict!==undefined)throw consentStallRefusalV1(label,root,verdict);
 remembered.set(root,at);
}
/** 🧽️ Forgets what was remembered about the consent of checkouts (tests and a refused retry start from a clean slate). */
export function forgetNativeConsentV1():void{remembered.clear();}
