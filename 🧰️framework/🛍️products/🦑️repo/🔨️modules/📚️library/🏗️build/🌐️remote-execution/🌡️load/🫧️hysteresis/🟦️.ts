import admissionSchema from "../🧬️schema/🔣️.json" with {type:"json"};
import type {RemoteExecutionAdmissionV1} from "../🟦️.ts";

const RULES=admissionSchema.definitions.Policy.const;

/** 🫧️ What the report remembers between two readings: when the current momentary refusal began (`refusedSinceMs`), when the current run of admissions began (`admittedSinceMs`), the refusal the machine reports while latched (`held`) and when it was last read. */
export type RemoteExecutionHeadroomLatchV1=Readonly<{refusedSinceMs:number|null;admittedSinceMs:number|null;held:Extract<RemoteExecutionAdmissionV1,{admit:false}>|null;atMs:number}>;

/** 🫧️ Turns the reading of the admission into the headroom the machine reports: the report is a latch, not a reading. A momentary refusal (`momentaryReasons`) counts only after it lasted `holdRefusalMilliseconds`, and a machine that reported no headroom reports it again only after `holdAdmitMilliseconds` of continuous admission; every other refusal shows at once. A latch last read more than `forgetAfterMilliseconds` ago starts afresh. Pure: the caller keeps the returned latch for the next reading.
 * @see ../🧬️schema/🔣️.json */
export function settleRemoteExecutionAdmissionV1(previous:RemoteExecutionHeadroomLatchV1|undefined,reading:RemoteExecutionAdmissionV1,nowMs:number,rules:typeof RULES=RULES):Readonly<{admission:RemoteExecutionAdmissionV1;latch:RemoteExecutionHeadroomLatchV1}>{
 const last=previous===undefined||nowMs-previous.atMs>rules.forgetAfterMilliseconds||nowMs<previous.atMs?undefined:previous;
 if(reading.admit){
  const since=last?.admittedSinceMs??nowMs,held=last?.held??null;
  if(held!==null&&nowMs-since<rules.holdAdmitMilliseconds)return {admission:held,latch:{refusedSinceMs:null,admittedSinceMs:since,held,atMs:nowMs}};
  return {admission:reading,latch:{refusedSinceMs:null,admittedSinceMs:since,held:null,atMs:nowMs}};
 }
 const momentary=(rules.momentaryReasons as readonly string[]).includes(reading.reason),since=last?.refusedSinceMs??nowMs;
 if(!momentary||last?.held!=null||nowMs-since>=rules.holdRefusalMilliseconds)return {admission:reading,latch:{refusedSinceMs:since,admittedSinceMs:null,held:reading,atMs:nowMs}};
 return {admission:{admit:true},latch:{refusedSinceMs:since,admittedSinceMs:null,held:null,atMs:nowMs}};
}

/** 🫧️ A latch kept in a closure: every call settles one reading with the clock and remembers the new latch. */
export function createRemoteExecutionHeadroomSettlerV1(now:()=>number,rules:typeof RULES=RULES):(reading:RemoteExecutionAdmissionV1)=>RemoteExecutionAdmissionV1{
 let latch:RemoteExecutionHeadroomLatchV1|undefined;
 return reading=>{const settled=settleRemoteExecutionAdmissionV1(latch,reading,now(),rules);latch=settled.latch;return settled.admission;};
}
