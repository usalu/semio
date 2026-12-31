import needSchema from "./🧬️schema/🔣️.json" with { type: "json" };

/** 🪅️ The numbers of the need admission: the declared need of every action class (measured peaks with their source), the sizes this rule judges, the margins and the background work that may pause.
 * @see ./🧬️schema/🔣️.json */
export const REMOTE_EXECUTION_NEED_POLICY_V1=needSchema.definitions.Policy.const;

/** 🏷️ The class of a gate action whose need is declared: the typecheck gate or one test file. */
export type RemoteExecutionNeedClassV1=keyof typeof REMOTE_EXECUTION_NEED_POLICY_V1.classes;

/** 🧾️ Why an action is refused by its need. */
export type RemoteExecutionNeedReasonV1="memory"|"pressure-warn"|"pressure-critical"|"swap-activity"|"warden"|"ledger";

/** 🙅️ What keeps a machine from taking a gate action by anything but memory. */
export type RemoteExecutionNeedWithheldV1="draining"|"compiler"|"disk"|"cache"|"load";

/** 📒️ What the host capacity ledger of a machine would admit for one lent job now (`roomMegabytes`, the largest request its own lease decision accepts) and what limits it (`none` at the cap, else the refusal reason of the first refused size). */
export type RemoteExecutionLedgerRoomV1=Readonly<{roomMegabytes:number;limit:string}>;

/** 🫧️ One background subject of the machine that may pause (its kind and what it holds). */
export type RemoteExecutionNeedSubjectV1=Readonly<{kind:string;megabytes:number}>;

/** 🔭️ What the decision looks at: the need, the floor the machine keeps for itself, the host sample, the part of the peaks of the units it already runs that they have not grown into yet (`ungrownMegabytes`, charged once so two units admitted a second apart never count on the same room), the warden state (`null` without one) and the background subjects. */
export type RemoteExecutionNeedInputV1=Readonly<{
 klass:RemoteExecutionNeedClassV1;need:number;floorMegabytes:number;
 host:Readonly<{totalMegabytes:number;availableMegabytes:number;pressure:"normal"|"warn"|"critical";swapOutMegabytesPerSecond:number|null}>;ungrownMegabytes?:number;ledger?:RemoteExecutionLedgerRoomV1;
 warden:Readonly<{level:"calm"|"guard"|"danger";trigger:string|null;guardMegabytes:number}>|null;
 background:readonly RemoteExecutionNeedSubjectV1[];
}>;

/** 📊️ The numbers behind one verdict. */
export type RemoteExecutionNeedFactsV1=Readonly<{need:number;floor:number;available:number;room:number;usable:number;paused:number;pause:readonly RemoteExecutionNeedSubjectV1[];level:string;trigger:string;pressure:string;guard:number;swap:number;ledger?:number;limit?:string;ungrown?:number}>;

/** ⚖️ The verdict: admit, yield (admit once `facts.pause` paused) or refuse with its reason. */
export type RemoteExecutionNeedVerdictV1=Readonly<{verdict:"admit"|"yield";facts:RemoteExecutionNeedFactsV1}>|Readonly<{verdict:"refuse";reason:RemoteExecutionNeedReasonV1;facts:RemoteExecutionNeedFactsV1}>;

/** 💾️ The need of a gate action in megabytes, the one number the load admission of a worker, the placement of the scheduler and the grant of the lease all read: the megabytes it declares itself (a test file: its row of the file budget table) when they are a whole number within `declared` bounds of the policy, else the peak its class measured on the machine that runs it (`learned`, within the same bounds), else the megabytes of its class, which only a class never seen on that machine keeps. Pure.
 * @see ./🧬️schema/🔣️.json */
export function remoteExecutionNeedMegabytesV1(klass:RemoteExecutionNeedClassV1,declared?:number,rules:typeof REMOTE_EXECUTION_NEED_POLICY_V1=REMOTE_EXECUTION_NEED_POLICY_V1,learned?:number):number{
 const within=(value:number|undefined):value is number=>value!==undefined&&Number.isInteger(value)&&value>=rules.declared.minimumMegabytes&&value<=rules.declared.maximumMegabytes;
 return within(declared)?declared:within(learned)?learned:rules.classes[klass].megabytes;
}

