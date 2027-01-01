import{admissionWaitRelayEnvironmentV1,createAdmissionWaitRelayV1,createAdmissionWaitFilterV1,stripAdmissionWaitRecordsV1}from"../../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import{requireIssuedResourceControlV1,withIssuedResourceOperationV1,withRequestedIssuedResourceControlV1,scriptResourceProcessEnvironmentV1,CallerBudgetExhaustedV1,ResourceLoanDeadlineExhaustedV1,firstFailureLanguagesV1}from"../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import{readOwnedCommandInputV1,type OwnedCommandInputV1}from"./📥️input/🟦️.ts";
export type{OwnedCommandInputV1}from"./📥️input/🟦️.ts";
import {spawn} from "node:child_process";
import {spawnOwnedBunCommandV1,readOwnedCommandAuxiliaryInputV1,publishOwnedAuxiliaryInputV1,OwnedAuxiliaryPublicationFailureV1,type OwnedCommandAuxiliaryInputV1,type OwnedAuxiliaryPipeV1} from "../📥️auxiliary/🟦️.ts";
import {routeRegisteredCommandV1} from "../../🧰️tools/🔌️funnel/🟦️.ts";
import {StringDecoder} from "node:string_decoder";
import {terminateOwnedChildTree} from "../../🪓️termination/🟦️.ts";
import {reapWithParentV1} from "../../🪓️termination/🧹️reaper/🟦️.ts";
import {checkResourceLeaseControl,type ResourceLeaseControl} from "../../🔒️leases/🟦️.ts";
/** 🏁️ Admits a child that already terminated on its own: only cancellation still refuses it, because the deadline is enforced while the child runs and an expired loan must not discard a finished command (a 41 minute cargo build that exited 0 was refused after the fact). */
export function requireCompletedCaptureAuthorityV1(control:ResourceLeaseControl|undefined,signal?:AbortSignal):void{control?.signal.throwIfAborted();signal?.throwIfAborted();}
import {validateJsonSchemaSubset} from "../../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import outputSchema from "../🧬️schema/📬️output.json" with {type:"json"};
import channelSchema from "./📡️channel/🧬️schema/🔣️.json" with {type:"json"};
import { refuseProcessV1 } from "../../📖️texts/🟦️.ts";
import{isAbsolute}from"node:path";
import{ownedChildLostErrorV1,settleOwnedChildV1}from"../🏁️settlement/🟦️.ts";
import{ownedCaptureIncompleteV1}from"./🩺️settlement/🟦️.ts";

