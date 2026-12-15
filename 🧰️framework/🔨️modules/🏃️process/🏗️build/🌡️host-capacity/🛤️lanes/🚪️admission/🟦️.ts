import {hostChargeViewV1,type HostGrantV1} from "../../📏️decision/🟦️.ts";
import {LANE_POLICY_V1,decideLaneV1,laneOfV1,type LaneAskV1,type LaneDecisionV1,type LaneV1} from "../🟦️.ts";

/** 🧱️ The fields of a ledger row the lane wiring reads. */
export type LaneRowV1=Readonly<{id:string;operation:string;priority?:string;label?:string;heldMegabytes:number;lentSinceMs?:number;foreign?:unknown}>;
/** 📏️ Projects the lane's memory charge: the memory the host gate charges the grant (`hostChargeViewV1`), never the memory it declared, so the lane budget and the decision cannot disagree.
 * @see ../../🧪️tests/🏧️lane-charge/🟦️.ts */
export function hostLaneRowV1(grant:HostGrantV1,charges:Pick<ReturnType<typeof hostChargeViewV1>,"committedOf">):LaneRowV1{
 return {...grant,heldMegabytes:charges.committedOf(grant)};
}
/** ⏳️ A queued request as the wiring reads it. */
export type LaneWaiterV1=Readonly<{request:Readonly<{id:string;operation:string;priority?:string;label?:string}>;arrivedAtMs:number}>;

/** 🪜️ The step of an operation: the first word of its name or label that is a high-memory phase (`link`, `final`), otherwise `compile`. */
export const laneStepV1=(operation:string,label?:string,policy:typeof LANE_POLICY_V1=LANE_POLICY_V1):string=>`${operation} ${label??""}`.toLowerCase().split(/[^a-z]+/u).find(word=>policy.highMemoryPhases.includes(word))??"compile";

/** 🛤️ The lane of a request or ledger row: interactive priority uses the reserved lane, link and final steps the high-memory lane, the rest the general lane. */
export const laneOfWorkV1=(work:Readonly<{operation:string;priority?:string;label?:string}>,policy:typeof LANE_POLICY_V1=LANE_POLICY_V1):LaneV1=>laneOfV1(laneStepV1(work.operation,work.label,policy),work.priority==="interactive",policy);

/** 🙋️ What the lane decision of one request is made against. */
export type LaneAdmissionV1=Readonly<{operation:string;priority?:string;label?:string;rows:readonly LaneRowV1[];waiters:readonly LaneWaiterV1[];requestId:string;nowMs:number;needMegabytes:number;wantedMegabytes:number;budgetMegabytes:number;waitedMilliseconds:number}>;

/** 🛤️ The lane decision of one request from the ledger (held megabytes per lane, high-memory steps running, the oldest waiting high-memory step) and the clock it is given. Lent and foreign rows hold no lane.
 * @see ../🟦️.ts */
export function decideLaneAdmissionV1(input:LaneAdmissionV1,policy:typeof LANE_POLICY_V1=LANE_POLICY_V1):Readonly<{ask:LaneAskV1;decision:LaneDecisionV1}>{
 const ours=input.rows.filter(row=>row.lentSinceMs===undefined&&row.foreign===undefined&&row.id!==input.requestId),held=(lane:LaneV1)=>ours.filter(row=>laneOfWorkV1(row,policy)===lane);
 const sum=(rows:readonly LaneRowV1[])=>rows.reduce((total,row)=>total+row.heldMegabytes,0);
 const oldest=input.waiters.filter(waiter=>waiter.request.id!==input.requestId&&laneOfWorkV1(waiter.request,policy)==="highMemory").reduce((most,waiter)=>Math.max(most,input.nowMs-waiter.arrivedAtMs),0);
 const ask:LaneAskV1=Object.freeze({phase:laneStepV1(input.operation,input.label,policy),interactive:input.priority==="interactive",needMegabytes:input.needMegabytes,wantedMegabytes:input.wantedMegabytes,budgetMegabytes:input.budgetMegabytes,generalHeldMegabytes:sum(held("general")),highMemoryHeldMegabytes:sum(held("highMemory")),highMemoryRunning:held("highMemory").length,interactiveHeldMegabytes:sum(held("interactive")),runningTotal:ours.length,oldestHighMemoryWaitMilliseconds:oldest,waitedMilliseconds:input.waitedMilliseconds});
 return Object.freeze({ask,decision:decideLaneV1(ask,policy)});
}
