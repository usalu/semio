import {cutCodePoints} from "../../../../../../🚧️blockers/✂️text/🟦️.ts";
/** 🩹️ The heal watcher of the readiness role: when the contract files of the live checkout fit no verified green receipt of the fleet, exactly one eligible host (the winner of an exclusive claim in the fleet store) waits for a quiet tree, runs the install with the source `heal` under progress, cancellation and a time bound, publishes the generation and files a fleet blocker with the cause when the build fails.
 * @see ./🧬️schema/🔣️.json
 * @see ./🐍️.py the independent model of the rank, the back-off, the settle window and the decision
 * @see ../../../../../../💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts `publishGreenRepoReleaseV1` */
import {createHash} from "node:crypto";
import {linkSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import type {ReportRequest} from "../../../../../../🚧️blockers/🟦️.ts";
import {readyBlockerCauseV1,readyBlockerSummaryV1} from "../📣️blocker-report/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 🔢️ The declared numbers and texts of the heal watcher (schema `Policy`). */
export const GREEN_HEAL_POLICY_V1=schema.definitions.Policy.const;
export type GreenHealPolicyV1=typeof GREEN_HEAL_POLICY_V1;
const P=GREEN_HEAL_POLICY_V1;
const sha=(text:string):string=>createHash("sha256").update(text).digest("hex");
const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_all,key:string)=>String(values[key]??""));
const pad=(number:number,digits:number=P.numberDigits):string=>String(number).padStart(digits,"0");

/** 🧾️ A claim of a contract set: created exclusively, one file per number. */
export type GreenHealClaimV1=Readonly<{version:1;number:number;origin:string;set:string;triple:string;claimedMs:number}>;
/** 🏁️ How a claim ended. */
export type GreenHealOutcomeV1=Readonly<{version:1;number:number;origin:string;state:"published"|"failed"|"cancelled";atMs:number;startedMs:number;cause:string;exit:number|null;lines:readonly string[]}>;
/** 📋️ What a host says about its heal in `green-heal.json` of its origin. */
export type GreenHealStatusV1=Readonly<{version:1;origin:string;state:"settling"|"staggering"|"held"|"backoff"|"exhausted"|"building"|"published"|"failed"|"cancelled";set:string;number:number|null;atMs:number;startedMs:number|null;lines:number;last:string;en:string;de:string}>;
/** 🗂️ The records of one contract set in the fleet store. */
export type GreenHealRecordsV1=Readonly<{claims:readonly GreenHealClaimV1[];beats:ReadonlyMap<number,number>;outcomes:ReadonlyMap<number,GreenHealOutcomeV1>}>;
/** 👁️ What the records say about the set: the newest claim with its last sign of life and outcome, and the failures so far. */
export type GreenHealViewV1=Readonly<{latest:Readonly<{number:number;origin:string;lastBeatMs:number;outcome:Readonly<{state:GreenHealOutcomeV1["state"];atMs:number}>|null}>|null;failures:Readonly<{count:number;lastMs:number|null}>}>;
/** 🧭️ The verdict of one look: what this host does now and how long it waits. */
export type GreenHealDecisionV1=Readonly<{action:"none"|"settling"|"ineligible"|"held"|"backoff"|"staggering"|"exhausted"|"claim";waitMs:number;number?:number}>;

/** 🔑️ The digest that names a contract set: the contract file paths with their digests, in path order. */
export const greenHealSetV1=(contracts:Readonly<Record<string,string>>):string=>sha(Object.keys(contracts).sort().map(path=>`${path}=${contracts[path]}`).join("\n")).slice(0,P.setDigits);

/** 🎲️ The place of an origin in the order that builds a contract set, a fraction in [0,1): the first 32 bits of a digest over the set and the origin, so every host computes the same order without talking. */
export const greenHealRankV1=(set:string,origin:string):number=>parseInt(sha(`${set}\n${origin}`).slice(0,8),16)/2**32;

/** ⏳️ The wait after `failures` failed attempts: the base doubled per further failure up to the maximum, none without a failure. */
export const greenHealBackoffV1=(failures:number,policy:GreenHealPolicyV1=P):number=>failures<=0?0:Math.min(policy.backoffMaximumMilliseconds,policy.backoffBaseMilliseconds*2**(failures-1));

