import {spawn} from "node:child_process";
import {createInterface} from "node:readline";
import {beginAdmissionWaitV1,enterScriptProcessWaitV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {refuseCachingV1,type CachingTextKeyV1} from "../../../../../📖️texts/🟦️.ts";
import texts from "../../../../../📖️texts/🔣️.json" with {type:"json"};
import {type ResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";

/** 🎟️ An admitted command's hold on the image. `release` ends the reservation and records what the command wrote; `imageWriteUncontended` asks the native lease whether no other measured writer was admitted in the observation interval. */
export type HeadroomLeaseV1=Readonly<{id:string;reservedBytes:number;waitedMs:number;imageWriteUncontended():Promise<boolean>;release(grown?:()=>number|Promise<number>,temperature?:"warm"|"cold"):Promise<void>}>;
/** 🔌️ The running native lease process as the client sees it; tests replace its start. */
export type NativeLeaseProcessV1=Readonly<{send(line:string):void;onLine(handler:(line:string)=>void):void;onReport(handler:(line:string)=>void):void;onClose(handler:(code:number)=>void):void;kill():void}>;
export type NativeLeaseStartV1=(request:Readonly<{directory:string;args:readonly string[]}>)=>NativeLeaseProcessV1;

/** 🔒️ Keeps a nested native protocol inside the already selected sealed implementation. */
export function nativeLeaseEnvironmentV1(environment:NodeJS.ProcessEnv):NodeJS.ProcessEnv{
 return environment.SEMIO_REPO_SEAL?.toLowerCase()==="promote"?{...environment,SEMIO_REPO_SEAL:"sealed"}:environment;
}

const defaultStart:NativeLeaseStartV1=request=>{
 const child=spawn(process.env.SEMIO_REPO_BINARY||"repo",[...request.args],{cwd:request.directory,windowsHide:true,env:nativeLeaseEnvironmentV1(process.env),stdio:["pipe","pipe","pipe"]});
 child.stdin.on("error",()=>{});
 return Object.freeze({
  send:line=>{if(!child.stdin.destroyed)child.stdin.write(line+"\n");},
  onLine:handler=>{createInterface({input:child.stdout}).on("line",handler);},
  onReport:handler=>{createInterface({input:child.stderr}).on("line",handler);},
  onClose:handler=>{child.on("close",code=>handler(code??1));child.on("error",()=>handler(1));},
  kill:()=>{child.kill("SIGTERM");},
 });
};

/** 🚨️ The refusal of an admit answer: a reason that is a message key of the caching catalog is that refusal, any other reason is named in the generic one. */
export function nativeLeaseRefusalV1(reason:string){return reason in texts.messages?refuseCachingV1("invalid",reason as CachingTextKeyV1):refuseCachingV1("invalid","cargo.native-lease-refused",{reason});}

/** 🏦️ Admits one Cargo command to the compiler image through the native lease (`repo cache cargo-unit-hashes-lease`, JSON lines): the one owner of the ledger, the history, the claim, the decision, the reclaim while waiting and the heartbeat. This side only speaks the protocol; the whole wait for admission counts as an admission wait of this process, so the deadline credit of the invocation stays correct. A cancelled signal ends the child; a refusal throws.
 * @see ../../../../../../🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧬️schema/🔣️.json */
export async function admitNativeLeaseV1(options:Readonly<{root:string;capacityBytes:number;classes:readonly string[];temperature:"warm"|"cold";label:string;language:"en"|"de";report:(line:string)=>void;signal?:AbortSignal;minimumBytes?:number;softRule?:Readonly<{softAvailableBytes:number;targetAvailableBytes:number}>;image?:Readonly<{backing:string;mount:string}>;id?:string;start?:NativeLeaseStartV1}>):Promise<HeadroomLeaseV1>{
 options.signal?.throwIfAborted();
 if(options.minimumBytes!==undefined&&(!Number.isSafeInteger(options.minimumBytes)||options.minimumBytes<=0))throw refuseCachingV1("invalid","cargo.positive-bounded-headroom-minimum-required");
 const child=(options.start??defaultStart)({directory:process.cwd(),args:["cache","cargo-unit-hashes-lease","--store="+options.root,"--language="+options.language]});
 const endWait=beginAdmissionWaitV1(),leave=enterScriptProcessWaitV1();
 let leaving=false;const finishWait=()=>{if(leaving)return;leaving=true;leave();endWait();};
 const pending:Array<(event:Record<string,unknown>)=>void>=[];let closed:number|undefined;
 child.onReport(options.report);
 child.onLine(line=>{let event:Record<string,unknown>;try{event=JSON.parse(line) as Record<string,unknown>;}catch{return;}if(event.type==="report")options.report(String(event.line));else pending.shift()?.(event);});
 child.onClose(code=>{closed=code;for(const waiter of pending.splice(0))waiter({type:"closed",code});});
 const next=():Promise<Record<string,unknown>>=>closed!==undefined?Promise.resolve({type:"closed",code:closed}):new Promise(resolve=>{pending.push(resolve);});
 const abort=()=>{child.kill();for(const waiter of pending.splice(0))waiter({type:"closed",code:130});};options.signal?.addEventListener("abort",abort,{once:true});
 child.send(JSON.stringify({type:"admit",classes:options.classes,temperature:options.temperature,label:options.label,capacityBytes:options.capacityBytes,minimumBytes:options.minimumBytes??null,id:options.id??null,softRule:options.softRule??null,image:options.image??null}));
 let admitted:Record<string,unknown>;
 try{
  admitted=await next();
  options.signal?.throwIfAborted();
 }catch(error){child.kill();throw error;}finally{finishWait();options.signal?.removeEventListener("abort",abort);}
 if(admitted.type==="refused")throw nativeLeaseRefusalV1(String(admitted.reason));
 if(admitted.type==="closed"&&admitted.code===130)throw nativeLeaseRefusalV1("cargo.native-lease-cancelled");
 if(admitted.type!=="admitted")throw refuseCachingV1("invalid","cargo.native-lease-ended-before-admission",{code:String(admitted.code??"unknown")});
 let released=false;
 return Object.freeze({
  id:String(admitted.id),reservedBytes:Number(admitted.reservedBytes),waitedMs:Number(admitted.waitedMs),
  async imageWriteUncontended():Promise<boolean>{if(released||closed!==undefined)return false;const answer=next();child.send(JSON.stringify({type:"uncontended"}));const event=await answer;return event.type==="uncontended"&&event.value===true;},
  async release(grown?:()=>number|Promise<number>,temperature?:"warm"|"cold"):Promise<void>{
   if(released)return;released=true;
   let bytes:number|null=null;
   if(grown!==undefined&&options.signal?.aborted!==true)try{bytes=Math.max(0,Math.floor(await grown()));}catch{bytes=null;}
   if(closed===undefined){const answer=next();child.send(JSON.stringify({type:"release",grownBytes:bytes,temperature:temperature??null}));await answer;}
   child.kill();
  },
 });
}

/** 🔬️ Whether the answer of the lease command to a malformed request is the exact harmless refusal: exit status 2, no signal, an empty error stream and one canonical JSON object that carries only `type` `refused` and `reason` `cargo.native-lease-invalid-request` (duplicate or extra members, other text or another status are no lease). Pure, deterministic and language-agnostic.
 * @see ./🧪️tests/capability.json */
export function nativeLeaseCapabilityResultV1(row:Readonly<{stdout:string;stderr:string;status:number|null;signal:string|null}>):boolean{
 if(row.status!==2||row.signal!==null||row.stderr!=="")return false;
 try{const answer=JSON.parse(row.stdout) as Record<string,unknown>;return answer!==null&&typeof answer==="object"&&!Array.isArray(answer)&&Object.keys(answer).length===2&&answer.type==="refused"&&answer.reason==="cargo.native-lease-invalid-request"&&row.stdout.trim()===JSON.stringify(answer);}catch{return false;}
}

/** 🛂️ Proves before any build work that the lease launcher answers: it sends one malformed request and requires the exact harmless refusal (`nativeLeaseCapabilityResultV1`), so a missing launcher, an older command line or a foreign program is refused here instead of after preparation. A cancelled control ends the probe with its reason. */
export async function requireNativeLeaseCapabilityV1(directory:string,store:string,language:"en"|"de",control:Pick<ResourceLeaseControl,"signal">,start:NativeLeaseStartV1=defaultStart):Promise<void>{
 control.signal?.throwIfAborted();
 const child=start({directory,args:["cache","cargo-unit-hashes-lease","--store="+store,"--language="+language]}),lines:string[]=[],errors:string[]=[];
 const status=await new Promise<number>((resolve,reject)=>{
  const abort=()=>{child.kill();reject(control.signal?.reason);};
  control.signal?.addEventListener("abort",abort,{once:true});
  child.onLine(line=>{lines.push(line);});child.onReport(line=>{errors.push(line);});
  child.onClose(code=>{control.signal?.removeEventListener("abort",abort);resolve(code);});
  child.send(JSON.stringify({type:"capability"}));
 });
 control.signal?.throwIfAborted();
 if(!nativeLeaseCapabilityResultV1({stdout:lines.map(line=>line+"\n").join(""),stderr:errors.join("\n"),status,signal:null}))throw refuseCachingV1("invalid","cargo.native-lease-unavailable");
}