/** 🧷️ The gate class a platform declares in the control property of the policy (`semio-need-class`), `undefined` for an action that declares none: such an action is never judged by this rule. */
export function remoteExecutionNeedGateOfV1(platform:readonly Readonly<{name:string;value:string}>[],rules:typeof REMOTE_EXECUTION_NEED_POLICY_V1=REMOTE_EXECUTION_NEED_POLICY_V1):RemoteExecutionNeedClassV1|undefined{
 const value=platform.find(row=>row.name===rules.property)?.value;
 return value!==undefined&&Object.hasOwn(rules.classes,value)?value as RemoteExecutionNeedClassV1:undefined;
}

/** 🐜️ The gate class with the smallest need: a worker whose host capacity ledger refuses the probe for a momentary memory state still polls the scheduler while this class fits the physical room (the placement then gives it only what fits). */
export const remoteExecutionNeedSmallestV1=():RemoteExecutionNeedClassV1=>(Object.keys(REMOTE_EXECUTION_NEED_POLICY_V1.classes) as RemoteExecutionNeedClassV1[]).reduce((least,klass)=>remoteExecutionNeedMegabytesV1(klass)<remoteExecutionNeedMegabytesV1(least)?klass:least);

/** 🚿️ Whether a refusal of `reason` is a momentary memory state of the machine: the scheduler starts no cool-down for it when a gate action was refused (the next report of the machine says whether it is over). */
export const remoteExecutionNeedMomentaryV1=(reason:string,rules:typeof REMOTE_EXECUTION_NEED_POLICY_V1=REMOTE_EXECUTION_NEED_POLICY_V1):boolean=>(rules.momentaryRefusals as readonly string[]).includes(reason);

/** 🪞️ What the warden state of a machine says, as far as the need rule reads it: its level, trigger and guard line and the megabytes it measured per kind of background work; the state of a warden that is older than `staleMilliseconds` is none. */
export type RemoteExecutionNeedWardenV1=Readonly<{atMs:number;level:"calm"|"guard"|"danger";trigger?:string|null;guardMegabytes:number;subjects?:Readonly<{byKind?:Readonly<Record<string,Readonly<{megabytes:number}>>>}>}>;

/** 📡️ What a machine tells about itself for the need rule, in its load report: whether it takes a gate action by everything but memory (`admits`; `withheld`, when a worker sends it, names what keeps it from that), the memory available, the floor, the swap rate, the warden state when it is fresh and the background work by kind. The one thing the placement and the worker both read, so they judge alike. */
export type RemoteExecutionNeedReportV1=Readonly<{admits:boolean;availableMegabytes:number;floorMegabytes:number;swapOutMegabytesPerSecond:number|null;warden:Readonly<{level:"calm"|"guard"|"danger";trigger:string|null;guardMegabytes:number}>|null;background:readonly RemoteExecutionNeedSubjectV1[];learned?:Readonly<Partial<Record<RemoteExecutionNeedClassV1,number>>>;ledger?:RemoteExecutionLedgerRoomV1;withheld?:readonly RemoteExecutionNeedWithheldV1[]}>;

