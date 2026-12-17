import {chargeWardenRowsV1} from "/home/deck/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts";
import {observeTreeMegabytesV1,readHostTextV1} from "/home/deck/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts";
import {readdir} from "node:fs/promises";
import {execFileSync} from "node:child_process";
let reads=0;const read=async(p:string)=>{reads++;return readHostTextV1(p);};
const rows=execFileSync("ps",["-A","-o","pid=,ppid=,pgid=,rss=,state="],{encoding:"utf8"}).split("\n").filter(Boolean).map(l=>{const [pid,parent,group,rss,state]=l.trim().split(/\s+/);return{pid:+pid!,parent:+parent!,group:+group!,memoryKilobytes:+rss!,stopped:state!.startsWith("T"),elapsedSeconds:100,start:"",command:""}}) as any;
const time=async(name:string,f:()=>Promise<unknown>)=>{reads=0;const c=process.cpuUsage(),t=performance.now();for(let i=0;i<5;i++)await f();const u=process.cpuUsage(c);console.log(name,"per call: reads",reads/5,"wall ms",((performance.now()-t)/5).toFixed(1),"cpu ms",((u.user+u.system)/5000).toFixed(1));};
await time("charge",()=>chargeWardenRowsV1("linux",rows,{read}));
await time("observeTree(init)",()=>observeTreeMegabytesV1(1,undefined,"linux",{read,list:()=>readdir("/proc")}));
