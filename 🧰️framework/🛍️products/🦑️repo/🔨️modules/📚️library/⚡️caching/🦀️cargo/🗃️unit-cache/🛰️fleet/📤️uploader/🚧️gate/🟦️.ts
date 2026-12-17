import {mkdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {randomBytes} from "node:crypto";
import {fleetCacheRootV1} from "../../../../../../🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
import {fleetIdentityDirectoryV1} from "../../../../../../🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {FLEET_POLICY_V1} from "../../🪪️identity/🟦️.ts";

const fleet=FLEET_POLICY_V1;
type Environment=Readonly<Record<string,string|undefined>>;
type Policy=Pick<typeof fleet.uploader,"retryBackoffMilliseconds"|"maximumBackoffMilliseconds"|"deniedMaximumBackoffMilliseconds">;

/** 🚧️ Why uploads wait (`denied`, `down`, `capacity`): when the next try may start and how many windows have passed (`UploadGate` of the schema). */
export type UploadGateV1=Readonly<{version:1;signature:string;reasons:Readonly<Record<string,Readonly<{attempts:number;until:number}>>>}>;

/** ⏱️ The window after the `attempts`-th refusal for one reason: `retryBackoffMilliseconds` doubled per refusal, capped at `maximumBackoffMilliseconds` (`deniedMaximumBackoffMilliseconds` for `denied`, which only a changed credential or an operator can end, so it is probed rarely). */
export const gateDelayV1=(reason:string,attempts:number,policy:Policy=fleet.uploader):number=>Math.min(reason==="denied"?policy.deniedMaximumBackoffMilliseconds:policy.maximumBackoffMilliseconds,policy.retryBackoffMilliseconds*2**Math.min(Math.max(attempts,1)-1,30));

/** 🚧️ The gate after a refusal at `now`: a refusal inside the window of the same reason changes nothing (the jobs that were in flight when it opened all report it), a changed `signature` forgets the older reasons. */
export function denyGateV1(gate:UploadGateV1|undefined,reason:string,now:number,signature:string,policy:Policy=fleet.uploader):UploadGateV1{
 const kept=gate?.signature===signature?gate:{version:1 as const,signature,reasons:{}},known=kept.reasons[reason];
 if(known!==undefined&&known.until>now)return kept;
 const attempts=(known?.attempts??0)+1;
 return{version:1,signature,reasons:{...kept.reasons,[reason]:{attempts,until:now+gateDelayV1(reason,attempts,policy)}}};
}

/** ⏳️ The time before which nothing may start (0 when open, or when the gate was learned under another signature). */
export const gateUntilV1=(gate:UploadGateV1|undefined,signature:string):number=>gate===undefined||gate.signature!==signature?0:Object.values(gate.reasons).reduce((latest,row)=>Math.max(latest,row.until),0);

/** 🔒️ Whether `reason` still blocks at `now`. */
export const gateBlocksV1=(gate:UploadGateV1|undefined,reason:string,now:number,signature:string):boolean=>gate?.signature===signature&&(gate.reasons[reason]?.until??0)>now;

const gatePath=(root:string):string=>join(root,fleet.layout.state,fleet.layout.gate);

/** 📖️ Reads the gate file of a cache root. */
export function readGateV1(root:string):UploadGateV1|undefined{try{const value=JSON.parse(readFileSync(gatePath(root),"utf8")) as UploadGateV1;return value.version===1&&typeof value.signature==="string"&&typeof value.reasons==="object"&&value.reasons!==null?value:undefined;}catch{return undefined;}}

/** 💾️ Replaces the gate file (atomically); `undefined` removes it. */
export function writeGateV1(root:string,gate:UploadGateV1|undefined):void{
 try{
  const path=gatePath(root);
  if(gate===undefined){rmSync(path,{force:true});return;}
  mkdirSync(join(path,".."),{recursive:true});const temporary=path+"."+randomBytes(4).toString("hex")+".tmp";writeFileSync(temporary,JSON.stringify(gate));renameSync(temporary,path);
 }catch{}
}

const stamp=(path:string):string=>{try{return String(statSync(path).mtimeMs);}catch{return "";}};
let signed:{at:number;root:string;identity:string;value:string}|undefined;

/** 🔏️ What can change the answer of the fleet cache for this machine: the identity of the settings (endpoint, generation, token) and the signing keys of the machine; cached for a second. */
export function gateSignatureV1(root:string,environment:Environment,identity:string):string{
 const now=Date.now();
 if(signed!==undefined&&signed.root===root&&signed.identity===identity&&now-signed.at<1000)return signed.value;
 let keys="";
 try{const workspace=environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||fleetCacheRootV1(environment);if(workspace!==undefined){const directory=fleetIdentityDirectoryV1(workspace);keys=stamp(join(directory,"cache-read.key"))+"/"+stamp(join(directory,"cache-write.key"));}}catch{}
 const value=identity+"|"+keys;signed={at:now,root,identity,value};return value;
}

/** 🚫️ Whether uploads of this machine are known to be refused right now (`denied` blocks under the current signature): producers then queue nothing, so a refused machine does not fill its spool. */
export function uploadDeniedV1(root:string,environment:Environment,identity:string,now:number=Date.now()):boolean{
 const gate=readGateV1(root);return gate!==undefined&&gateBlocksV1(gate,"denied",now,gateSignatureV1(root,environment,identity));
}
