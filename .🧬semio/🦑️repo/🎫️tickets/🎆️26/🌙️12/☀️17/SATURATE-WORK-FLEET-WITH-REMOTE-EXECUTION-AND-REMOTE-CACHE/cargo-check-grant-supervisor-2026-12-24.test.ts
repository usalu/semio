/** 🛂️ Probe: does the host warden end a run that holds more than its grant? Pure decisions over a 16 GiB worker. */
import {expect,test} from "bun:test";
import {HOST_WARDEN_POLICY_V1,decideHostWardenV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";

const run={id:"p101",pid:101,kind:"granted",rank:70,elapsedSeconds:120,megabytes:9000,grantMegabytes:2048,suspended:false,suspendedSeconds:0,canSuspend:true,canCancel:true,scope:"tree",signal:"SIGTERM"} as never;
const host=(availableMegabytes:number,pressure:"normal"|"warn"|"critical")=>({totalMegabytes:16384,availableMegabytes,swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,compressedMegabytes:0,pressure,swapFreeMegabytes:null,swapVolumeFreeMegabytes:null});

for(const [name,available,pressure] of [["roomy",9000,"normal"],["guard",2800,"warn"],["danger",900,"critical"]] as const)test(name,()=>{
 const decision=decideHostWardenV1(HOST_WARDEN_POLICY_V1,host(available,pressure),[run],{level:"calm",calmTicks:0});
 console.log(name,JSON.stringify({level:decision.level,trigger:decision.trigger,actions:decision.actions}));
 expect(decision.actions.some(action=>action.action==="cancel"&&name==="roomy")).toBe(false);
});