/** 🎐️ How long the build still waits for a quiet tree: zero when the tree was quiet for `settleMilliseconds` or the wait lasted `settleMaximumMilliseconds`, else the smaller rest capped by the poll interval; zero when nothing was observed yet. */
export function greenHealSettleV1(input:Readonly<{changedMs:number|null;nowMs:number;waitingSinceMs:number|null}>,policy:GreenHealPolicyV1=P):number{
 if(input.changedMs===null)return 0;
 const quiet=input.nowMs-input.changedMs,held=input.waitingSinceMs===null?0:input.nowMs-input.waitingSinceMs;
 if(quiet>=policy.settleMilliseconds||held>=policy.settleMaximumMilliseconds)return 0;
 return Math.max(1,Math.min(policy.settleMilliseconds-quiet,policy.settleMaximumMilliseconds-held,policy.settlePollMilliseconds));
}

/** 🕰️ When the need of the current contract set began: the newest edit of its files (never in the future), so a restart of the role does not restart the settle bound; `null` when no edit time is known.
 * @see ./🐍️.py */
export function greenHealNeedSinceV1(input:Readonly<{modifiedMs:readonly number[];nowMs:number}>):number|null{
 return input.modifiedMs.length===0?null:Math.min(input.nowMs,Math.max(...input.modifiedMs));
}

/** 🔭️ The view of the records at `nowMs` (the set is incompatible, so a published outcome that left it so counts as a failure like a failed one; a cancelled claim costs nothing). */
export function greenHealViewV1(records:GreenHealRecordsV1):GreenHealViewV1{
 const newest=records.claims.reduce<GreenHealClaimV1|null>((best,claim)=>best===null||claim.number>best.number?claim:best,null);
 const outcomes=[...records.outcomes.values()].filter(row=>row.state!=="cancelled");
 const failures={count:outcomes.length,lastMs:outcomes.length===0?null:Math.max(...outcomes.map(row=>row.atMs))};
 if(newest===null)return{latest:null,failures};
 const outcome=records.outcomes.get(newest.number);
 return{latest:{number:newest.number,origin:newest.origin,lastBeatMs:Math.max(newest.claimedMs,records.beats.get(newest.number)??0),outcome:outcome===undefined?null:{state:outcome.state,atMs:outcome.atMs}},failures};
}

/** ⚖️ The decision of one look. Order: nothing to heal, exhausted attempts, a tree that is not quiet, an ineligible host, a live claim of another or an earlier run, the back-off after a failure, the host's own place in the order, else claim the next number.
 * @see ./🐍️.py the independent model */
export function greenHealDecideV1(input:Readonly<{nowMs:number;fleet:boolean;compatible:boolean;settleWaitMs:number;eligible:boolean;rank:number;readySinceMs:number|null;view:GreenHealViewV1}>,policy:GreenHealPolicyV1=P):GreenHealDecisionV1{
 if(!input.fleet||input.compatible)return{action:"none",waitMs:0};
 const {latest,failures}=input.view;
 if(failures.count>=policy.maximumAttempts)return{action:"exhausted",waitMs:0};
 if(input.settleWaitMs>0)return{action:"settling",waitMs:input.settleWaitMs};
 if(!input.eligible)return{action:"ineligible",waitMs:0};
 if(latest!==null&&latest.outcome===null){const rest=latest.lastBeatMs+policy.leaseMilliseconds-input.nowMs;if(rest>0)return{action:"held",waitMs:rest,number:latest.number};}
 if(failures.lastMs!==null){const rest=failures.lastMs+greenHealBackoffV1(failures.count,policy)-input.nowMs;if(rest>0)return{action:"backoff",waitMs:rest};}
 const since=input.readySinceMs??input.nowMs,rest=Math.ceil(input.rank*policy.electionWindowMilliseconds)-(input.nowMs-since);
 if(rest>0)return{action:"staggering",waitMs:rest};
 return{action:"claim",waitMs:0,number:(latest?.number??0)+1};
}