/** 📻️ The need report of a machine from its host sample, its floor and its warden state, which counts only when it is at most `staleMilliseconds` old at `nowMs`. Pure. */
export function remoteExecutionNeedReportV1(facts:Readonly<{withheld:readonly RemoteExecutionNeedWithheldV1[];floorMegabytes:number;host:Pick<RemoteExecutionNeedInputV1["host"],"availableMegabytes"|"swapOutMegabytesPerSecond">;warden:RemoteExecutionNeedWardenV1|null;nowMs:number;staleMilliseconds:number;learned?:Readonly<Partial<Record<RemoteExecutionNeedClassV1,number>>>;ledger?:RemoteExecutionLedgerRoomV1}>):RemoteExecutionNeedReportV1{
 const state=facts.warden!==null&&facts.nowMs-facts.warden.atMs<=facts.staleMilliseconds?facts.warden:null;
 return {admits:facts.withheld.length===0,...facts.withheld.length===0?{}:{withheld:facts.withheld},availableMegabytes:Math.round(facts.host.availableMegabytes),floorMegabytes:Math.round(facts.floorMegabytes),swapOutMegabytesPerSecond:facts.host.swapOutMegabytesPerSecond,warden:state===null?null:{level:state.level,trigger:state.trigger??null,guardMegabytes:Math.round(state.guardMegabytes)},background:state===null?[]:Object.entries(state.subjects?.byKind??{}).map(([kind,row])=>({kind,megabytes:Math.round(row.megabytes)})),...facts.learned===undefined||Object.keys(facts.learned).length===0?{}:{learned:facts.learned},...facts.ledger===undefined?{}:{ledger:facts.ledger}};
}

/** 🔗️ The input of the decision for a gate action of `klass` on a machine of `machine` size and pressure that reported `report`, less `ungrownMegabytes`, the part of the peaks of the units it runs that they have not grown into yet, for an action that declares its own need (`declaredMegabytes`) by that need. The worker (its own report) and the placement (the last report of the machine, the scheduler's own charge) both build the decision's input here. Pure. */
export function remoteExecutionNeedInputV1(klass:RemoteExecutionNeedClassV1,report:RemoteExecutionNeedReportV1,machine:Readonly<{totalMegabytes:number;pressure:RemoteExecutionNeedInputV1["host"]["pressure"]}>,ungrownMegabytes:number=0,declaredMegabytes?:number):RemoteExecutionNeedInputV1{
 return {klass,need:remoteExecutionNeedMegabytesV1(klass,declaredMegabytes,undefined,report.learned?.[klass]),floorMegabytes:report.floorMegabytes,host:{totalMegabytes:machine.totalMegabytes,availableMegabytes:report.availableMegabytes,pressure:machine.pressure,swapOutMegabytesPerSecond:report.swapOutMegabytesPerSecond},...ungrownMegabytes>0?{ungrownMegabytes}:{},...report.ledger===undefined?{}:{ledger:report.ledger},warden:report.warden,background:report.background};
}

/** 🪁️ Plans which background subjects to pause (never cancel) to free `missing` megabytes: the largest of the allowed kinds first, each counted at the policy share of what it holds, until the sum covers it; an empty plan when they cannot.
 * @see ./🧪️tests/🟦️.ts */
export function planRemoteExecutionYieldV1(subjects:readonly RemoteExecutionNeedSubjectV1[],missing:number,rules:typeof REMOTE_EXECUTION_NEED_POLICY_V1=REMOTE_EXECUTION_NEED_POLICY_V1):readonly RemoteExecutionNeedSubjectV1[]{
 const allowed=subjects.filter(row=>(rules.yield.kinds as readonly string[]).includes(row.kind)).sort((left,right)=>right.megabytes-left.megabytes||(left.kind<right.kind?-1:left.kind>right.kind?1:0));
 const plan:RemoteExecutionNeedSubjectV1[]=[];let freed=0;
 for(const row of allowed){if(freed>=missing)break;plan.push(row);freed+=Math.floor(row.megabytes*rules.yield.shareBasisPoints/10000);}
 return freed>=missing?plan:[];
}

/** 🧮️ Decides whether a machine takes one action of a declared need beside its own work, from what is physically free and nothing booked: critical pressure and swapping refuse; a warden holding for a hard trigger refuses; otherwise the room above the floor must cover the need (else the background work that could pause is counted, a `yield`, else `memory`); raised pressure lets an action above `warnMaximumMegabytes` through only with `warnMarginMegabytes` left over; a warden above calm needs the available memory after the action at its guard line and, at danger, an action of at most `dangerSmallMaximumMegabytes`. Pure; the order of the rules is the order of the reasons.
 * @see ./🧬️schema/🔣️.json
 * @see ../../🧪️tests/🧮️need-admission/🐍️.py */
