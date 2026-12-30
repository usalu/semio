import {createConnection} from "node:net";
import {onStreamTextV1} from "../../../../../../../../🔨️modules/🏃️process/📥️capture/🔤️stream-text/🟦️.ts";
import {UNIT_CACHE_POLICY_V1,type AdmitFactsV1} from "../🔏️key/🟦️.ts";
import {renewedLinkV1} from "../../../../🏗️build/💓️renewal/🟦️.ts";
import { refuseCachingV1 } from "../../../📖️texts/🟦️.ts";

const policy=UNIT_CACHE_POLICY_V1.broker;
type Environment=Readonly<Record<string,string|undefined>>;
/** 🧾️ What the compiler measured when the unit was first built, kept in the cache entry so a later hit can report it. */
export type UnitProvenanceV1=Readonly<{peakRssBytes:number;userMs:number;sysMs:number;wallMs:number;rmetaOffsetMs:number|null}>;
type Endpoint=Readonly<{endpoint:string;pass:string}>;

/** 🎟️ The broker appointed by the current compiler launcher. */
export function compilerBrokerOfV1(environment:Environment):Endpoint|undefined{
 const endpoint=environment[policy.environment],pass=environment[policy.pass];
 return endpoint&&pass?{endpoint,pass}:undefined;
}

/** 🙊️ The broker that can be asked a question (`probe`, `recall`, `queue`): one without replay support only admits units, so it is asked nothing. */
export function askableBrokerOfV1(environment:Environment):Endpoint|undefined{
 return environment[policy.replay.environment]===policy.replay.modes.unsupported?undefined:compilerBrokerOfV1(environment);
}

/** 🎚️ The broker the build driver started for this compiler call, when replay is switched on. */
export function brokerOfV1(environment:Environment):Endpoint|undefined{
 return environment[policy.replay.environment]===policy.replay.modes.on?compilerBrokerOfV1(environment):undefined;
}

function attempt(endpoint:string,message:object,reply:"verdict"|"unit"|"headroom"|"queued",signal?:AbortSignal):Promise<Record<string,unknown>|undefined>{
 return new Promise((done,fail)=>{
  const socket=createConnection(endpoint),timer=setTimeout(()=>{socket.destroy();done(undefined);},policy.timeoutMilliseconds);let text="",connected=false;
  const finish=(value:Record<string,unknown>|undefined)=>{clearTimeout(timer);socket.destroy();done(value);};
  const dropped=()=>{clearTimeout(timer);socket.destroy();if(connected)fail(Object.assign(refuseCachingV1("failed","cargo.the-broker-closed-the-connection-before-it"),{lost:true}));else done(undefined);};
  signal?.addEventListener("abort",()=>finish(undefined),{once:true});
  socket.on("error",dropped);
  socket.on("connect",()=>{connected=true;socket.write(JSON.stringify(message)+"\n");});
  onStreamTextV1(socket,chunk=>{text+=chunk;const at=text.indexOf("\n");if(at<0)return;try{const row=JSON.parse(text.slice(0,at));finish(row.op===reply?row:undefined);}catch{finish(undefined);}});
  socket.on("close",dropped);
 });
}

/** 💓️ One exchange with the broker. A question that can be asked again without a second effect (`probe`, `recall`) is renewed when the connection drops after it was made (the broker restarted under a landing): asked again at most `renewAttempts` times in all, after `renewPauseMilliseconds`; a broker that is not there, or that does not answer in time, is no broker as before. `cached` reports an effect and is asked once.
 * @see ../../../../🏗️build/💓️renewal/🟦️.ts */
async function exchange(endpoint:string,message:object,reply:"verdict"|"unit"|"headroom"|"queued"):Promise<Record<string,unknown>|undefined>{
 if(!["probe","recall"].includes(String((message as {op?:string}).op)))return attempt(endpoint,message,reply).catch(()=>undefined);
 return renewedLinkV1({name:"capacity broker",silenceMilliseconds:policy.timeoutMilliseconds,maximumAttempts:policy.renewAttempts,backoffInitialMilliseconds:policy.renewPauseMilliseconds,backoffMaximumMilliseconds:policy.renewPauseMilliseconds,deadlineMilliseconds:policy.timeoutMilliseconds*policy.renewAttempts+policy.renewPauseMilliseconds*policy.renewAttempts},run=>attempt(endpoint,message,reply,run.signal)).catch(()=>undefined);
}

/** 🔭️ Asks the broker for the measurements of a unit its scheduler just finished (the scheduler reports after the compiler exits, so the answer is awaited briefly). */
export async function recallProvenanceV1(environment:Environment,facts:AdmitFactsV1,localInputKey?:string):Promise<UnitProvenanceV1|undefined>{
 const broker=localInputKey?askableBrokerOfV1(environment):brokerOfV1(environment);if(!broker)return undefined;
 for(let attempt=0;attempt<policy.recallAttempts;attempt++){
  const row=await exchange(broker.endpoint,{v:1,op:"recall",pass:broker.pass,crate:facts.crate,outDir:facts.outDir,extraFilename:facts.extraFilename,...localInputKey?{localInputKey}:{}},"unit");
  const record=row?.record as {startMs:number;endMs:number;rmetaMs:number|null;peakRssBytes:number;userMs:number;sysMs:number}|null|undefined;
  if(record)return{peakRssBytes:record.peakRssBytes,userMs:record.userMs,sysMs:record.sysMs,wallMs:Math.max(0,record.endMs-record.startMs),rmetaOffsetMs:record.rmetaMs===null?null:Math.max(0,record.rmetaMs-record.startMs)};
  if(row===undefined)return undefined;
  await new Promise(done=>setTimeout(done,policy.recallPauseMilliseconds));
 }
 return undefined;
}

