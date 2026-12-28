import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,readdirSync,realpathSync,renameSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {machinePathV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {ownedDeathNoteSignalV1} from "../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/🪦️death-note/🟦️.ts";
import {detectVerdictToolchainV1,verdictReuseKeyV1} from "../../🔁️verdict-reuse/🟦️.ts";
import type {LandChangesetV1} from "../🟦️.ts";
import {landLiveBytesV1} from "../📖️live-read/🟦️.ts";
import type {LandTestFailureV1,LandTestOutcomeV1} from "../🔬️gates/🟦️.ts";
import type {LandRemotePortV1} from "../🛰️remote/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export type LandBaselineLanguageV1="en"|"de";
export type LandBaselinePolicyV1=Readonly<typeof schema.definitions.Policy.const>;
export type LandBaselineStatusV1="passed"|"failed"|"unknown"|"unverified";
export type LandBaselineRowV1=Readonly<{file:string;status:LandBaselineStatusV1;names:readonly string[];reason?:string;cached:boolean}>;
export type LandBaselineRequestV1=Readonly<{files:readonly string[];fresh?:readonly string[];language:LandBaselineLanguageV1;notice?:(line:string)=>void;signal?:AbortSignal}>;
export type LandBaselinePortV1=(request:LandBaselineRequestV1)=>Promise<readonly LandBaselineRowV1[]>;
export type LandBaselineVerdictV1="stage-caused"|"unknown"|"unverified"|"live-red";
export type LandBaselineClassV1=Readonly<{verdict:LandBaselineVerdictV1;stage:readonly string[];preexisting:readonly string[]}>;
export type LandBaselineSplitV1=Readonly<{refused:readonly LandTestFailureV1[];unverified:readonly LandTestFailureV1[];suffix:ReadonlyMap<string,string>;warnings:readonly string[];preexisting:readonly string[];unsteady:readonly string[];loadTimeouts:readonly string[]}>;
/** 🔂️ What the one repeat of a red file answered; a file the repeat did not verify has no answer. */
export type LandBaselineRepeatV1=Readonly<{passed:boolean;names:readonly string[];detail:string}>;
/** 🚧️ Why a red file that is green on the live tree gets no repeat: it had its one in this landing, too many files are red, or it was unsteady too often. */
export type LandBaselineNoRepeatV1="already"|"limit"|"often";
export type LandBaselineHostV1=Readonly<{load:number;cpus:number}>;
export type LandBaselineTimeoutVerdictV1="failure"|"live-red"|"quiet"|"again"|"load-timeout";
export type LandBaselineLedgerV1=LedgerV1;
export type LandBaselineTypecheckRedV1=TypecheckRedV1;
export type LandBaselineSetupV1=Readonly<{root:string;tests:(request:Readonly<{overlay:string;files:readonly string[];state?:string;signal?:AbortSignal}>)=>Promise<LandTestOutcomeV1>;remote?:LandRemotePortV1;scope?:()=>string|undefined;now?:()=>number;policy?:LandBaselinePolicyV1}>;
export type LandBaselineStoredV1=Readonly<{file:string;key:string;status:"passed"|"failed";names:readonly string[];at:number;scope?:string;volatile?:true}>;
export type LandBaselineScopeRuleV1=Readonly<{paths:readonly string[];testSegment:string;testExtension:string}>;
type RowV1=LandBaselineStoredV1;
type RedV1=Readonly<{file:string;key:string;names:readonly string[];since:number;checkedAt:number}>;
type TypecheckRedV1=Readonly<{file:string;key:string;diagnostics:readonly Readonly<{code:string;message:string}>[];since:number;checkedAt:number}>;
export type LandBaselineUnsteadyV1=Readonly<{file:string;names:readonly string[];first:string;second:string;load:number;cpus:number;stage:string}>;
type UnsteadyRowV1=LandBaselineUnsteadyV1&Readonly<{times:readonly number[]}>;
type LedgerV1=Readonly<{version:1;at:number;reds:readonly RedV1[];typecheck?:readonly TypecheckRedV1[];unsteady?:readonly UnsteadyRowV1[]}>;
type MeasureV1=Readonly<{status:LandBaselineStatusV1;names:readonly string[];reason?:string;volatile?:true}>;

/** 📒️ The declared numbers: where the live verdicts and the ledger of live reds are kept, how long a verdict holds and the bounds; the schema file is the single source.
 * @see ./🧬️schema/🔣️.json */
export const LAND_BASELINE_POLICY_V1:LandBaselinePolicyV1=Object.freeze({...schema.definitions.Policy.const});
const texts=schema.definitions.Texts.const as Readonly<Record<string,Readonly<Record<LandBaselineLanguageV1,string>>>>;
const EMPTY:LandChangesetV1=Object.freeze({stage:Object.freeze({version:1 as const,id:"live-baseline",lane:"baseline",title:"live baseline",bases:Object.freeze({}),deletes:Object.freeze([])}),entries:Object.freeze([]),bytes:new Map<string,Uint8Array>()});

/** 🔤️ One text of the baseline in the chosen language, its `{name}` placeholders filled. */
export const landBaselineTextV1=(language:LandBaselineLanguageV1,key:string,values:Readonly<Record<string,string|number>>={}):string=>texts[key]![language].replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name]??""));

