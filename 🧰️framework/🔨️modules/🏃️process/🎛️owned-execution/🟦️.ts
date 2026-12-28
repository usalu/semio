import {noticeLanguagesV1} from "../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import{readOwnedCommandAuxiliaryInputV1,publishOwnedAuxiliaryInputV1,spawnOwnedBunCommandV1,OwnedAuxiliaryPublicationFailureV1,type OwnedCommandAuxiliaryInputV1}from"./📥️auxiliary/🟦️.ts";
export {OwnedAuxiliaryPublicationFailureV1}from"./📥️auxiliary/🟦️.ts";
export type{OwnedCommandAuxiliaryInputV1,OwnedAuxiliaryPublicationContextV1,OwnedAuxiliaryPublicationPhaseV1}from"./📥️auxiliary/🟦️.ts";
import {captureOwnedCommandBodyV1,writeOwnedCommandOutputV1,type OwnedCommandInputV1,type OwnedCommandInputFramesV1} from "./📥️capture/🟦️.ts";
import captureSchema from "./📥️capture/🧬️schema/🔣️.json" with {type:"json"};
import {resultStreamV1} from "../🏗️build/📤️output/🟦️.ts";
import {bunTestCeilingV1} from "../🧪️testing/🟨️bun/🧯️ceiling/🟦️.ts";
import {routeRegisteredCommandV1} from "../🧰️tools/🔌️funnel/🟦️.ts";
import {tmpdir} from "node:os";
import {prepareTestCommandV1,testProtocolMessageV1} from "../🧪️testing/🚦️protocol/🟦️.ts";
export {withOwnedCommandChannelV1,withOwnedResidentCommandChannelV1,readOwnedCommandChannelLineV1,readOwnedCommandChannelTerminalV1,writeOwnedCommandChannelV1,finishOwnedCommandChannelInputV1,closeOwnedCommandChannelV1,readOwnedCommandChannelDiagnosticsV1,streamOwnedCommandChannelV1,type OwnedCommandChannelSinksV1,type OwnedCommandChannelV1,type OwnedCommandTerminalV1,writeOwnedCommandOutputV1,type OwnedCommandOutputSinkV1,captureOwnedCommandResultV1,readOwnedCommandEncodingContextV1,readOwnedCommandCaptureV1,type OwnedCommandCaptureV1,type OwnedCommandCaptureOptionsV1,type OwnedCommandSpawnHookV1,type OwnedCommandInputV1,type OwnedCommandInputFramesV1} from "./📥️capture/🟦️.ts";
import { ownedKillRecorderV1, terminateOwnedChildTreeGracefullyV1 } from "../🪓️termination/🟦️.ts";
import { reapWithParentV1 } from "../🪓️termination/🧹️reaper/🟦️.ts";
import { ownedSessionEnvironmentV1, ownedSweepProgramV1, sweepBeforeOwnedCommandV1 } from "../🪓️termination/🧹️session/🟦️.ts";
import { deathCauseV1, findCrashReportV1, killSenderV1, ownedDeathNoteV1, stopRequestSenderV1, wardenKillSenderV1 } from "./🪦️death-note/🟦️.ts";
import { checkResourceLeaseControl, watchResourceLeaseControlDeadlineV1, type ResourceLeaseControl } from "../🔒️leases/🟦️.ts";
import { StringDecoder } from "node:string_decoder";
import { spawn } from "node:child_process";
import {closeSync,openSync} from "node:fs";
import { requireOwnedChildTerminalV1, settleOwnedChildV1 } from "./🏁️settlement/🟦️.ts";
import {ownedCaptureIncompleteV1} from "./📥️capture/🩺️settlement/🟦️.ts";
import { OwnedCommandFailure } from "./📪️outcome/🟦️.ts";
import { refuseProcessV1 } from "../📖️texts/🟦️.ts";
import type { RepoErrorV1 } from "../🏗️build/🗣️language/🚨️error/🟦️.ts";
import stdoutDestination from "./🧬️schema/📤️stdout.json" with { type: "json" };
import outputSchema from "./🧬️schema/📬️output.json" with { type: "json" };
import heartbeat from "./🧬️schema/📣️heartbeat.json" with { type: "json" };
import processBudgetSchema from "../⏱️budget/🧬️schema/🔣️.json" with { type: "json" };
import {Transform} from "node:stream";
import {CONSENT_STALL_POLICY_V1,consentStallRefusalV1,nativeStepV1,startConsentStallWatchV1,startNativeStallWatchV1,consentStallDefaultV1,type ConsentStallCheckV1} from "./🔐️consent-stall/🟦️.ts";
export {registerConsentStallDefaultV1,type ConsentStallDefaultV1} from "./🔐️consent-stall/🟦️.ts";
export {consentStallDueV1,consentStallRefusalV1,consentStallWindowV1,nativeStallWindowV1,nativeStepV1,processStateV1,startNativeStallWatchV1,type ConsentStallCheckV1,type ConsentStallVerdictV1} from "./🔐️consent-stall/🟦️.ts";
import{requireIssuedResourceControlV1,ResourceLoanDeadlineExhaustedV1}from"../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import{noteScriptProcessActivityV1,admissionWaitRelayEnvironmentV1,createAdmissionWaitRelayV1,createAdmissionWaitFilterV1}from"../🧭️routing/📥️invocation/🏃️process/🐕️watchdog/🟦️.ts";
import{ProgressDeadlineExpiredV1}from"../⏱️budget/🟦️.ts";
import {validateJsonSchemaSubset} from "../../🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
export { OwnedCommandFailure, isOwnedCommandFailureV1, ownedCommandExitCodeV1, readOwnedCommandOutcome, type OwnedCommandOutcome } from "./📪️outcome/🟦️.ts";
/** 🌓️ Names the closed stdout and stderr roles declared by the owned output stream schema. */
export type OwnedCommandStreamV1="stdout"|"stderr";

