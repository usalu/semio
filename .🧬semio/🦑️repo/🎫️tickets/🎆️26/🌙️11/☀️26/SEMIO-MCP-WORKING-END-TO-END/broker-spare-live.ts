/** 🔬️ Read-only live check of the broker spare accounting: reads the real `vm_stat`, `sysctl` counters and the real gate directory (no reclaiming, nothing written) and evaluates the same snapshot twice, with the policy before the fix (kernel-available memory, whole reservations) and with the shipped one (reclaimable memory, measured ramp). Prints one JSON line.
 * @see ./🔎️broker-spare-accounting.md */
import {spawnSync} from "node:child_process";
import {totalmem} from "node:os";
import buildPolicy from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";
import {readGrants,readWaiters,hostCapacityDirectoryV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts";
import {evaluateHostCapacityV1,readHostCapacityPolicyV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
import {parseDarwinCountersV1,reduceHostSampleV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";

const run=(command:string,args:string[])=>spawnSync(command,args,{encoding:"utf8"}).stdout;
const {rampLookaheadMilliseconds:_a,compressedReclaimBasisPoints:_b,...plainMemory}=buildPolicy.hostCapacity.memory as Record<string,unknown>;
const shipped=readHostCapacityPolicyV1(buildPolicy.hostCapacity),before=readHostCapacityPolicyV1({...buildPolicy.hostCapacity,memory:plainMemory});
const now=Date.now(),counters=parseDarwinCountersV1(run("vm_stat",[]),run("sysctl",["vm.swapusage"]),run("sysctl",["-n","kern.memorystatus_vm_pressure_level"]));
const facts={platform:"darwin" as const,cores:Number(run("sysctl",["-n","hw.logicalcpu"])),totalMegabytes:Math.floor(totalmem()/1048576),atMs:now,load:null};
const directory=hostCapacityDirectoryV1(),grants=readGrants(directory,now,shipped,undefined,undefined,false),waiters=readWaiters(directory,now,shipped,undefined,false);
const report=(label:string,policy:typeof shipped)=>{const host=reduceHostSampleV1(policy,facts,counters),evaluation=evaluateHostCapacityV1(policy,host,grants,waiters,now);return {label,availableMegabytes:host.availableMegabytes,compressedMegabytes:host.compressedMegabytes,swapUsedMegabytes:host.swapUsedMegabytes,floorMegabytes:evaluation.floorMegabytes,unrealizedMegabytes:evaluation.unrealizedMegabytes,spareMegabytes:evaluation.headroomMegabytes,binding:evaluation.binding,waiting:evaluation.decisions.filter(row=>row.verdict==="wait").map(row=>row.reason),admitting:evaluation.decisions.filter(row=>row.verdict==="admit").length};};
console.log(JSON.stringify({grants:grants.length,waiters:waiters.length,before:report("before",before),after:report("after",shipped)}));
