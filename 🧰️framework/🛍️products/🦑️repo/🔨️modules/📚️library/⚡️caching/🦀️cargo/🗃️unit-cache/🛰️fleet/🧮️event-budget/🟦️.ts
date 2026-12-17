/** 🧮️ How many file events one background daemon may cause per window: the machine's event service keeps every change it sees, so each daemon declares a budget and backs off when it is spent.
 * @see ../🧬️schema/🔣️.json (`Policy.fileEvents`) */
export type FileEventPolicyV1=Readonly<{maximumPerMinute:number;windowMilliseconds:number}>;
/** 🧮️ The ledger of the events of one window. */
export type FileEventBudgetV1=Readonly<{spend:(events:number)=>boolean;force:(events:number)=>void;used:()=>number;waitMilliseconds:()=>number}>;
/** 🪟️ A sliding window over the events a daemon caused: `spend` records them and answers `true` while they stay within the budget, `false` (recording nothing) when they would exceed it, `force` records the events of a write that cannot be skipped, `waitMilliseconds` is how long until the oldest event leaves a full window. */
export function createFileEventBudgetV1(policy:FileEventPolicyV1,now:()=>number):FileEventBudgetV1{
 let rows:{at:number;cost:number}[]=[];
 const prune=():void=>{const clock=now();rows=rows.filter(row=>clock-row.at<policy.windowMilliseconds);};
 const used=():number=>{prune();return rows.reduce((sum,row)=>sum+row.cost,0);};
 return Object.freeze({
  spend:(events:number)=>{if(used()+events>policy.maximumPerMinute)return false;rows.push({at:now(),cost:events});return true;},
  force:(events:number)=>{prune();rows.push({at:now(),cost:events});},
  used,
  waitMilliseconds:()=>used()>=policy.maximumPerMinute&&rows.length>0?Math.max(0,rows[0]!.at+policy.windowMilliseconds-now()):0,
 });
}

/** 🫀️ The gate of a writer that must not fall silent (a heartbeat, a status record): a write is allowed within the budget, and beyond it at least once per `floorMilliseconds`, so a backed-off daemon is slower, never absent; the allowed write is recorded. */
export function createFileEventGateV1(budget:FileEventBudgetV1,policy:Readonly<{floorMilliseconds:number}>,now:()=>number):Readonly<{allow:(events:number)=>boolean}>{
 let last:number|undefined;
 return Object.freeze({allow:(events:number)=>{
  const at=now();
  if(budget.spend(events)){last=at;return true;}
  if(last===undefined||at-last>=policy.floorMilliseconds){budget.force(events);last=at;return true;}
  return false;
 }});
}