/** ⏸️ Carries authenticated intervals for the exact owned process. */
export type OwnedCommandPauseV1=Readonly<{suspendedAtMs:number;resumedAtMs?:number;history?:readonly Readonly<{suspendedAtMs:number;resumedAtMs:number}>[]}>;

/** 🎛️ Receives actual output, cancellation and awaited publication ports. `deadline` is the live control whose possibly renewable (progress-aware) deadline supervises the command: it is read again whenever it is believed due, so output, child CPU time and declared waits that renew it keep the command alive, where a remaining time passed as `timeoutMs` would be a fixed wall clock. */
export interface OwnedCommandOptions {
  readonly stdout?: "inherit" | "ignore" | "stderr";
  readonly outputStyle?: "stream" | "stream-without-prefixes" | "static";
  readonly progressIntervalMs?: number;
  readonly control?: ResourceLeaseControl;
  readonly deadline?: ResourceLeaseControl;
  readonly pauseObservation?: Readonly<{start(pid:number): (at:number)=>OwnedCommandPauseV1|undefined}>;
  readonly onSpawn?: (pid:number)=>void;
  readonly input?: string | Uint8Array;
  readonly auxiliaryInput?: OwnedCommandAuxiliaryInputV1;
  readonly diagnosticDescriptor?: 2;
  readonly output?: Readonly<{maximumBytes:number;maximumLines:number;overflow?:"refuse"|"elide";stream?:true}>;
  readonly outputConsumer?: (bytes: Uint8Array, stream: OwnedCommandStreamV1) => unknown;
  /** 🪃️ Rewrites the text of both output streams before anyone sees it (a closed Cargo workspace is turned back into the checkout path); one fresh rewriter per stream. */
  readonly rewrite?: () => Readonly<{push(text: string): string; flush(): string}>;
  readonly env?: Readonly<Record<string, string | undefined>>;
  readonly signal?: AbortSignal;
  readonly onLine?: (line: string,stream:OwnedCommandStreamV1) => void;
  readonly onProgress?: (line: string) => void | Promise<void>;
  readonly consentStall?: Readonly<{root:string;check:ConsentStallCheckV1;noProgressMilliseconds?:number;sampleMilliseconds?:number;checkCooldownMilliseconds?:number}>;
  /** 🧱️ The stall watch of a native step (cargo, rustc, a compiler driver, a linker): a tree without CPU and output for the window ends with the typed stall and its process state; `false` turns it off, nothing else than a native program has it. */
  readonly stall?: false | Readonly<{noProgressMilliseconds?:number;sampleMilliseconds?:number}>;
  /** 🪢️ Names what this command starts that lives on and keeps its output streams (a service, a build server): the streams are then closed by force and the command still succeeds. Without a name a forced close is incomplete output, never a success. */
  readonly leavesRunning?: string;
}


/** 🧺️ Runs one tool without blocking the event loop and without forwarding its output: several tools run at once (jco, wasm-opt, a descriptor emitter, a
 * module probe), so their output is kept as a 64 KiB tail and surfaced only in the failure. Cancellation terminates the tool's process tree, forcefully after 2 s.
 * Resolves with the output tail. */