/** 🧬️ Carries finite stream facts without arguments, environment or captured payload. */
export type OwnedCommandEncodingContextV1=Readonly<{version:1;kind:"output-encoding";program:string;programTruncated:boolean;stream:"stdout"|"stderr";phase:"chunk"|"final";streamBytes:number;observedBytes:number}>;
/** 🔎️ Retains a validated bounded encoding cause from an actual child diagnostic before tail truncation. */
export function readOwnedCommandEncodingContextV1(text:string):OwnedCommandEncodingContextV1|undefined {
 const policy=schema.definitions.EncodingProtocol.const;let start=text.indexOf(policy.marker);
 while(start>=0){const tail=text.slice(start+policy.marker.length,start+policy.marker.length+policy.maximumCharacters),line=tail.split("\n",1)[0]!;try{const row:unknown=JSON.parse(line);if(!validateJsonSchemaSubset(schema.definitions.OutputEncoding,row).length)return Object.freeze({...row as OwnedCommandEncodingContextV1});}catch{}start=text.indexOf(policy.marker,start+policy.marker.length);}
}
/** 🧬️ Preserves fatal decoder identity while retaining exact bounded stream context. */
function decodeOwnedCommandTextV1(decoder:TextDecoder,chunk:Uint8Array|undefined,program:string,stream:"stdout"|"stderr",phase:"chunk"|"final",streamBytes:number,observedBytes:number):string {
 try{return phase==="final"?decoder.decode():decoder.decode(chunk,{stream:true});}catch(error){if(error instanceof Error){const cause:OwnedCommandEncodingContextV1=Object.freeze({version:1,kind:"output-encoding",program:program.length>256?program.slice(-256):program,programTruncated:program.length>256,stream,phase,streamBytes,observedBytes});Object.defineProperty(error,"cause",{value:cause,configurable:true});error.message+=" "+schema.definitions.EncodingProtocol.const.marker+JSON.stringify(cause);}throw error;}
}
/** 📪️ Preserves both complete UTF8 streams and the actual native terminal values. */
export type OwnedCommandCaptureV1=Readonly<{version:1;stdout:string;stderr:string;status:number|null;signal:string|null}>;
/** 📏️ Carries bounded overflow DATA without argv, output payload or ordinary execution authority. */
export type OwnedCommandCaptureOverflowV1=Readonly<{version:1;kind:"output-limit";program:string;programTruncated:boolean;stream:"stdout"|"stderr";observedBytes:number;observedLines:number;maximumBytes:number;maximumLines:number}>;
type CaptureOutputCountersV1={bytes:number;lines:number;open:{stdout:boolean;stderr:boolean}};
/** 🧮️ Counts raw bytes and logical lines across both independently continued output streams. */
function advanceOwnedCommandCaptureCountersV1(state:CaptureOutputCountersV1,chunk:Uint8Array,stream:"stdout"|"stderr"):void{state.bytes+=chunk.length;for(const byte of chunk){if(!state.open[stream])state.lines++;state.open[stream]=byte!==10;}}
/** 🎛️ Supplies finite output custody and the actual existing operation control. */
/** 🔭️ Hands a caller the pid of the spawned child and the function that terminates its process tree (the capture then answers the terminal status and signal of the killed tree like any other, it is no refusal); the caller answers the function that lets go of the child, called when the capture ends. */
export type OwnedCommandSpawnHookV1=(pid:number,kill:()=>void)=>(()=>void)|void;
export type OwnedCommandCaptureOptionsV1=Readonly<{control:ResourceLeaseControl;output:Readonly<{maximumBytes:number;maximumLines:number;overflow?:"refuse"|"elide"}>;input?:OwnedCommandInputV1|OwnedCommandInputFramesV1;auxiliaryInput?:OwnedCommandAuxiliaryInputV1;env?:Readonly<Record<string,string|undefined>>;onSpawn?:OwnedCommandSpawnHookV1;stderrSink?:OwnedCommandOutputSinkV1}>;
type Options=Readonly<{input?:OwnedCommandInputV1|OwnedCommandInputFramesV1;auxiliaryInput?:OwnedCommandAuxiliaryInputV1;env?:Readonly<Record<string,string|undefined>>;signal?:AbortSignal;control?:ResourceLeaseControl;output?:Readonly<{maximumBytes:number;maximumLines:number;overflow?:"refuse"|"elide"}>;onSpawn?:OwnedCommandSpawnHookV1;stderrSink?:OwnedCommandOutputSinkV1}>;
declare const channelBrand:unique symbol;
/** 📡️ Identifies one privately retained actual child channel only inside its producing callback. */
export interface OwnedCommandChannelV1{readonly pid:number|null;readonly[channelBrand]:true}
/** 🏁️ Records the actual terminal values after the accepted child tree closes. */
export type OwnedCommandTerminalV1=Readonly<{status:number|null;signal:string|null}>;
type ChannelWaiter={resolve:(line:string|null)=>void;reject:(error:unknown)=>void};
type ChannelOwner={control:ResourceLeaseControl;live:boolean;accepting:boolean;ended:boolean;streaming?:boolean;streamingInput?:boolean;sending?:boolean;inputPending?:number;inputEnded?:boolean;lines:string[];waiting:ChannelWaiter[];pending:Set<Promise<unknown>>;failures:unknown[];inputFrames:number;inputBytes:number;diagnostics:()=>string;startStream?:(sinks:OwnedCommandChannelSinksV1)=>Promise<void>;send:(input:OwnedCommandInputV1)=>Promise<void>;finishInput:()=>Promise<void>;terminal:()=>Promise<OwnedCommandTerminalV1>;close:()=>Promise<OwnedCommandTerminalV1>};
type ResidentChannelV1=Readonly<{sinks:OwnedCommandChannelSinksV1;handshakeMilliseconds:number;stop:AbortController}>;
type ChannelRun={body:(channel:OwnedCommandChannelV1)=>Promise<unknown>;value?:unknown;resident?:ResidentChannelV1};
const channelOwners=new WeakMap<OwnedCommandChannelV1,ChannelOwner>(),channelPolicy=Object.freeze({...channelSchema.definitions.Policy.const});
/** 🎞️ An ordered finite sequence of bounded input frames written in order before the child's input ends; a closure bootstrap spans several frames and never needs one unbounded buffer. @see ./📡️channel/🧬️schema/🔣️.json */
export type OwnedCommandInputFramesV1=readonly OwnedCommandInputV1[];
const inputFramesRefusalV1=Object.freeze({en:"Bounded owned child input frames required: at most {frames} frames and {bytes} bytes",de:"Begrenzte Eingabeframes des Kindprozesses erforderlich: höchstens {frames} Frames und {bytes} Bytes"});
function inputFrameBytesV1(frame:OwnedCommandInputV1):Buffer{return"text"in frame?Buffer.from(frame.text,"utf8"):Buffer.from(frame.base64,"base64");}
function refuseInputFramesV1():Error{return Error(firstFailureLanguagesV1(process.env).map(language=>inputFramesRefusalV1[language].replace("{frames}",String(channelPolicy.maximumInputFrames)).replace("{bytes}",String(channelPolicy.maximumInputBytes))).join("\n"));}
function readOwnedCommandInputSequenceV1(value:unknown):OwnedCommandInputV1|OwnedCommandInputFramesV1{
 if(!Array.isArray(value))return readOwnedCommandInputV1(value);
 if(value.length>channelPolicy.maximumInputFrames)throw refuseInputFramesV1();
 const frames=Object.freeze(value.map(frame=>readOwnedCommandInputV1(frame)));let bytes=0;
 for(const frame of frames){bytes+="text"in frame?Buffer.byteLength(frame.text,"utf8"):frame.base64.length/4*3-(frame.base64.endsWith("==")?2:frame.base64.endsWith("=")?1:0);if(bytes>channelPolicy.maximumInputBytes)throw refuseInputFramesV1();}
 return frames;
}
function ownedCommandInputBytesV1(value:OwnedCommandInputV1|OwnedCommandInputFramesV1):Buffer{
 if(!Array.isArray(value))return inputFrameBytesV1(value as OwnedCommandInputV1);
 const parts=(value as OwnedCommandInputFramesV1).map(inputFrameBytesV1),joined=Buffer.concat(parts);for(const part of parts)part.fill(0);return joined;
}
function channelOf(channel:OwnedCommandChannelV1,closing=false):ChannelOwner{const owner=channelOwners.get(channel);if(!owner?.live||!closing&&!owner.accepting)throw Error("Actual live owned command channel required");if(!closing)requireIssuedResourceControlV1(owner.control);return owner;}
function channelFailure<T>(error:unknown):Promise<T>{const failure=Promise.reject<T>(error);void failure.catch(()=>{});return failure;}
function channelEnd(owner:ChannelOwner,failure?:{error:unknown}):void{owner.ended=true;for(const waiter of owner.waiting.splice(0))if(failure)waiter.reject(failure.error);else waiter.resolve(null);}
function channelWork<T>(owner:ChannelOwner,run:()=>Promise<T>):Promise<T>{if(owner.pending.size>=channelPolicy.maximumPendingOperations)throw Error("Finite owned command channel pending limit exceeded");const work=withIssuedResourceOperationV1(owner.control,run);owner.pending.add(work);void work.then(()=>{owner.pending.delete(work);},error=>{owner.accepting=false;if(!owner.failures.length)owner.failures.push(error);owner.pending.delete(work);});return work;}
/** 📥️ Enrolls one bounded line read before waiting on the same actual child. */
export function readOwnedCommandChannelLineV1(channel:OwnedCommandChannelV1):Promise<string|null>{try{const owner=channelOf(channel);if(owner.streaming)throw Error("Owned command output is already streaming");return channelWork(owner,async()=>{const line=owner.lines.length?owner.lines.shift()!:owner.ended?null:await new Promise<string|null>((resolve,reject)=>{owner.waiting.push({resolve,reject});});requireIssuedResourceControlV1(owner.control);return line;});}catch(error){return channelFailure(error);}}
/** 📤️ The backpressured sinks of a live owned command, with optional sequential input. */
export type OwnedCommandChannelSinksV1=Readonly<{stdout:OwnedCommandOutputSinkV1;stderr:OwnedCommandOutputSinkV1;streamInput?:true}>;
/** 🌊️ Changes one live channel from bounded handshake capture to backpressured output delivery. */
export function streamOwnedCommandChannelV1(channel:OwnedCommandChannelV1,sinks:OwnedCommandChannelSinksV1):Promise<void>{try{const owner=channelOf(channel);if(!sinks||typeof sinks.stdout?.write!=="function"||typeof sinks.stderr?.write!=="function"||!owner.startStream)throw Error("Actual owned output sinks required");return channelWork(owner,()=>owner.startStream!(sinks));}catch(error){return channelFailure(error);}}
/** 🎞️ Snapshots a finite immutable frame and retains its real stdin completion before returning. */
export function writeOwnedCommandChannelV1(channel:OwnedCommandChannelV1,input:OwnedCommandInputV1):Promise<void>{try{const owner=channelOf(channel);if(owner.ended||owner.inputEnded||owner.pending.size>=channelPolicy.maximumPendingOperations)throw Error("Finite live owned command channel required");const captured=readOwnedCommandInputV1(input),bytes="text"in captured?Buffer.byteLength(captured.text,"utf8"):captured.base64.length/4*3-(captured.base64.endsWith("==")?2:captured.base64.endsWith("=")?1:0);if(owner.streamingInput){
 if(owner.sending)throw Error("Sequential owned command input required");
 owner.sending=true;
 const work=channelWork(owner,()=>owner.send(captured)).finally(()=>{owner.sending=false;});
 void work.catch(()=>{});return work;
 }if(owner.inputFrames>=channelPolicy.maximumInputFrames||owner.inputBytes+bytes>channelPolicy.maximumInputBytes)throw Error("Owned command channel input frame or byte limit exceeded");const work=channelWork(owner,()=>owner.send(captured));owner.inputFrames++;owner.inputBytes+=bytes;owner.inputPending=(owner.inputPending??0)+1;const tracked=work.finally(()=>{owner.inputPending=(owner.inputPending??1)-1;});void tracked.catch(()=>{});return tracked;}catch(error){return channelFailure(error);}}
