/** 🛰️ The `lock-watch` sidecar of the replica daemon on the group server: every `intervalSeconds` it runs one round in a process of its own, so the heartbeat never waits, and that round reads in workers of their own, so their memory goes back. All of them run at low priority, Cargo included. Only one holds `run.lock` at a time; a second start says so and ends. A stop ends every process through its own handle. State, inventory, log and progress live in `.cache/f/lock-watch` of the checkout, the offered stage in `~/.local/share/semio`.
 *
 * usage: bun 🟦️.ts sidecar | bun 🟦️.ts round [--root=<tree>] [--state=<folder>] [--stage=<folder>] [--store=<store>] [--policy=<file of values that replace the policy>] | bun 🟦️.ts work --root=<tree>
 * @see ../🧬️schema/🔣️.json */
import {spawn} from "node:child_process";
import {readFileSync,rmSync} from "node:fs";
import {homedir,setPriority} from "node:os";
import {join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {setTimeout as delay} from "node:timers/promises";
import {ownProcessIdentityV1} from "../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import * as protocol from "../../🔁️replica/🧷️sidecars/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};
import {lockRowTextV1,lockTextV1,LOCK_LANGUAGES_V1} from "../📖️texts/🟦️.ts";
import {lockWatchRoundV1,type LockPhaseV1,type LockPolicyV1,type LockRowV1} from "../🟦️.ts";

const file=fileURLToPath(import.meta.url),abort=new AbortController(),stop=()=>abort.abort();
for(const name of ["SIGTERM","SIGINT"] as const)process.once(name,stop);
const argument=(name:string):string|undefined=>process.argv.find(word=>word.startsWith(`--${name}=`))?.slice(name.length+3);
const both=(line:(language:"en"|"de")=>string,write:(text:string)=>void=console.log):void=>{for(const language of LOCK_LANGUAGES_V1)write(line(language));};
const root=resolve(argument("root")??process.env.SEMIO_FLEET_ROOT??process.cwd()),state=resolve(argument("state")??join(root,".cache","f","lock-watch")),claim=join(state,"run.lock");
const low=():void=>{try{setPriority(policy.priority);}catch{}};
const rules=():LockPolicyV1=>({...policy,...argument("policy")?JSON.parse(readFileSync(argument("policy")!,"utf8")):{}}) as LockPolicyV1;

async function work():Promise<void>{
 const{lockWorkV1}=await import("../👷️worker/🟦️.ts");
 let text="";
 for await(const chunk of process.stdin)text+=chunk;
 lockWorkV1(root,JSON.parse(text),policy.recycleMiB,(folder,answer)=>process.stdout.write(JSON.stringify({folder,answer})+"\n"));
}

async function round():Promise<void>{
 low();
 const{lockClaimV1,lockWatchPortsV1}=await import("../🔌️adapters/🟦️.ts");
 const supervisor=Number(process.env.SEMIO_LOCK_WATCH_HOLDER)||0,holder=lockClaimV1(claim);
 if(holder&&holder.pid!==supervisor){both(language=>lockTextV1(language,"held",{pid:holder.pid}),console.error);process.exitCode=3;return;}
 const watch=supervisor?setInterval(()=>{if(process.ppid!==supervisor)stop();},1000):undefined;
 try{
  const applied=rules(),store=argument("store")??process.env.SEMIO_FLEET_STORE_ROOT,started=performance.now();
  let spoken=0;
  const report=(phase:LockPhaseV1,done:number,total:number):void=>{if(total>20&&(done===total||Date.now()-spoken>30_000)){spoken=Date.now();both(language=>lockTextV1(language,"progress."+phase,{done,total}));}};
  const ports=lockWatchPortsV1({root,state,stage:resolve(argument("stage")??join(homedir(),".local","share","semio",applied.stageId+"-stage")),...store?{store}:{}},applied,[process.execPath,file,"work",`--root=${root}`],abort.signal,(row:LockRowV1)=>both(language=>lockRowTextV1(language,row)),report);
  const{state:held,inventory}=ports.load(),summary=await lockWatchRoundV1(ports,held,inventory,applied);
  if(summary){const raw=process.resourceUsage().maxRSS;console.log(JSON.stringify({...summary,seconds:Math.round((performance.now()-started)/100)/10,peakMiB:Math.round(raw/(raw>1<<24?1<<20:1<<10))}));}
 }finally{clearInterval(watch);if(!holder)rmSync(claim,{force:true});}
}

async function sidecar():Promise<void>{
 const{SEMIO_FLEET_ORIGIN:self,SEMIO_FLEET_ROOT:worktree,SEMIO_FLEET_SIDECAR_RECORD:record,SEMIO_FLEET_SIDECAR_LEASE:base,SEMIO_FLEET_SIDECAR_LEASE_MS:declared}=process.env;
 if(!self||!worktree||!record||!base)throw Error("fleet context missing");
 low();
 const{lockClaimV1}=await import("../🔌️adapters/🟦️.ts");
 const holder=lockClaimV1(claim);
 if(holder){both(language=>lockTextV1(language,"held",{pid:holder.pid}),console.error);process.exitCode=3;return;}
 const startedMs=Date.now(),entrySha256=protocol.sidecarEntryHashV1(file);
 if(!entrySha256)throw Error("lock watch entry unreadable");
 const lease=protocol.sidecarLeaseOfV1(base,process.pid),expire=Number(declared)||protocol.sidecarProtocolV1.leaseMilliseconds;
 const tick=()=>{
  if(protocol.sidecarLeaseExpiredV1(lease,Date.now(),expire,startedMs))return stop();
  protocol.writeSidecarRecordV1(record,{version:1,name:"lock-watch",...ownProcessIdentityV1(),startedMs,wallMs:Date.now(),entrySha256});
 };
 tick();
 const heartbeat=setInterval(tick,protocol.sidecarProtocolV1.recordMilliseconds);
 try{
  while(!abort.signal.aborted&&protocol.sidecarEntryHashV1(file)===entrySha256){
   const began=Date.now(),child=spawn(process.execPath,[file,"round",`--root=${worktree}`],{stdio:["ignore","inherit","inherit"],windowsHide:true,env:{...process.env,SEMIO_LOCK_WATCH_HOLDER:String(process.pid)}});
   const ended=new Promise<number|null>(done=>{child.once("error",()=>done(1));child.once("exit",done);});
   let force:ReturnType<typeof setTimeout>|undefined;
   const end=()=>{child.kill("SIGTERM");force=setTimeout(()=>child.kill("SIGKILL"),3000);};
   abort.signal.addEventListener("abort",end,{once:true});
   if(abort.signal.aborted)end();
   const code=await ended;
   clearTimeout(force);
   abort.signal.removeEventListener("abort",end);
   if(code!==0&&!abort.signal.aborted)both(language=>lockTextV1(language,"round.failed",{code}),console.error);
   await delay(Math.max(1000,policy.intervalSeconds*1000-(Date.now()-began)),undefined,{signal:abort.signal}).catch(()=>{});
  }
 }finally{clearInterval(heartbeat);rmSync(claim,{force:true});}
}

const mode=process.argv[2];
try{
 if(mode==="work")await work();
 else if(mode==="round")await round();
 else if(mode==="sidecar")await sidecar();
 else{both(language=>lockTextV1(language,"usage",{}),console.error);process.exitCode=1;}
}catch(error){
 if(!abort.signal.aborted)throw error;
 if(mode==="round")both(language=>lockTextV1(language,"round.cancelled",{}),console.error);
}
