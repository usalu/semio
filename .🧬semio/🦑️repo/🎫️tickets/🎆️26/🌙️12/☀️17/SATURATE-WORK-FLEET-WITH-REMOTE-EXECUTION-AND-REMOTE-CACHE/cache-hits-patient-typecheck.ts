/** 🐢️ Asks the fleet for the type check of prepared stages through the land gate's own remote port: one request at a time, worker only (the port never runs here and no overlay is built here), each request queued up to 12 minutes on its worker, the time the worker puts it back included (given up when the worker stops publishing for 3), 90 s between attempts, never on g1-m03, m04, m05, m06, m09, m12, m15, m19 or m20; workers whose published serving verdict is `sealed` are asked first.
 * The stages take turns: one attempt each, unanswered ones come round again. At memory pressure 4, after 3 minutes of pressure 2 with swap-outs rising, when the memory guard reports danger or below 32 GiB free it cancels its request and waits for two calm minutes; it ends at 09:00.
 * Usage (from the checkout root): bun cache-hits-patient-typecheck.ts <out.jsonl> [--plan] */
import {execFileSync} from "node:child_process";
import {appendFileSync,readFileSync,readdirSync,statfsSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {join,resolve} from "node:path";

const root=process.cwd(),out=resolve(process.argv[2]!),planOnly=process.argv.includes("--plan"),home=join(homedir(),".local/share/semio");
const library=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"),land=join(library,"🏗️build/🚉️land"),checkout=join(library,"🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test");
const {landChangesetV1,landHashV1,readLandPolicyV1}=await import(join(land,"🟦️.ts"));
const {landRemoteFleetV1}=await import(join(land,"🛰️remote/🟦️.ts"));
const {landCheckedScriptsV1}=await import(join(land,"🔬️gates/🟦️.ts"));
const {offloadCheckoutTestV1}=await import(join(checkout,"🔌️client/🟦️.ts"));
const {fleetCheckoutReplicaV1}=await import(join(checkout,"🧭️replica/🟦️.ts"));
const {executeOffloadV1}=await import(join(library,"🏗️build/🌐️remote-execution/🚀️offload/🔌️client/🟦️.ts"));

/** 📋️ Label, the cumulative stage whose files are shipped, and the stage whose scripts are checked. */
const stages:readonly (readonly [string,string,string])[]=[
 ["landfix","cache-hits/stage-landfix","cache-hits/stage-landfix"],["landqueue","cache-hits/check-landqueue","cache-hits/stage-landqueue"],["serving-fix","serving-fix-stage","serving-fix-stage"],["held-pass","held-pass-stage","held-pass-stage"],["sidecar-lease","sidecar-lease-stage","sidecar-lease-stage"],
 ["compress","cache-hits/stage-compress","cache-hits/stage-compress"],["leases2","cache-hits/check-leases2","cache-hits/stage-leases2"],["spoolpin","cache-hits/check-spoolpin","cache-hits/stage-spoolpin"],["unitkey","cache-hits/check-unitkey","cache-hits/stage-unitkey"],
 ["cutoff","cache-hits/stage-cutoff","cache-hits/stage-cutoff"],["landsignal","cache-hits/check-landsignal","cache-hits/stage-landsignal"],["landdryrun","cache-hits/stage-landdryrun","cache-hits/stage-landdryrun"]];
const excluded=/m(?:03|04|05|06|09|12|15|19|20)\b/u,queueMilliseconds=12*60_000,silentMilliseconds=180_000,pauseMilliseconds=90_000,policy=readLandPolicyV1();
const note=(row:object):void=>appendFileSync(out,JSON.stringify({at:new Date().toLocaleTimeString("de-CH"),...row})+"\n");

const deadline=new Date();deadline.setHours(9,0,0,0);
const read=(command:string,args:string[]):string=>execFileSync(command,args,{encoding:"utf8"});
const swapouts=():number=>Number(/Swapouts:\s+(\d+)/u.exec(read("vm_stat",[]))![1]);
let warned:{at:number;swapouts:number}|undefined;
const unfit=():string|undefined=>{
 const level=Number(read("sysctl",["-n","kern.memorystatus_vm_pressure_level"]));
 if(level>=4)return "memory pressure "+level;
 if(level!==2)warned=undefined;else if(warned===undefined)warned={at:Date.now(),swapouts:swapouts()};
 else if(Date.now()-warned.at>180_000){const now=swapouts();if(now>warned.swapouts)return "memory pressure 2 for 3 minutes with swap-outs rising";warned={at:Date.now(),swapouts:now};}
 try{if(JSON.parse(readFileSync("/Users/Shared/semio-store/v1/origins/g1-server/memory.json","utf8")).level==="danger")return "memory guard reports danger";}catch{}
 const disk=statfsSync(tmpdir());
 if(disk.bavail*disk.bsize<32*2**30)return "below 32 GiB free";
 return undefined;
};
let stop=new AbortController();
const end=(reason:string):never=>{note({kind:"stop",reason});stop.abort();process.exit(75);};
/** ⏸️ Holds every new request until the hub has been calm for two minutes. */
const calm=async():Promise<void>=>{
 for(let quiet=12,said:string|undefined;;){
  if(Date.now()>=deadline.getTime())end("09:00 reached");
  const reason=unfit();
  if(reason===undefined){if(said===undefined||--quiet<=0){if(said!==undefined){note({kind:"resume"});stop=new AbortController();}return;}}
  else{if(said===undefined)note({kind:"pause",reason});said=reason;quiet=12;}
  await Bun.sleep(10_000);
 }
};

const replica=fleetCheckoutReplicaV1(root);
if(replica===undefined)throw Error("no fleet replica");
const sealed=(pin:string):number=>{try{return JSON.parse(readFileSync(join("/Users/Shared/semio-store/v1/origins",pin,"serving.json"),"utf8")).verdict.reason==="sealed"?0:1;}catch{return 1;}};
const readyWorkers=async():Promise<readonly string[]>=>((await replica.peers?.(undefined,stop.signal))??[]).filter((pin:string)=>!excluded.test(pin)).sort((left:string,right:string)=>sealed(left)-sealed(right));
let tried:string[]=[];
const offload=async(input:Parameters<typeof offloadCheckoutTestV1>[0]):ReturnType<typeof offloadCheckoutTestV1>=>{
 let last:Awaited<ReturnType<typeof offloadCheckoutTestV1>>={kind:"local",reason:"no-idle-machine",detail:"no ready worker outside the excluded ones"};
 for(const worker of await readyWorkers()){
  tried.push(worker);
  const gone=new AbortController(),reachable=setInterval(()=>{try{if(Date.now()-JSON.parse(readFileSync(join("/Users/Shared/semio-store/v1/origins",worker,"serving.json"),"utf8")).updatedMs>silentMilliseconds){note({kind:"silent",worker});gone.abort();}}catch{}},30_000);
  /** One bound for both queue phases: it runs while the request waits or was put back, not while it executes. */
  const spent=new AbortController(),until=Date.now()+queueMilliseconds;let bound:ReturnType<typeof setTimeout>|undefined;
  const onStage=(stage:string):void=>{clearTimeout(bound);if(stage==="QUEUED")bound=setTimeout(()=>{note({kind:"bound",worker});spent.abort();},Math.max(0,until-Date.now()));if(stage==="EXECUTING"||stage==="QUEUED")note({kind:"stage",worker,stage});};
  const execute=(spec:Parameters<typeof executeOffloadV1>[0])=>executeOffloadV1({...spec,requeueMilliseconds:queueMilliseconds});
  try{last=await offloadCheckoutTestV1({...input,queue:true,queueMilliseconds,onStage,ports:{execute},signal:AbortSignal.any([gone.signal,spent.signal,...input.signal===undefined?[]:[input.signal]]),target:{platform:undefined as never,worker}});}finally{clearInterval(reachable);clearTimeout(bound);}
  if(spent.signal.aborted&&last.kind==="local")last={kind:"local",reason:"queue-timeout",detail:"queued for the whole bound"};
  if(last.kind==="done"||(last.kind==="local"&&last.reason==="queue-timeout"))break;
 }
 return last;
};
const remote=landRemoteFleetV1(root,process.env,{offload},policy);

const plan=stages.map(([label,shipped,checked])=>{
 const changeset=landChangesetV1(join(home,shipped)),own=landChangesetV1(join(home,checked));
 const stale=changeset.entries.filter((entry:{path:string;base:string|null})=>{try{return entry.base!==landHashV1(readFileSync(join(root,entry.path)));}catch{return entry.base!==null;}}).map((entry:{path:string})=>entry.path);
 const paths=landCheckedScriptsV1(root,own,join(tmpdir(),"cache-hits-typecheck"),policy) as readonly string[];
 return {label,changeset,paths,stale};
});
if(planOnly){for(const row of plan)console.log(row.label,"entries",row.changeset.entries.length,"scripts",row.paths.length,"stale",row.stale.length);console.log("ready",await readyWorkers());process.exit(0);}

const watch=setInterval(()=>{if(Date.now()>=deadline.getTime())end("09:00 reached");const reason=unfit();if(reason!==undefined&&!stop.signal.aborted){note({kind:"cancel",reason});stop.abort();}},10_000);
const open=plan.filter(row=>{if(row.stale.length===0&&row.paths.length>0)return true;note({kind:"skipped",stage:row.label,stale:row.stale,scripts:row.paths.length});return false;});
note({kind:"start",stages:open.map(row=>row.label)});
/** 📏️ The type check peaks this checkout has learned from worker answers (megabytes by thread count), the measurement the declared class need lacks for a few files. */
const learnedPeaks=():Record<string,string>=>{const folder=join(root,".cache/f/offload-test/.cache/f/gate-peaks/c");try{return Object.fromEntries(readdirSync(folder).filter(name=>name.startsWith("typecheck_")).map(name=>[name,readFileSync(join(folder,name),"utf8")]));}catch{return {};}};
const attempts=new Map<string,number>();
while(open.length>0){
 for(const row of [...open]){
  if(stop.signal.aborted)stop=new AbortController();
  await calm();
  tried=[];const begun=Date.now(),attempt=(attempts.get(row.label)??0)+1;attempts.set(row.label,attempt);
  const answer=await remote({gate:{kind:"typecheck",paths:row.paths},changeset:row.changeset,language:"en",signal:stop.signal});
  const seconds=Math.round((Date.now()-begun)/1000);
  if(answer.kind==="verdict"){note({kind:"verdict",stage:row.label,worker:answer.worker,passed:answer.passed,files:row.paths.length,seconds,tail:answer.passed?undefined:answer.tail,typecheckPeaks:learnedPeaks()});open.splice(open.indexOf(row),1);}
  else note({kind:"unavailable",stage:row.label,attempt,reason:answer.reason,detail:answer.detail.slice(0,300),tried,seconds});
  await Bun.sleep(pauseMilliseconds);
 }
}
clearInterval(watch);note({kind:"end"});