/** 📁️ The directory of the records of one contract set below the fleet store. */
export const greenHealDirectoryV1=(store:string,triple:string,set:string):string=>join(store,...P.directory,triple,set);

const readRecord=<T>(file:string):T|undefined=>{try{const text=readFileSync(file,"utf8");return text.length>P.maximumRecordBytes?undefined:JSON.parse(text) as T;}catch{return undefined;}};
const numberOf=(name:string,prefix:string):number|undefined=>{const match=new RegExp(`^${prefix}(\\d+)\\.json$`,"u").exec(name);return match===null?undefined:Number(match[1]);};

/** 📖️ Reads the claims, the last beats and the outcomes of a set; an unreadable claim (a file still being written) counts as claimed at its first sight, so it is never overtaken by a guess. */
export function readGreenHealV1(directory:string,nowMs:number=Date.now()):GreenHealRecordsV1{
 let names:string[]=[];
 try{names=readdirSync(directory).sort();}catch{}
 const claims:GreenHealClaimV1[]=[],beats=new Map<number,number>(),outcomes=new Map<number,GreenHealOutcomeV1>();
 for(const name of names.slice(0,P.maximumClaims*3)){
  const claim=numberOf(name,P.claimPrefix),beat=numberOf(name,P.beatPrefix),outcome=numberOf(name,P.outcomePrefix);
  if(claim!==undefined){const row=readRecord<GreenHealClaimV1>(join(directory,name));claims.push(row?.version===1&&row.number===claim?row:{version:1,number:claim,origin:"?",set:"?",triple:"?",claimedMs:nowMs});}
  else if(beat!==undefined){const row=readRecord<{atMs?:number}>(join(directory,name));if(typeof row?.atMs==="number")beats.set(beat,row.atMs);}
  else if(outcome!==undefined){const row=readRecord<GreenHealOutcomeV1>(join(directory,name));if(row?.version===1&&row.number===outcome)outcomes.set(outcome,row);}
 }
 return{claims:claims.slice(-P.maximumClaims),beats,outcomes};
}

const writeAtomic=(file:string,text:string):void=>{mkdirSync(dirname(file),{recursive:true});const temporary=`${file}.${process.pid}.tmp`;try{writeFileSync(temporary,text);renameSync(temporary,file);}catch(error){try{rmSync(temporary,{force:true});}catch{}throw error;}};

/** 🥇️ Creates the claim exclusively (a temporary file hard-linked to its final name, so no reader sees a half-written claim); `true` for the one winner of this number, `false` when it exists. */
export function claimGreenHealV1(directory:string,claim:GreenHealClaimV1):boolean{
 const file=join(directory,`${P.claimPrefix}${pad(claim.number)}.json`),temporary=`${file}.${process.pid}.${claim.origin.length}.tmp`;
 mkdirSync(directory,{recursive:true});writeFileSync(temporary,JSON.stringify(claim));
 try{linkSync(temporary,file);return true;}
 catch(error){
  if((error as NodeJS.ErrnoException).code==="EEXIST")return false;
  try{writeFileSync(file,JSON.stringify(claim),{flag:"wx"});return true;}catch(second){if((second as NodeJS.ErrnoException).code==="EEXIST")return false;throw second;}
 }finally{try{rmSync(temporary,{force:true});}catch{}}
}

/** 💓️ Renews the sign of life of a claim (only the holder writes it). */
export const beatGreenHealV1=(directory:string,number:number,origin:string,atMs:number):void=>writeAtomic(join(directory,`${P.beatPrefix}${pad(number)}.json`),JSON.stringify({version:1,number,origin,atMs}));

/** 🔚️ Ends a claim with its outcome (only the holder writes it). */
export const endGreenHealV1=(directory:string,outcome:GreenHealOutcomeV1):void=>writeAtomic(join(directory,`${P.outcomePrefix}${pad(outcome.number)}.json`),JSON.stringify(outcome));

/** 📛️ The two-language text of a heal notice. */
export const greenHealTextV1=(key:Exclude<keyof typeof P.texts,"reasons"|"awaitReasons"|"timedOut"|"noPublication"|"noCommand">,values:Readonly<Record<string,string|number>>={}):Readonly<{en:string;de:string}>=>({en:fill(P.texts[key].en,values),de:fill(P.texts[key].de,values)});
const line=(text:Readonly<{en:string;de:string}>):string=>`${text.en} / ${text.de}`;