/** 🗂️ The ledger of the live reds as the path lanes read it, relative to the checkout (`.cache/f/land-baseline/live-reds.json`). */
export const landBaselineLedgerNameV1=(policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1):string=>[...policy.directory,policy.redsFile].join("/");

/** 🧭️ The absolute path of the ledger of the live reds of a checkout (below its machine state). */
export const landBaselineLedgerPathV1=(root:string,policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1):string=>join(machinePathV1(root,...policy.directory),policy.redsFile);

/** ⚖️ The verdict on one red test file, by the identity of its failing tests alone (a test the stage touches is judged like any other): `unverified` when the measurement of the live tree did not complete (a timeout, a lost worker, a run that named no result: an outcome of the host, never evidence against the stage and never a pass), `unknown` when the live tree can give no verdict (the file is not on it), `stage-caused` when the file passes on the live tree or fails here with a test (or a crash) that does not fail there, else `live-red` (every failing test fails on the live tree too, a crash only when the live file crashes without a named test). `stage` are the failing tests the stage caused, `preexisting` those that fail on the live tree too. */
export function landBaselineClassifyV1(input:Readonly<{names:readonly string[];live:Readonly<{status:LandBaselineStatusV1;names:readonly string[]}>}>):LandBaselineClassV1{
 const names=[...new Set(input.names)].sort();
 if(input.live.status==="unverified")return {verdict:"unverified",stage:names,preexisting:[]};
 if(input.live.status==="unknown")return {verdict:"unknown",stage:names,preexisting:[]};
 if(input.live.status==="passed")return {verdict:"stage-caused",stage:names,preexisting:[]};
 const known=new Set(input.live.names),stage=names.filter(name=>!known.has(name)),preexisting=names.filter(name=>known.has(name));
 if(names.length===0)return {verdict:known.size===0?"live-red":"stage-caused",stage:[],preexisting:[]};
 return {verdict:stage.length===0?"live-red":"stage-caused",stage,preexisting};
}

/** 🪦️ The signal that ended a test run from outside, read from the death note in the detail of its failure (a warden cancel, a kill by the host or by a peer: the run left no verdict on the file, the host took it), `undefined` for a run that failed or crashed on its own (a signal outside `externalSignals`, no death note). A run ended from outside is never evidence against the stage and never a pass: the gate counts it unverified and the train retries it without a restage.
 * @see ./🧬️schema/🔣️.json */
export const landBaselineKilledV1=(detail:string,policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1):string|undefined=>{const signal=ownedDeathNoteSignalV1(detail);return signal!==undefined&&(policy.externalSignals as readonly string[]).includes(signal)?signal:undefined;};

/** ⏱️ Whether every failing test of a file failed by its per-test timeout: at least one failing test, each of them a timeout. */
export const landBaselineTimedOutOnlyV1=(names:readonly string[],timedOut:readonly string[]):boolean=>names.length>0&&names.every(name=>timedOut.includes(name));

/** 🌡️ Whether the measured host is contended: the runnable load per CPU reaches the declared minimum. */
export const landBaselineLoadedV1=(host:LandBaselineHostV1,policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1):boolean=>host.cpus>0&&host.load/host.cpus>=policy.loadTimeoutPerCpuMinimum;

