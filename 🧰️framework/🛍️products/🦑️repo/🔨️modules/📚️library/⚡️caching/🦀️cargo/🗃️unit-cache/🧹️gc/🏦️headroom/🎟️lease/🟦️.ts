import {spawn} from "node:child_process";
import {createInterface} from "node:readline";
import {beginAdmissionWaitV1,enterScriptProcessWaitV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import {refuseCachingV1,type CachingTextKeyV1} from "../../../../../📖️texts/🟦️.ts";
import texts from "../../../../../📖️texts/🔣️.json" with {type:"json"};

/** 🎟️ An admitted command's hold on the image. `release` ends the reservation and records what the command wrote; `imageWriteUncontended` asks the native lease whether no other measured writer was admitted in the observation interval. */
export type HeadroomLeaseV1=Readonly<{id:string;reservedBytes:number;waitedMs:number;imageWriteUncontended():Promise<boolean>;release(grown?:()=>number|Promise<number>,temperature?:"warm"|"cold"):Promise<void>}>;
/** 🔌️ The running native lease process as the client sees it; tests replace its start. */
export type NativeLeaseProcessV1=Readonly<{send(line:string):void;onLine(handler:(line:string)=>void):void;onReport(handler:(line:string)=>void):void;onClose(handler:(code:number)=>void):void;kill():void}>;
export type NativeLeaseStartV1=(request:Readonly<{directory:string;args:readonly string[]}>)=>NativeLeaseProcessV1;

const start:NativeLeaseStartV1=request=>{
 const child=spawn(process.env.SEMIO_REPO_BINARY||"repo",[...request.args],{cwd:request.directory,windowsHide:true,env:process.env,stdio:["pipe","pipe","pipe"]});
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
 const child=(options.start??start)({directory:process.cwd(),args:["cache","cargo-unit-hashes-lease","--store="+options.root,"--language="+options.language]});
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