/** 📮️ The fleet blocker of a failed heal: the failure's normalized cause in the summary (the same fault of two hosts is one blocker), the cause, both languages and the log tail in the detail, the outcome and the status of the origin as evidence. */
export function greenHealBlockerRequestV1(origin:string,failure:Readonly<{set:string;number:number;triple:string;cause:string;exit:number|null;lines:readonly string[]}>):ReportRequest&{area:string;evidence:string[]}{
 const report=P.report,outcome=`${P.directory.join("/")}/${failure.triple}/${failure.set}/${P.outcomePrefix}${pad(failure.number)}.json`,status=`v1/origins/${origin}/${P.statusName}`;
 const suggestion=`${fill(report.texts.suggestion.en,{outcome})} / ${fill(report.texts.suggestion.de,{outcome})}`;
 return{agent:report.agent,summary:cutCodePoints(fill(report.texts.summary,{cause:readyBlockerSummaryV1(failure.cause,"green-heal")}),report.maximumSummaryCharacters),detail:[line(greenHealTextV1("failed",{set:failure.set,cause:failure.cause})),`triple ${failure.triple}, claim ${failure.number}, exit ${failure.exit??"-"}`,...failure.lines.slice(-P.outcomeLines)].join("\n"),category:report.category as ReportRequest["category"],severity:report.severity as ReportRequest["severity"],area:report.area,suggestion:{summary:suggestion,kind:report.suggestionKind as never,scope:report.scope as never},evidence:[outcome,status]};
}

/** 🔎️ What one look at the fleet answers: whether this machine is of a fleet and a contract set exists, and whether a verified receipt fits it. */
export type GreenHealObservationV1=Readonly<{fleet:boolean;compatible:boolean;triple?:string;contracts?:Readonly<Record<string,string>>}>;
/** 🧱️ How the heal install ended. */
export type GreenHealBuildV1=Readonly<{code:number|null;lines:readonly string[];timedOut:boolean;spawnFailed?:boolean}>;
/** 🧩️ Everything the watcher needs from its environment; a test replaces any of it. */
export type GreenHealPortsV1=Readonly<{
 origin:string;signal:AbortSignal;now():number;store():string|undefined;tree():string|null|Promise<string|null>;needSince?(contracts:Readonly<Record<string,string>>):number|null;
 observe():Promise<GreenHealObservationV1>;
 eligible():Readonly<{ok:boolean;reason?:string}>;
 build(request:Readonly<{set:string;signal:AbortSignal;timeoutMilliseconds:number;onLine(line:string):void}>):Promise<GreenHealBuildV1>;
 report(request:ReportRequest&{area:string;evidence:string[]}):unknown;
 say(line:string):void;
 policy?:Partial<GreenHealPolicyV1>;
}>;

/** 🪢️ What an install that found no fitting receipt sees of the heal of its contract set: the newest claim with its time of claim, last beat and outcome, and how many failed attempts there were. */
export type GreenHealAwaitViewV1=Readonly<{latest:Readonly<{number:number;origin:string;claimedMs:number;lastBeatMs:number;outcome:Readonly<{state:GreenHealOutcomeV1["state"];atMs:number}>|null}>|null;failures:number}>;
/** 🧭️ Why an install stops waiting for a heal and builds itself. */
export type GreenHealAwaitReasonV1="holder"|"none"|"exhausted"|"ended"|"own"|"overdue"|"abandoned"|"waited";
/** 🪑️ Wait for the live claim of another host (at most `waitMs`) or build. */
export type GreenHealAwaitDecisionV1=Readonly<{action:"wait";waitMs:number;number:number}>|Readonly<{action:"build";reason:GreenHealAwaitReasonV1}>;