/** 🔚️ Finishes the original child's input and leaves its output and lifetime attached. */
export function finishOwnedCommandChannelInputV1(channel:OwnedCommandChannelV1):Promise<void>{
 try{
  const owner=channelOf(channel);
  if(owner.inputEnded||owner.sending||(owner.inputPending??0)!==0)throw Error("Live sequential input must settle before EOF");
  if(owner.pending.size>=channelPolicy.maximumPendingOperations)throw Error("Finite owned command channel pending limit exceeded");
  owner.inputEnded=true;
  try{return channelWork(owner,owner.finishInput);}catch(error){owner.inputEnded=false;throw error;}
 }catch(error){return channelFailure(error);}
}
/** 🖥️ Awaits actual child closure under its unchanged Original without terminating a live child. */
export function readOwnedCommandChannelTerminalV1(channel:OwnedCommandChannelV1):Promise<OwnedCommandTerminalV1>{try{const owner=channelOf(channel);return channelWork(owner,owner.terminal);}catch(error){return channelFailure(error);}}
/** 🧹️ Joins only this preaccepted child and its accepted operations without creating ordinary authority. */
export function closeOwnedCommandChannelV1(channel:OwnedCommandChannelV1):Promise<OwnedCommandTerminalV1>{try{return channelOf(channel,true).close();}catch(error){return channelFailure(error);}}
/** 📝️ Copies bounded cached stderr DATA while its exact accepted child scope remains live. */
export function readOwnedCommandChannelDiagnosticsV1(channel:OwnedCommandChannelV1):string{return channelOf(channel,true).diagnostics();}
/** 🪢️ Uses the same private capture owner for finite interactive transport and actual terminal drainage. */
export function withOwnedCommandChannelV1<T>(command:string,args:readonly string[],cwd:string,options:Omit<OwnedCommandCaptureOptionsV1,"input">,body:(channel:OwnedCommandChannelV1)=>Promise<T>):Promise<Readonly<{value:T;capture:OwnedCommandCaptureV1}>>{const conversation:ChannelRun={body};const work=startCapture(command,args,cwd,options,true,conversation).then(({result})=>Object.freeze({value:conversation.value as T,capture:result}));void work.catch(()=>{});return work;}

