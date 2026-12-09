import{randomBytes}from"node:crypto";
import{acquireQueuedResourceLease,type ResourceLease,type ResourceLeaseControl}from"../../../../../🔒️leases/🟦️.ts";
import{beginAdmissionWaitV1,enterScriptProcessWaitV1}from"../../../../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import{bindHostCapacityWaitMarkerV1}from"../../../../../🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts";
import{hostCapacityDirectoryV1}from"../../../../../🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import{validateJsonSchemaSubset}from"../../../../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from"./🧬️schema/🔣️.json" with {type:"json"};
const protocol=schema.definitions.Protocol.const;
let markerBound=false;

/** 🚪️ Who asks for the machine-wide attach slot: the cancellation of the caller, its control (deadline and progress) where it has one, and, for a test or a private host, the lease directory and the bounded wait instead of the machine defaults. */
export type NativeImageAttachAdmissionV1=Readonly<{signal:AbortSignal;control?:ResourceLeaseControl;directory?:string;waitMilliseconds?:number;holdMilliseconds?:number;graceMilliseconds?:number}>;
/** 🏃️ The command runner every image tool call goes through. */
export type NativeImageAttachRunnerV1=(program:string,args:readonly string[],signal?:AbortSignal)=>Promise<string>;

/** ⏱️ An attach that outlived the hold bound of the machine-wide slot: it was aborted, the slot released, and the text names the bound in both languages. */
export class NativeImageAttachDeadlineErrorV1 extends Error{
 readonly holdMilliseconds:number;readonly texts:Readonly<{en:string;de:string}>;
 constructor(holdMilliseconds:number){
  const seconds=String(Number((holdMilliseconds/1000).toFixed(1))),texts={en:`Native image attach exceeded its hold of ${seconds} s: it was aborted and the machine-wide attach slot released`,de:`Das Anhängen des Native-Images überschritt seine Haltezeit von ${seconds.replace(".",",")} s: es wurde abgebrochen und der maschinenweite Anhänge-Platz freigegeben`};
  super(texts.en+" / "+texts.de);this.name="NativeImageAttachDeadlineErrorV1";this.holdMilliseconds=holdMilliseconds;this.texts=texts;
 }
}

/** 🔎️ Whether a command is the macOS attach verb (`diskutil image attach`), the one call whose concurrency wedged the host; `info`, `detach` and every other tool call are never queued. */
export function nativeImageAttachCommandV1(program:string,args:readonly string[]):boolean{return program===protocol.program&&args[0]===protocol.verb[0]&&args[1]===protocol.verb[1];}

/** 🚪️ Runs `body`, which starts exactly one attach, as the only attach of the machine: the slot is one exclusive lease of the machine-wide gate directory of the host capacity, the same admission domain that already bounds grants and attached images, queued first come first served, counted as admission wait so the deadline of the caller starts when the attach is admitted, and released when the body ends by value, failure, cancellation or its hold bound. The hold is bounded as well as the wait: a body that outlives `holdMilliseconds` is aborted through the signal it receives (its child process is terminated by it), is given `graceMilliseconds` to end and the slot is released either way, so a hung `diskutil` cannot keep every other attach of the machine waiting; the caller sees {@link NativeImageAttachDeadlineErrorV1}. A wait that outlives its bound is the typed lease timeout naming the holder; a cancelled wait never runs the body.
 * @see ../../../../../🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts */
export async function withNativeImageAttachAdmissionV1<T>(request:NativeImageAttachAdmissionV1,body:(signal:AbortSignal)=>Promise<T>):Promise<T>{
 const directory=request.directory??hostCapacityDirectoryV1(),waitMilliseconds=Math.min(request.waitMilliseconds??protocol.waitMilliseconds,protocol.waitMilliseconds),holdMilliseconds=Math.min(request.holdMilliseconds??protocol.holdMilliseconds,protocol.holdMilliseconds),graceMilliseconds=Math.min(request.graceMilliseconds??protocol.graceMilliseconds,protocol.graceMilliseconds);
 if(validateJsonSchemaSubset(schema.definitions.Request,{directory,waitMilliseconds,holdMilliseconds,graceMilliseconds},schema).length)throw Error("Bounded native image attach admission required");
 if(!markerBound){markerBound=true;bindHostCapacityWaitMarkerV1();}
 const end=beginAdmissionWaitV1();let lease:ResourceLease;
 try{lease=await acquireQueuedResourceLease({directory,resource:protocol.resource,mode:"exclusive",owner:randomBytes(16).toString("base64url"),signal:request.signal,...request.control===undefined?{}:{control:request.control},timeoutMs:waitMilliseconds});}finally{end();}
 let failed=false,failure:unknown,value:T|undefined;
 const inner=new AbortController(),forward=()=>inner.abort(request.signal.reason),timers:ReturnType<typeof setTimeout>[]=[];
 request.signal.addEventListener("abort",forward,{once:true});if(request.signal.aborted)forward();
 const endAttachWait=enterScriptProcessWaitV1();
 try{
  const settled=Promise.resolve().then(()=>body(inner.signal)).then(result=>({result}),error=>({error})),expired=new Promise<"expired">(done=>{timers.push(setTimeout(()=>done("expired"),holdMilliseconds));}),first=await Promise.race([settled,expired]);
  if(first==="expired"){
   const deadline=new NativeImageAttachDeadlineErrorV1(holdMilliseconds);inner.abort(deadline);
   await Promise.race([settled,new Promise<void>(done=>{timers.push(setTimeout(done,graceMilliseconds));})]);
   failed=true;failure=deadline;
  }else if("error" in first){failed=true;failure=first.error;}
  else value=first.result;
 }finally{endAttachWait();for(const timer of timers)clearTimeout(timer);request.signal.removeEventListener("abort",forward);}
 try{lease.release();}catch(error){if(!failed)throw error;throw new AggregateError([failure,error],"Native image attach and its admission release failed");}
 if(failed)throw failure;
 return value as T;
}

/** 🧵️ Wraps a command runner so that only its attach calls queue for the machine-wide slot, each call on its own: the recovery attach of a killed kick is admitted like the first one, the tool calls between them are not. */
export function admitNativeImageAttachRunnerV1(run:NativeImageAttachRunnerV1,request:NativeImageAttachAdmissionV1):NativeImageAttachRunnerV1{
 return (program,args)=>nativeImageAttachCommandV1(program,args)?withNativeImageAttachAdmissionV1(request,signal=>run(program,args,signal)):run(program,args);
}
