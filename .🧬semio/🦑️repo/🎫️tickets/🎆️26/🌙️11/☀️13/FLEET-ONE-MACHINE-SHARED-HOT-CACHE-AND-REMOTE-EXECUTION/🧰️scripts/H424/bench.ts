import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
const root=process.argv[2]!,ticks=Number(process.argv[3]??200),size=Number(process.argv[4]??1500);
const W=`${root}/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/`;
const loop:any=await import(W+"🔁️loop/🟦️.ts"),warden:any=await import(W+"🟦️.ts");
import {makeRows} from "./rows.ts";
const base="/work/semio";
const rows=makeRows(size);
const dir=mkdtempSync(join(tmpdir(),"h424-bench-"));
let clock=1_800_000_000_000;
const ports={directory:join(dir,"warden"),now:()=>clock,sleep:async(ms:number)=>{clock+=ms;},write:()=>undefined,signal:()=>undefined,mode:()=>"enforce" as const,
 sample:async()=>({totalMegabytes:16384,availableMegabytes:3600,swapUsedMegabytes:2000,swapOutMegabytesPerSecond:0,compressedMegabytes:2000,pressure:"warn" as const,swapFreeMegabytes:1500,swapVolumeFreeMegabytes:50000,swapFileMegabytes:1024,intervalMilliseconds:500}),
 table:async()=>rows};
const {mkdirSync}=await import("node:fs");mkdirSync(join(dir,"warden"),{recursive:true});
const policy={...warden.HOST_WARDEN_POLICY_V1,idleMilliseconds:3.6e9};
const cpu0=process.cpuUsage(),t0=performance.now();
const result=await loop.runHostWardenLoopV1({ports,policy,maxTicks:ticks,code:"bench",workspaces:[base],grants:()=>[],waiters:()=>[]});
const cpu=process.cpuUsage(cpu0),wall=performance.now()-t0;
const sleeps=Math.round((clock-1_800_000_000_000)/ticks);
console.log(JSON.stringify({root:root.includes("stage")?"stage":"live",rows:rows.length,ticks:result.ticks,cpuMsPerTick:+((cpu.user+cpu.system)/1000/ticks).toFixed(2),wallMsPerTick:+(wall/ticks).toFixed(2),avgSimulatedIntervalMs:sleeps,counters:result.counters}));
rmSync(dir,{recursive:true,force:true});