/** 🛋️ Whether an install without a fitting receipt waits for the heal of its contract set or compiles itself. The install that is the heal (`source` equals the heal source) always builds; otherwise it waits only for a live claim of another host: not exhausted, not ended, not older than the heal time bound, with a beat inside the lease, and within the wait bound of this install. With no claim at all the install is not the one to build (it holds no claim and its host runs a stage, which makes the watcher ineligible), so the generation is built here without waiting for a stagger that cannot come. The wait is the smallest of the lease rest, the time-bound rest, the wait-bound rest and the poll interval.
 * @see ./🐍️.py the independent model */
export function greenHealAwaitDecideV1(input:Readonly<{nowMs:number;source:string;origin:string;waitedMs:number;view:GreenHealAwaitViewV1}>,policy:GreenHealPolicyV1=P):GreenHealAwaitDecisionV1{
 const {latest,failures}=input.view;
 if(input.source===policy.source)return{action:"build",reason:"holder"};
 if(failures>=policy.maximumAttempts)return{action:"build",reason:"exhausted"};
 if(latest===null)return{action:"build",reason:"none"};
 if(latest.outcome!==null)return{action:"build",reason:"ended"};
 if(latest.origin===input.origin)return{action:"build",reason:"own"};
 const bound=latest.claimedMs+policy.buildTimeoutMilliseconds-input.nowMs,lease=latest.lastBeatMs+policy.leaseMilliseconds-input.nowMs,spare=policy.waitMaximumMilliseconds-input.waitedMs;
 if(bound<=0)return{action:"build",reason:"overdue"};
 if(lease<=0)return{action:"build",reason:"abandoned"};
 if(spare<=0)return{action:"build",reason:"waited"};
 return{action:"wait",waitMs:Math.max(1,Math.min(lease,bound,spare,policy.waitPollMilliseconds)),number:latest.number};
}

/** 🔭️ The await view of the records of a set (the failures count like the view of the watcher: cancelled claims cost nothing). */
export function greenHealAwaitViewV1(records:GreenHealRecordsV1):GreenHealAwaitViewV1{
 const newest=records.claims.reduce<GreenHealClaimV1|null>((best,claim)=>best===null||claim.number>best.number?claim:best,null),failures=[...records.outcomes.values()].filter(row=>row.state!=="cancelled").length;
 if(newest===null)return{latest:null,failures};
 const outcome=records.outcomes.get(newest.number);
 return{latest:{number:newest.number,origin:newest.origin,claimedMs:newest.claimedMs,lastBeatMs:Math.max(newest.claimedMs,records.beats.get(newest.number)??0),outcome:outcome===undefined?null:{state:outcome.state,atMs:outcome.atMs}},failures};
}

/** 🧩️ What the waiting install needs from its environment; a test replaces any of it. `adopt` tries to install a fitting green generation (`state` is `build` when none fits yet), `check` throws when the install is cancelled. */
export type GreenHealAwaitPortsV1<A extends Readonly<{state:string}>>=Readonly<{
 origin:string;source:string;set:string;now():number;sleep(milliseconds:number):Promise<void>;
 records():GreenHealRecordsV1;adopt():Promise<A>;say(line:string):void;check():void;policy?:Partial<GreenHealPolicyV1>;
}>;
/** 🏁️ How the wait ended: the adopted generation, or the reason to build (with the adoption of the last try, `state` `build`; none when no try was made because no claim existed). */
export type GreenHealAwaitResultV1<A>=Readonly<{adoption:A|undefined;reason:GreenHealAwaitReasonV1|"adopted"}>;

/** 🛏️ Lets an install that found no fitting receipt wait for the live heal claim of its contract set instead of compiling the same generation in parallel: it polls the records, probes the receipts every `waitProbeMilliseconds` and when the claim ends, says its progress every `progressMilliseconds` in both languages and adopts the published generation. A claim that is abandoned (no beat within the lease), failed, cancelled, exhausted or past the heal time bound, or no claim at all, ends the wait with the reason to build. Waiting is no failure: nothing is thrown except by `check`.
 * @see ./🧪️tests/🟦️.ts */
