import {mkdirSync,readFileSync,renameSync,rmSync,statSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {randomBytes} from "node:crypto";
import {fleetCacheRootV1} from "../../../../../../🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
import {fleetIdentityDirectoryV1} from "../../../../../../🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {FLEET_POLICY_V1} from "../../🪪️identity/🟦️.ts";
import {emitUnitEventV1} from "../../../💾️store/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};

const fleet=FLEET_POLICY_V1,texts=schema.definitions.UploadGateTexts.const,told=new Set<string>();
type Environment=Readonly<Record<string,string|undefined>>;
type Policy=Pick<typeof fleet.uploader,"retryBackoffMilliseconds"|"maximumBackoffMilliseconds"|"deniedMaximumBackoffMilliseconds">;

/** 🚧️ Why uploads wait (`denied`, `outdated`, `down`, `capacity`): when the next try may start and how many windows have passed (`UploadGate` of the schema). */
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

/** 🗨️ One line of the gate in English and German (`UploadGateTexts` of the schema). */
export const gateTextV1=(name:keyof typeof texts.en,values:Readonly<Record<string,string|number>>={}):string=>(["en","de"] as const).map(language=>texts[language][name].replace(/\{(\w+)\}/gu,(_,key:string)=>String(values[key]))).join(" / ");

/** 📣️ Tells a person: the event journal of the `uploader` lane (the detached worker has no terminal) and standard error. */
export function sayGateV1(root:string,line:string):void{
 emitUnitEventV1(root,{lane:"uploader",kind:"remote-skip",crate:"",key:null,milliseconds:0,waitedMs:0,reason:line});
 process.stderr.write("[unit-cache] "+line+"\n");
}

/** 🩹️ A file of the gate that cannot be used is told once per process; the caller goes on as if nothing were refused. */
function failedV1(root:string,name:"unreadable"|"unwritable"|"unsigned",path:string,error:unknown):void{
 if(told.has(name+path))return;
 told.add(name+path);sayGateV1(root,gateTextV1(name,{path,error:(error as NodeJS.ErrnoException).code??(error as Error).message}));
}

/** 📖️ Reads the gate file of a cache root; `undefined` when there is none or it cannot be used (which is told). */
export function readGateV1(root:string):UploadGateV1|undefined{
 const path=gatePath(root);
 try{
  const value=JSON.parse(readFileSync(path,"utf8")) as UploadGateV1;
  if(value?.version!==1||typeof value.signature!=="string"||!Object.values(value.reasons).every(row=>Number.isInteger(row.attempts)&&Number.isInteger(row.until)))throw Error("UploadGate");
  return value;
 }catch(error){
  if((error as NodeJS.ErrnoException).code!=="ENOENT")failedV1(root,"unreadable",path,error);
  return undefined;
 }
}

/** 💾️ Replaces the gate file (atomically); `undefined` removes it. `false` when that failed (which is told). */
export function writeGateV1(root:string,gate:UploadGateV1|undefined):boolean{
 const path=gatePath(root),temporary=path+"."+randomBytes(4).toString("hex")+".tmp";
 try{
  if(gate===undefined)rmSync(path,{force:true});
  else{mkdirSync(join(path,".."),{recursive:true});writeFileSync(temporary,JSON.stringify(gate));renameSync(temporary,path);}
  return true;
 }catch(error){
  failedV1(root,"unwritable",path,error);
  try{rmSync(temporary,{force:true});}catch(left){failedV1(root,"unwritable",temporary,left);}
  return false;
 }
}

const stamp=(path:string):string=>{try{return String(statSync(path).mtimeMs);}catch{return "";}};
let signed:{at:number;root:string;identity:string;value:string}|undefined;

/** 🔏️ What can change the answer of the fleet cache for this machine: the identity of the settings (endpoint, generation, token) and the signing keys of the machine; cached for a second. */
export function gateSignatureV1(root:string,environment:Environment,identity:string):string{
 const now=Date.now();
 if(signed!==undefined&&signed.root===root&&signed.identity===identity&&now-signed.at<1000)return signed.value;
 let keys="";
 try{const workspace=environment.SEMIO_UNIT_CACHE_WORKSPACE_ROOT||fleetCacheRootV1(environment);if(workspace!==undefined){const directory=fleetIdentityDirectoryV1(workspace);keys=stamp(join(directory,"cache-read.key"))+"/"+stamp(join(directory,"cache-write.key"));}}catch(error){failedV1(root,"unsigned",root,error);}
 const value=identity+"|"+keys;signed={at:now,root,identity,value};return value;
}

/** 🚫️ Whether uploads of this machine are known to be refused right now (`denied` blocks under the current signature): producers then queue nothing, so a refused machine does not fill its spool. */
export function uploadDeniedV1(root:string,environment:Environment,identity:string,now:number=Date.now()):boolean{
 const gate=readGateV1(root);return gate!==undefined&&gateBlocksV1(gate,"denied",now,gateSignatureV1(root,environment,identity));
}

/** 🙅️ What the fleet cache can hold against a machine: its credential (`denied`), or a run of results built from what it no longer is (`outdated`). */
export type UploadRefusalV1="denied"|"outdated";

/** ⚖️ What the end of one upload says about the machine: it may write (`accepted`), its result is behind (`outdated`), it is refused (`denied`: the client saw 401, or 403 on a write), or nothing. A result the server will never take for its own bytes (400, 413), a full or unreachable server and a local end say nothing.
 * @see ./🧪️tests/🔣️.json */
export function uploadEvidenceV1(outcome:boolean|string,denied:boolean):"accepted"|UploadRefusalV1|undefined{
 return outcome===true||outcome==="diverged"?"accepted":outcome==="stale"?"outdated":outcome==="retry"&&denied?"denied":undefined;
}

/** 🚪️ The gate as the upload worker holds it: `closed` while a window lasts, `probe` once it has passed, `open` else. */
export type UploadGateKeeperV1=Readonly<{look():Readonly<{phase:"open"|"closed"}|{phase:"probe";reason:UploadRefusalV1}>;refuse(reason:UploadRefusalV1):boolean;outdated():void;accept():void;forget():void}>;

/** 🗝️ Keeps the gate of one cache root for one cache identity. A changed signature opens it at once, a refusal is written down and said when an episode begins, `outdatedRun` outdated results in a row close it, one accepted write opens it and removes the file. `refuse` answers `false` when the refusal could not be written: then nothing counts as refused. */
export function keepUploadGateV1(input:Readonly<{root:string;environment:Environment;identity:string;now():number;count(reason:string):void}>):UploadGateKeeperV1{
 const {root,now}=input,policy=fleet.uploader,denied=join(root,fleet.layout.state,fleet.layout.denied),signature=()=>gateSignatureV1(root,input.environment,input.identity);
 let run=0;
 const forget=():void=>{try{rmSync(denied,{force:true});}catch(error){failedV1(root,"unwritable",denied,error);}};
 const current=():UploadGateV1|undefined=>{
  const gate=readGateV1(root);if(gate===undefined||gate.signature===signature())return gate;
  if(writeGateV1(root,undefined))forget();
  return undefined;
 };
 const refuse=(reason:UploadRefusalV1):boolean=>{
  const known=current(),next=denyGateV1(known,reason,now(),signature());
  if(next===known)return true;
  if(!writeGateV1(root,next))return false;
  if(next.reasons[reason]!.attempts===1){
   sayGateV1(root,gateTextV1(reason,{path:gatePath(root),run,seconds:gateDelayV1(reason,1)/1000,minutes:policy.deniedMaximumBackoffMilliseconds/60000,hours:policy.deniedJobAgeMilliseconds/3600000,entries:policy.deniedMaximumEntries}));
   input.count("upload-"+reason);
  }
  return true;
 };
 return Object.freeze({
  refuse,forget,
  look(){
   const gate=current();
   return gate===undefined?{phase:"open" as const}:gateUntilV1(gate,gate.signature)>now()?{phase:"closed" as const}:{phase:"probe" as const,reason:gate.reasons.denied===undefined?"outdated" as const:"denied" as const};
  },
  outdated(){if(current()?.reasons.outdated!==undefined||++run>=policy.outdatedRun)refuse("outdated");},
  accept(){
   run=0;if(current()===undefined)return;
   forget();if(writeGateV1(root,undefined))sayGateV1(root,gateTextV1("resumed"));
  },
 });
}
