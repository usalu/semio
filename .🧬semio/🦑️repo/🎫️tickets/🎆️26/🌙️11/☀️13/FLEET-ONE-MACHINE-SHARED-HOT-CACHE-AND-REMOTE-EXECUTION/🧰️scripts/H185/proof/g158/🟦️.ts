import schema from "../g162/🔣️.json" with {type:"json"};

/** 🚏️ The authored numbers of the queue command: back-off, attempts, which exits are transient, the rate window and the operation classes with their default peak memory (schema `Policy`). */
export const QUEUE_RUN_POLICY_V1=schema.definitions.Policy.const;
const MESSAGES=schema.definitions.Messages.const;
export type QueueLanguageV1="en"|"de";
export type QueueClassV1="plan"|"compile"|"test"|"generate";
/** 🧾️ What one operation asks of the queue: its dedupe key (the canonical operation text, so two agents asking for the same thing join one run), its class, the default peak memory and the command that runs it. */
export type QueueOperationV1=Readonly<{key:string;class:QueueClassV1;peakMegabytes:number;command:readonly string[]}>;

const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>Object.entries(values).reduce((sum,[name,value])=>sum.split(`{${name}}`).join(String(value)),text);
const say=(language:QueueLanguageV1,name:keyof typeof MESSAGES.en,values:Readonly<Record<string,string|number>>={}):string=>fill(MESSAGES[language][name],values);

/** 🧭️ Reads `<operation…>` (the arguments after `scheduler run` when no `--` is given): the verb names the class and the default peak, the key is the canonical text of the operation (flags in order, whitespace collapsed), the command runs `repo <operation…>`; `undefined` for an empty operation. */
export function parseQueueOperationV1(tokens:readonly string[]):QueueOperationV1|undefined{
 const words=tokens.map(token=>token.trim()).filter(token=>token!=="");
 if(words.length===0)return undefined;
 const verb=words.find(word=>!word.startsWith("-"))??words[0]!,classes=Object.entries(QUEUE_RUN_POLICY_V1.classes) as [QueueClassV1,{verbs:readonly string[];peakMegabytes:number}][];
 const found=classes.find(([,row])=>row.verbs.includes(verb));
 return Object.freeze({key:`repo ${words.join(" ")}`,class:found?.[0]??"compile",peakMegabytes:found?.[1].peakMegabytes??QUEUE_RUN_POLICY_V1.classes.compile.peakMegabytes,command:Object.freeze(["repo",...words])});
}

/** 🔁️ Whether an exit is a transient refusal worth another attempt (the runner was lost or the queue deadline expired); a failure, a cancel and a memory breach are answers, never retried. */
export function isTransientQueueExitV1(exit:string):boolean{return(QUEUE_RUN_POLICY_V1.transientExits as readonly string[]).includes(exit);}

/** ⏲️ The pause before attempt `attempt + 1` (1-based `attempt` just ended), in seconds; the last declared pause repeats; 0 beyond the maximum attempts. */
export function queueBackoffSecondsV1(attempt:number):number{
 return attempt>=QUEUE_RUN_POLICY_V1.maximumAttempts||attempt<1?0:QUEUE_RUN_POLICY_V1.backoffSeconds[Math.min(attempt,QUEUE_RUN_POLICY_V1.backoffSeconds.length)-1]!;
}

/** 📈️ The measured completion rate in jobs per minute: the finished jobs of the last `rateWindow` completions (their times in ms, any order) over the time they span; `undefined` below two completions or with no span. */
export function queueRateV1(finishedAtMs:readonly number[]):number|undefined{
 const times=[...finishedAtMs].sort((a,b)=>a-b).slice(-QUEUE_RUN_POLICY_V1.rateWindow);
 if(times.length<2)return undefined;
 const span=times[times.length-1]!-times[0]!;
 return span<=0?undefined:(times.length-1)*60000/span;
}

/** ⏱️ The estimated wait in seconds of the ticket at `position` (1 = next) at `ratePerMinute`: the position over the rate, rounded up; `undefined` without a rate. */
export function queueEtaSecondsV1(position:number,ratePerMinute:number|undefined):number|undefined{
 return ratePerMinute===undefined||ratePerMinute<=0?undefined:Math.ceil(position*60/ratePerMinute);
}