export async function awaitGreenHealV1<A extends Readonly<{state:string}>>(ports:GreenHealAwaitPortsV1<A>):Promise<GreenHealAwaitResultV1<A>>{
 const policy={...P,...ports.policy} as GreenHealPolicyV1,startedMs=ports.now();
 let probedMs=startedMs,saidMs=-Infinity;
 for(;;){
  ports.check();
  const now=ports.now(),view=greenHealAwaitViewV1(ports.records()),decision=greenHealAwaitDecideV1({nowMs:now,source:ports.source,origin:ports.origin,waitedMs:now-startedMs,view},policy);
  if(decision.action==="build"){
   if(decision.reason==="holder"||decision.reason==="none")return{adoption:undefined,reason:decision.reason};
   const last=await ports.adopt();
   if(last.state!=="build")return{adoption:last,reason:"adopted"};
   const text={en:fill(P.texts.buildsItself.en,{set:ports.set,reason:P.texts.awaitReasons[decision.reason].en}),de:fill(P.texts.buildsItself.de,{set:ports.set,reason:P.texts.awaitReasons[decision.reason].de})};
   try{ports.say(line(text));}catch{}
   return{adoption:last,reason:decision.reason};
  }
  if(now-probedMs>=policy.waitProbeMilliseconds){
   probedMs=now;
   const last=await ports.adopt();
   if(last.state!=="build")return{adoption:last,reason:"adopted"};
  }
  if(now-saidMs>=policy.progressMilliseconds){
   saidMs=now;
   try{ports.say(line(greenHealTextV1("awaiting",{set:ports.set,origin:view.latest!.origin,number:decision.number,seconds:Math.round((now-startedMs)/1000),remaining:Math.max(0,Math.round(Math.min(policy.waitMaximumMilliseconds-(now-startedMs),view.latest!.claimedMs+policy.buildTimeoutMilliseconds-now)/1000))})));}catch{}
  }
  await ports.sleep(decision.waitMs);
 }
}

/** 🩺️ The watcher: `tick` looks (rate-limited by `tickMilliseconds`), decides and, as the winner of a claim, runs the heal install in the background; `idle` resolves when no heal runs; `stop` cancels a running heal and waits for its end.
 * @see ./🧪️tests/🟦️.ts */
