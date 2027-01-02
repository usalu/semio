import {checkoutTestMemoRootV1,offloadCheckoutTestV1,type CheckoutTestOutcomeV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts";
import type {CheckoutTestRequestV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import {fleetCheckoutReplicaV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts";
import type {CheckoutTestOverlayEntryV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import {readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
import {landPauseV1} from "../🪟️overlay/🟦️.ts";
import {landSumCountsV1,landTestCountsV1,landTestRowsV1,type LandTestCountsV1,type LandExpiredV1,type LandNotVerifiedV1,type LandTestFailureV1} from "../🧾️test-results/🟦️.ts";
import {landTextV1,type LandLanguageV1,type LandTextKeyV1} from "../📖️texts/🟦️.ts";
import {LAND_FLEET_CIRCUIT_REASON_V1,landFleetCircuitV1} from "./🛑️circuit/🟦️.ts";

/** 🧪️ One gate shipped to the fleet: the type check of scripts or the run of test files. */
export type LandRemoteGateV1=Readonly<{kind:"typecheck"|"tests";paths:readonly string[]}>;

type LandRemoteFieldsV1=Readonly<{worker:string;seconds:number;passed:boolean;counts?:LandTestCountsV1;lines:readonly string[];tail?:string;failures?:readonly LandTestFailureV1[];notVerified?:readonly LandNotVerifiedV1[];expired?:readonly LandExpiredV1[]}>;

/** 🧩️ A test file of a gate that no worker verified, with the last reason; the caller runs it here. */
export type LandRemoteOpenV1=Readonly<{file:string;reason:string;detail:string}>;

/** 🏁️ How the fleet answered: a verdict on every file (the workers that ran it, the seconds, the last lines, for a type check the whole returned tail, and, for tests, the failing files), a partial one (the same for the verified files plus the `open` files the caller still has to run here; it never passes for the gate), or that no worker verified anything, with a reason and detail and `submitted: false` when no request reached the scheduler; the caller then runs the gate here. */
export type LandRemoteOutcomeV1=LandRemoteFieldsV1&Readonly<{kind:"verdict"}>|LandRemoteFieldsV1&Readonly<{kind:"partial";open:readonly LandRemoteOpenV1[]}>|Readonly<{kind:"unavailable";reason:string;detail:string;submitted?:boolean}>;

/** 🔌️ Runs one gate of a changeset on idle fleet workers; never throws. `notice` receives the progress lines of a wait for a worker. */
export type LandRemotePortV1=(request:Readonly<{gate:LandRemoteGateV1;changeset:LandChangesetV1;language:LandLanguageV1;measurement?:boolean;notice?:(line:string)=>void;signal?:AbortSignal}>)=>Promise<LandRemoteOutcomeV1>;

/** 🔌️ The seams of the fleet port: the offload, the clock and the sleep (cancelled by the signal); tests replace them. */
export type LandRemoteSeamsV1=Readonly<{offload?:typeof offloadCheckoutTestV1;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;cut?:()=>Promise<CheckoutTestRequestV1["cut"]|undefined>}>;

const testNeedV1=async(paths:readonly string[]):Promise<number|undefined>=>{
 const table=await import("../../../../../../../🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🟦️.ts");
 return table.testFileNeedMegabytesV1(table.readTestFileBudgetsV1(),paths);
};

type LandRemoteWhyV1="bound"|"predicted"|"attempts"|"refused";
type LandRemoteAskV1=Readonly<{kind:"done";done:Extract<CheckoutTestOutcomeV1,{kind:"done"}>;rows?:ReturnType<typeof landTestRowsV1>}>|Readonly<{kind:"unmet";done:Extract<CheckoutTestOutcomeV1,{kind:"unmet"}>}>|Readonly<{kind:"open";reason:string;detail:string;why:LandRemoteWhyV1;count:number;submitted?:boolean}>;
type LandRemoteQueueV1=Readonly<{avoid?:readonly string[];queue?:boolean;queueMilliseconds?:number;retryMilliseconds?:number}>;
const HERE={bound:"remote.file-here-bound",predicted:"remote.file-here-predicted",attempts:"remote.file-here-attempts",refused:"remote.file-here-refused"} as const satisfies Record<LandRemoteWhyV1,LandTextKeyV1>;

/** 🛰️ The default fleet port: ships the changeset as a digest-addressed delta on the replica of an idle Ready worker (`overlay` of the checkout test offload: the worker refuses when its replica differs from a base), runs a type check on one worker and each test file on its own worker, asked for the megabytes of its row in the file budget table (the class of a file nobody declared), at most `remote.parallel` at once, and returns structured verdicts. A refusal or failure of one file concerns only that file: for a reason of `remote.retryReasons` it is asked again, avoiding the workers known to have failed it, until `remote.attempts` asks failed; a file the run reports expired or not verified counts the same, so a remote pass is never weaker than a local one. A file no worker has room for (`remote.capacityReasons`) is queued at the scheduler for at most `remote.waitSeconds`, unless the scheduler predicts no room within that time (then this machine is faster); after a file waited that long in vain, later files do not wait until a worker answers again. Every file left over is `open` in a partial answer. A failing test is a verdict and is never asked again. The port stops asking by the rule of `fleetCircuit` (see `landFleetCircuitV1`). `notice` says for every file where it ran or why it runs here. A machine without a workspace variable is the member of the fleet in the checkout the command runs in (`SEMIO_WORKSPACE_ROOT` defaults to `root`). The mode `never` of `SEMIO_LAND_REMOTE` answers `unavailable` without asking.
 * @see ../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🧬️schema/🔣️.json */
export function landRemoteFleetV1(root:string,environment:NodeJS.ProcessEnv,ports:LandRemoteSeamsV1={},limits:LandPolicyV1=readLandPolicyV1()):LandRemotePortV1{
 const claim=new Set<string>(),rule=limits.gates.remote,unavailable=(reason:string,detail="",submitted?:boolean):LandRemoteOutcomeV1=>({kind:"unavailable",reason,detail:detail.slice(0,rule.detailCharacters),...submitted===undefined?{}:{submitted}}),now=ports.now??Date.now,sleep=ports.sleep??landPauseV1,fleet={...environment,SEMIO_WORKSPACE_ROOT:environment.SEMIO_WORKSPACE_ROOT||root};
 const attempt=async(request:Parameters<LandRemotePortV1>[0],paths:readonly string[],queue:LandRemoteQueueV1,cut?:CheckoutTestRequestV1["cut"]):Promise<CheckoutTestOutcomeV1>=>{
  const entries:CheckoutTestOverlayEntryV1[]=request.changeset.entries.map(row=>({path:row.path,op:row.op,...row.base?{base:row.base}:{},...row.after?{after:row.after}:{}})),bytes=new Map<string,Uint8Array>();
  for(const row of request.changeset.entries)if(row.after&&request.changeset.bytes.has(row.path))bytes.set(row.after,request.changeset.bytes.get(row.path)!);
  const need=request.gate.kind==="tests"?await testNeedV1(paths):undefined;
  return (ports.offload??offloadCheckoutTestV1)({root,memoRoot:checkoutTestMemoRootV1(root),environment:fleet,file:paths[0]!,...need===undefined?{}:{needMegabytes:need},...entries.length?{overlay:{value:{entries,gate:{kind:request.gate.kind,paths}},bytes}}:{},budgetSeconds:request.gate.kind==="typecheck"?rule.typecheckSeconds:rule.testSeconds,language:request.language,claim,...queue,...cut===undefined?{}:{cut},...request.signal?{signal:request.signal}:{}});
 };
 const readCut=ports.cut??(async()=>await fleetCheckoutReplicaV1(root)?.cut());
 return async request=>{
  if(environment[rule.variable]==="never")return unavailable("disabled",rule.variable+"=never");
  const begin=now(),circuit=landFleetCircuitV1(limits.gates.fleetCircuit),say=(key:LandTextKeyV1,values:Record<string,string|number>)=>request.notice?.(landTextV1(request.language,key,values));
  const cut=request.measurement===true?await readCut().catch(()=>undefined):undefined;
  const short=(reason:string,detail:string)=>(detail===""?reason:reason+": "+detail).slice(0,limits.limits.diagnosticCharacters);
  let saturated=false;
  const ask=async(label:string,paths:readonly string[]):Promise<LandRemoteAskV1>=>{
   const avoid=new Set<string>();let failed=0,until:number|undefined,queued:number|undefined,said=-Infinity,submitted:boolean|undefined;
   const open=(reason:string,detail:string,why:LandRemoteWhyV1="refused"):LandRemoteAskV1=>({kind:"open",reason,detail,why,count:failed,...submitted===undefined?{}:{submitted}});
   for(;;){
    if(request.signal?.aborted)return open("cancelled","");
    if(circuit.open())return open(LAND_FLEET_CIRCUIT_REASON_V1,"");
    let done:CheckoutTestOutcomeV1,reason:string,detail:string,worker:string|undefined;
    try{
     done=await attempt(request,paths,{...avoid.size?{avoid:[...avoid]}:{},...queued===undefined?{}:{queue:true,queueMilliseconds:queued,retryMilliseconds:0}},cut);
     if(done.kind==="unmet"){saturated=false;return {kind:"unmet",done};}
     if(done.kind==="done"){
      saturated=false;
      if(request.gate.kind==="typecheck")return {kind:"done",done};
      const rows=landTestRowsV1(done.result,limits,paths);
      if(request.measurement===true||rows.expired.length+rows.notVerified.length===0)return {kind:"done",done,rows};
      [reason,detail,worker]=rows.expired.length?["capacity-expired",rows.expired[0]!.holder,done.origin]:["not-verified",rows.notVerified[0]!.missing,done.origin];
     }else{[reason,detail,worker]=[done.reason,done.detail,done.worker];submitted=submitted===true||done.submitted;}
    }catch(error){done={kind:"local",reason:"infrastructure",detail:"",submitted:true};submitted=true;[reason,detail,worker]=["fault",String((error as Error)?.message??error),undefined];}
    if(request.signal?.aborted)return open("cancelled","");
    if(rule.capacityReasons.includes(reason)){
     const at=now();until??=at+rule.waitSeconds*1000;
     const left=until-at,predicted=done.kind==="local"?done.retryAfterMilliseconds:undefined;
     if(left<=0){saturated=true;return open(reason,detail,"bound");}
     if(predicted!==undefined&&predicted>left)return open(reason,detail,"predicted");
     if(saturated)return open(reason,detail,"bound");
     const pause=Math.min(left,Math.max(1000,Math.min(rule.pollSeconds*1000,predicted??Infinity)));
     if(at-said>=pause){said=at;say("remote.waiting",{gate:label,waited:Math.round((at-begin)/1000),maximum:rule.waitSeconds,reason:short(reason,detail)});}
     if(queued!==undefined)try{await sleep(pause,request.signal);}catch{return open("cancelled","");}
     queued=Math.max(1,until-now());
     continue;
    }
    if(!rule.retryReasons.includes(reason))return open(reason,detail);
    if(worker!==undefined)avoid.add(worker);
    if(++failed>=rule.attempts)return open(reason,detail,"attempts");
    say("remote.file-retry",{file:label,worker:worker??landTextV1(request.language,"remote.a-worker",{}),reason:short(reason,detail),next:failed+1,maximum:rule.attempts});
    until=undefined;queued=undefined;
   }
  };
  const here=(label:string,found:Extract<LandRemoteAskV1,{kind:"open"}>)=>{if(found.reason!=="cancelled")say(HERE[found.why],{file:label,reason:short(found.reason,found.detail),...found.why==="attempts"?{count:found.count}:found.why==="refused"?{}:{maximum:rule.waitSeconds}});};
  try{
   if(request.gate.kind==="typecheck"){
    const found=await ask("typecheck",request.gate.paths);
    if(found.kind==="open"){here("typecheck",found);return unavailable(found.reason,found.detail,found.submitted);}
    if(found.kind==="unmet")return unavailable("no-capable-worker",found.done.detail);
    const done=found.done,row=done.result as {exitCode?:number;tail?:string};
    say("remote.file-ran",{file:"typecheck",worker:done.origin,seconds:done.seconds});
    return {kind:"verdict",worker:done.origin,seconds:done.seconds,passed:done.exitCode===0&&row.exitCode===0,lines:(row.tail??"").split("\n").filter(Boolean).slice(-12),tail:row.tail??""};
   }
   const paths=request.gate.paths,queue=[...paths],verdicts=new Map<string,LandRemoteFieldsV1>(),open=new Map<string,LandRemoteOpenV1>();
   let reached=false;
   await Promise.all(Array.from({length:Math.min(rule.parallel,queue.length)},async()=>{
    for(let file=queue.shift();file!==undefined;file=queue.shift()){
     let found=await ask(file,[file]);
     if(found.kind==="unmet"){
      if(request.measurement===true&&found.done.missingTool!==undefined){verdicts.set(file,{worker:found.done.origin,seconds:0,passed:false,lines:[],failures:[],notVerified:[{file,missing:"tool "+found.done.missingTool}],expired:[]});continue;}
      found={kind:"open",reason:"no-capable-worker",detail:found.done.detail,why:"refused",count:0};
     }
     circuit.record(found.kind==="open"?{kind:"unavailable",reason:found.reason,...found.submitted===undefined?{}:{submitted:found.submitted}}:{kind:"verdict"});
     if(found.kind==="open"&&found.submitted!==false&&found.reason!==LAND_FLEET_CIRCUIT_REASON_V1&&found.reason!=="cancelled")reached=true;
     if(found.kind==="open"){open.set(file,{file,reason:found.reason,detail:found.detail.slice(0,rule.detailCharacters)});here(file,found);continue;}
     const done=found.done,rows=found.rows!,silent=request.measurement!==true&&done.exitCode!==0&&rows.failures.length===0,failures=silent?[{file,names:[],detail:"exit "+done.exitCode}]:rows.failures;
     say("remote.file-ran",{file,worker:done.origin,seconds:done.seconds});
     const counts=landTestCountsV1(done.result);
     verdicts.set(file,{worker:done.origin,seconds:done.seconds,...counts===undefined?{}:{counts},passed:done.exitCode===0&&failures.length===0,lines:silent?[file+": exit "+done.exitCode]:rows.lines,failures,notVerified:rows.notVerified,expired:rows.expired});
    }
   }));
   const answered=paths.flatMap(file=>verdicts.get(file)??[]),left=paths.flatMap(file=>open.get(file)??[]);
   if(!answered.length&&left.length){const first=left.find(row=>row.reason!=="cancelled"&&row.reason!==LAND_FLEET_CIRCUIT_REASON_V1)??left[0]!;return unavailable(first.reason,first.detail,reached);}
   const fields:LandRemoteFieldsV1={worker:[...new Set(answered.map(row=>row.worker))].join(", "),seconds:Math.max(0,...answered.map(row=>row.seconds)),...landSumCountsV1(answered.map(row=>row.counts))===undefined?{}:{counts:landSumCountsV1(answered.map(row=>row.counts))!},passed:answered.every(row=>row.passed),lines:answered.flatMap(row=>row.lines),failures:answered.flatMap(row=>row.failures??[]),notVerified:answered.flatMap(row=>row.notVerified??[]),expired:answered.flatMap(row=>row.expired??[])};
   return left.length?{kind:"partial",...fields,open:left}:{kind:"verdict",...fields};
  }catch(error){return unavailable("fault",String((error as Error)?.message??error));}
 };
}
