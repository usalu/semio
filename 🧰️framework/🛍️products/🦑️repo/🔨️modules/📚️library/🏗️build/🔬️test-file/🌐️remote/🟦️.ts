import {join} from "node:path";
import {testFileNeedV1,validateTestFileDocumentV1,type TestFileResultV1} from "../🟦️.ts";
import {testFileTextV1,type TestFileLanguageV1} from "../📖️texts/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";

/** 🏁️ How the remote attempt for one test file ended: it ran on another machine (`ran`: the machine's origin, the seconds, the structured result with every row of the file and the output of its run that was not already shown live, which this machine prints as a local run would have), it stays here (`local`: the reason, whether a remote run was attempted at all) or the run was cancelled. A test file that failed on the other machine is a `ran` result, never a reason to run it again. */
export type TestFileRemoteOutcomeV1=Readonly<{kind:"ran";origin:string;seconds:number;result:TestFileResultV1;output:string}>|Readonly<{kind:"local";reason:string;detail:string;attempted:boolean}>|Readonly<{kind:"cancelled"}>;

/** 📥️ What one remote attempt is given: the language of its notices, where progress lines go (`notice`), where the output of the remote run goes while it runs (`output`, every line already prefixed with `[<tag><origin>]`) and the tag naming this file among many (`2/3 `, empty for a single file). */
export type TestFileRemoteInputV1=Readonly<{language:TestFileLanguageV1;notice:(line:string)=>void;output?:(text:string)=>void;tag?:string;signal?:AbortSignal}>;

/** 🌐️ The remote port of a run: asks whether one file leaves this machine, hands it to an idle Ready machine of the same platform and revision, and answers; progress lines go through `notice`, the live output through `output`. `parallel` is how many files the run may have out at once; `measure` records how long a file took here, so the next verdict knows the local and the remote duration. */
export type TestFileRemoteV1=((file:string,budgetMs:number,input:TestFileRemoteInputV1)=>Promise<TestFileRemoteOutcomeV1>)&Readonly<{parallel?:number;measure?:(file:string,seconds:number)=>Promise<void>}>;

const PROGRAM_FAULT_ATTEMPTS_V1=3;

/** 🚑️ Whether the other machine gave no verdict on the file (its program ended without a test result, or it could not meet a need) and nothing of it failed. */
function faultedV1(result:unknown,file:string):boolean{
 const rows=(result as Partial<TestFileResultV1>|undefined)?.files?.filter(row=>row.file===file)??[];
 return rows.some(row=>row.notRun==="fault"||row.notRun==="banned"||(row.unverified?.length??0)>0)&&!rows.some(row=>row.status==="failed");
}

/** 🔌️ The seams of the remote port; tests replace them. Replacing `host` replaces the CPU load signal too (it is read only when neither is given). */
export type TestFileRemotePortsV1=Readonly<{placementMilliseconds?:number;reportMilliseconds?:number;memoRoot?:string;host?:()=>Promise<"admit"|"wait">;load?:(file:string)=>Promise<"offload"|"keep">;idle?:()=>Promise<number|null>;offload?:typeof import("../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts")["offloadCheckoutTestV1"]}>;

/** 🧠️ Remembers the answer of an asynchronous question for a short time, so a run of many files asks the host once per window. */
function rememberV1<T>(question:()=>Promise<T>,milliseconds:number):()=>Promise<T>{
 let at=0,answer:T|undefined;
 return async()=>{if(answer!==undefined&&Date.now()-at<milliseconds)return answer;answer=await question();at=Date.now();return answer;};
}

/** 🏷️ Prefixes every complete line of a live output with `[<tag><origin>] `, holding back the partial line until it is complete or the run ends. */
function prefixerV1(tag:string):Readonly<{push:(origin:string,text:string)=>string;end:(origin:string)=>string}>{
 let partial="";
 const label=(origin:string,line:string)=>"["+tag+origin+"] "+line+"\n";
 return{
  push(origin,text){const all=partial+text,cut=all.lastIndexOf("\n");if(cut<0){partial=all;return"";}partial=all.slice(cut+1);return all.slice(0,cut).split("\n").map(line=>label(origin,line)).join("");},
  end(origin){const rest=partial;partial="";return rest===""?"":label(origin,rest);},
 };
}

