/** 🎟️ Original base64 output is admitted, written, published and retired by the caller's retained ledger. */
import {RetainedWorkBytes,RetainedWorkLedger,RetainedWorkTurnCounter,type RetainedWorkDemand,type RetainedWorkRetirementCursor} from "../../../../🌱️value/📋️list/🔗️persistent/🎟️work/🟦️.ts";
const alphabet="ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const none=():RetainedWorkDemand=>({copyBytes:0,capacityBytes:0,releaseBytes:0,depth:0});
const admitted=(work:RetainedWorkLedger,demand:RetainedWorkDemand):boolean=>{const grant=work.childGrant,relative={...demand,depth:Math.max(0,demand.depth-1)};if(grant.maximumItems===0||grant.maximumCopyBytes<demand.copyBytes||grant.maximumCapacityBytes<demand.capacityBytes||grant.maximumReleaseBytes<demand.releaseBytes||grant.maximumDepth<relative.depth){work.requireChild(relative);return false;}return true;};
let issue:(storage:RetainedWorkBytes)=>Base64EncodedBytes;
/** 📦️ A published byte owner retains its funded backing until explicit funded close. */
export class Base64EncodedBytes implements RetainedWorkRetirementCursor{
 #storage:RetainedWorkBytes;#phase:"backing"|"header"|"complete"="backing";#last=0;#work=0;#counter=new RetainedWorkTurnCounter();
 private constructor(storage:RetainedWorkBytes){this.#storage=storage;}
 static{issue=storage=>new Base64EncodedBytes(storage);}
 get bytes():Uint8Array{if(this.#phase!=="backing")throw Error("base64 output is closed");return this.#storage.bytes;}
 terminalIsEmpty():boolean{return this.#phase==="complete"&&this.#storage.terminalIsEmpty();}
 lastTurnWork():number{return this.#last;}
 nextDemand():RetainedWorkDemand{return this.#phase==="complete"?none():this.#phase==="backing"?{...this.#storage.nextRetireDemand(),depth:2}:{copyBytes:0,capacityBytes:0,releaseBytes:0,depth:1};}
 advance(items:number,work:RetainedWorkLedger):{done:boolean;work:number}{this.#last=0;const turn=this.#counter.beginTurn();let entered:boolean|null=null;try{if(!Number.isSafeInteger(items)||items<1)throw RangeError("invalid base64 close quantum");if(this.#phase==="complete")return{done:true,work:this.#work};entered=work.enter();if(entered!==null&&admitted(work,this.nextDemand())){if(this.#phase==="backing"){if(!this.#storage.retire(work,turn))throw Error("base64 close authority lost");this.#phase="header";}else{this.#phase="complete";turn.commitActualWork();}this.#work++;work.noteSource(entered);}return{done:this.#phase==="complete",work:this.#work};}finally{if(entered!==null)work.exit();this.#last=this.#counter.endTurn(turn);}}
}
/** 🧵️ Borrows immutable source bytes, admitting one complete output backing before funded byte writes. */
export class Base64EncodeWork {
 #source:Uint8Array|null;#storage:RetainedWorkBytes|null=new RetainedWorkBytes();#output:Base64EncodedBytes|null=null;#at=0;#work=0;#last=0;#counter=new RetainedWorkTurnCounter();#phase:"admission"|"bytes"|"publication"|"complete"="admission";#cancelled=false;#transferred=false;#failure:unknown=null;readonly outputLength:number;
 private readonly prefix:string;
 constructor(source:Uint8Array,maximumBytes:number,prefix=""){
  this.prefix=prefix;
  if(!(source instanceof Uint8Array)||!Number.isSafeInteger(maximumBytes)||maximumBytes<0||![...prefix].every(ch=>ch.charCodeAt(0)<128))throw RangeError("invalid base64 work input");
  const length=prefix.length+Math.ceil(source.length/3)*4;if(!Number.isSafeInteger(length)||length>maximumBytes)throw RangeError("base64 work output limit exceeded");this.#source=source;this.outputLength=length;
 }
 lastTurnWork():number{return this.#last;}
 nextWorkDemand():RetainedWorkDemand{if(this.#phase==="admission"){const d=this.#storage!.nextAdmissionDemand(this.outputLength);return{...d,depth:d.depth+1};}if(this.#phase==="bytes")return{copyBytes:1,capacityBytes:0,releaseBytes:0,depth:2};if(this.#phase==="publication")return{copyBytes:0,capacityBytes:0,releaseBytes:0,depth:1};return none();}
 advance(items:number,work:RetainedWorkLedger):{done:boolean;work:number}{
  this.#last=0;const turn=this.#counter.beginTurn();let entered:boolean|null=null;
  try{if(!Number.isSafeInteger(items)||items<1)throw RangeError("invalid base64 work quantum");if(this.#cancelled||this.#transferred)throw Error("base64 work cancelled");if(this.#failure)throw this.#failure;entered=work.enter();
   while(entered!==null&&turn.actualWork()<items&&this.#phase!=="complete"&&work.remaining.maximumItems>0){if(!admitted(work,this.nextWorkDemand()))break;const before=turn.actualWork();
    if(this.#phase==="admission"){if(!this.#storage!.admit(this.outputLength,work,turn))break;this.#phase=this.outputLength?"bytes":"publication";}
    else if(this.#phase==="bytes"){
     let value:number;if(this.#at<this.prefix.length)value=this.prefix.charCodeAt(this.#at);else{const index=this.#at-this.prefix.length,group=Math.floor(index/4)*3,part=index%4,source=this.#source!,a=source[group]!,b=source[group+1]??0,c=source[group+2]??0,n=(a<<16)|(b<<8)|c;value=part===0?alphabet.charCodeAt(n>>>18):part===1?alphabet.charCodeAt((n>>>12)&63):part===2?(group+1<source.length?alphabet.charCodeAt((n>>>6)&63):61):(group+2<source.length?alphabet.charCodeAt(n&63):61);}
     if(!this.#storage!.set(this.#at,value,work,turn))break;this.#at++;this.#work++;if(this.#at===this.outputLength)this.#phase="publication";
    }else if(this.#phase==="publication"){this.#output=issue(this.#storage!);this.#storage=null;this.#phase="complete";turn.commitActualWork();}
    if(turn.actualWork()>before)work.noteSource(entered);if(work.blocked||turn.actualWork()===before)break;
   }return{done:this.#phase==="complete",work:this.#work};
  }catch(error){this.#failure=error;throw error;}finally{if(entered!==null)work.exit();this.#last=this.#counter.endTurn(turn);}
 }
 result():Base64EncodedBytes{if(this.#cancelled||this.#transferred||this.#failure||this.#phase!=="complete")throw Error("base64 output incomplete");return this.#output!;}
 cancel():void{this.#cancelled=true;}
 /** ♻️ Returns a close cursor for private backing and the complete published owner, if any. */
 intoRetirement():{job:RetainedWorkRetirementCursor;output:Base64EncodedBytes|null}{
  if(this.#transferred)throw Error("base64 ownership already transferred");const output=this.#phase==="complete"&&!this.#cancelled&&!this.#failure?this.result():null;this.#transferred=true;let storage=this.#storage,failed=output?null:this.#output,source=this.#source;this.#storage=null;this.#output=null;this.#source=null;this.#cancelled=true;let done=false,total=0,last=0;const counter=new RetainedWorkTurnCounter();
  const demand=():RetainedWorkDemand=>done?none():failed?{...failed.nextDemand(),depth:failed.nextDemand().depth+1}:storage&&!storage.terminalIsEmpty()?{...storage.nextRetireDemand(),depth:2}:{copyBytes:0,capacityBytes:0,releaseBytes:0,depth:1};
  const job:RetainedWorkRetirementCursor=Object.freeze({nextDemand:demand,lastTurnWork:()=>last,terminalIsEmpty:()=>done&&source===null&&storage===null&&failed===null,advance:(items:number,work:RetainedWorkLedger)=>{last=0;const turn=counter.beginTurn();let entered:boolean|null=null;try{if(!Number.isSafeInteger(items)||items<1)throw RangeError("invalid base64 retirement quantum");if(done)return{done:true,work:total};entered=work.enter();if(entered!==null&&admitted(work,demand())){if(failed){if(failed.terminalIsEmpty()){failed=null;turn.commitActualWork();total++;work.noteSource(entered);return{done:false,work:total};}const child=failed;child.advance(1,work);turn.commitActualWork(child.lastTurnWork());if(turn.actualWork()>0){total++;work.noteSource(entered);return{done:false,work:total};}}if(storage){if(!storage.terminalIsEmpty()){if(!storage.retire(work,turn))throw Error("base64 storage close did not settle");total++;work.noteSource(entered);return{done:false,work:total};}storage=null;}source=null;done=true;turn.commitActualWork();total++;work.noteSource(entered);}return{done,work:total};}finally{if(entered!==null)work.exit();last=counter.endTurn(turn);}}});return{job,output};
 }
}