export async function captureOwnedCommandV1(command: string, args: readonly string[], cwd: string, options: Readonly<{ input?: OwnedCommandInputV1|OwnedCommandInputFramesV1; env?: Readonly<Record<string, string | undefined>>; signal?: AbortSignal; control?: ResourceLeaseControl; output?: OwnedCommandOptions["output"]; acceptedStatuses?:readonly number[]; onSpawn?: (pid:number,kill:()=>void)=>(()=>void)|void; onOutcome?: (outcome:Readonly<{status:number|null;signal:string|null}>)=>void }> = {}): Promise<string> {
 if(options.acceptedStatuses!==undefined&&validateJsonSchemaSubset(captureSchema.definitions.AcceptedStatuses,options.acceptedStatuses,captureSchema).length)throw Error("Valid accepted command statuses required");
 const prepared=prepareTestCommandV1(command,args,options.env??process.env,tmpdir()),started=performance.now(),granted=Object.keys(prepared.environment).length?{...options,env:{...(options.env??process.env),...prepared.environment}}:options;
 let captured:Awaited<ReturnType<typeof captureOwnedCommandBodyV1>>;
 try{captured=await captureOwnedCommandBodyV1(command,prepared.args,cwd,granted,false);}
 catch(error){try{prepared.finish({code:1,signal:null,reason:String(error instanceof Error?error.message:error).slice(0,2000),durationMs:performance.now()-started});}catch{}throw error;}
 const {result,tail}=captured;options.onOutcome?.(result);
 try{prepared.finish({code:result.status,signal:result.signal,durationMs:performance.now()-started});}catch(error){process.stderr.write(testProtocolMessageV1("reportFailed",{reason:String(error)})+"\n");}
 if(result.signal===null&&result.status!==null&&(result.status===0||options.acceptedStatuses?.includes(result.status)===true))return tail;
 const origin=result.signal===null?"":options.signal?.aborted===true?" [ended by this process: its signal was aborted ("+String((options.signal.reason as Error)?.message??options.signal.reason).slice(0,160)+")]":options.control?.signal.aborted===true?" [ended by this process: its lease control was aborted ("+String((options.control.signal.reason as Error)?.message??options.control.signal.reason).slice(0,160)+")]":" [sent from outside this process: neither its signal nor its lease control was aborted; see the stop request notes of "+"repo service host stop"+" and the owner of the process "+process.pid+" (parent "+process.ppid+")]";
 throw new Error(`${command} ${args.join(" ")} exited with status ${result.status} signal ${result.signal}${origin}\n${tail}`);
}

/** ⏱️ Keeps long native queue waits observable until the owning operation completes. */
export function startNativeProgress(label: string, intervalMs = 10_000, output: (line: string) => void = (line) => { process.stderr.write(line + "\n"); }, environment: Readonly<Record<string, string | undefined>> = process.env): () => void {
  const started = Date.now(), languages = nativeProgressLanguagesV1(environment),
    progress = setInterval(() => { const seconds = String(Math.round((Date.now() - started) / 1000)); for (const language of languages) output(heartbeat.const.labels[language].running.replace("{label}", () => label).replace("{seconds}", seconds)); }, intervalMs);
  return () => clearInterval(progress);
}

/** 🌐️ The languages a heartbeat is written in: the one the language protocol chooses, English and German when it chooses none. */
export function nativeProgressLanguagesV1(environment: Readonly<Record<string, string | undefined>>): readonly ("en" | "de")[] {
  return noticeLanguagesV1(heartbeat.const.languages as readonly ("en" | "de")[], environment);
}

/** ⌛️ Checks one monotonic command deadline in intervals within the native timer range. */
export function startOwnedCommandTimeoutV1(milliseconds:number,expire:()=>void):()=>void {
  if(!Number.isSafeInteger(milliseconds)||milliseconds<0||typeof expire!=="function")throw Error("Finite nonnegative safe command timeout and callback required");
  const started=performance.now();let active=milliseconds>0,timer:ReturnType<typeof setTimeout>|undefined;
  const check=():void=>{if(!active)return;const remaining=milliseconds-(performance.now()-started);if(remaining<=0){active=false;expire();}else timer=setTimeout(check,Math.min(processBudgetSchema.$defs.TimerMaximumMilliseconds.const,Math.ceil(remaining)));};
  if(active)check();
  return()=>{active=false;if(timer!==undefined)clearTimeout(timer);};
}

/** ⏳️ Counts only intervals proved before the fixed execution budget was exhausted. */
export function ownedCommandElapsedV1(start:number,at:number,budget:number,pause?:OwnedCommandPauseV1):number {
 let credit=0,end=-Infinity;
 for(const row of pause?[...(pause.history??[]),pause]:[]){
  const from=row.suspendedAtMs,to=row.resumedAtMs??at;
  if(!Number.isFinite(from)||!Number.isFinite(to)||from<end||to<from||from>at||from-start-credit>=budget)break;
  credit+=Math.max(0,Math.min(to,at)-Math.max(start,from));end=to;
 }
 return Math.max(0,at-start-credit);
}