/** ⚖️ The verdict on a red whose tests may all have timed out: `failure` when some failing test did not time out or the live tree has no verdict (a timeout is never waved through without knowing whether the live tree fails the same way), `live-red` when the live tree fails the same way, `quiet` when the host was not contended (a timeout nobody can blame on load), `again` when the second run against the same stage timed out or failed again, `load-timeout` when it passed (green, reported as a load timeout). */
export function landBaselineTimeoutVerdictV1(input:Readonly<{names:readonly string[];timedOut:readonly string[];live:Readonly<{status:LandBaselineStatusV1;names:readonly string[]}>;host:LandBaselineHostV1;rerunPassed:boolean}>,policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1):LandBaselineTimeoutVerdictV1{
 if(!landBaselineTimedOutOnlyV1(input.names,input.timedOut))return "failure";
 if(input.live.status==="unknown")return "failure";
 if(landBaselineClassifyV1({names:input.names,live:input.live}).verdict==="live-red")return "live-red";
 if(!landBaselineLoadedV1(input.host,policy))return "quiet";
 return input.rerunPassed?"load-timeout":"again";
}

/** 🔁️ Measures `files` and measures each file whose measurement did not complete (`unverified`) again, at most `unverifiedRetries` times and only while the time since the first attempt began is within `unverifiedRetryBudgetMilliseconds`; a file that stays unverified keeps the answer of its last attempt, a cancelled run stops asking. The one retry rule of every live baseline (tests and type check), so a host that was too loaded for one attempt does not decide a landing.
 * @see ./🧬️schema/🔣️.json */
export async function landBaselineAgainV1<Row extends Readonly<{status:string}>>(input:Readonly<{files:readonly string[];measure:(files:readonly string[])=>Promise<ReadonlyMap<string,Row>>;now:()=>number;policy?:LandBaselinePolicyV1;notice?:(count:number)=>void;signal?:AbortSignal}>):Promise<Map<string,Row>>{
 const policy=input.policy??LAND_BASELINE_POLICY_V1,begin=input.now(),answers=new Map(await input.measure(input.files));
 for(let attempt=0;attempt<policy.unverifiedRetries;attempt++){
  const open=input.files.filter(file=>answers.get(file)?.status==="unverified");
  if(open.length===0||input.signal?.aborted===true||input.now()-begin>policy.unverifiedRetryBudgetMilliseconds)break;
  input.notice?.(open.length);
  for(const [file,row] of await input.measure(open))answers.set(file,row);
 }
 return answers;
}