/** 🛰️ Bounds a resident child's handshake and then retains its streamed output and terminal under the same Original. */
export function withOwnedResidentCommandChannelV1(command:string,args:readonly string[],cwd:string,options:Omit<OwnedCommandCaptureOptionsV1,"input">&Readonly<{sinks:OwnedCommandChannelSinksV1;handshakeMilliseconds?:number}>,handshake:(channel:OwnedCommandChannelV1)=>Promise<void>):Promise<Readonly<{value:OwnedCommandTerminalV1;capture:OwnedCommandCaptureV1}>>{
 const {sinks,handshakeMilliseconds=channelPolicy.residentHandshakeMilliseconds,...capture}=options;
 const stop=new AbortController(),conversation:ChannelRun={body:handshake,resident:{sinks,handshakeMilliseconds,stop}};
 const run=async()=>withRequestedIssuedResourceControlV1(capture.control,0,control=>startCapture(command,args,cwd,{...capture,control},true,conversation),stop.signal);
 const work=run().then(({result})=>Object.freeze({value:conversation.value as OwnedCommandTerminalV1,capture:result}));
 void work.catch(()=>{});return work;
}

/** 🔐️ Admits separated terminal evidence without replacing missing native status or signal. */
export function readOwnedCommandCaptureV1(value:unknown):OwnedCommandCaptureV1{if(validateJsonSchemaSubset(schema,value).length)throw Error("Complete owned separated capture required");return Object.freeze({...value as OwnedCommandCaptureV1});}

/** 📤️ Accepts one already bounded captured payload without exposing a platform stream type. */
export interface OwnedCommandOutputSinkV1{write(text:string,complete:(error?:Error|null)=>void):unknown}
/** 🖨️ Awaits actual payload delivery under the same nonrenewable Original deadline and cancellation. */
export async function writeOwnedCommandOutputV1(sink:OwnedCommandOutputSinkV1,text:string,control:ResourceLeaseControl):Promise<void>{
 checkResourceLeaseControl(control);if(typeof sink.write!=="function"||typeof text!=="string")throw Error("Actual owned output sink and payload required");const remaining=control.remainingMilliseconds();
 await new Promise<void>((accept,reject)=>{let settled=false,timer:ReturnType<typeof setTimeout>|undefined;const emitter=sink as Partial<NodeJS.EventEmitter>,refused=(error:unknown)=>finish(error),finish=(error?:unknown)=>{if(settled)return;settled=true;if(timer)clearTimeout(timer);control.signal.removeEventListener("abort",abort);if(!error)emitter.removeListener?.("error",refused);error?reject(error):accept();},abort=()=>finish(control.signal.reason??Error("Original output cancelled"));control.signal.addEventListener("abort",abort,{once:true});if(remaining!==null)timer=setTimeout(()=>finish(new ResourceLoanDeadlineExhaustedV1("Original output deadline exhausted")),remaining);if(control.signal.aborted){abort();return;}emitter.once?.("error",refused);try{sink.write(text,error=>finish(error));}catch(error){finish(error);}});
 checkResourceLeaseControl(control);
}

/** 🧺️ Shares one actual process owner between bounded separated results and bounded diagnostic tails. */
export function captureOwnedCommandBodyV1(command:string,args:readonly string[],cwd:string,options:Options,separated:boolean):Promise<Readonly<{result:OwnedCommandCaptureV1;tail:string}>>{return startCapture(command,args,cwd,options,separated);}
type Captured=Readonly<{result:OwnedCommandCaptureV1;tail:string}>;
const unavailableSpawnCodes=new Set(schema.definitions.UnavailableObservationSpawn.enum);

