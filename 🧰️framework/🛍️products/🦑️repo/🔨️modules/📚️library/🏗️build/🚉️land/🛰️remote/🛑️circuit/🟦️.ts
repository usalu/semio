import type {LandPolicyV1} from "../../🟦️.ts";

/** 🛑️ The fleet circuit of one gate run: after `infrastructureRefusals` infrastructure refusals in a row of requests a worker could have seen, or `unsubmittedRefusals` in a row that never left this machine (`submitted: false`: observation, session or upload failed), the run stops asking the fleet and every gate runs here at once. A refusal that does not say whether it was submitted counts as submitted. Any other answer (a verdict, a busy fleet, no capable worker) shows that the fleet infrastructure works and resets both counts; a cancelled or skipped request says nothing and changes nothing; once open the circuit stays open for the rest of the run. The limits are `gates.fleetCircuit` of the land policy.
 * @see ../../🧬️schema/🔣️.json
 * @see ../../🧪️tests/🛑️fleet-circuit/📮️submitted/🔣️.json */
export type LandFleetCircuitV1=Readonly<{open:()=>boolean;record:(answer:Readonly<{kind:string;reason?:string;submitted?:boolean}>|undefined)=>void;streak:()=>number}>;

export const LAND_FLEET_CIRCUIT_REASON_V1="circuit-open";

export function landFleetCircuitV1(limits:LandPolicyV1["gates"]["fleetCircuit"]):LandFleetCircuitV1{
 let asked=0,early=0;
 const open=():boolean=>asked>=limits.infrastructureRefusals||early>=limits.unsubmittedRefusals;
 return Object.freeze({
  open,
  streak:()=>early>=limits.unsubmittedRefusals?early:asked,
  record:answer=>{
   if(answer===undefined||open())return;
   if(answer.kind==="unavailable"&&(answer.reason==="cancelled"||answer.reason===LAND_FLEET_CIRCUIT_REASON_V1||answer.reason==="disabled"))return;
   if(answer.kind!=="unavailable"||answer.reason!=="infrastructure"){asked=0;early=0;}
   else if(answer.submitted===false)early++;
   else asked++;
  },
 });
}