export function createGreenHealV1(ports:GreenHealPortsV1):Readonly<{tick(force?:boolean):Promise<GreenHealDecisionV1|undefined>;running():boolean;idle():Promise<void>;stop():Promise<void>}>{
 const policy={...P,...ports.policy} as GreenHealPolicyV1;
 let lastTick:number|null=null,looking=false,building:Promise<void>|undefined,changedMs:number|null=null,waitingSince:number|null=null,seenKey="",readySince:number|null=null,said="",statusKey="";
 const control=new AbortController();
 const status=(row:Omit<GreenHealStatusV1,"version"|"origin"|"atMs"|"en"|"de">&{text:Readonly<{en:string;de:string}>},store:string|undefined):void=>{
  const key=`${row.state}|${row.set}|${row.number}`;
  if(store===undefined||key===statusKey&&row.state!=="building")return;
  statusKey=key;
  try{const {text,...rest}=row;writeAtomic(join(store,"v1","origins",ports.origin,policy.statusName),JSON.stringify({version:1,origin:ports.origin,atMs:ports.now(),...rest,en:text.en,de:text.de}));}catch{}
 };
 const announce=(key:string,text:Readonly<{en:string;de:string}>):void=>{if(said===key)return;said=key;try{ports.say(line(text));}catch{}};
 const reset=():void=>{changedMs=null;waitingSince=null;seenKey="";readySince=null;said="";};
 const run=async(directory:string,store:string|undefined,observation:GreenHealObservationV1,set:string,number:number):Promise<void>=>{
  const startedMs=ports.now(),local=new AbortController(),signal=AbortSignal.any([ports.signal,control.signal,local.signal]),tail:string[]=[];
  let count=0,why:"stopped"|"compatible"|"moved"|undefined,compatibleSince:number|null=null,progressMs=startedMs;
  const text=(key:"claimed"|"progress"|"published"|"failed"|"cancelled",values:Readonly<Record<string,string|number>>={})=>greenHealTextV1(key,{set,number,...values});
  const beat=()=>{try{beatGreenHealV1(directory,number,ports.origin,ports.now());}catch{}};
  beat();announce(`claimed|${set}|${number}`,text("claimed"));status({state:"building",set,number,startedMs,lines:0,last:"",text:text("claimed")},store);
  const watch=setInterval(()=>{
   beat();
   void ports.observe().then(now=>{
    if(signal.aborted)return;
    const moved=now.contracts!==undefined&&greenHealSetV1(now.contracts)!==set;
    if(moved){why="moved";local.abort();return;}
    if(now.compatible){compatibleSince??=ports.now();if(ports.now()-compatibleSince>=policy.supersedeGraceMilliseconds){why="compatible";local.abort();}}else compatibleSince=null;
   },()=>undefined);
  },policy.beatMilliseconds);
  (watch as {unref?():void}).unref?.();
  const onLine=(row:string):void=>{
   const trimmed=row.trim();if(trimmed==="")return;
   count++;tail.push(cutCodePoints(trimmed,policy.maximumCauseCharacters));if(tail.length>policy.tailLines)tail.shift();
   const now=ports.now();
   if(now-progressMs<policy.progressMilliseconds)return;
   progressMs=now;const progress=text("progress",{minutes:Math.round((now-startedMs)/60000),lines:count,last:cutCodePoints(trimmed,120)});
   try{ports.say(line(progress));}catch{}status({state:"building",set,number,startedMs,lines:count,last:cutCodePoints(trimmed,120),text:progress},store);
  };
  let result:GreenHealBuildV1;
  try{result=await ports.build({set,signal,timeoutMilliseconds:policy.buildTimeoutMilliseconds,onLine});}
  catch(error){result={code:null,lines:[String((error as Error)?.message??error)],timedOut:false};}
  clearInterval(watch);
  if(ports.signal.aborted||control.signal.aborted)why??="stopped";
  const finished=await ports.observe().catch(()=>({fleet:false,compatible:false}) as GreenHealObservationV1),lines=[...tail.length>0?tail:result.lines].slice(-policy.outcomeLines),endedMs=ports.now();
  const minutes=Math.round((endedMs-startedMs)/60000);
  let state:GreenHealOutcomeV1["state"],cause="";
  if(result.code===0&&finished.compatible)state="published";
  else if(why!==undefined){state="cancelled";cause=fill(P.texts.reasons[why].en,{})+" / "+fill(P.texts.reasons[why].de,{});}
  else{
   state="failed";
   cause=result.timedOut?`${fill(P.texts.timedOut.en,{minutes:Math.round(policy.buildTimeoutMilliseconds/60000)})} / ${fill(P.texts.timedOut.de,{minutes:Math.round(policy.buildTimeoutMilliseconds/60000)})}`
    :result.spawnFailed?`${P.texts.noCommand.en} / ${P.texts.noCommand.de}`
    :result.code===0?`${P.texts.noPublication.en} / ${P.texts.noPublication.de}`
    :cutCodePoints(readyBlockerCauseV1(lines),policy.maximumCauseCharacters)||fill(P.report.texts.noCause.en,{exit:result.code??"-"})+" / "+fill(P.report.texts.noCause.de,{exit:result.code??"-"});
  }
  const outcome:GreenHealOutcomeV1={version:1,number,origin:ports.origin,state,atMs:endedMs,startedMs,cause,exit:result.code,lines};
  try{endGreenHealV1(directory,outcome);}catch{}
  const done=state==="published"?text("published",{minutes}):state==="failed"?text("failed",{cause}):text("cancelled",{reason:cause});
  try{ports.say(line(done));}catch{}
  status({state,set,number,startedMs,lines:count,last:cutCodePoints(cause,120),text:done},store);
  if(state==="failed")try{const outcomeReport=ports.report(greenHealBlockerRequestV1(ports.origin,{set,number,triple:observation.triple!,cause,exit:result.code,lines}));if(outcomeReport instanceof Promise)outcomeReport.catch(error=>{try{ports.say(line({en:fill(P.texts.reportFailed.en,{reason:String((error as Error)?.message??error)}),de:fill(P.texts.reportFailed.de,{reason:String((error as Error)?.message??error)})}));}catch{}});}catch(error){try{ports.say(line({en:fill(P.texts.reportFailed.en,{reason:String((error as Error)?.message??error)}),de:fill(P.texts.reportFailed.de,{reason:String((error as Error)?.message??error)})}));}catch{}}
  waitingSince=null;readySince=null;said="";
 };
 const look=async():Promise<GreenHealDecisionV1|undefined>=>{
  const now=ports.now(),observation=await ports.observe(),store=ports.store();
  if(!observation.fleet||observation.compatible||observation.contracts===undefined||observation.triple===undefined||store===undefined){reset();return{action:"none",waitMs:0};}
  const set=greenHealSetV1(observation.contracts),key=`${set}|${await ports.tree()??""}`;
  waitingSince=ports.needSince?.(observation.contracts)??waitingSince??now;
  if(key!==seenKey){seenKey=key;changedMs=now;}
  const settleWaitMs=greenHealSettleV1({changedMs,nowMs:now,waitingSinceMs:waitingSince},policy),eligible=ports.eligible();
  if(!eligible.ok||settleWaitMs>0)readySince=null;else readySince??=now;
  const directory=greenHealDirectoryV1(store,observation.triple,set),view=greenHealViewV1(readGreenHealV1(directory,now)),rank=greenHealRankV1(set,ports.origin);
  const decision=greenHealDecideV1({nowMs:now,fleet:true,compatible:false,settleWaitMs,eligible:eligible.ok,rank,readySinceMs:readySince,view},policy);
  const seconds=Math.ceil(decision.waitMs/1000);
  if(decision.action==="settling"){announce(`settling|${set}`,greenHealTextV1("settling",{seconds:Math.ceil(policy.settleMilliseconds/1000)}));status({state:"settling",set,number:null,startedMs:null,lines:0,last:"",text:greenHealTextV1("settling",{seconds:Math.ceil(policy.settleMilliseconds/1000)})},store);}
  else if(decision.action==="staggering"){const text=greenHealTextV1("staggering",{set,seconds:Math.ceil(policy.electionWindowMilliseconds/1000)});announce(`staggering|${set}`,text);status({state:"staggering",set,number:null,startedMs:null,lines:0,last:"",text},store);}
  else if(decision.action==="held"){const text=greenHealTextV1("held",{set,origin:view.latest!.origin,number:decision.number!});announce(`held|${set}|${decision.number}`,text);status({state:"held",set,number:decision.number!,startedMs:null,lines:0,last:"",text},store);}
  else if(decision.action==="backoff"){const text=greenHealTextV1("backoff",{set,seconds});announce(`backoff|${set}|${view.failures.count}`,text);status({state:"backoff",set,number:null,startedMs:null,lines:0,last:"",text},store);}
  else if(decision.action==="exhausted"){const text=greenHealTextV1("exhausted",{set,count:view.failures.count});announce(`exhausted|${set}`,text);status({state:"exhausted",set,number:null,startedMs:null,lines:0,last:"",text},store);}
  else if(decision.action==="ineligible")announce(`ineligible|${set}|${eligible.reason??""}`,greenHealTextV1("ineligible",{reason:eligible.reason??"-"}));
  else if(decision.action==="claim"){
   const number=decision.number!,claim:GreenHealClaimV1={version:1,number,origin:ports.origin,set,triple:observation.triple,claimedMs:now};
   let won=false;
   try{won=claimGreenHealV1(directory,claim);}catch{won=false;}
   if(!won){announce(`lost|${set}|${number}`,greenHealTextV1("lost",{set,number}));return decision;}
   building=run(directory,store,observation,set,number).finally(()=>{building=undefined;});
  }
  return decision;
 };
 return Object.freeze({
  async tick(force=false){
   if(ports.signal.aborted||control.signal.aborted||looking||building!==undefined)return undefined;
   const now=ports.now();
   if(!force&&lastTick!==null&&now-lastTick<policy.tickMilliseconds)return undefined;
   lastTick=now;looking=true;
   try{return await look();}catch{return undefined;}finally{looking=false;}
  },
  running:()=>building!==undefined,
  idle:async()=>{while(building!==undefined)await building;},
  async stop(){control.abort();if(building!==undefined)await building;},
 });
}