export function decideRemoteExecutionNeedV1(input:RemoteExecutionNeedInputV1,rules:typeof REMOTE_EXECUTION_NEED_POLICY_V1=REMOTE_EXECUTION_NEED_POLICY_V1):RemoteExecutionNeedVerdictV1{
 const {host,warden,need}=input,room=host.availableMegabytes-input.floorMegabytes-(input.ungrownMegabytes??0),swap=host.swapOutMegabytesPerSecond;
 const base={need,floor:input.floorMegabytes,available:host.availableMegabytes,room,usable:room-need,paused:0,pause:[] as readonly RemoteExecutionNeedSubjectV1[],level:warden?.level??"none",trigger:warden?.trigger??"none",pressure:host.pressure,guard:warden?.guardMegabytes??0,swap:swap??0};
 const refuse=(reason:RemoteExecutionNeedReasonV1,facts:RemoteExecutionNeedFactsV1=base):RemoteExecutionNeedVerdictV1=>({verdict:"refuse",reason,facts});
 if(host.pressure==="critical")return refuse("pressure-critical");
 if(swap!==null&&swap*10000>=host.totalMegabytes*rules.swapActiveBasisPointsPerSecond)return refuse("swap-activity");
 const held=warden!==null&&warden.level!=="calm";
 if(held&&(warden.trigger===null||(rules.wardenHardTriggers as readonly string[]).includes(warden.trigger)))return refuse("warden");
 let paused=0,pause:readonly RemoteExecutionNeedSubjectV1[]=[];
 if(room<need){
  pause=planRemoteExecutionYieldV1(input.background,need-room,rules);
  paused=pause.reduce((sum,row)=>sum+Math.floor(row.megabytes*rules.yield.shareBasisPoints/10000),0);
  if(pause.length===0)return refuse("memory",{...base,paused:input.background.filter(row=>(rules.yield.kinds as readonly string[]).includes(row.kind)).reduce((sum,row)=>sum+Math.floor(row.megabytes*rules.yield.shareBasisPoints/10000),0)});
 }
 const facts={...base,usable:room+paused-need,paused,pause};
 if(input.ledger!==undefined&&need>input.ledger.roomMegabytes-(input.ungrownMegabytes??0))return refuse("ledger",{...facts,usable:input.ledger.roomMegabytes-(input.ungrownMegabytes??0)-need,ledger:input.ledger.roomMegabytes,limit:input.ledger.limit,...input.ungrownMegabytes?{ungrown:input.ungrownMegabytes}:{}});
 if(host.pressure==="warn"&&need>rules.warnMaximumMegabytes&&facts.usable<rules.warnMarginMegabytes)return refuse("pressure-warn",facts);
 if(held&&(warden.level==="danger"&&need>rules.dangerSmallMaximumMegabytes||host.availableMegabytes-(input.ungrownMegabytes??0)+paused-need<warden.guardMegabytes))return refuse("warden",facts);
 return {verdict:paused>0?"yield":"admit",facts};
}

/** 🗣️ The sentence of a verdict in `language` with its numbers, for the refusal a worker reports and the line `repo fleet status` shows for an action no worker took.
 * @see ./🧬️schema/🔣️.json */
export function remoteExecutionNeedTextV1(language:"en"|"de",klass:RemoteExecutionNeedClassV1,verdict:RemoteExecutionNeedVerdictV1,rules:typeof REMOTE_EXECUTION_NEED_POLICY_V1=REMOTE_EXECUTION_NEED_POLICY_V1):string{
 const texts=needSchema.definitions.Texts.const[language] as Readonly<Record<string,string>>,facts=verdict.facts,key=verdict.verdict!=="refuse"?verdict.verdict:verdict.reason==="ledger"&&facts.ungrown?"ledger-ungrown":verdict.reason;
 const fields:Record<string,string>={class:klass,need:String(facts.need),floor:String(facts.floor),available:String(facts.available),room:String(facts.room),usable:String(facts.usable),paused:String(facts.paused),pressure:facts.pressure,level:facts.level,trigger:facts.trigger,guard:String(facts.guard),margin:String(rules.warnMarginMegabytes),swap:String(Math.round(facts.swap*10)/10),ledger:String(facts.ledger??"?"),limit:facts.limit??"?",ungrown:String(facts.ungrown??0),left:String(Math.max(0,(facts.ledger??0)-(facts.ungrown??0)))};
 return texts[key]!.replace(/\{(\w+)\}/gu,(_,name:string)=>fields[name]??"?");
}