/** 🗣️ The progress line of a queued ticket: position, what it waits for and the estimate from the measured rate. */
export function formatQueuePositionV1(language:QueueLanguageV1,facts:Readonly<{position:number;total:number;running:number;ratePerMinute?:number}>):string{
 const waitsFor=facts.running>0?say(language,"waitsForRunning",{count:facts.running}):say(language,"waitsForNothing"),eta=queueEtaSecondsV1(facts.position,facts.ratePerMinute);
 return eta===undefined?say(language,"positionUnknown",{position:facts.position,waitsFor}):say(language,"position",{position:facts.position,total:facts.total,waitsFor,eta,rate:Math.round(facts.ratePerMinute!*10)/10});
}

/** ✅️ The one compact verdict line of a finished queue run. */
export function formatQueueVerdictV1(language:QueueLanguageV1,facts:Readonly<{ok:boolean;key:string;waitedMilliseconds:number;ranMilliseconds:number;attempts:number;shared:boolean}>):string{
 return say(language,"verdict",{status:facts.ok?"OK":"FAILED",key:facts.key,waited:Math.round(facts.waitedMilliseconds/1000),ran:Math.round(facts.ranMilliseconds/1000),attempts:facts.attempts,shared:facts.shared?say(language,"shared"):""});
}

export const queueEmptyTextV1=(language:QueueLanguageV1):string=>say(language,"empty");

/** 🔌️ The ports of one queue run: one attempt through the scheduler, the clock, the pause (which a cancel ends), the progress sink. */
export type QueueRunPortsV1=Readonly<{attempt:(attempt:number)=>Promise<Readonly<{exit:string;shared:boolean;ranMilliseconds:number}>>;now:()=>number;sleep:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;write:(line:string)=>void;signal?:AbortSignal}>;
export type QueueRunResultV1=Readonly<{ok:boolean;exit:string;attempts:number;shared:boolean;waitedMilliseconds:number;ranMilliseconds:number}>;

/** ▶️ Runs one operation through the queue until it has an answer: an attempt that ends in a transient exit is repeated after the declared back-off, at most `maximumAttempts` times, never after a cancel; the first attempt that ends in an answer (ok, failed, cancelled, memory breach) ends the run. The agent writes no retry loop. */
export async function runQueuedV1(language:QueueLanguageV1,ports:QueueRunPortsV1):Promise<QueueRunResultV1>{
 const began=ports.now();let attempts=0,last:Readonly<{exit:string;shared:boolean;ranMilliseconds:number}>={exit:"failed",shared:false,ranMilliseconds:0};
 for(;;){
  attempts++;last=await ports.attempt(attempts);
  if(ports.signal?.aborted)return Object.freeze({ok:false,exit:"cancelled",attempts,shared:last.shared,waitedMilliseconds:Math.max(0,ports.now()-began-last.ranMilliseconds),ranMilliseconds:last.ranMilliseconds});
  const pause=queueBackoffSecondsV1(attempts);
  if(!isTransientQueueExitV1(last.exit))break;
  if(pause===0){ports.write(say(language,"gaveUp",{attempts,exit:last.exit}));break;}
  ports.write(say(language,"retry",{attempt:attempts,exit:last.exit,seconds:pause,next:attempts+1,maximum:QUEUE_RUN_POLICY_V1.maximumAttempts}));
  await ports.sleep(pause*1000,ports.signal);
  if(ports.signal?.aborted)return Object.freeze({ok:false,exit:"cancelled",attempts,shared:last.shared,waitedMilliseconds:Math.max(0,ports.now()-began-last.ranMilliseconds),ranMilliseconds:last.ranMilliseconds});
 }
 const total=ports.now()-began;
 return Object.freeze({ok:last.exit==="ok",exit:last.exit,attempts,shared:last.shared,waitedMilliseconds:Math.max(0,total-last.ranMilliseconds),ranMilliseconds:last.ranMilliseconds});
}
