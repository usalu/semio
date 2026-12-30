/** ⏸️ The pause of a stage that keeps failing the same way: consecutive `stage-failed` results of one stage on one stage digest with one cause summary are counted, from the third on the wait doubles beyond the longest back-off up to four hours, and a changed named file or installed implementation ends it (a changed stage digest ends it through `readyStageRetryV1`).
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️vectors.json
 * A file the evidence names that is absent is waited for from the first failure on: the plain back-off stays the upper bound and the stage starts once the file is there.
 * @see ./🐍️.py */
import {statSync} from "node:fs";
import {join} from "node:path";
import {readyFluxFaultsV1} from "../🌬️source-in-flux/🟦️.ts";
import {readyStageMissingFilesV1} from "../🔬️stage-cause/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 📜️ The declared numbers and texts of the pause. */
export const READY_REPEAT_POLICY_V1=schema.definitions.Policy.const;
const P=READY_REPEAT_POLICY_V1;

/** 🖋️ Presence, size and modification time of a file, `null` when it is not there. */
export type ReadyRepeatStampV1=Readonly<{size:number;modifiedMs:number}>|null;
/** 👁️ One file the failure names, as it was when the stage failed. */
export type ReadyRepeatWatchedV1=Readonly<{file:string;stamp:ReadyRepeatStampV1}>;
/** 🔂️ The optional `repeat` of a recorded failure; `dueMs` (the plain back-off) is there only while a change is waited for: the pause holds the stage longer or a named file is absent. */
export type ReadyRepeatV1=Readonly<{count:number;summary:string;watched:readonly ReadyRepeatWatchedV1[];implementation?:string;dueMs?:number}>;
type FailureV1=Readonly<{stage:string;code:string;stageDigest?:string;repeat?:ReadyRepeatV1}>;

/** ⏳️ The wait after the `count`-th equal failure, zero while the plain back-off alone holds. */
export const readyRepeatPauseV1=(count:number):number=>count<P.pauseFrom?0:Math.min(P.ceilingMilliseconds,P.baseMilliseconds*2**(count-P.pauseFrom+1));

/** 🧭️ The real stamp of a file of the checkout `root`. */
export const readyRepeatStampV1=(root:string)=>(file:string):ReadyRepeatStampV1=>{try{const found=statSync(join(root,...file.split("/")));return {size:found.size,modifiedMs:found.mtimeMs};}catch{return null;}};

/** 👁️ The files the evidence lines name, missing ones first, at most `maximumWatched`, with their stamps. */
export const readyRepeatWatchV1=(lines:readonly string[],root:string,stampOf:(file:string)=>ReadyRepeatStampV1):readonly ReadyRepeatWatchedV1[]=>[...new Set([...readyStageMissingFilesV1(lines,root),...readyFluxFaultsV1(lines,root).map(fault=>fault.file)])].slice(0,P.maximumWatched).map(file=>({file,stamp:stampOf(file)}));

/** 🔂️ The new failure record with its count and, when it pauses, the later `nextAttemptMs`: only `stage-failed` counts; a record without `repeat` is the first of its `previousSummary`. A run that is not `pausable` or during which a watched file changed keeps the plain back-off. */
export function readyRepeatedV1<Next extends FailureV1&Readonly<{atMs:number;nextAttemptMs:number}>>(input:Readonly<{previous:FailureV1|null;previousSummary?:string;next:Next;summary:string;startedMs:number;watched:readonly ReadyRepeatWatchedV1[];implementation?:string;pausable:boolean}>):Next&Readonly<{repeat?:ReadyRepeatV1}>{
 const {previous,next,summary,watched}=input;
 if(next.code!==P.code)return next;
 const same=previous!==null&&previous.code===P.code&&previous.stage===next.stage&&next.stageDigest!==undefined&&previous.stageDigest===next.stageDigest&&(previous.repeat?.summary??input.previousSummary)===summary;
 const count=same?(previous.repeat?.count??1)+1:1,changed=watched.some(row=>row.stamp!==null&&row.stamp.modifiedMs>=input.startedMs);
 const until=next.atMs+(input.pausable&&!changed?readyRepeatPauseV1(count):0),paused=until>next.nextAttemptMs,waiting=paused||input.pausable&&watched.some(row=>row.stamp===null);
 return {...next,nextAttemptMs:paused?until:next.nextAttemptMs,repeat:{count,summary,watched,...input.implementation===undefined?{}:{implementation:input.implementation},...waiting?{dueMs:next.nextAttemptMs}:{}}};
}

