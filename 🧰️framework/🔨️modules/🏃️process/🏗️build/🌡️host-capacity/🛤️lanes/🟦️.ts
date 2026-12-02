import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 📜️ The authored numbers of the capacity lanes. */
export const LANE_POLICY_V1=Object.freeze({...schema.definitions.Policy.const});

/** 🙋️ One request and the machine state it is decided against. */
export type LaneAskV1=Readonly<{phase:string;interactive:boolean;needMegabytes:number;wantedMegabytes:number;budgetMegabytes:number;generalHeldMegabytes:number;highMemoryHeldMegabytes:number;highMemoryRunning:number;interactiveHeldMegabytes:number;runningTotal:number;oldestHighMemoryWaitMilliseconds:number;waitedMilliseconds:number}>;
/** 🛤️ The lanes: interactive (reserved), highMemory (link and final, one at a time), general. */
export type LaneV1="interactive"|"highMemory"|"general";
/** 🎯️ The one answer of the broker. */
export type LaneDecisionV1=Readonly<{lane:LaneV1;verdict:"admit"|"wait"|"alone"|"refuse";reason:"fits"|"no-room"|"high-memory-busy"|"starved-high-memory-drain"|"alone-fits"|"exceeds-budget";grantMegabytes:number;retryMilliseconds:number;roomMegabytes:number}>;

/** 🧭️ The lane of a request: interactive work always uses the reserved lane, link and final phases the high-memory lane, everything else the general lane. */
export const laneOfV1=(phase:string,interactive:boolean,policy:typeof LANE_POLICY_V1=LANE_POLICY_V1):LaneV1=>interactive?"interactive":policy.highMemoryPhases.includes(phase)?"highMemory":"general";

/** 🛤️ Decides a request by lane. The interactive reserve belongs to the interactive lane alone (it may also use the shared pool); the shared pool is the budget less the reserve, the general and high-memory holds and the interactive overflow. A high-memory step needs a free high-memory slot and room; once it waited `starveMilliseconds` the general lane admits nothing new until it ran (protection from starvation). Work above the budget of an idle machine is refused; work that waited `aloneMilliseconds` runs alone with its least need once nothing else runs. A pure function every language ports as written.
 * @see ./🧪️tests/🐍️oracle/🐍️.py */
export function decideLaneV1(ask:LaneAskV1,policy:typeof LANE_POLICY_V1=LANE_POLICY_V1):LaneDecisionV1{
 const lane=laneOfV1(ask.phase,ask.interactive,policy),reserve=Math.min(policy.interactiveReserveMegabytes,ask.budgetMegabytes);
 const inReserve=Math.min(ask.interactiveHeldMegabytes,reserve),overflow=ask.interactiveHeldMegabytes-inReserve;
 const shared=Math.max(0,ask.budgetMegabytes-reserve-ask.generalHeldMegabytes-ask.highMemoryHeldMegabytes-overflow);
 const room=lane==="interactive"?reserve-inReserve+shared:shared;
 const answer=(verdict:LaneDecisionV1["verdict"],reason:LaneDecisionV1["reason"],grant:number,retry:number):LaneDecisionV1=>Object.freeze({lane,verdict,reason,grantMegabytes:grant,retryMilliseconds:retry,roomMegabytes:room});
 if(ask.needMegabytes>ask.budgetMegabytes)return answer("refuse","exceeds-budget",0,0);
 const wait=(reason:LaneDecisionV1["reason"])=>ask.waitedMilliseconds>=policy.aloneMilliseconds&&ask.runningTotal===0?answer("alone","alone-fits",ask.needMegabytes,0):answer("wait",reason,0,policy.pollMilliseconds);
 const starved=ask.oldestHighMemoryWaitMilliseconds>=policy.starveMilliseconds;
 if(lane==="highMemory"&&ask.highMemoryRunning>=policy.highMemoryConcurrent)return wait("high-memory-busy");
 if(lane==="general"&&starved)return wait("starved-high-memory-drain");
 if(room<ask.needMegabytes)return wait("no-room");
 return answer("admit","fits",Math.min(Math.max(ask.wantedMegabytes,ask.needMegabytes),room),0);
}

/** 🗣️ Renders a decision in the given language (English first, German second). */
export function describeLaneV1(language:"en"|"de",operation:string,ask:LaneAskV1,decision:LaneDecisionV1):string{
 const values:Readonly<Record<string,string|number>>={operation,lane:decision.lane,grant:decision.grantMegabytes,room:decision.roomMegabytes,need:ask.needMegabytes,budget:ask.budgetMegabytes};
 return schema.definitions.Messages.const[language][decision.reason].replace(/\{([a-z]+)\}/gu,(match,key:string)=>key in values?String(values[key]):match);
}
