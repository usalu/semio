/** 🔐 Requires an authentic retained capacity reservation for grouped graph preflights. */
import { resolve } from "node:path";
type Plan={id:string;memoryMegabytes:number;jobs?:number;cpu?:number};
type Grant={id:string;reservedMegabytes:number;cpu:number;jobs?:number;retainReservation?:boolean};
export function requirePreflightGrant(environment:Readonly<Record<string,string|undefined>>,plan:Plan|undefined,grant:Grant|undefined,minimum=1024) {
 if (environment.SEMIO_HOST_CAPACITY === "off" || !plan || !grant || environment.SEMIO_HOST_CAPACITY_GRANT !== plan.id || plan.id !== grant.id || plan.memoryMegabytes < minimum || grant.reservedMegabytes < minimum || grant.cpu < 1 || grant.retainReservation !== true) throw Error(`A live retained ${minimum} MB acceptance grant is required`);
 if (minimum === 2560 && (plan.jobs !== 1 || plan.cpu !== 1 || grant.jobs !== 1 || grant.cpu !== 1 || environment.SEMIO_BUILD_PARALLEL !== "1")) throw Error("A single-job, one-CPU extension grant is required");
}
if (import.meta.main) {
 const root=resolve(import.meta.dir,"../../../../../../..");
 const gate=await import(`${root}/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🟦️.ts`);
 const policy=(await import(`${root}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`)).default;
 const parsed=gate.readHostCapacityPolicyV1(policy.hostCapacity);
 const args=process.argv.slice(2);
 if(args.length>1||(args.length===1&&args[0]!=="--extension-build"))throw Error("Invalid acceptance grant mode");
 requirePreflightGrant(process.env,gate.readHostCapacityPlanV1(process.env),gate.readLiveHostCapacityReservationV1(process.env,parsed),args.length?2560:1024);
}