function startCapture<T=never>(command:string,args:readonly string[],cwd:string,options:Options,separated:boolean,conversation?:ChannelRun,observation?:{unavailable:T}):Promise<Captured|T>{
 try{
  const control=options.control;
  if(separated){if(!control)throw Error("Actual separated capture control required");requireIssuedResourceControlV1(control);}
  const input=options.input,auxiliary=options.auxiliaryInput===undefined?undefined:readOwnedCommandAuxiliaryInputV1(options.auxiliaryInput),output=options.output,environment=options.env,signal=options.signal;
  if(input!==undefined){if(!control)throw Error("Actual input capture control required");requireIssuedResourceControlV1(control);}
  if(options.stderrSink&&(!separated||!control||!output||output.overflow==="elide"||conversation||typeof options.stderrSink.write!=="function"))throw Error("Bounded separated stderr capture sink required");
  if(auxiliary!==undefined){if(!control||!conversation)throw Error("Actual owned channel control required for auxiliary source");requireIssuedResourceControlV1(control);}
  const captured=Object.freeze({...(control?{control}:{}),...(signal?{signal}:{}),...(options.onSpawn?{onSpawn:options.onSpawn}:{}),...(options.stderrSink?{stderrSink:options.stderrSink}:{}),...(input===undefined?{}:{input:readOwnedCommandInputSequenceV1(input)}),...(auxiliary===undefined?{}:{auxiliaryInput:auxiliary}),...(output?{output:Object.freeze({...output})}:{}),...(environment?{env:Object.freeze({...environment})}:{})}),argv=Object.freeze([...args]);
  if(conversation){
   const remaining=control?.remainingMilliseconds(),resident=conversation.resident;
   if(resident&&(validateJsonSchemaSubset(channelSchema.definitions.ResidentHandshakeMilliseconds,resident.handshakeMilliseconds).length||!resident.sinks||resident.sinks.streamInput===true||typeof resident.sinks.stdout?.write!=="function"||typeof resident.sinks.stderr?.write!=="function"))throw Error("Bounded resident handshake and actual owned output sinks required");
   if(!control||remaining===undefined||remaining===null&&!resident||remaining!==null&&remaining<1||input!==undefined||typeof conversation.body!=="function"||typeof command!=="string"||command.length>256||command.includes("\0")||typeof cwd!=="string"||cwd.length>256||!isAbsolute(cwd)||cwd.includes("\0")||argv.length>channelPolicy.maximumArguments||argv.some(arg=>typeof arg!=="string"||arg.includes("\0"))||argv.reduce((total,arg)=>total+Buffer.byteLength(arg,"utf8"),0)>channelPolicy.maximumArgumentBytes)throw Error("Finite owned interactive command and actual Original control required");
  }
  const run=async()=>{
   try{return await captureOwnedCommandLiveV1(command,argv,cwd,captured,separated,conversation);}
   catch(error){
    const system=error as NodeJS.ErrnoException;
    if(!observation||!control||!unavailableSpawnCodes.has(system?.code??"")||!/^(?:posix_)?spawn(?: |$)/u.test(system.syscall??""))throw error;
    checkResourceLeaseControl(control);
    return observation.unavailable;
   }
  };
  if(separated||captured.input){if(!captured.control)throw Error("Actual input capture control required");return withIssuedResourceOperationV1(captured.control,run);}
  return run();
 }catch(error){const failure=Promise.reject(error);void failure.catch(()=>{});return failure;}
}
async function captureOwnedCommandLiveV1(command:string,args:readonly string[],cwd:string,options:Options,separated:boolean,conversation?:ChannelRun):Promise<Readonly<{result:OwnedCommandCaptureV1;tail:string}>>{
 const request=options.input,auxiliary=options.auxiliaryInput,argv=[...args];options=Object.freeze({...options,...(options.output?{output:Object.freeze({...options.output})}:{}),...(options.env?{env:Object.freeze({...options.env})}:{})});
 if(options.output&&validateJsonSchemaSubset(outputSchema,options.output).length)throw Error("Owned data capture requires complete output limits");
 if(request&&!options.control||separated&&(!options.control||!options.output||options.output.maximumBytes>schema.properties.stdout.maxLength||options.output.maximumLines>schema.properties.stderr.maxLength))throw Error("Separated capture and input require finite Original control and bounded output",{cause:{version:1,program:command.slice(-256),separated,hasControl:options.control!==undefined,hasInput:request!==undefined,output:options.output}});
 const signal=options.control?.signal??options.signal;
 if(options.control){const remaining=checkResourceLeaseControl(options.control);if(options.signal&&options.signal!==signal)throw Error("Owned capture requires its original signal");if(remaining!==null&&Math.floor(remaining)<1)throw Error("Original compiler admission deadline exhausted");}signal?.throwIfAborted();
 const input=request?ownedCommandInputBytesV1(request):undefined;try{
 const routed=routeRegisteredCommandV1(command,argv,cwd,options.control?scriptResourceProcessEnvironmentV1(options.control,options.env??process.env):options.env??process.env);
 const nativeInput=(input!==undefined||auxiliary!==undefined)&&typeof Bun!=="undefined"&&process.platform!=="win32";
 const child=nativeInput
  ?spawnOwnedBunCommandV1(routed.command,routed.arguments,cwd,admissionWaitRelayEnvironmentV1(routed.environment),{input:conversation?"pipe":input??"inherit",output:true,...auxiliary?{auxiliary:true as const}:{}})
  :spawn(routed.command,[...routed.arguments],{cwd,env:admissionWaitRelayEnvironmentV1(routed.environment) as NodeJS.ProcessEnv,shell:false,detached:process.platform!=="win32",stdio:[input||conversation?"pipe":"ignore","pipe","pipe",...auxiliary?["pipe" as const]:[]],windowsHide:true});
 const unreap=reapWithParentV1(child.pid);
 let failed=false,stopped:unknown,closed=false,channel:ChannelOwner|undefined,rejectResidentHandshake:((error:unknown)=>void)|undefined;
 const stop=(cause:unknown)=>{if(!failed){failed=true;stopped=cause;rejectResidentHandshake?.(cause);conversation?.resident?.stop.abort(cause);}if(channel){channel.accepting=false;channelEnd(channel,{error:stopped});}if(!closed)terminateOwnedChildTree(child);};
 const auxiliaryPipe=("auxiliary" in child?child.auxiliary:("stdio" in child?child.stdio[3]:undefined)) as OwnedAuxiliaryPipeV1|undefined;
 const auxiliaryPublication=auxiliary?publishOwnedAuxiliaryInputV1(auxiliaryPipe,auxiliary.text,(error,phase)=>stop(new OwnedAuxiliaryPublicationFailureV1(error,phase))):Promise.resolve();
 const release=options.onSpawn!==undefined&&child.pid!==undefined?options.onSpawn(child.pid,()=>{if(!closed)terminateOwnedChildTree(child);}):undefined;
 const terminal=new Promise<OwnedCommandTerminalV1>(accept=>{child.once("error",stop);void settleOwnedChildV1(child,command).then(row=>{closed=true;if(row.kind==="lost")stop(ownedChildLostErrorV1(command,child.pid));else{const incomplete=ownedCaptureIncompleteV1(row,command);if(incomplete)stop(incomplete);}if(channel)channelEnd(channel,failed?{error:stopped}:undefined);accept(Object.freeze({status:row.code,signal:row.signal}));});});
 const started=performance.now(),streams={stdout:"",stderr:""},rawBytes={stdout:0,stderr:0},counters:CaptureOutputCountersV1={bytes:0,lines:0,open:{stdout:false,stderr:false}},decoders={stdout:new StringDecoder("utf8"),stderr:new StringDecoder("utf8")},strict={stdout:new TextDecoder("utf-8",{fatal:true}),stderr:new TextDecoder("utf-8",{fatal:true})};
 let tail="",timer:ReturnType<typeof setTimeout>|undefined,publication=Promise.resolve(),inputPublication=Promise.resolve(),result:{status:number|null;signal:string|null}|undefined;
 const abort=()=>{if(!failed)stop(signal?.reason??Error("Original capture cancelled"));};
 const awaitOriginal=async(body:Promise<void>)=>{const control=options.control;if(!control)throw Error("Actual capture control required");let expiry:ReturnType<typeof setTimeout>|undefined,remove=()=>{},failure:{error:unknown}|undefined;try{const remaining=checkResourceLeaseControl(control),interrupted=new Promise<never>((_,reject)=>{const abort=()=>reject(control.signal.reason);control.signal.addEventListener("abort",abort,{once:true});remove=()=>control.signal.removeEventListener("abort",abort);if(control.signal.aborted)abort();if(remaining!==null)expiry=setTimeout(()=>reject(new ResourceLoanDeadlineExhaustedV1("Original capture deadline exhausted")),remaining);});await Promise.race([body,interrupted]);checkResourceLeaseControl(control);}catch(error){failure={error};stop(error);}finally{clearTimeout(expiry);remove();}try{await body;}catch(error){if(!failure)failure={error};}if(failure)throw failure.error;};
 let lineBuffer="",channelToken:OwnedCommandChannelV1|undefined,channelClosing:Promise<OwnedCommandTerminalV1>|undefined,streamSinks:OwnedCommandChannelSinksV1|undefined;
 const offer=(text:string)=>{if(!channel||channel.ended)return;lineBuffer+=text;let boundary:number;while((boundary=lineBuffer.indexOf("\n"))>=0){const line=lineBuffer.slice(0,boundary).replace(/\r$/u,"");lineBuffer=lineBuffer.slice(boundary+1);const waiter=channel.waiting.shift();if(waiter)waiter.resolve(line);else channel.lines.push(line);}};
 const flushChannel=()=>{if(!channel||channel.ended)return;if(lineBuffer){const waiter=channel.waiting.shift();if(waiter)waiter.resolve(lineBuffer);else channel.lines.push(lineBuffer);lineBuffer="";}channelEnd(channel,failed?{error:stopped}:undefined);};
 if(conversation){const control=options.control!;channel={control,live:true,accepting:true,ended:false,lines:[],waiting:[],pending:new Set(),failures:[],inputFrames:0,inputBytes:0,diagnostics:()=>streams.stderr,send:async request=>{const buffer="text"in request?Buffer.from(request.text,"utf8"):Buffer.from(request.base64,"base64");try{const stdin=child.stdin;if(!stdin)throw Error("Actual interactive child input required");const publishing=new Promise<void>((accept,reject)=>{let settled=false;const finish=(error?:Error|null)=>{if(settled)return;settled=true;stdin.removeListener("error",onError);stdin.removeListener("close",onClose);error?reject(error):accept();},onError=(error:Error)=>finish(error),onClose=()=>finish(Error("Owned interactive input closed before completion"));stdin.once("error",onError);stdin.once("close",onClose);try{stdin.write(buffer,finish);}catch(error){settled=true;stdin.removeListener("error",onError);stdin.removeListener("close",onClose);reject(error);}});void publishing.catch(stop);await awaitOriginal(publishing);}finally{buffer.fill(0);}},finishInput:async()=>{
  const stream=child.stdin;if(!stream||stream.destroyed)throw refuseProcessV1("invalid","owned-execution.actual-child-input-channel-required");
  await awaitOriginal(new Promise<void>((accept,reject)=>{
   const finish=(error?:Error|null)=>{stream.off("error",finish);stream.off("close",closed);if(error)reject(error);else accept();};
   const closed=()=>finish(Error("Owned child input closed before EOF"));
   stream.once("error",finish);stream.once("close",closed);stream.end(finish);
  }));
 },terminal:async()=>{await awaitOriginal(terminal.then(()=>{}));if(failed)throw stopped;requireIssuedResourceControlV1(control);return await terminal;},close:()=>{if(channelClosing)return channelClosing;channel!.accepting=false;channelEnd(channel!);channelClosing=(async()=>{try{if(!closed){if(child.stdin&&!child.stdin.destroyed)child.stdin.end();terminateOwnedChildTree(child);}}catch(error){stop(error);}while(channel!.pending.size)await Promise.allSettled([...channel!.pending]);return await terminal;})();void channelClosing.catch(()=>{});return channelClosing;}};channelToken=Object.freeze({pid:child.pid??null})as OwnedCommandChannelV1;channelOwners.set(channelToken,channel);child.stdin?.on("error",error=>{if(channel?.accepting)stop(error);});}
 if(channel)channel.startStream=async sinks=>{
  if(!channel||channel.streaming||channel.ended||lineBuffer||channel.lines.length||channel.waiting.length)throw refuseProcessV1("invalid","owned-execution.drained-live-owned-handshake-required-before-streaming");
  if(conversation?.resident&&(sinks!==conversation.resident.sinks||sinks.streamInput===true))throw refuseProcessV1("invalid","owned-execution.exact-resident-output-sinks-required");
  child.stdout?.pause();child.stderr?.pause();channel.streaming=true;channel.streamingInput=sinks.streamInput===true;streamSinks=sinks;
  try{if(streams.stderr)await writeOwnedCommandOutputV1(sinks.stderr,streams.stderr,channel.control);streams.stderr="";}catch(error){stop(error);throw error;}
  finally{if(!failed){child.stdout?.resume();child.stderr?.resume();}}
 };
 const sendStream=(text:string,stream:"stdout"|"stderr"):void=>{
  if(!text)return;if(!channel||!streamSinks)throw refuseProcessV1("invalid","owned-execution.live-owned-output-stream-required");
  const output=child[stream];output?.pause();
  const work=channelWork(channel,()=>writeOwnedCommandOutputV1(streamSinks![stream],text,channel!.control));
  void work.then(()=>{if(!failed)output?.resume();},error=>{stop(error);});
 };
 const stderrFilter=options.stderrSink?createAdmissionWaitFilterV1():undefined;let stderrPublication=Promise.resolve(),stderrPending=0;
 const publishStderr=(text:string)=>{if(!text||!options.stderrSink)return;child.stderr?.pause();stderrPending++;stderrPublication=stderrPublication.then(()=>writeOwnedCommandOutputV1(options.stderrSink!,text,options.control!)).catch(stop).finally(()=>{if(--stderrPending===0&&!failed)child.stderr?.resume();});};
 const progress=async()=>{if(closed||!options.control)return;try{const remaining=checkResourceLeaseControl(options.control);if(separated){const publishing=Promise.resolve(options.control.publish({resource:command,mode:"shared",elapsedMs:performance.now()-started}));await awaitOriginal(publishing);await awaitOriginal(options.control.yieldContinuation());}if(!closed)timer=setTimeout(()=>{publication=progress();},Math.min(remaining??1000,1000));}catch(error){stop(error);}};
 const elide=options.output?.overflow==="elide"&&separated,half=elide?Math.max(1,Math.floor((options.output!.maximumBytes-256)/2)):0,kept={stdout:{head:"",tail:"",dropped:0},stderr:{head:"",tail:"",dropped:0}};
 const append=(text:string,stream:"stdout"|"stderr")=>{if(elide){const row=kept[stream];if(row.head.length<half){const take=text.slice(0,half-row.head.length);row.head+=take;text=text.slice(take.length);}row.tail+=text;if(row.tail.length>half){row.dropped+=row.tail.length-half;row.tail=row.tail.slice(-half);}return;}streams[stream]=separated?streams[stream]+text:(streams[stream]+text).slice(-65536);tail=separated?"":options.output?tail+text:(tail+text).slice(-65536);};
 const capture=(chunk:Buffer,stream:"stdout"|"stderr")=>{if(failed)return;try{if(streamSinks&&chunk.length>channelPolicy.maximumStreamChunkBytes)throw refuseProcessV1("invalid","owned-execution.bounded-owned-output-stream-chunk-required");rawBytes[stream]+=chunk.length;if(options.output&&!elide&&!streamSinks){advanceOwnedCommandCaptureCountersV1(counters,chunk,stream);if(counters.bytes>options.output.maximumBytes||counters.lines>options.output.maximumLines){const cause:OwnedCommandCaptureOverflowV1=Object.freeze({version:1,kind:"output-limit",program:command.length>256?command.slice(-256):command,programTruncated:command.length>256,stream,observedBytes:counters.bytes,observedLines:counters.lines,maximumBytes:options.output.maximumBytes,maximumLines:options.output.maximumLines});throw new CallerBudgetExhaustedV1(`Owned data capture output limit exceeded: ${cause.program} ${stream} ${cause.observedBytes}/${cause.maximumBytes} bytes ${cause.observedLines}/${cause.maximumLines} lines`,{cause});}}const text=separated?decodeOwnedCommandTextV1(strict[stream],chunk,command,stream,"chunk",rawBytes[stream],rawBytes.stdout+rawBytes.stderr):decoders[stream].write(chunk);if(streamSinks)sendStream(text,stream);else{append(text,stream);if(stream==="stdout")offer(text);else if(stderrFilter)publishStderr(stderrFilter.push(text));}}catch(error){stop(error);}};
 try{
  signal?.addEventListener("abort",abort,{once:true});if(signal?.aborted)abort();
  const admissionRelay=createAdmissionWaitRelayV1();child.once("close",admissionRelay.end);child.once("exit",admissionRelay.end);
  for(const stream of ["stdout","stderr"]as const){const output=child[stream];if(!output)throw refuseProcessV1("invalid","owned-execution.actual-child-output-channel-required");output.on("data",chunk=>{capture(chunk,stream);if(stream==="stderr")admissionRelay.feed(chunk);});output.once("error",stop);output.once("end",()=>{if(failed)return;try{const text=separated?decodeOwnedCommandTextV1(strict[stream],undefined,command,stream,"final",rawBytes[stream],rawBytes.stdout+rawBytes.stderr):decoders[stream].end();if(streamSinks)sendStream(text,stream);else{append(text,stream);if(stream==="stdout")offer(text);}if(stream==="stderr"&&stderrFilter)publishStderr(stderrFilter.push(text)+stderrFilter.flush());if(stream==="stdout")flushChannel();}catch(error){stop(error);}});}
  if(input&&!nativeInput){const stdin=child.stdin;if(!stdin)throw refuseProcessV1("invalid","owned-execution.actual-child-input-channel-required");inputPublication=new Promise<void>((accept,reject)=>{let settled=false;const failure=(error:unknown)=>{if(!settled){settled=true;reject(error);}};stdin.once("error",failure);stdin.once("close",()=>{if(!settled)failure(refuseProcessV1("failed","owned-execution.owned-child-input-closed-before-publication"));});stdin.end(input,()=>{if(!settled){settled=true;accept();}});});void inputPublication.catch(stop);}
  if(options.control){const remaining=checkResourceLeaseControl(options.control);timer=setTimeout(()=>{publication=progress();},Math.min(remaining??1000,1000));}if(conversation){try{
    if(conversation.resident){
     let expiry:ReturnType<typeof setTimeout>|undefined;
     try{
      const interruption=new Promise<never>((_,reject)=>{
       rejectResidentHandshake=reject;
       expiry=setTimeout(()=>reject(new ResourceLoanDeadlineExhaustedV1("Owned resident handshake deadline exhausted")),conversation.resident!.handshakeMilliseconds);
      });
      if(failed)rejectResidentHandshake!(stopped);
      await Promise.race([interruption,Promise.resolve().then(()=>{if(failed)throw stopped;return conversation.body(channelToken!);})]);
      if(!channel!.streaming)throw refuseProcessV1("invalid","owned-execution.resident-handshake-must-attach-owned-output-sinks");
      if(failed)throw stopped;
      channel!.inputEnded=true;
     }finally{clearTimeout(expiry);rejectResidentHandshake=undefined;}
     conversation.value=await readOwnedCommandChannelTerminalV1(channelToken!);
    }else conversation.value=await conversation.body(channelToken!);
   }catch(error){stop(error);}finally{await channel!.close();if(!failed&&channel!.failures.length)stop(channel!.failures[0]);}}result=await terminal;
 }catch(error){stop(error);result=await terminal;}
 finally{unreap();if(release)release();clearTimeout(timer);signal?.removeEventListener("abort",abort);try{await inputPublication;await auxiliaryPublication;}catch(error){stop(error);}if(channel){await channel.close();channel.accepting=false;channel.live=false;}await publication;await stderrPublication;}
 if(failed)throw stopped;requireCompletedCaptureAuthorityV1(options.control,signal);if(!result)throw refuseProcessV1("invalid","owned-execution.actual-child-terminal-required");if(elide)for(const stream of ["stdout","stderr"]as const){const row=kept[stream];streams[stream]=row.head+(row.dropped>0?`\n[… ${row.dropped} characters elided / ${row.dropped} Zeichen ausgelassen …]\n`:"")+row.tail;}return{result:readOwnedCommandCaptureV1({version:1,...streams,stderr:stripAdmissionWaitRecordsV1(streams.stderr),...result}),tail};
 }finally{input?.fill(0);}
}

/** 🎥️ Captures finite separate streams while joining the actual child before every result or refusal. */
export function captureOwnedCommandResultV1(command:string,args:readonly string[],cwd:string,options:OwnedCommandCaptureOptionsV1):Promise<OwnedCommandCaptureV1>{const result=captureOwnedCommandBodyV1(command,args,cwd,options,true).then(row=>row.result);void result.catch(()=>{});return result;}

/** 🔭️ Captures a bounded observation and returns null when the operating system cannot spawn its probe. */
export function captureOwnedObservationV1(command:string,args:readonly string[],cwd:string,options:Pick<OwnedCommandCaptureOptionsV1,"control"|"output">):Promise<OwnedCommandCaptureV1|null>{
 const result=startCapture(command,args,cwd,options,true,undefined,{unavailable:null}).then(row=>row?.result??null);
 void result.catch(()=>{});
 return result;
}