/** ✂️ Splits the red test files of a run on the overlay into the reds the stage causes (refused, with the names the stage caused) and the reds that fail the same way on the live tree (warned, one bilingual line each, never refused). The live verdicts come from `port` once per file and live revision (a file named in `fresh` depends on the whole tree: its verdict is reused only under the scope digest of the port). A red whose live measurement did not complete is neither: it is `unverified` (its own list, never refused, never counted as a pass), so the gate can report an unverified outcome the train retries without a restage. A file that is red with the stage while the failing tests are green on the live tree (also when other tests of the file are red there) is run once more, alone, with the stage (`retry`; never a file of `fresh`): red again it is refused, green it is unsteady, named in a warning and handed to `record`. No file is repeated twice in one landing (`repeated`), more than `unsteadyFilesPerLanding` such files refuse without any repeat, and a file that was unsteady `unsteadyTimesBeforeRed` times within the window counts as red. Every refused or unverified file carries a bilingual suffix naming why. */
export async function landBaselineSplitV1(input:Readonly<{failures:readonly LandTestFailureV1[];fresh?:readonly string[];port:LandBaselinePortV1;language:LandBaselineLanguageV1;notice?:(line:string)=>void;signal?:AbortSignal;retry?:(files:readonly string[])=>Promise<ReadonlyMap<string,LandBaselineRepeatV1>>;repeated?:Set<string>;history?:(file:string)=>number;stage?:string;host?:()=>LandBaselineHostV1;record?:(rows:readonly LandBaselineUnsteadyV1[])=>void;policy?:LandBaselinePolicyV1}>):Promise<LandBaselineSplitV1>{
 const text=(key:string,values:Readonly<Record<string,string|number>>={})=>landBaselineTextV1(input.language,key,values),asked=input.failures;
 let rows:readonly LandBaselineRowV1[]=[];
 if(asked.length)try{rows=await input.port({files:asked.map(row=>row.file),...input.fresh?{fresh:input.fresh}:{},language:input.language,...input.notice?{notice:input.notice}:{},...input.signal?{signal:input.signal}:{}});}
 catch(error){if(input.signal?.aborted)throw error;rows=asked.map(row=>({file:row.file,status:"unverified" as const,names:[],reason:text("unknown.fault",{detail:String((error as Error)?.message??error).slice(0,200)}),cached:false}));}
 const refused:LandTestFailureV1[]=[],unverified:LandTestFailureV1[]=[],suffix=new Map<string,string>(),warnings:string[]=[],preexisting:string[]=[],unsteady:string[]=[],ledger=landBaselineLedgerNameV1(),crashed:string[]=[],eligible=new Map<string,readonly string[]>(),loadTimeouts:string[]=[],host=input.host?.()??{load:0,cpus:1},hostValues={load:Math.round(host.load*10)/10,cpus:host.cpus};
 for(const row of input.failures){
  const killed=landBaselineKilledV1(row.detail);
  if(killed!==undefined){unverified.push(row);suffix.set(row.file,text("refused.unverified",{reason:text("unknown.killed",{signal:killed})}));continue;}
  const live=rows.find(found=>found.file===row.file)??{file:row.file,status:"unverified" as const,names:[],reason:text("unknown.no-verdict"),cached:false},verdict=landBaselineClassifyV1({names:row.names,live});
  if(verdict.verdict==="live-red"){
   preexisting.push(row.file);
   warnings.push(row.names.length?text("live-red",{file:row.file,count:row.names.length,names:row.names.join("; "),ledger}):text("live-red.crashed",{file:row.file,ledger}));
   continue;
  }
  if(verdict.verdict==="unverified")unverified.push(row);else refused.push({...row,names:verdict.stage});
  if(verdict.verdict==="stage-caused"&&!input.fresh?.includes(row.file)&&(live.status==="passed"||live.status==="failed"&&live.names.length>0&&verdict.stage.length>0))eligible.set(row.file,live.status==="passed"?[]:live.names);
  if(verdict.verdict==="stage-caused"&&row.names.length===0&&live.status==="passed")crashed.push(row.file);
  suffix.set(row.file,verdict.verdict==="unverified"?text("refused.unverified",{reason:live.reason??""}):verdict.verdict==="unknown"?text("refused.unknown",{reason:live.reason??""}):text("refused.stage"));
 }
 const policy=input.policy??LAND_BASELINE_POLICY_V1,repeated=input.repeated??new Set<string>(),times=Object.fromEntries([...eligible.keys()].map(file=>[file,input.history?.(file)??0] as const));
 const plan=input.retry===undefined?{repeat:[] as readonly string[],refused:{} as Readonly<Record<string,LandBaselineNoRepeatV1>>}:landBaselineRepeatPlanV1({files:[...eligible.keys()],repeated,times},policy);
 for(const [file,why] of Object.entries(plan.refused))suffix.set(file,suffix.get(file)!+text("refused."+why,{count:eligible.size,maximum:policy.unsteadyFilesPerLanding,times:times[file]??0,days:Math.round(policy.unsteadyWindowMilliseconds/86400000)}));
 let answers:ReadonlyMap<string,LandBaselineRepeatV1>=new Map();
 if(plan.repeat.length&&input.signal?.aborted!==true){
  for(const file of plan.repeat)repeated.add(file);
  answers=await input.retry!(plan.repeat).catch((error:unknown)=>{if(input.signal?.aborted)throw error;return new Map<string,LandBaselineRepeatV1>();});
 }
 const green=new Set(plan.repeat.filter(file=>landBaselineRepeatGreenV1(eligible.get(file)!,answers.get(file)))),recorded:LandBaselineUnsteadyV1[]=[];
 for(const row of input.failures){
  if(!plan.repeat.includes(row.file))continue;
  const timedOut=landBaselineTimedOutOnlyV1(row.names,row.timedOut??[]),live=rows.find(found=>found.file===row.file)!,kind=landBaselineTimeoutVerdictV1({names:row.names,timedOut:row.timedOut??[],live,host,rerunPassed:green.has(row.file)});
  if(!green.has(row.file)){suffix.set(row.file,suffix.get(row.file)!+text(timedOut?kind==="quiet"?"refused.timeout-quiet":"refused.timeout-again":"refused.repeat",hostValues));continue;}
  unsteady.push(row.file);suffix.delete(row.file);
  recorded.push({file:row.file,names:row.names.slice(0,policy.maximumNames),first:row.detail.slice(0,policy.maximumMessageCharacters),second:(answers.get(row.file)!.passed?"passed":answers.get(row.file)!.detail).slice(0,policy.maximumMessageCharacters),load:host.load,cpus:host.cpus,stage:input.stage??""});
  if(kind==="load-timeout"){loadTimeouts.push(row.file);warnings.push(text("load-timeout",{file:row.file,count:row.names.length,names:row.names.join("; "),...hostValues}));}
  else warnings.push(crashed.includes(row.file)?text("flaky",{file:row.file}):text("flaky.tests",{file:row.file,names:row.names.join("; "),ledger,...hostValues}));
 }
 if(recorded.length>0)input.record?.(recorded);
 return {refused:refused.filter(row=>!green.has(row.file)),unverified,suffix,warnings,preexisting,unsteady,loadTimeouts};
}