export type BrokerReplayOutcomeV1="disabled"|"unsupported"|"recorded"|"refused"|"no-reply";

/** 📣️ Reports a verified cache hit only to a replay-capable broker, with its previously recorded compile measurements. */
export async function replayCachedUnitV1(environment:Environment,facts:AdmitFactsV1,cacheKey:string,provenance:UnitProvenanceV1|null|undefined):Promise<BrokerReplayOutcomeV1>{
 if(environment[policy.replay.environment]===policy.replay.modes.unsupported)return "unsupported";
 const broker=brokerOfV1(environment);if(!broker)return "disabled";
 const row=await exchange(broker.endpoint,{v:1,op:"cached",pass:broker.pass,pid:process.pid,...facts,cacheKey,provenance:provenance??null},"verdict");
 if(row?.v!==1||typeof row.admitted!=="boolean"||Object.keys(row).length!==3)return "no-reply";
 return row.admitted?"recorded":"refused";
}

export type BrokerHeadroomV1=Readonly<{wait:boolean;fleetOnly?:true;growthRequired?:true;predictedBytes?:number}>;

/** 🔎️ Reads the same bounded prediction contract for each broker preview consumer. */
export function readBrokerHeadroomV1(row:Record<string,unknown>|undefined):BrokerHeadroomV1|undefined{
 if(row===undefined||Object.keys(row).some(key=>!["v","op","wait","fleetOnly","growthRequired","predictedBytes"].includes(key))||row.v!==1||row.op!=="headroom"||typeof row.wait!=="boolean"||(row.fleetOnly!==undefined&&row.fleetOnly!==true)||(row.growthRequired!==undefined&&(row.growthRequired!==true||row.wait!==true||row.fleetOnly!==undefined))||(row.predictedBytes!==undefined&&(typeof row.predictedBytes!=="number"||!Number.isSafeInteger(row.predictedBytes)||row.predictedBytes<=0)))return undefined;
 return {wait:row.wait,...row.fleetOnly===true?{fleetOnly:true}:{},...row.growthRequired===true?{growthRequired:true}:{},...row.predictedBytes===undefined?{}:{predictedBytes:row.predictedBytes as number}};
}

/** ⏳️ Waits for the broker's headroom BEFORE the compile slot is taken: a wrapper that held the single slot while its scheduler waited for admission froze every other unit behind it (one stuck admission, 28 queued units). Polls the broker's `probe` (never joins its queue) every `headroomPauseMilliseconds` until it would admit the unit, signals `growth` for real broker admission without a slot, or `headroomMaximumWaitMilliseconds` passed; `"none"` when no broker answers, `"timeout"` when the bound passed (the caller then goes on, and the broker's own bounds end the wait).
 * @see ./../🧪️tests/⌛️headroom-first/🟦️.ts */
export async function awaitBrokerHeadroomV1(environment:Environment,facts:AdmitFactsV1,options:Readonly<{maximumWaitMilliseconds?:number;pauseMilliseconds?:number}>={}):Promise<"admit"|"growth"|"timeout"|"none">{
 const broker=askableBrokerOfV1(environment);if(!broker)return"none";
 const started=Date.now(),limit=options.maximumWaitMilliseconds??policy.headroomMaximumWaitMilliseconds,pause=options.pauseMilliseconds??policy.headroomPauseMilliseconds;
 for(;;){
  const row=await exchange(broker.endpoint,{v:1,op:"probe",pass:broker.pass,pid:process.pid,...facts},"headroom");
  const preview=readBrokerHeadroomV1(row);if(preview===undefined||preview.fleetOnly===true)return"none";
  if(preview.growthRequired===true)return"growth";
  if(!preview.wait)return"admit";
  const waited=Date.now()-started;if(waited>=limit)return"timeout";
  await new Promise(done=>setTimeout(done,Math.min(pause,limit-waited)));
 }
}

/** 🙋️ Asks the build's admission broker whether a process of this compiler tree is a unit that still waits for admission (it asked, is estimated or is queued, and has not started): such a tree is idle by the broker's order, so the stall watchdog does not count it. `undefined` when no broker answers in time (the watchdog then judges by CPU alone). The wait itself is bounded by the broker (`bounds.queueMilliseconds`, then it refuses the unit).
 * @see ../🧯️stall/🟦️.ts (`superviseStallV1`)
 * @see ../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json (`QueueRequestV1`, `QueueV1`) */
export async function awaitsAdmissionV1(environment:Environment,pids:readonly number[]):Promise<boolean|undefined>{
 const broker=askableBrokerOfV1(environment);if(!broker||pids.length===0)return undefined;
 const row=await exchange(broker.endpoint,{v:1,op:"queue",pass:broker.pass,pids},"queued");
 return typeof row?.waiting==="boolean"?row.waiting:undefined;
}

/** 🔭️ Asks the build's admission broker whether a unit with these facts would queue behind its memory budget right now, without joining the queue: `true` for wait, `false` for admit, `undefined` when no broker answers in time. */
export async function brokerHeadroomV1(environment:Environment,facts:AdmitFactsV1,localInputKey?:string):Promise<BrokerHeadroomV1|undefined>{
 const broker=localInputKey?askableBrokerOfV1(environment):brokerOfV1(environment);if(!broker)return undefined;
 return readBrokerHeadroomV1(await exchange(broker.endpoint,{v:1,op:"probe",pass:broker.pass,pid:process.pid,...facts,...localInputKey?{localInputKey}:{}},"headroom"));
}

export async function brokerWouldWaitV1(environment:Environment,facts:AdmitFactsV1,localInputKey?:string):Promise<boolean|undefined>{
 return (await brokerHeadroomV1(environment,facts,localInputKey))?.wait;
}