/** 🌐️ Builds the remote port of `repo test-file` for one checkout, or `undefined` when the mode (`SEMIO_TEST_FILE_OFFLOAD=never`) keeps every file here. The environment is read once now, before the run scrubs the fleet variables from its own. A file leaves when the shared offload gate says the host is under pressure (`auto`: the host-capacity verdict of the compile units, or the CPU load per core with the measured local and remote durations of the file) or always (`always`), and a Ready machine of this platform exists; the other machine runs `repo test-file` for the same file in its own replica at the same revision (its replica cut covers this one's, its copy of the file has this one's digest) and answers with the structured result and the exit status, its output streamed meanwhile. The files of one run that are out at once never share a machine (`claim`). Every fault returns the file to this machine. The heavy parts load only when a file is offered. A file the ban list keeps from workers is never offered, supervised or not: a worker with older tools would not know the ban. */
export async function createTestFileRemoteV1(root:string,environment:Readonly<Record<string,string|undefined>>,ports:TestFileRemotePortsV1={}):Promise<TestFileRemoteV1|undefined>{
 const {CHECKOUT_TEST_POLICY_V1,checkoutTestBothV1,checkoutTestModeV1,checkoutTestTextV1}=await import("../../🌐️remote-execution/🚀️offload/🔬️checkout-test/📐️policy/🟦️.ts"),mode=checkoutTestModeV1(environment);
 if(mode==="never")return undefined;
 const snapshot:Readonly<Record<string,string|undefined>>={...environment,SEMIO_WORKSPACE_ROOT:environment.SEMIO_WORKSPACE_ROOT??root},memoRoot=ports.memoRoot??machinePathV1(root,".cache","f","offload-test"),claim=new Set<string>();
 const remembered=rememberV1<"admit"|"wait">((ports.host??(async()=>(await (await import("../../🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts")).localUnitAdmissionV1()).verdict)),10000);
 const {readTestFileBansV1,testFileBannedV1,TEST_FILE_SUPERVISED_VARIABLE_V1}=await import("../🚫️banned/🟦️.ts"),liveRoot=environment.SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT??root,bans=readTestFileBansV1(liveRoot);
 const remote=async(file:string,budgetMs:number,input:TestFileRemoteInputV1):Promise<TestFileRemoteOutcomeV1>=>{
  if(testFileBannedV1({root,liveRoot,files:[file],place:"worker",environment:{...environment,[TEST_FILE_SUPERVISED_VARIABLE_V1]:undefined},language:input.language},bans).refused.has(file))return{kind:"local",reason:"banned-on-workers",detail:"",attempted:false};
  const gates=await import("../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🚦️gate/🟦️.ts");
  const load=ports.load!==undefined?()=>ports.load!(file):ports.host!==undefined?undefined:async()=>gates.checkoutTestLoadVerdictV1({loadPerCore:gates.checkoutTestLoadPerCoreV1(),measure:gates.readCheckoutTestMeasuresV1(memoRoot).files[file]});
  const gate=await gates.checkoutTestGateV1({mode,host:remembered,saturated:()=>gates.checkoutTestSaturatedV1(memoRoot),...load===undefined?{}:{load},idle:ports.idle??(async()=>{const replica=(await import("../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts")).fleetCheckoutReplicaV1(root);return replica===undefined?null:(await replica.peers?.())?.length??null;})});
  if(!gate.offload)return{kind:"local",reason:gate.reason,detail:"",attempted:false};
  const refusal=await import("../../🌐️remote-execution/🚀️offload/🈵️store-refusal/🟦️.ts");
  const offload=ports.offload??(await import("../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts")).offloadCheckoutTestV1,controller=new AbortController(),abort=():void=>{controller.abort();},prefixer=prefixerV1(input.tag??"");
  process.once("SIGINT",abort);process.once("SIGTERM",abort);input.signal?.addEventListener("abort",abort,{once:true});if(input.signal?.aborted)abort();
  const declared=testFileNeedV1(file),needs=declared===undefined?undefined:{...declared.managed===undefined?{}:{managed:declared.managed},...declared.system===undefined?{}:{system:declared.system},...declared.conditions===undefined?{}:{conditions:declared.conditions}};
  const table=await import("../../../../../../../🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🟦️.ts"),need=table.testFileNeedMegabytesV1(table.readTestFileBudgetsV1(),[file]);
  let outcome,placed=false,expired=false;
  const wait={placementMilliseconds:ports.placementMilliseconds??CHECKOUT_TEST_POLICY_V1.wait.placementMilliseconds,reportMilliseconds:ports.reportMilliseconds??CHECKOUT_TEST_POLICY_V1.wait.reportMilliseconds},began=Date.now(),limit=Math.max(1,Math.round(wait.placementMilliseconds/1000));
  const report=setInterval(()=>{if(!placed&&!controller.signal.aborted)input.notice(checkoutTestTextV1(input.language,"wait.placement",{file,seconds:Math.round((Date.now()-began)/1000),limit}));},wait.reportMilliseconds);
  const bound=setTimeout(()=>{if(!placed){expired=true;controller.abort();}},wait.placementMilliseconds);
  try{
   const send=async()=>offload({root,memoRoot,environment:snapshot,file,...need===undefined?{}:{needMegabytes:need},budgetSeconds:Math.max(1,Math.ceil(budgetMs/1000)),language:input.language,stretchBasisPoints:(await import("../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎚️budget/🟦️.ts")).launchStretchBasisPointsV1(),signal:controller.signal,claim,...needs===undefined?{}:{needs},...input.output===undefined?{}:{onOutput:(text:string,origin:string)=>{const lines=prefixer.push(origin,text);if(lines!=="")input.output!(lines);}},onStage:stage=>{if(stage==="EXECUTING"){placed=true;clearTimeout(bound);}if(stage==="QUEUED"||stage==="EXECUTING")input.notice(checkoutTestTextV1(input.language,stage==="QUEUED"?"stage.queued":"stage.executing",{file}));}});
   outcome=await send();
   for(let tried=1;tried<PROGRAM_FAULT_ATTEMPTS_V1&&outcome.kind!=="local"&&outcome.kind!=="unmet"&&faultedV1(outcome.result,file)&&!claim.has(outcome.origin)&&!controller.signal.aborted;tried++){
    const faulted=outcome.origin;
    input.notice(testFileTextV1(input.language,"run.remote-fault",{file,origin:faulted}));
    claim.add(faulted);
    try{const again=await send();if(again.kind==="local"||again.kind==="unmet")break;outcome=again;}finally{claim.delete(faulted);}
   }
  }finally{clearInterval(report);clearTimeout(bound);process.off("SIGINT",abort);process.off("SIGTERM",abort);input.signal?.removeEventListener("abort",abort);}
  if(expired&&!placed){input.notice(checkoutTestTextV1(input.language,"wait.local",{file,seconds:limit}));return{kind:"local",reason:"queue-timeout",detail:"",attempted:true};}
  if(outcome.kind==="local"&&outcome.reason==="infrastructure"&&refusal.fleetStoreRefusalV1(outcome.detail))return{kind:"local",reason:refusal.FLEET_STORE_FULL_REASON_V1,detail:"",attempted:true};
  if(outcome.kind==="unmet")return{kind:"local",reason:"no-capable-worker",detail:outcome.detail,attempted:true};
  if(outcome.kind==="local"&&outcome.reason==="no-idle-machine")gates.recordCheckoutTestSaturationV1(memoRoot);
  if(outcome.kind==="local")return outcome.reason==="cancelled"?{kind:"cancelled"}:{kind:"local",reason:outcome.reason,detail:outcome.detail,attempted:true};
  const problems=validateTestFileDocumentV1("Result",outcome.result);
  if(problems.length>0)return{kind:"local",reason:"remote-failed-local-redo",detail:problems[0]!.slice(0,200),attempted:true};
  const result=outcome.result as TestFileResultV1;
  if(!result.files.some(row=>row.file===file))return{kind:"local",reason:"remote-failed-local-redo",detail:checkoutTestBothV1("detail.no-row"),attempted:true};
  const refused=result.files.find(row=>row.file===file&&row.status==="failed"&&/deadline refused|deadline exhausted/iu.test((row.error??"")+(row.tail??"")));
  if(refused!==undefined)return{kind:"local",reason:"remote-failed-local-redo",detail:(refused.error??"deadline").slice(0,200),attempted:true};
  gates.recordCheckoutTestMeasureV1(memoRoot,file,"remote",outcome.seconds);
  return{kind:"ran",origin:outcome.origin,seconds:outcome.seconds,result,output:outcome.streamed===true?prefixer.push(outcome.origin,outcome.stderr)+prefixer.end(outcome.origin):outcome.stderr};
 };
 return Object.assign(remote,{parallel:CHECKOUT_TEST_POLICY_V1.limits.maximumParallel,measure:async(file:string,seconds:number):Promise<void>=>{(await import("../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🚦️gate/🟦️.ts")).recordCheckoutTestMeasureV1(memoRoot,file,"local",seconds);}});
}