/** 🔂️ Which of the red files that are green on the live tree run once more: none twice in one landing, none that was unsteady `unsteadyTimesBeforeRed` times within the window, and none at all when the landing would repeat more than `unsteadyFilesPerLanding` files.
 * @see ./🧪️tests/🎲️flaky/🔣️.json */
export function landBaselineRepeatPlanV1(input:Readonly<{files:readonly string[];repeated:ReadonlySet<string>;times:Readonly<Record<string,number>>}>,policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1):Readonly<{repeat:readonly string[];refused:Readonly<Record<string,LandBaselineNoRepeatV1>>}>{
 const refused:Record<string,LandBaselineNoRepeatV1>={},open:string[]=[];
 for(const file of input.files)if(input.repeated.has(file))refused[file]="already";else if((input.times[file]??0)>=policy.unsteadyTimesBeforeRed)refused[file]="often";else open.push(file);
 if(input.repeated.size+open.length<=policy.unsteadyFilesPerLanding)return {repeat:open,refused};
 for(const file of open)refused[file]="limit";
 return {repeat:[],refused};
}

/** 🟢️ Whether a repeat cleared a file: it passed, or every test it failed is one that fails on the live tree too (`live`). No answer, and a crash that names no test, are red.
 * @see ./🧪️tests/🎲️flaky/🔣️.json */
export const landBaselineRepeatGreenV1=(live:readonly string[],repeat:LandBaselineRepeatV1|undefined):boolean=>repeat!==undefined&&(repeat.passed||repeat.names.length>0&&repeat.names.every(name=>live.includes(name)));

const keyOf=(root:string,file:string,toolchain:Readonly<Record<string,string>>):string|undefined=>{try{const found=verdictReuseKeyV1({file:join(root,file),root,toolchain});return found.kind==="key"?found.key:undefined;}catch{return undefined;}};
/** 📖️ Reads one schema-checked document (`definition` of the baseline schema) of the baseline state, `undefined` when it is missing, unreadable or violates the schema. */
export const landBaselineReadV1=<Value>(path:string,definition:string):Value|undefined=>{try{const value=JSON.parse(readFileSync(path,"utf8"));return validateJsonSchemaSubset({$ref:`#/definitions/${definition}`},value,schema as never).length?undefined:value as Value;}catch{return undefined;}};
/** 💾️ Writes one document of the baseline state atomically (a temporary file renamed over the target). */
export const landBaselineWriteV1=(path:string,value:unknown):void=>{mkdirSync(dirname(path),{recursive:true});const temporary=`${path}.${process.pid}.tmp`;writeFileSync(temporary,JSON.stringify(value,null,1)+"\n");renameSync(temporary,path);};
const storable=(names:readonly string[],policy:LandBaselinePolicyV1):boolean=>names.length<=policy.maximumNames&&names.every(name=>name.length<=policy.maximumNameCharacters);

function interpret(files:readonly string[],outcome:Readonly<{passed:boolean;failures:readonly LandTestFailureV1[];notVerified:readonly Readonly<{file:string;missing:string}>[];expired:readonly Readonly<{file:string}>[]}>,language:LandBaselineLanguageV1):Map<string,MeasureV1>{
 const found=new Map<string,MeasureV1>(),text=(key:string,values:Readonly<Record<string,string|number>>={})=>landBaselineTextV1(language,key,values),silent=!outcome.passed&&outcome.failures.length===0&&outcome.notVerified.length===0&&outcome.expired.length===0;
 for(const file of files){
  const unmet=outcome.notVerified.find(row=>row.file===file),failed=outcome.failures.find(row=>row.file===file);
  if(unmet!==undefined)found.set(file,{status:"unverified",names:[],reason:text("unknown.not-verified",{detail:unmet.missing})});
  else if(outcome.expired.some(row=>row.file===file))found.set(file,{status:"unverified",names:[],reason:text("unknown.expired")});
  else if(failed!==undefined&&landBaselineKilledV1(failed.detail)!==undefined)found.set(file,{status:"unverified",names:[],reason:text("unknown.killed",{signal:landBaselineKilledV1(failed.detail)!})});
  else if(failed!==undefined)found.set(file,{status:"failed",names:[...new Set(failed.names)].sort(),...landBaselineVolatileV1(failed)?{volatile:true as const}:{}});
  else found.set(file,silent?{status:"unverified",names:[],reason:text("unknown.no-verdict")}:{status:"passed",names:[]});
 }
 return found;
}