/** 🧭️ The typed refusal of a caller deadline that ended: a progress deadline names its idle or maximum reason in every selected language, a cancelled control is a cancellation, anything else is an exhausted deadline. */
function deadlineRefusalV1(label: string, control: ResourceLeaseControl, reason: unknown): RepoErrorV1 {
  return reason instanceof ProgressDeadlineExpiredV1 ? refuseProcessV1("timeout", "execution.progress-expired", { label, notice: reason.message })
    : control.signal.aborted ? stopRefusalV1(label, "cancelled")
    : refuseProcessV1("timeout", "execution.deadline-exhausted", { label });
}

/** 🛑️ The typed refusal of a stop the owner decided: cancellation, termination, a timeout or an output limit, each with its exit class. */
function stopRefusalV1(label: string, stop: "cancelled" | "SIGTERM" | "timeout" | "output-limit", milliseconds = 0): RepoErrorV1 {
  return stop === "cancelled" ? refuseProcessV1("cancelled", "execution.cancelled", { label })
    : stop === "SIGTERM" ? refuseProcessV1("terminated", "execution.terminated", { label, signal: "SIGTERM" })
    : stop === "timeout" ? refuseProcessV1("timeout", "execution.timed-out", { label, milliseconds })
    : refuseProcessV1("breach", "execution.output-limit", { label });
}

/** 🏃️ Runs a bounded owned command with progress and process-tree cancellation. Its stdout (unless ignored) and stderr are piped and
 * forwarded, never inherited: an inherited pipe shares this Bun process's `O_NONBLOCK`, and a burst from the command then fails with
 * `EAGAIN` once a slow reader lets the pipe fill ([[cargoStreamingStatus]], ticket 26/09/23 W4). */