/** 🔔️ What ends a wait now: an absent watched file that is there (`arrived`), another installed implementation than the one that ran the stage, or a watched file whose presence, size or modification time changed. */
export function readyRepeatWokenV1(repeat:ReadyRepeatV1,stampOf:(file:string)=>ReadyRepeatStampV1,implementation:string|undefined):"arrived"|"implementation"|"file"|null{
 if(repeat.watched.some(({file,stamp})=>stamp===null&&stampOf(file)!==null))return "arrived";
 if(repeat.implementation!==undefined&&implementation!==undefined&&repeat.implementation!==implementation)return "implementation";
 return repeat.watched.some(({file,stamp})=>{const now=stampOf(file);return stamp!==null&&(now===null||now.size!==stamp.size||now.modifiedMs!==stamp.modifiedMs);})?"file":null;
}

/** 🔓️ The record of an ended wait: an arrived file makes the stage due at `nowMs`, any other change at its plain back-off, never earlier than `nowMs`; the count stays. */
export function readyRepeatReleasedV1<Failure extends Readonly<{nextAttemptMs:number;repeat?:ReadyRepeatV1}>>(failure:Failure,nowMs:number,woken:"arrived"|"request"|"implementation"|"file"):Failure{
 if(failure.repeat?.dueMs===undefined)return failure;
 const {dueMs,...repeat}=failure.repeat;
 return {...failure,nextAttemptMs:woken==="arrived"?nowMs:Math.max(dueMs,nowMs),repeat};
}

/** 🗣️ The bilingual line of an ended pause. */
export function readyRepeatWokenLineV1(stage:string,cause:"arrived"|"request"|"implementation"|"file"):string{
 const say=(language:"en"|"de"):string=>P.texts[language].woken.replace("{stage}",stage).replace("{what}",P.texts[language][cause]);
 return `${say("en")} / ${say("de")}`;
}

/** ⏸️ What a paused stage says: which cause, how often, what it waits for and the latest time. */
export function readyRepeatTextV1(failure:Readonly<{stage:string;nextAttemptMs:number;repeat?:ReadyRepeatV1}>):Readonly<{en:string;de:string}>{
 const {count,summary,watched}=failure.repeat!,values:Readonly<Record<string,string>>={stage:failure.stage,count:String(count),cause:summary,files:watched.map(row=>`, ${row.file}`).join(""),until:new Date(failure.nextAttemptMs).toISOString(),missing:watched.filter(row=>row.stamp===null).map(row=>row.file).join(", ")};
 const say=(language:"en"|"de"):string=>P.texts[language][count<P.pauseFrom?"awaiting":"waiting"].replace(/\{(\w+)\}/gu,(_all,key:string)=>values[key]??"");
 return {en:say("en"),de:say("de")};
}

/** 🪧️ Puts the text of a pause into the fields the present readers of `ready.json` know: a worker that is not ready says it as its `stage-failed` refusal, a ready one gets no refusal (a reader takes that for not ready) and says it in its degraded record, or as its reason. */
export function readyRepeatShownV1<Patch extends Readonly<{ready?:boolean;state?:string;refusal?:Readonly<{code:string}>|null;degraded?:Readonly<{en:string;de:string}>|null;reason?:unknown}>>(patch:Patch,text:Readonly<{en:string;de:string}>):Patch{
 if(patch.degraded)return {...patch,degraded:{...patch.degraded,en:`${patch.degraded.en} ${text.en}`,de:`${patch.degraded.de} ${text.de}`},...patch.ready===false&&(patch.refusal==null||patch.refusal.code===P.code)?{refusal:{code:P.code,...text}}:{}};
 if(patch.ready===false&&patch.state!=="running"&&(patch.refusal==null||patch.refusal.code===P.code))return {...patch,refusal:{code:P.code,...text}};
 return patch.ready===true&&patch.state==="ready"&&patch.reason==null?{...patch,reason:{code:"previous-failed",...text}}:patch;
}
