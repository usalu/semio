import {hostFloorMegabytesV1,hostSpareTermsV1,hostLightLaneMegabytesV1,type HostCapacityPolicyV1,type HostSampleV1} from "../📏️decision/🟦️.ts";

/** 🧮️ What the host-capacity gate gives out to heavy requests, as the scheduler must count it so that one admission covers both: `budgetMegabytes` is the memory above the floor and the light lane (the most the reservations of all admitted jobs may sum to), `spareMegabytes` the memory that is really free for a heavy request right now (available - floor - light lane - pressure charge, the decision's own `hostSpareTermsV1`). A job the scheduler admits within these numbers is admitted by the gate at once, so no job is admitted twice by two budgets. A pure function that every language ports as written.
 * @see ../📏️decision/🟦️.ts hostSpareTermsV1
 * @see ./🧪️tests/🔣️.json */
export function hostSchedulerRoomV1(policy:HostCapacityPolicyV1,host:Pick<HostSampleV1,"totalMegabytes"|"availableMegabytes">):Readonly<{budgetMegabytes:number;spareMegabytes:number}>{
 const sample:HostSampleV1=Object.freeze({version:1,atMs:0,platform:"linux",cores:1,pressure:"normal",swapUsedMegabytes:null,swapOutMegabytesPerSecond:null,load:null,openFiles:null,openFilesMaximum:null,attachedImages:null,...host}),floor=hostFloorMegabytesV1(policy,sample),lane=(policy as HostCapacityPolicyV1&{lightLane?:Parameters<typeof hostLightLaneMegabytesV1>[0]}).lightLane,kept=lane===undefined?0:hostLightLaneMegabytesV1(lane,sample),terms=hostSpareTermsV1(policy,sample,[]);
 return Object.freeze({budgetMegabytes:Math.max(1,host.totalMegabytes-floor-kept),spareMegabytes:Math.max(0,host.availableMegabytes-floor-terms.laneMegabytes-terms.chargeMegabytes)});
}