export async function runOwnedCommand(command: string, args: string[], cwd: string, label: string, timeoutMs: number, options: OwnedCommandOptions = {}): Promise<void> {
  if(options.pauseObservation!==undefined&&!options.deadline)throw Error("Pause observation requires an independent lease deadline");
  if (options.stdout !== undefined && !stdoutDestination.enum.includes(options.stdout)) throw new Error(`${label} has an invalid stdout destination`);
  if(options.output!==undefined&&validateJsonSchemaSubset(outputSchema,options.output).length)throw new Error(`${label} has invalid output limits`);
  if(options.output?.stream&&(options.outputStyle==="static"||options.onLine!==undefined))throw Error(`${label} streaming output cannot buffer or observe unbounded lines`);
  if(options.outputConsumer!==undefined&&(typeof options.outputConsumer!=="function"||options.output===undefined))throw new Error(`${label} output consumer requires finite output limits`);
  if(options.outputStyle!==undefined&&!outputSchema.definitions.Style.enum.includes(options.outputStyle))throw Error(`${label} has an invalid output style`);
  if(options.outputStyle==="static"){if(!options.output||!options.control)throw Error(`${label} static output requires finite limits and actual control`);requireIssuedResourceControlV1(options.control);}
  if(options.diagnosticDescriptor!==undefined&&options.diagnosticDescriptor!==2)throw new Error(`${label} has an invalid diagnostic descriptor`);
  const auxiliary=options.auxiliaryInput===undefined?undefined:readOwnedCommandAuxiliaryInputV1(options.auxiliaryInput);
  if(auxiliary){if(!options.control)throw Error("Actual Original auxiliary input control required");requireIssuedResourceControlV1(options.control);if(options.signal!==undefined&&options.signal!==options.control.signal)throw refuseProcessV1("invalid","owned-execution.same-original-auxiliary-input-signal-required");}
  const commandSignal=auxiliary?options.control!.signal:options.signal;
  if (commandSignal?.aborted) {if(auxiliary||commandSignal.reason instanceof ResourceLoanDeadlineExhaustedV1)throw commandSignal.reason;throw stopRefusalV1(label, "cancelled");}
  const ceiling = bunTestCeilingV1(command, args, cwd, options.env ?? process.env);
  const routed = routeRegisteredCommandV1(command, args, cwd, options.env ?? process.env);
  if(ownedSweepProgramV1(routed.command))await sweepBeforeOwnedCommandV1(routed.command);
  const outputPipe = options.stdout !== "ignore" || options.output !== undefined;
  let descriptor:number|undefined;
  if(options.diagnosticDescriptor===2&&process.platform!=="win32")try{descriptor=openSync("/dev/fd/2","a");}catch{}
  const {bunChild,nativeChild}=(()=>{try{const bunChild = auxiliary && typeof Bun !== "undefined" && process.platform !== "win32"
    ? spawnOwnedBunCommandV1(routed.command, routed.arguments, cwd, { ...admissionWaitRelayEnvironmentV1(routed.environment), ...ceiling?.environment, ...ownedSessionEnvironmentV1() }, {
        input: options.input === undefined ? "inherit" : typeof options.input === "string" ? Buffer.from(options.input) : Uint8Array.from(options.input),
        output: outputPipe,
        auxiliary: true,
        ...(descriptor===undefined?{}:{diagnosticDescriptor:descriptor}),
      })
    : undefined;
  const nativeChild = bunChild ? undefined : spawn(routed.command, [...routed.arguments], { cwd, env: { ...admissionWaitRelayEnvironmentV1(routed.environment), ...ceiling?.environment, ...ownedSessionEnvironmentV1() } as NodeJS.ProcessEnv, detached: process.platform !== "win32", stdio: [options.input === undefined ? "inherit" : "pipe", outputPipe ? "pipe" : "ignore", "pipe", ...(descriptor!==undefined?[auxiliary?"pipe" as const:"ignore" as const,descriptor]:auxiliary?["pipe" as const]:[])], windowsHide: true });return{bunChild,nativeChild};}finally{if(descriptor!==undefined)try{closeSync(descriptor);}catch{}}})();
  const child = bunChild ?? nativeChild!;
  const unreap = reapWithParentV1(child.pid);
  let stopped = "", stopRefusal: RepoErrorV1 | ResourceLoanDeadlineExhaustedV1 | undefined, closed = false, publicationRefused = false, publicationFailure: unknown, interruptPublication!: () => void;
  const pending = new Set<Promise<void>>(), interrupted = new Promise<void>(accept => { interruptPublication = accept; });
  let terminating = false;
  const terminate = (reason: string, refusal?: RepoErrorV1 | ResourceLoanDeadlineExhaustedV1): void => {
    if (!stopped) { stopped = reason; stopRefusal = refusal; }
    interruptPublication();
    bunChild?.auxiliary?.destroy();
    if (!closed && !terminating) { terminating = true; void terminateOwnedChildTreeGracefullyV1(child, { record: ownedKillRecorderV1(label, () => stopped) }).catch(() => undefined); }
  };
  const release = ceiling !== undefined && child.pid !== undefined ? ceiling(child.pid, terminate) : undefined;
  let survivors: Readonly<{ orphans: readonly unknown[] }> | undefined;
  const abort = (): void => commandSignal?.reason instanceof ProgressDeadlineExpiredV1 ? terminate(commandSignal.reason.message, refuseProcessV1("timeout", "execution.progress-expired", { label, notice: commandSignal.reason.message })) : commandSignal?.reason instanceof ResourceLoanDeadlineExhaustedV1 ? terminate(commandSignal.reason.message, commandSignal.reason) : terminate("cancelled", stopRefusalV1(label, "cancelled"));
  const observe = (stream: NodeJS.ReadableStream,source:OwnedCommandStreamV1): void => {
    const decoder = new StringDecoder("utf8");
    let pending = "";
    stream.on("data", (bytes: Buffer) => {
      pending += decoder.write(bytes);
      let boundary: number;
      while ((boundary = pending.indexOf("\n")) >= 0) {
        options.onLine!(pending.slice(0, boundary).replace(/\r$/u, ""),source);
        pending = pending.slice(boundary + 1);
      }
    });
    stream.once("end", () => { pending += decoder.end(); if (pending) options.onLine!(pending,source); });
  };
  let deliveryFailed=false,deliveryFailure:unknown;const deliveryStreams=new Set<NodeJS.EventEmitter>(),deliveryRefused=(error:unknown):void=>{if(!deliveryFailed){deliveryFailed=true;deliveryFailure=error;}terminate("output delivery refused");},watchDelivery=(stream:NodeJS.EventEmitter):void=>{if(!deliveryStreams.has(stream)){deliveryStreams.add(stream);stream.on("error",deliveryRefused);}};
  let outputBytes=0,outputLines=0,outputRefused=false,consumerRefused=false,consumerFailure:unknown;const consumerWork:Promise<PromiseSettledResult<unknown>>[]=[];
  const buffered:{destination:NodeJS.WritableStream;text:string}[]=[];
  const rewriting=(stream:NodeJS.ReadableStream):NodeJS.ReadableStream=>{if(options.rewrite===undefined)return stream;const rewriter=options.rewrite(),decoder=new StringDecoder("utf8");return stream.pipe(new Transform({transform(bytes:Buffer,_encoding,done){done(null,rewriter.push(decoder.write(bytes)));},flush(done){done(null,rewriter.push(decoder.end())+rewriter.flush());}}));};
  const admissionWaitFilterV1=():Transform=>{const filter=createAdmissionWaitFilterV1(),decoder=new StringDecoder("utf8");return new Transform({transform(bytes:Buffer,_encoding,done){done(null,filter.push(decoder.write(bytes)));},flush(done){done(null,filter.flush()+decoder.end());}});};
  const forward=(stream:NodeJS.ReadableStream,destination:NodeJS.WritableStream|undefined,observed:boolean,source:OwnedCommandStreamV1):void=>{
    const limits=options.output;
    let tail=false;
    const admitted:NodeJS.ReadableStream=limits?new Transform({transform(bytes:Buffer,_encoding,done){
      if(outputRefused||consumerRefused){done();return;}
      if(limits.stream){
        const size=Math.min(limits.maximumBytes,limits.maximumLines);
        for(let at=0;at<bytes.length;at+=size){const chunk=bytes.subarray(at,at+size);if(options.outputConsumer)try{const result=options.outputConsumer(chunk,source);if(result!==undefined){if(result&&typeof result==="object"&&typeof(result as PromiseLike<unknown>).then==="function")consumerWork.push(Promise.resolve(result).then(value=>({status:"fulfilled" as const,value}),reason=>({status:"rejected" as const,reason})));throw refuseProcessV1("invalid","owned-execution.output-consumer-must-settle-synchronously-without-a",{label:String(label)});}}catch(error){consumerRefused=true;consumerFailure=error;terminate("output consumer refused");done();return;}this.push(chunk);}
        done();return;
      }
      if(bytes.length>limits.maximumBytes-outputBytes){outputRefused=true;terminate("output byte limit", stopRefusalV1(label, "output-limit"));done();return;}
      let lines=outputLines,open=tail;
      for(const byte of bytes){if(!open)lines++;open=byte!==10;if(lines>limits.maximumLines){outputRefused=true;terminate("output line limit", stopRefusalV1(label, "output-limit"));done();return;}}
      outputBytes+=bytes.length;outputLines=lines;tail=open;
      if(options.outputConsumer)try{const result=options.outputConsumer(bytes,source);if(result!==undefined){if(result&&typeof result==="object"&&typeof(result as PromiseLike<unknown>).then==="function")consumerWork.push(Promise.resolve(result).then(value=>({status:"fulfilled" as const,value}),reason=>({status:"rejected" as const,reason})));throw refuseProcessV1("invalid","owned-execution.output-consumer-must-settle-synchronously-without-a",{label:String(label)});}}catch(error){consumerRefused=true;consumerFailure=error;terminate("output consumer refused");done();return;}done(null,bytes);
    }}):stream;
    if(destination&&options.outputStyle!=="static"){watchDelivery(destination);watchDelivery(admitted);}
    if(options.onLine&&observed)observe(admitted,source);
    if(destination&&options.outputStyle==="static"){const decoder=new StringDecoder("utf8");admitted.on("data",(bytes:Buffer)=>{const text=decoder.write(bytes);if(text)buffered.push({destination,text});});admitted.once("end",()=>{const text=decoder.end();if(text)buffered.push({destination,text});});admitted.resume();}
    else if(destination&&options.outputStyle==="stream"){const decoder=new StringDecoder("utf8"),prefix=`[${label}] `;let beginning=true;const render=(text:string)=>{if(!text)return"";const result=(beginning?prefix:"")+text.replace(/\n(?=[\s\S])/gu,"\n"+prefix);beginning=text.endsWith("\n");return result;},rendered=new Transform({transform(bytes:Buffer,_encoding,done){done(null,render(decoder.write(bytes)));},flush(done){const text=render(decoder.end());if(text)this.push(text);done();}});watchDelivery(rendered);admitted.pipe(rendered).pipe(destination,{end:false});}
    else if(destination)admitted.pipe(destination,{end:false});else (admitted as Transform).resume();
    if(limits)stream.pipe(admitted as Transform);
  };
  let outputAt=0;for(const stream of[child.stdout,child.stderr])stream?.on("data",()=>{outputAt=Date.now();noteScriptProcessActivityV1();});
  const admissionRelay=createAdmissionWaitRelayV1();child.stderr?.on("data",(bytes:Buffer)=>admissionRelay.feed(bytes));child.once("close",admissionRelay.end);child.once("exit",admissionRelay.end);
  let stderrTail="";child.stderr?.on("data",(bytes:Buffer)=>{stderrTail=(stderrTail+bytes.toString("utf8")).slice(-8192);});
  if(child.stdout)forward(rewriting(child.stdout),options.stdout==="ignore"?undefined:options.stdout==="stderr"?process.stderr:resultStreamV1(),options.stdout!=="ignore","stdout");
  forward(rewriting(child.stderr!.pipe(admissionWaitFilterV1())),process.stderr,true,"stderr");
  commandSignal?.addEventListener("abort", abort, { once: true });
  if (commandSignal?.aborted) abort();
  const interrupt = (): void => terminate("SIGINT", stopRefusalV1(label, "cancelled"));
  const stop = (): void => terminate("SIGTERM", stopRefusalV1(label, "SIGTERM"));
  process.once("SIGINT", interrupt);
  process.once("SIGTERM", stop);
  const publish = (line: string): void => {
    const publication = Promise.resolve().then(() => options.onProgress ? options.onProgress(line) : options.stdout === "stderr" ? console.error(line) : console.log(line));
    pending.add(publication);
    publication.then(() => { pending.delete(publication); }, error => {
      publicationRefused = true;
      publicationFailure = error;
      pending.delete(publication);
      terminate("progress publication refused");
    });
  };
  const stopProgress = startNativeProgress(label, options.progressIntervalMs ?? 10_000, publish);
  let abandon!:()=>void;const abandoned=new Promise<"abandoned">(accept=>{abandon=()=>accept("abandoned");});
  const consentStall:NonNullable<typeof options.consentStall>|undefined=options.consentStall??(nativeStepV1(command)?consentStallDefaultV1(cwd):undefined);
  const stopConsentWatch=consentStall===undefined||child.pid===undefined?undefined:startConsentStallWatchV1({pid:child.pid,check:consentStall.check,activityAt:()=>outputAt,noProgressMilliseconds:consentStall.noProgressMilliseconds,sampleMilliseconds:consentStall.sampleMilliseconds,checkCooldownMilliseconds:consentStall.checkCooldownMilliseconds,onVerdict:verdict=>{terminate("consent "+verdict.state,consentStallRefusalV1(label,consentStall.root,verdict));const grace=setTimeout(abandon,CONSENT_STALL_POLICY_V1.abandonGraceMilliseconds);grace.unref();}});
  const stallOptions=options.stall===false?undefined:options.stall;const stopNativeStall=options.stall===false||child.pid===undefined||!nativeStepV1(command)?undefined:startNativeStallWatchV1({pid:child.pid,activityAt:()=>outputAt,noProgressMilliseconds:stallOptions?.noProgressMilliseconds,sampleMilliseconds:stallOptions?.sampleMilliseconds,onVerdict:verdict=>{terminate("stalled",consentStallRefusalV1(label,cwd,verdict,stallOptions?.noProgressMilliseconds));const grace=setTimeout(abandon,CONSENT_STALL_POLICY_V1.abandonGraceMilliseconds);grace.unref();}});
  const pauseStarted=Date.now(),pauseClock=performance.now();let observePause:((at:number)=>OwnedCommandPauseV1|undefined)|undefined;
  try{if(child.pid!==undefined){options.onSpawn?.(child.pid);observePause=options.pauseObservation?.start(child.pid);}}catch{}
  const stopFixed = observePause&&timeoutMs>0 ? (()=>{
    let active=true,timer:ReturnType<typeof setTimeout>|undefined;
    const check=()=>{if(!active)return;const at=pauseStarted+Math.max(0,performance.now()-pauseClock);let pause:OwnedCommandPauseV1|undefined;try{pause=observePause(at);}catch{}const remaining=timeoutMs-ownedCommandElapsedV1(pauseStarted,at,timeoutMs,pause);if(remaining<=0){active=false;terminate(`timeout ${timeoutMs}ms`,stopRefusalV1(label,"timeout",timeoutMs));}else timer=setTimeout(check,Math.min(1000,Math.ceil(remaining)));};
    timer=setTimeout(check,Math.min(timeoutMs,processBudgetSchema.$defs.TimerMaximumMilliseconds.const));return()=>{active=false;if(timer!==undefined)clearTimeout(timer);};
  })() : startOwnedCommandTimeoutV1(timeoutMs,() => terminate(`timeout ${timeoutMs}ms`, stopRefusalV1(label, "timeout", timeoutMs))),
    stopLive = options.deadline === undefined ? undefined : watchResourceLeaseControlDeadlineV1(options.deadline, reason => terminate("deadline", deadlineRefusalV1(label, options.deadline!, reason))),
    stopTimeout = (): void => { stopFixed(); stopLive?.(); };
  let auxiliaryFailed=false,auxiliaryFailure:unknown;
  try {
    const auxiliaryPublication=auxiliary?publishOwnedAuxiliaryInputV1(bunChild?.auxiliary??nativeChild?.stdio[3] as import("node:stream").Writable|null,auxiliary.text,(error,phase)=>{if(!auxiliaryFailed){auxiliaryFailed=true;auxiliaryFailure=new OwnedAuxiliaryPublicationFailureV1(error,phase);}terminate("auxiliary input publication refused");}):Promise.resolve();
    const inputPublication = options.input === undefined || !child.stdin ? Promise.resolve() : new Promise<void>(accept => {
      child.stdin!.once("finish", accept); child.stdin!.once("close", accept);
      child.stdin!.once("error", () => { if (!closed && !stopped) terminate("input publication refused"); accept(); });
      child.stdin!.end(options.input);
    });
    child.once("error", error => console.error(error.message));
    const settled = await Promise.race([settleOwnedChildV1(child, label), abandoned]);
    const settlement:Awaited<ReturnType<typeof settleOwnedChildV1>> = settled === "abandoned" ? Object.freeze({ code: null, signal: "SIGKILL" as const, kind: "lost" as const }) : settled;
    if (settled === "abandoned") for (const stream of [child.stdout, child.stderr, child.stdin]) try { stream?.destroy(); } catch {}
    closed = true;
    await Promise.all([inputPublication,auxiliaryPublication]);
    stopProgress();
    if(consumerRefused)await Promise.allSettled([...pending]);else await Promise.race([Promise.all([...pending]), interrupted]);
    if(options.outputStyle==="static")try{for(const row of buffered)await Promise.race([writeOwnedCommandOutputV1(row.destination,row.text,options.control!),interrupted.then(()=>{throw refuseProcessV1("failed","owned-execution.output-delivery-stopped",{label:String(label),stopped:String(stopped)});})]);}catch(error){deliveryFailed=true;deliveryFailure=error;}
    try{await Promise.race([Promise.all([process.stdout,process.stderr].map(output=>new Promise<void>((accept,reject)=>output.write("",error=>error?reject(error):accept())))),interrupted]);}catch(error){if(!deliveryFailed){deliveryFailed=true;deliveryFailure=error;}}
    if(consumerRefused){const returned=await Promise.all(consumerWork),failures=[consumerFailure,...returned.flatMap(row=>row.status==="rejected"?[row.reason]:[]),...(publicationRefused?[publicationFailure]:[])];if(failures.length>1)throw new AggregateError(failures,`${label} output consumer and accepted work failed`);throw consumerFailure;}
    if (publicationRefused) throw publicationFailure;
    if(auxiliary&&commandSignal?.aborted)throw commandSignal.reason;
    if(auxiliaryFailed)throw auxiliaryFailure;
    if(auxiliary)requireIssuedResourceControlV1(options.control!);
    if (stopped&&stopped!=="output delivery refused") throw stopRefusal ?? new Error(`${label} stopped: ${stopped}`);
    if(stopped==="output delivery refused"&&(settlement.signal!==null||settlement.kind==="lost"))throw deliveryFailure;
    if(options.deadline!==undefined)try{checkResourceLeaseControl(options.deadline);}catch(reason){throw deadlineRefusalV1(label,options.deadline,reason);}
    const status = requireOwnedChildTerminalV1(settlement, label, child.pid);
    const death=deathCauseV1(status.signal,status.code);if(death!==undefined&&!stopped)try{const report=child.pid===undefined?undefined:await findCrashReportV1(child.pid);const sender=(child.pid===undefined?undefined:killSenderV1(child.pid))??stopRequestSenderV1(),warden=child.pid===undefined?undefined:wardenKillSenderV1(child.pid);process.stderr.write(ownedDeathNoteV1({label,pid:child.pid,signal:death,status:status.code,stderrTail,...warden===undefined?{}:{warden},...report===undefined?{}:{report},...sender===undefined?{}:{sender}})+"\n");}catch{}
    if (status.signal !== null || status.code !== 0) throw new OwnedCommandFailure(label, { version: 1, status: status.code, signal: status.signal }, stderrTail);
    if(deliveryFailed)throw deliveryFailure;
    const incomplete=options.leavesRunning===undefined?ownedCaptureIncompleteV1(settlement,label):undefined;if(incomplete)throw incomplete;
  } finally {
    unreap();
    bunChild?.auxiliary?.destroy();
    survivors = release === undefined ? undefined : await release().catch(() => undefined);
    for(const stream of deliveryStreams)stream.off("error",deliveryRefused);
    commandSignal?.removeEventListener("abort", abort);
    stopProgress();
    stopConsentWatch?.();
    stopNativeStall?.();
    stopTimeout();
    process.off("SIGINT", interrupt);
    process.off("SIGTERM", stop);
  }
  if (survivors !== undefined && survivors.orphans.length > 0) throw new Error(`${label}: ${ceiling!.describe(survivors as Parameters<NonNullable<typeof ceiling>["describe"]>[0])}`);
}