/** 🧺️ The things that keep a machine from a gate action, of those that are true, in a fixed order. Memory is none of them: the decision judges it, the ledger room included. Pure.
 * @see ../../🧪️tests/📮️withheld/🐍️.py */
export function remoteExecutionNeedWithheldV1(facts:Readonly<Partial<Record<RemoteExecutionNeedWithheldV1,boolean>>>):readonly RemoteExecutionNeedWithheldV1[]{
 return (["draining","compiler","disk","cache","load"] as const).filter(cause=>facts[cause]===true);
}

/** 🙊️ The sentence for a machine that takes no gate action now, in `language`: the cause it refused one for a moment ago, else what its report names, else that it names nothing (a worker that runs older code).
 * @see ./🧬️schema/🔣️.json */
export function remoteExecutionNeedWithheldTextV1(language:"en"|"de",withheld?:readonly RemoteExecutionNeedWithheldV1[],refused?:string):string{
 const texts=needSchema.definitions.Texts.const[language] as Readonly<Record<string,string>>;
 if(refused!==undefined)return texts["gate-refused"]!.replace("{cause}",refused);
 if(!withheld?.length)return texts["withheld-unknown"]!;
 return texts.withheld!.replace("{causes}",withheld.map(cause=>texts[`cause-${cause}`]).join(", "));
}

/** 🔌️ The refusal reason the remote execution protocol knows for a need refusal: the warden refuses as raised pressure does. */
export const remoteExecutionNeedRefusalV1=(reason:RemoteExecutionNeedReasonV1):"memory"|"pressure-warn"|"pressure-critical"|"swap-activity"=>reason==="warden"?"pressure-warn":reason==="ledger"?"memory":reason;

/** 🧯️ One sample of a running task against its grant: what it holds, what the machine has left and how many samples in a row already called for a stop. */
export type RemoteExecutionOverGrantSampleV1=Readonly<{grantMegabytes:number;usedMegabytes:number;availableMegabytes:number;floorMegabytes:number;pressure:"normal"|"warn"|"critical";strikes:number}>;

/** ✋️ Whether a running task is stopped: it holds more than its grant with the tolerance of the policy while the machine is short of its floor (or under critical pressure) for `strikes` samples in a row; one roomy or within-grant sample starts over. Pure.
 * @see ./🧬️schema/🔣️.json
 * @see ../../🧪️tests/✋️over-grant/🐍️.py */
export function decideRemoteExecutionOverGrantV1(sample:RemoteExecutionOverGrantSampleV1,rules:typeof needSchema.definitions.OverGrant.const=needSchema.definitions.OverGrant.const):Readonly<{strikes:number;stop:boolean}>{
 const over=sample.usedMegabytes*10000>sample.grantMegabytes*rules.toleranceBasisPoints,short=sample.availableMegabytes<sample.floorMegabytes||sample.pressure==="critical",strikes=over&&short?sample.strikes+1:0;
 return {strikes,stop:strikes>=rules.strikes};
}

/** 🗣️ The sentence of a stop in `language` with its numbers. */
export function remoteExecutionOverGrantTextV1(language:"en"|"de",sample:RemoteExecutionOverGrantSampleV1):string{
 const fields:Record<string,number>={used:Math.round(sample.usedMegabytes),grant:sample.grantMegabytes,available:Math.round(sample.availableMegabytes),floor:Math.round(sample.floorMegabytes)};
 return needSchema.definitions.Texts.const[language]["over-grant"].replace(/\{(\w+)\}/gu,(_,name:string)=>String(fields[name]??"?"));
}