async function measure(setup:LandBaselineSetupV1,request:LandBaselineRequestV1,files:readonly string[]):Promise<Map<string,MeasureV1>>{
 try{
  const answer=setup.remote===undefined?undefined:await setup.remote({gate:{kind:"tests",paths:files},changeset:EMPTY,language:request.language,measurement:true,...request.notice?{notice:request.notice}:{},...request.signal?{signal:request.signal}:{}});
  if(answer?.kind==="verdict")return interpret(files,{passed:answer.passed,failures:answer.failures??[],notVerified:answer.notVerified??[],expired:answer.expired??[]},request.language);
  const open=answer?.kind==="partial"?answer.open.map(row=>row.file):files,there=answer?.kind==="partial"?interpret(files.filter(file=>!open.includes(file)),{passed:answer.passed,failures:answer.failures??[],notVerified:answer.notVerified??[],expired:answer.expired??[]},request.language):new Map<string,MeasureV1>();
  const local=await setup.tests({overlay:setup.root,state:machinePathV1(realpathSync(setup.root),".cache"),files:open,...request.signal?{signal:request.signal}:{}});
  return new Map([...there,...interpret(open,{passed:local.passed,failures:local.failures??[],notVerified:local.notVerified??[],expired:local.expired??[]},request.language)]);
 }catch(error){
  if(request.signal?.aborted)throw error;
  const reason=landBaselineTextV1(request.language,"unknown.fault",{detail:String((error as Error)?.message??error).slice(0,200)});
  return new Map(files.map(file=>[file,{status:"unverified" as const,names:[],reason}]));
 }
}

/** 📒️ Brings the ledger of the live reds up to date from the stored verdicts: a failed verdict is a live red as long as the key of its file on the live tree is unchanged (a changed test, closure, member folder or toolchain drops it until it is asked again); `since` stays from the first time the file was seen red. The ledger is written beside the verdicts and returned. */
export function landBaselineLedgerV1(root:string,now:number,policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1):LedgerV1{
 const directory=machinePathV1(root,...policy.directory),toolchain=detectVerdictToolchainV1(root),rows=landBaselineReadV1<{rows:readonly RowV1[]}>(join(directory,policy.verdictsFile),"Verdicts")?.rows??[],previous=landBaselineReadV1<LedgerV1>(join(directory,policy.redsFile),"Ledger"),before=previous?.reds??[];
 const reds=rows.filter(row=>row.status==="failed"&&keyOf(root,row.file,toolchain)===row.key).map(row=>({file:row.file,key:row.key,names:row.names,since:before.find(red=>red.file===row.file)?.since??row.at,checkedAt:row.at})).sort((left,right)=>left.file<right.file?-1:left.file>right.file?1:0);
 const ledger:LedgerV1={version:1,at:now,reds,...previous?.typecheck===undefined?{}:{typecheck:previous.typecheck},...previous?.unsteady===undefined?{}:{unsteady:previous.unsteady}};
 landBaselineWriteV1(join(directory,policy.redsFile),ledger);
 return ledger;
}

/** 🎲️ Records in the ledger of the live reds the test files that were unsteady: one row per file with its failing tests, both results, the load, the stage and the times within the window, newest files first, at most `maximumUnsteady` rows. */
export function landBaselineUnsteadyV1(root:string,unsteady:readonly LandBaselineUnsteadyV1[],now:number,policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1):LedgerV1{
 const path=landBaselineLedgerPathV1(root,policy),previous=landBaselineReadV1<LedgerV1>(path,"Ledger")??{version:1 as const,at:now,reds:[]},before=previous.unsteady??[];
 const seen=unsteady.map(row=>({...row,times:[...(before.find(found=>found.file===row.file)?.times??[]).filter(at=>now-at<policy.unsteadyWindowMilliseconds),now].slice(-policy.unsteadyTimesBeforeRed)}));
 const ledger:LedgerV1={...previous,at:now,unsteady:[...seen,...before.filter(row=>!unsteady.some(found=>found.file===row.file))].slice(0,policy.maximumUnsteady)};
 landBaselineWriteV1(path,ledger);
 return ledger;
}

