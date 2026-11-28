/** H156: deterministic micro-benchmark of one repo catalogue operation, cold (`bun script repo <argv>` as the daemon runs it today) against warm (the staged warm operation port), same argv and environment, on a worker. Prints one JSON row per argument vector and variant: wall milliseconds (median and all runs), peak resident bytes of the process that ran the command, idle resident bytes of a warm worker, and whether stdout and exit code equal the cold ones. */
import {expect,test} from "bun:test";
import {execFile,spawn,spawnSync} from "node:child_process";
import {writeWarmPreloadV1} from "../../../🏊️delegate/🟨️.mjs";
import {existsSync,mkdtempSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {createWarmOperationPortV1} from "../../../⚙️operation/🔥️warm/🟨️.mjs";
import {HOST_POLICY_V1} from "../../../📨️protocol/🎚️policy/🟨️.mjs";
import {waitFor} from "../../🟦️.ts";

const MiB=1048576,RUNS=Number(process.env.H156_RUNS??5);
const door="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts";
let root=import.meta.dir;while(!existsSync(join(root,door)))root=dirname(root);
const script=join(root,door);
const environment={...process.env,SEMIO_BUILD_SERVICE:"off",SEMIO_LANGUAGE:"en"} as Record<string,string>;
const ARGVS=(process.env.H156_ARGVS??"--help;tools list").split(";").map(text=>text.split(" "));
const median=(values:number[])=>[...values].sort((a,b)=>a-b)[Math.floor(values.length/2)]!;

const timed=(argv:string[])=>new Promise<{ms:number;peak:number;out:string;exit:number}>(resolve=>{
 const began=performance.now(),flag=process.platform==="darwin"?"-l":"-v",child=spawn("/usr/bin/time",[flag,process.execPath,script,"repo",...argv],{cwd:root,env:environment,stdio:["ignore","pipe","pipe"]});
 let out="",err="";child.stdout.on("data",chunk=>{out+=chunk;});child.stderr.on("data",chunk=>{err+=chunk;});
 child.once("close",code=>{
  const ms=performance.now()-began,darwin=/(\d+)\s+maximum resident set size/u.exec(err),linux=/Maximum resident set size \(kbytes\): (\d+)/u.exec(err);
  resolve({ms,peak:darwin?Number(darwin[1]):linux?Number(linux[1])*1024:0,out,exit:code??1});
 });
});
const idleOne=async(port:ReturnType<typeof portFor>,name:string)=>{if(!await waitFor(()=>port.memory().filter(row=>row.state==="idle").length===1,90000)){const probe=spawnSync(process.execPath,["--preload",writeWarmPreloadV1(mkdtempSync(join(tmpdir(),"h156p-"))),script],{cwd:root,env:environment,stdio:["ignore","pipe","pipe","pipe"],timeout:8000,encoding:"utf8"});throw new Error("H156-BENCH probe status="+probe.status+" signal="+probe.signal+" stderr="+String(probe.stderr).slice(0,1200)+" stdout="+String(probe.stdout).slice(0,300));}if(false)throw new Error("H156-BENCH no idle worker for "+name+" stats="+JSON.stringify(port.stats())+" memory="+JSON.stringify(port.memory())+" logs="+logs.join(" | "));};
const rssOf=(pid:number)=>new Promise<number>(resolve=>execFile("ps",["-o","rss=","-p",String(pid)],(error,text)=>resolve(error?0:Number(text.trim())*1024)));

const logs:string[]=[];
const portFor=(modules:readonly string[])=>createWarmOperationPortV1({log:(kind:string,detail:string)=>logs.push(kind+" "+detail),policy:{...HOST_POLICY_V1.operation.warm,modules,size:1} as never,script,environment,cwd:root,directory:mkdtempSync(join(tmpdir(),"h156-")),measure:()=>({budgetBytes:64*1024*MiB,otherBytes:0})});

test("cold against warm for the same argument vectors",async()=>{
 const rows:string[]=[],variants:[string,readonly string[]][]=[["warm-bare",[]],["warm-modules",HOST_POLICY_V1.operation.warm.modules]];
 for(const argv of ARGVS){
  const cold:Awaited<ReturnType<typeof timed>>[]=[];for(let i=0;i<RUNS;i++)cold.push(await timed(argv));
  rows.push(JSON.stringify({argv:argv.join(" "),variant:"cold",ms:cold.map(run=>Math.round(run.ms)),median:Math.round(median(cold.map(run=>run.ms))),peakMiB:Math.round(median(cold.map(run=>run.peak))/MiB),exit:cold[0]!.exit,bytes:cold[0]!.out.length}));
  for(const[name,modules]of variants){
   const port=portFor(modules);port.warm();
   await idleOne(port,name);
   const idle=port.memory()[0]!.bytes,times:number[]=[],peaks:number[]=[];let equal=true,exit=-1;
   for(let i=0;i<RUNS;i++){
    await idleOne(port,name);
    const pid=port.memory().find(row=>row.state==="idle")!.pid!,out:string[]=[];let peak=0,running=true;
    const sampler=(async()=>{while(running){peak=Math.max(peak,await rssOf(pid));await new Promise(done=>setTimeout(done,15));}})();
    const began=performance.now(),result=await port.run({argv,cwd:root,onOutput:(stream:string,text:string)=>{if(stream==="stdout")out.push(text);},onProgress:()=>undefined});
    times.push(performance.now()-began);running=false;await sampler;peaks.push(peak);exit=result.exit;equal=equal&&out.join("")===cold[0]!.out&&result.exit===cold[0]!.exit;
   }
   rows.push(JSON.stringify({argv:argv.join(" "),variant:name,ms:times.map(Math.round),median:Math.round(median(times)),peakMiB:Math.round(median(peaks)/MiB),idleMiB:Math.round(idle/MiB),exit,equalToCold:equal}));
   await port.close();
  }
 }
 throw new Error("H156-BENCH\n"+rows.join("\n"));
},600000);
