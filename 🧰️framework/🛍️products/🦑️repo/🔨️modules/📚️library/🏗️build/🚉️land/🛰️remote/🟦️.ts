import {checkoutTestMemoRootV1,offloadCheckoutTestV1,type CheckoutTestOutcomeV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts";
import type {CheckoutTestRequestV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import {fleetCheckoutReplicaV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts";
import type {CheckoutTestOverlayEntryV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts";
import {readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../🟦️.ts";
import {landPauseV1} from "../🪟️overlay/🟦️.ts";
import {landTestRowsV1,type LandExpiredV1,type LandNotVerifiedV1,type LandTestFailureV1} from "../🔬️gates/🟦️.ts";
import {landTextV1,type LandLanguageV1} from "../📖️texts/🟦️.ts";

/** 🧪️ One gate shipped to the fleet: the type check of scripts or the run of test files. */
export type LandRemoteGateV1=Readonly<{kind:"typecheck"|"tests";paths:readonly string[]}>;

/** 🏁️ How the fleet answered: a verdict (the worker that ran it, the seconds, the last lines, for a type check the whole returned tail, and, for tests, the failing files), or that no worker verified it, with a reason and detail; the caller then runs the gate here. */
export type LandRemoteOutcomeV1=Readonly<{kind:"verdict";worker:string;seconds:number;passed:boolean;lines:readonly string[];tail?:string;failures?:readonly LandTestFailureV1[];notVerified?:readonly LandNotVerifiedV1[];expired?:readonly LandExpiredV1[]}>|Readonly<{kind:"unavailable";reason:string;detail:string}>;

/** 🔌️ Runs one gate of a changeset on idle fleet workers; never throws. `notice` receives the progress lines of a wait for a worker. */
export type LandRemotePortV1=(request:Readonly<{gate:LandRemoteGateV1;changeset:LandChangesetV1;language:LandLanguageV1;measurement?:boolean;notice?:(line:string)=>void;signal?:AbortSignal}>)=>Promise<LandRemoteOutcomeV1>;

/** 🔌️ The seams of the fleet port: the offload, the clock and the sleep (cancelled by the signal); tests replace them. */
export type LandRemoteSeamsV1=Readonly<{offload?:typeof offloadCheckoutTestV1;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;cut?:()=>Promise<CheckoutTestRequestV1["cut"]|undefined>}>;

const testNeedV1=async(paths:readonly string[]):Promise<number|undefined>=>{
 const table=await import("../../../../../../../🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🟦️.ts");
 return table.testFileNeedMegabytesV1(table.readTestFileBudgetsV1(),paths);
};
const BUSY:ReadonlySet<string>=new Set(["no-idle-machine","queue-timeout"]);

/** 🛰️ The default fleet port: ships the changeset as a digest-addressed delta on the replica of an idle Ready worker (`overlay` of the checkout test offload: the worker refuses when its replica differs from a base), runs a type check on one worker and each test file on its own worker, asked for the megabytes of its row in the file budget table (the class of a file nobody declared) (at most `remote.parallel` at once, one worker per file; the first refusal of a file ends the gate: it aborts the requests of the sibling files and is the answer, never their later `cancelled`), and returns structured verdicts. A machine without a workspace variable is the member of the fleet in the checkout the command runs in (`SEMIO_WORKSPACE_ROOT` defaults to `root`). While every worker is busy (`no-idle-machine`, `queue-timeout`) a gate waits only when the scheduler predicts a compatible worker frees the room within `remote.waitSeconds` (`retryAfterMilliseconds` of the answer, from the end estimates of the running actions): then it looks again every `remote.pollSeconds` or at the predicted end, whichever is first, naming what it waits for (`remote.waiting`, at most one line per poll and gate) and ending at once when cancelled; with no such prediction, or one beyond the bound, the caller runs the gate here at once. The mode `never` of `SEMIO_LAND_REMOTE` and every other fleet fault answer `unavailable` without waiting.
 * @see ../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🧬️schema/🔣️.json */
export function landRemoteFleetV1(root:string,environment:NodeJS.ProcessEnv,ports:LandRemoteSeamsV1={},limits:LandPolicyV1=readLandPolicyV1()):LandRemotePortV1{
 const claim=new Set<string>(),rule=limits.gates.remote,unavailable=(reason:string,detail=""):LandRemoteOutcomeV1=>({kind:"unavailable",reason,detail:detail.slice(0,rule.detailCharacters)}),now=ports.now??Date.now,sleep=ports.sleep??landPauseV1,fleet={...environment,SEMIO_WORKSPACE_ROOT:environment.SEMIO_WORKSPACE_ROOT||root};
 const attempt=async(request:Parameters<LandRemotePortV1>[0],paths:readonly string[],signal:AbortSignal|undefined,cut?:CheckoutTestRequestV1["cut"]):Promise<CheckoutTestOutcomeV1>=>{
  const entries:CheckoutTestOverlayEntryV1[]=request.changeset.entries.map(row=>({path:row.path,op:row.op,...row.base?{base:row.base}:{},...row.after?{after:row.after}:{}})),bytes=new Map<string,Uint8Array>();
  for(const row of request.changeset.entries)if(row.after&&request.changeset.bytes.has(row.path))bytes.set(row.after,request.changeset.bytes.get(row.path)!);
  const need=request.gate.kind==="tests"?await testNeedV1(paths):undefined;
  return (ports.offload??offloadCheckoutTestV1)({root,memoRoot:checkoutTestMemoRootV1(root),environment:fleet,file:paths[0]!,...need===undefined?{}:{needMegabytes:need},...entries.length?{overlay:{value:{entries,gate:{kind:request.gate.kind,paths}},bytes}}:{},budgetSeconds:request.gate.kind==="typecheck"?rule.typecheckSeconds:rule.testSeconds,language:request.language,claim,...cut===undefined?{}:{cut},...signal?{signal}:{}});
 };
 const readCut=ports.cut??(async()=>await fleetCheckoutReplicaV1(root)?.cut());
 return async request=>{
  if(environment[rule.variable]==="never")return unavailable("disabled",rule.variable+"=never");
  const begin=now(),until=begin+rule.waitSeconds*1000;let said=-Infinity;
  const cut=request.measurement===true?await readCut().catch(()=>undefined):undefined;
  const run=async(paths:readonly string[],signal:AbortSignal|undefined):Promise<CheckoutTestOutcomeV1>=>{
   for(;;){
    const done=await attempt(request,paths,signal,cut);
    if(done.kind!=="local"||!BUSY.has(done.reason)||signal?.aborted)return done;
    const at=now(),predicted=done.retryAfterMilliseconds,step=Math.max(1000,Math.min(rule.pollSeconds*1000,predicted??0));
    if(predicted===undefined||at+predicted>until)return done;
    if(at-said>=step){said=at;request.notice?.(landTextV1(request.language,"remote.waiting",{gate:request.gate.kind,waited:Math.round((at-begin)/1000),maximum:rule.waitSeconds,reason:done.reason+": "+done.detail}));}
    try{await sleep(step,signal);}catch{return {kind:"local",reason:"cancelled",detail:""};}
   }
  };
  try{
   if(request.gate.kind==="typecheck"){
    const done=await run(request.gate.paths,request.signal);
    if(done.kind==="local")return unavailable(done.reason,done.detail);
    if(done.kind==="unmet")return unavailable("no-capable-worker",done.detail);
    const row=done.result as {exitCode?:number;tail?:string};
    return {kind:"verdict",worker:done.origin,seconds:done.seconds,passed:done.exitCode===0&&row.exitCode===0,lines:(row.tail??"").split("\n").filter(Boolean).slice(-12),tail:row.tail??""};
   }
   const own=new AbortController(),signal=request.signal===undefined?own.signal:AbortSignal.any([request.signal,own.signal]),verdicts:Extract<LandRemoteOutcomeV1,{kind:"verdict"}>[]=[],queue=[...request.gate.paths];let refused:LandRemoteOutcomeV1|undefined;
   await Promise.all(Array.from({length:Math.min(rule.parallel,queue.length)},async()=>{
    for(let file=queue.shift();file!==undefined&&refused===undefined;file=queue.shift()){
     const done=await run([file],signal);
     if(done.kind==="local"){refused??=unavailable(done.reason,done.detail);own.abort();return;}
     if(done.kind==="unmet"&&request.measurement===true&&done.missingTool!==undefined){verdicts.push({kind:"verdict",worker:done.origin,seconds:0,passed:false,lines:[],failures:[],notVerified:[{file,missing:"tool "+done.missingTool}],expired:[]});continue;}
     if(done.kind==="unmet"){refused??=unavailable("no-capable-worker",done.detail);own.abort();return;}
     const rows=landTestRowsV1(done.result,limits);
     verdicts.push({kind:"verdict",worker:done.origin,seconds:done.seconds,passed:done.exitCode===0&&rows.failures.length===0,lines:rows.lines,failures:rows.failures,notVerified:rows.notVerified,expired:rows.expired});
    }
   }));
   if(refused!==undefined)return refused;
   return {kind:"verdict",worker:[...new Set(verdicts.map(row=>row.worker))].join(", "),seconds:Math.max(0,...verdicts.map(row=>row.seconds)),passed:verdicts.every(row=>row.passed),lines:verdicts.flatMap(row=>row.lines),failures:verdicts.flatMap(row=>row.failures??[]),notVerified:verdicts.flatMap(row=>row.notVerified??[]),expired:verdicts.flatMap(row=>row.expired??[])};
  }catch(error){return unavailable("fault",String((error as Error)?.message??error));}
 };
}