/** 🔢️ The unsteady files of the ledger with the times they were unsteady within the window. */
export const landBaselineUnsteadyListV1=(root:string,now:number,policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1):readonly UnsteadyRowV1[]=>(landBaselineReadV1<LedgerV1>(landBaselineLedgerPathV1(root,policy),"Ledger")?.unsteady??[]).map(row=>({...row,times:row.times.filter(at=>now-at<policy.unsteadyWindowMilliseconds)})).filter(row=>row.times.length>0);

/** ♻️ The stored verdict a request reuses: the row of the file whose key equals the key of the file on the live tree, that is not volatile and whose scope is the scope digest asked (a scoped file needs a digest and takes only a row stored under it, a plain file takes only a row stored without a scope). There is no clock: a verdict holds exactly as long as its inputs are unchanged. */
export function landBaselineHitV1(rows:readonly LandBaselineStoredV1[],file:string,key:string|undefined,scope:Readonly<{scoped:boolean;digest?:string}>):LandBaselineStoredV1|undefined{
 if(key===undefined||scope.scoped&&scope.digest===undefined)return undefined;
 return rows.find(row=>row.file===file&&row.key===key&&row.volatile!==true&&(scope.scoped?row.scope===scope.digest:row.scope===undefined));
}

/** 🌊️ Whether a failed verdict says more about the host than about the file: no test is named (a crash, possibly of a broken dependency cache), every failing test hit its timeout, or the failure is bound to the workspace of the run. Such a verdict is stored for the ledger and never reused, so it can never excuse a failure of a stage. */
export const landBaselineVolatileV1=(failure:Readonly<{names:readonly string[];timedOut?:readonly string[];bound?:boolean}>):boolean=>failure.names.length===0||failure.bound===true||landBaselineTimedOutOnlyV1(failure.names,failure.timedOut??[]);

const digestOf=(value:string|Uint8Array):string=>createHash("sha256").update(value).digest("hex");

/** 🔭️ The digest of what the suite laws read on a checkout: every route table, project file and platform rule the rule names, every declared extra input and every test source, found by walking the checkout without links, hidden folders and the skipped folders; the SHA-256 of the sorted `path NUL content digest LF` lines. A change in any of them moves it, a change elsewhere never does. */
export function landBaselineScopeV1(root:string,rule:LandBaselineScopeRuleV1,policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1):string{
 const suffixes=[...rule.paths,...policy.scopeInputs],lines:string[]=[],skipped=new Set(policy.scopeSkippedDirectories);
 const walk=(directory:string,prefix:string):void=>{
  let entries:import("node:fs").Dirent[];
  try{entries=readdirSync(directory,{withFileTypes:true});}catch{return;}
  for(const entry of entries){
   const relative=prefix+entry.name;
   if(entry.isDirectory()){if(!skipped.has(entry.name)&&!entry.name.startsWith(policy.scopeSkippedPrefix))walk(join(directory,entry.name),relative+"/");continue;}
   if(!entry.isFile())continue;
   const slashed="/"+relative;
   if(suffixes.some(suffix=>slashed.endsWith(suffix))||slashed.includes(rule.testSegment)&&slashed.endsWith(rule.testExtension))try{lines.push(relative+"\0"+digestOf(landLiveBytesV1(join(directory,entry.name)))+"\n");}catch{lines.push(relative+"\0\n");}
  }
 };
 walk(root,"");
 return digestOf(lines.sort((left,right)=>Buffer.compare(Buffer.from(left),Buffer.from(right))).join(""));
}

/** 🔎️ The stored verdicts files of the live tree reuse: the key of each file (`undefined` when its inputs are too large to digest) and the stored row that `landBaselineHitV1` takes for it; `scopes` names the files whose verdict depends on the whole tree and the digest of what they read (`undefined`: it cannot be digested, so no verdict is reused). */
export function landBaselineLookupV1(root:string,files:readonly string[],policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1,scopes:ReadonlyMap<string,string|undefined>=new Map()):Readonly<{keys:ReadonlyMap<string,string|undefined>;hits:ReadonlyMap<string,RowV1>}>{
 const toolchain=detectVerdictToolchainV1(root),known=landBaselineReadV1<{rows:readonly RowV1[]}>(join(machinePathV1(root,...policy.directory),policy.verdictsFile),"Verdicts")?.rows??[],keys=new Map(files.map(file=>[file,keyOf(root,file,toolchain)] as const)),hits=new Map<string,RowV1>();
 for(const file of files){const row=landBaselineHitV1(known,file,keys.get(file),{scoped:scopes.has(file),...scopes.get(file)===undefined?{}:{digest:scopes.get(file)!}});if(row!==undefined)hits.set(file,row);}
 return {keys,hits};
}

