/** 🛑️ The fleet circuit of one gate run: after `limit` answers in a row that were an infrastructure refusal (the fleet could not even be observed or uploaded to), the run stops asking the fleet and every gate runs here at once. Any other answer (a verdict, a busy fleet, no capable worker) shows that the fleet infrastructure works and resets the count; a cancelled or skipped request says nothing and changes nothing; once open the circuit stays open for the rest of the run. `limit` is `gates.fleetCircuit.infrastructureRefusals` of the land policy.
 * @see ../../🧬️schema/🔣️.json */
export type LandFleetCircuitV1=Readonly<{open:()=>boolean;record:(answer:Readonly<{kind:string;reason?:string}>|undefined)=>void;streak:()=>number}>;

export const LAND_FLEET_CIRCUIT_REASON_V1="circuit-open";

export function landFleetCircuitV1(limit:number):LandFleetCircuitV1{
 let streak=0;
 return Object.freeze({
  open:()=>streak>=limit,
  streak:()=>streak,
  record:answer=>{
   if(answer===undefined||streak>=limit)return;
   if(answer.kind==="unavailable"&&(answer.reason==="cancelled"||answer.reason===LAND_FLEET_CIRCUIT_REASON_V1||answer.reason==="disabled"))return;
   streak=answer.kind==="unavailable"&&answer.reason==="infrastructure"?streak+1:0;
  },
 });
}