/** 📋️ The files red on the live tree as the ledger records them, each only while its inputs on the live tree are unchanged; nothing is written. */
export function landBaselineCurrentV1(root:string,policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1):LedgerV1{
 const ledger=landBaselineReadV1<LedgerV1>(landBaselineLedgerPathV1(root,policy),"Ledger"),toolchain=detectVerdictToolchainV1(root);
 return ledger===undefined?{version:1,at:0,reds:[]}:{...ledger,reds:ledger.reds.filter(red=>keyOf(root,red.file,toolchain)===red.key)};
}

/** ⚙️ The default live baseline: for each red test file the verdict of the file on the live tree without the stage, cached by the verdict-reuse key of the file on the live checkout (its content, import closure, member folder and toolchain), so a verdict is computed once per live revision of the file and reused for as long as those inputs are unchanged, with no expiry by the clock; a file named in `fresh` (a suite law, whose verdict depends on the whole tree) is keyed by `setup.scope` too, the digest of what the laws read, and never reused without one; a verdict that depends on the host (`landBaselineVolatileV1`) is stored for the ledger and never reused. A file without a known verdict runs once on an idle fleet worker (`remote` with no delta, the plain checkout test of the live replica), else here on the live tree; A run that gave no result (a timeout, a lost worker, a refused capacity grant) is `unverified`: it is measured once more within the declared budget (`landBaselineAgainV1`), never cached, and never evidence that the stage caused a red; a file that is not on the live tree is `unknown` (every red in it is the stage's). Every definite verdict is stored beside the ledger of the live reds, which is rewritten (`landBaselineLedgerV1`). */
export function landBaselineV1(setup:LandBaselineSetupV1):LandBaselinePortV1{
 const policy=setup.policy??LAND_BASELINE_POLICY_V1,now=setup.now??Date.now,root=setup.root,verdicts=join(machinePathV1(root,...policy.directory),policy.verdictsFile);
 return async request=>{
  const at=now(),scoped=request.fresh?.filter(file=>request.files.includes(file))??[],digest=scoped.length?setup.scope?.():undefined,scopes=new Map(scoped.map(file=>[file,digest] as const)),{keys,hits}=landBaselineLookupV1(root,request.files,policy,scopes),hit=(file:string):RowV1|undefined=>hits.get(file);
  const absent=(file:string):boolean=>!existsSync(join(root,file)),missing=request.files.filter(file=>hit(file)===undefined&&!absent(file));
  if(missing.length)request.notice?.(landBaselineTextV1(request.language,"progress.run",{count:missing.length,cached:request.files.length-missing.length}));
  const measured=missing.length?await landBaselineAgainV1({files:missing,measure:files=>measure(setup,request,files),now,policy,...request.signal?{signal:request.signal}:{},...request.notice?{notice:count=>request.notice!(landBaselineTextV1(request.language,"unverified.again",{count}))}:{}}):new Map<string,MeasureV1>(),fresh:RowV1[]=[];
  for(const [file,row] of measured){const key=keys.get(file);if(key!==undefined&&(row.status==="passed"||row.status==="failed")&&storable(row.names,policy))fresh.push({file,key,status:row.status,names:row.names,at,...scopes.get(file)===undefined?{}:{scope:scopes.get(file)!},...row.volatile===true||scopes.has(file)&&scopes.get(file)===undefined?{volatile:true as const}:{}});}
  if(fresh.length){
   const current=landBaselineReadV1<{rows:readonly RowV1[]}>(verdicts,"Verdicts")?.rows??[],replaced=new Set(fresh.map(row=>row.file)),kept=current.filter(row=>!replaced.has(row.file));
   landBaselineWriteV1(verdicts,{version:1,rows:[...kept,...fresh].sort((left,right)=>right.at-left.at).slice(0,policy.maximumRows)});
   landBaselineLedgerV1(root,at,policy);
  }
  return request.files.map((file):LandBaselineRowV1=>{
   const row=hit(file);
   if(row!==undefined)return {file,status:row.status,names:row.names,cached:true};
   if(absent(file))return {file,status:"unknown",names:[],reason:landBaselineTextV1(request.language,"unknown.new-file"),cached:false};
   const found=measured.get(file)??{status:"unverified" as const,names:[],reason:landBaselineTextV1(request.language,"unknown.no-verdict")};
   return {file,status:found.status,names:found.names,...found.reason===undefined?{}:{reason:found.reason},cached:false};
  });
 };
}
