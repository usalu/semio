/** 🧲️ Snapshot on lag: when a joiner of the fleet lags hopelessly, one elected healthy peer publishes a fresh snapshot of the store and the joiner adopts it (its replica already jumps to any snapshot that saves it `catchUpEvents` events), instead of replaying a journal it can never catch up with. The rules (bounds, verdict, pace, rank, decision) are pure and shared with the Rust twin and the Python oracle through the fixture; the protocol (exclusive claim, beat, outcome) lives in the fleet store; the runner takes every effect as a port, so the replica loop, the tests and a command can all drive it.
 * @see ./🧬️schema/🔣️.json
 * @see ../🟦️.ts `estimateEventsBehindV1`, `snapshotSavesV1`
 * @see ../../🔁️replica/🧮️operations/🟦️.ts `autoLagSnapshotV1`, the loop that drives it
 * @see ../../../📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️green-heal/🟦️.ts the election it follows */
import {linkSync,mkdirSync,readFileSync,readdirSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {estimateEventsBehindV1,snapshotSavesV1,type SnapshotRefV1} from "../🟦️.ts";
import type {FleetCursorV1,FleetHeadV1} from "../../📒️journal/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

export const LAG_SNAPSHOT_POLICY_V1=schema.definitions.Policy.const;
export type LagSnapshotPolicyV1=typeof LAG_SNAPSHOT_POLICY_V1;
const P=LAG_SNAPSHOT_POLICY_V1;
const fill=(text:string,values:Readonly<Record<string,string|number>>):string=>text.replace(/\{(\w+)\}/gu,(_all,key:string)=>String(values[key]??""));
const pad=(number:number):string=>String(number).padStart(P.numberDigits,"0");

export type LagVerdictV1="ok"|"switch"|"publish";
export type LagSampleV1=Readonly<{atMs:number;behind:number}>;
export type LagClaimV1=Readonly<{version:1;number:number;origin:string;claimedMs:number;joiners:readonly string[]}>;
export type LagOutcomeV1=Readonly<{version:1;number:number;origin:string;state:"published"|"failed"|"cancelled";atMs:number;startedMs:number;cause:string;file:string|null;entries:number}>;
export type LagRecordsV1=Readonly<{claims:readonly LagClaimV1[];beats:ReadonlyMap<number,number>;outcomes:ReadonlyMap<number,LagOutcomeV1>}>;
export type LagViewV1=Readonly<{latest:Readonly<{number:number;origin:string;lastBeatMs:number;outcome:Readonly<{state:LagOutcomeV1["state"];atMs:number}>|null}>|null;failures:Readonly<{count:number;lastMs:number|null}>;lastPublishedMs:number|null;windowPublished:Readonly<{count:number;oldestMs:number|null}>}>;
export type LagDecisionV1=Readonly<{action:"none"|"cooldown"|"ineligible"|"held"|"backoff"|"staggering"|"claim";waitMs:number;number?:number}>;

/** ⏱️ The minutes a joiner needs for `behindEvents` at `ratePerMinute` (a pace below `minimumRatePerMinute` counts as that minimum, so a stalled joiner has a finite, huge estimate); `null` while its pace is not known. */
export const lagMinutesV1=(behindEvents:number,ratePerMinute:number|null,policy:LagSnapshotPolicyV1=P):number|null=>ratePerMinute===null?null:behindEvents/Math.max(ratePerMinute,policy.minimumRatePerMinute);

/** 🧮️ The verdict on one joiner: `ok` while it is within both bounds (`lagEvents` behind the heads, `catchUpMinutes` at its pace); when it is hopeless, `switch` if the newest snapshot of the store saves it at least `switchSavesEvents` events (`newestSavesEvents`, `null` without a snapshot), else `publish`: a fresh snapshot is needed. */
export function lagVerdictV1(input:Readonly<{behindEvents:number;ratePerMinute:number|null;newestSavesEvents:number|null}>,policy:LagSnapshotPolicyV1=P):LagVerdictV1{
 const minutes=lagMinutesV1(input.behindEvents,input.ratePerMinute,policy);
 if(!(input.behindEvents>policy.lagEvents||minutes!==null&&minutes>policy.catchUpMinutes))return "ok";
 return input.newestSavesEvents!==null&&input.newestSavesEvents>=policy.switchSavesEvents?"switch":"publish";
}

/** 📈️ The pace of a joiner in events a minute from its samples (oldest first, the last is the present): the oldest sample that is at least `sampleMinimumMilliseconds` older than the present and not older than `sampleWindowMilliseconds` before `nowMs` gives the span; a joiner that fell further behind has pace 0; `null` when no such sample exists. */
export function lagRateV1(samples:readonly LagSampleV1[],nowMs:number,policy:LagSnapshotPolicyV1=P):number|null{
 const present=samples.at(-1);
 if(present===undefined)return null;
 const older=samples.find(sample=>present.atMs-sample.atMs>=policy.sampleMinimumMilliseconds&&nowMs-sample.atMs<=policy.sampleWindowMilliseconds);
 return older===undefined?null:Math.max(0,(older.behind-present.behind)/((present.atMs-older.atMs)/60000));
}

const fnv=(text:string):number=>{let hash=0x811c9dc5;for(const byte of new TextEncoder().encode(text)){hash^=byte;hash=Math.imul(hash,0x01000193)>>>0;}return hash;};

/** 🎲️ The place of an origin in the order that publishes claim `number`, a fraction in [0,1): the group server (`serverSuffix`) first while the record is clean (`failures` 0), else the FNV-1a hash of the number and the origin, so every host computes the same order without talking and a failed server does not keep the first place. */
export const lagRankV1=(number:number,origin:string,failures:number,policy:LagSnapshotPolicyV1=P):number=>origin.endsWith(policy.serverSuffix)&&failures===0?0:fnv(`${number}\n${origin}`)/2**32;

/** ⏳️ The wait after `failures` failed attempts: the base doubled per further failure up to the maximum, none without a failure. */
export const lagBackoffV1=(failures:number,policy:LagSnapshotPolicyV1=P):number=>failures<=0?0:Math.min(policy.backoffMaximumMilliseconds,policy.backoffBaseMilliseconds*2**(failures-1));

/** 🔭️ The view of the records: the newest claim with its last sign of life and outcome, the failures since the last published snapshot (a cancelled claim costs nothing) and when that snapshot was published. */
export function lagViewV1(records:LagRecordsV1,nowMs:number=Date.now(),policy:LagSnapshotPolicyV1=P):LagViewV1{
 const newest=records.claims.reduce<LagClaimV1|null>((best,claim)=>best===null||claim.number>best.number?claim:best,null);
 const outcomes=[...records.outcomes.values()],published=outcomes.filter(row=>row.state==="published"),lastPublishedMs=published.length===0?null:Math.max(...published.map(row=>row.atMs));
 const failed=outcomes.filter(row=>row.state==="failed"&&(lastPublishedMs===null||row.atMs>lastPublishedMs)),inWindow=published.filter(row=>nowMs-row.atMs<policy.budgetWindowMilliseconds),windowPublished={count:inWindow.length,oldestMs:inWindow.length===0?null:Math.min(...inWindow.map(row=>row.atMs))};
 const failures={count:failed.length,lastMs:failed.length===0?null:Math.max(...failed.map(row=>row.atMs))};
 if(newest===null)return {latest:null,failures,lastPublishedMs,windowPublished};
 const outcome=records.outcomes.get(newest.number);
 return {latest:{number:newest.number,origin:newest.origin,lastBeatMs:Math.max(newest.claimedMs,records.beats.get(newest.number)??0),outcome:outcome===undefined?null:{state:outcome.state,atMs:outcome.atMs}},failures,lastPublishedMs,windowPublished};
}

/** ⚖️ The decision of one look, in this order: nothing needed; the cool-down after a published snapshot (and the budget of `maximumPerWindow` snapshots per `budgetWindowMilliseconds`, so a machine that is switched off on purpose and attests for ever cannot make the fleet write one every half hour); an ineligible host; a live claim of another or an earlier run; the back-off after a failure; the host's own place in the order (`rank` times `electionWindowMilliseconds` after it first saw the need); else claim the next number.
 * @see ./🧪️tests/🐍️.py the independent model */
export function lagDecideV1(input:Readonly<{nowMs:number;needed:boolean;eligible:boolean;rank:number;readySinceMs:number|null;view:LagViewV1}>,policy:LagSnapshotPolicyV1=P):LagDecisionV1{
 if(!input.needed)return {action:"none",waitMs:0};
 const {latest,failures,lastPublishedMs,windowPublished}=input.view;
 if(lastPublishedMs!==null){const rest=lastPublishedMs+policy.cooldownMilliseconds-input.nowMs;if(rest>0)return {action:"cooldown",waitMs:rest};}
 if(windowPublished.count>=policy.maximumPerWindow&&windowPublished.oldestMs!==null){const rest=windowPublished.oldestMs+policy.budgetWindowMilliseconds-input.nowMs;if(rest>0)return {action:"cooldown",waitMs:rest};}
 if(!input.eligible)return {action:"ineligible",waitMs:0};
 if(latest!==null&&latest.outcome===null){const rest=latest.lastBeatMs+policy.leaseMilliseconds-input.nowMs;if(rest>0)return {action:"held",waitMs:rest,number:latest.number};}
 if(failures.lastMs!==null){const rest=failures.lastMs+lagBackoffV1(failures.count,policy)-input.nowMs;if(rest>0)return {action:"backoff",waitMs:rest};}
 const since=input.readySinceMs??input.nowMs,rest=Math.ceil(input.rank*policy.electionWindowMilliseconds)-(input.nowMs-since);
 if(rest>0)return {action:"staggering",waitMs:rest};
 return {action:"claim",waitMs:0,number:(latest?.number??0)+1};
}

/** 🏷️ What one watched joiner looks like to a host: its distance, pace, minutes and verdict. */
export type LagJoinerV1=Readonly<{origin:string;behindEvents:number;ratePerMinute:number|null;minutes:number|null;verdict:LagVerdictV1;newestSavesEvents:number|null}>;

/** 📮️ What a host reads of an attestation: when it was written, the cursors the machine has read to and the events it has read and not applied yet (`queue.incoming`, which is the whole backlog of a cold joiner that read the journal quickly and applies it slowly). */
export type LagAttestationV1=Readonly<{wallMs:number;cursors:Readonly<Record<string,FleetCursorV1>>;queue?:Readonly<{incoming:number}>}>;

/** 🔎️ Judges every machine a host can read: an attestation of another origin not older than `attestFreshMilliseconds` (its `sync` flag says nothing here: a replica that lags is attested as not in sync, which is exactly the joiner this rule looks for); its distance is `estimateEventsBehindV1` of its attested cursors against the heads plus the events it read and has not applied, its pace comes from `samples` (the host's own earlier looks, oldest first, appended here and trimmed to the window), and the saving of the newest snapshot is that distance minus the distance of the snapshot itself. Sorted by origin. */
export function lagJoinersV1(input:Readonly<{self:string;nowMs:number;attestations:Readonly<Record<string,LagAttestationV1>>;heads:ReadonlyMap<string,FleetHeadV1|undefined>;newest:Pick<SnapshotRefV1,"cursors">|undefined;samples:Map<string,LagSampleV1[]>}>,policy:LagSnapshotPolicyV1=P):readonly LagJoinerV1[]{
 const rows:LagJoinerV1[]=[];
 for(const origin of Object.keys(input.attestations).sort()){
  const attestation=input.attestations[origin]!;
  if(origin===input.self||input.nowMs-attestation.wallMs>policy.attestFreshMilliseconds){input.samples.delete(origin);continue;}
  const behindEvents=estimateEventsBehindV1(attestation.cursors,input.heads,origin)+Math.max(0,attestation.queue?.incoming??0),kept=(input.samples.get(origin)??[]).filter(sample=>input.nowMs-sample.atMs<=policy.sampleWindowMilliseconds);
  if(kept.at(-1)?.atMs!==input.nowMs)kept.push({atMs:input.nowMs,behind:behindEvents});
  input.samples.set(origin,kept);
  const ratePerMinute=lagRateV1(kept,input.nowMs,policy),newestSavesEvents=input.newest===undefined?null:behindEvents-estimateEventsBehindV1(input.newest.cursors,input.heads,origin);
  const verdict=lagVerdictV1({behindEvents,ratePerMinute,newestSavesEvents},policy);
  rows.push({origin,behindEvents,ratePerMinute,minutes:lagMinutesV1(behindEvents,ratePerMinute,policy),verdict,newestSavesEvents});
 }
 return rows;
}

/** 🧭️ Whether the joiner would take the newest snapshot by itself, the way its replica asks (`snapshotSavesV1` with `catchUpEvents`): used to keep the verdict `switch` honest in the tests. */
/** 🦘️ Whether a replica takes the newest snapshot for itself (`JumpCase` of the schema, twin of `joiner_jump` of `🦀️.rs`): `skip` when automatic compaction is off, the last look is younger than `jumpRetryMilliseconds` or it lags less than `catchUpEvents`; `look` when the newest snapshot is to be read (`savesEvents` unknown) or saves it less than `catchUpEvents`; `jump` when the snapshot saves it at least that many. */
export const lagJumpV1=(input:Readonly<{automatic:boolean;nowMs:number;triedMs:number|null;behindEvents:number;savesEvents:number|null;catchUpEvents:number}>):"skip"|"look"|"jump"=>{
 if(!input.automatic||(input.triedMs!==null&&input.nowMs-input.triedMs<P.jumpRetryMilliseconds)||input.behindEvents<input.catchUpEvents)return "skip";
 return input.savesEvents!==null&&input.savesEvents>=input.catchUpEvents?"jump":"look";
};

export const lagJoinerJumpsV1=(cursors:Readonly<Record<string,FleetCursorV1>>,newest:Readonly<Record<string,FleetCursorV1>>,heads:ReadonlyMap<string,FleetHeadV1|undefined>,self:string,catchUpEvents:number):boolean=>snapshotSavesV1(cursors,newest,heads,self,catchUpEvents);

export const lagDirectoryV1=(storeRoot:string):string=>join(storeRoot,...P.directory);
const readRecord=<T>(file:string):T|undefined=>{try{const text=readFileSync(file,"utf8");return text.length>P.maximumRecordBytes?undefined:JSON.parse(text) as T;}catch{return undefined;}};
const numberOf=(name:string,prefix:string):number|undefined=>{const match=new RegExp(`^${prefix}(\\d+)\\.json$`,"u").exec(name);return match===null?undefined:Number(match[1]);};
const writeAtomic=(file:string,text:string):void=>{mkdirSync(dirname(file),{recursive:true});const temporary=`${file}.${process.pid}.tmp`;try{writeFileSync(temporary,text);renameSync(temporary,file);}catch(error){try{rmSync(temporary,{force:true});}catch{}throw error;}};

/** 📖️ Reads the claims, the last beats and the outcomes; an unreadable claim (a file still being written) counts as claimed at its first sight, so it is never overtaken by a guess. */
export function readLagRecordsV1(directory:string,nowMs:number=Date.now()):LagRecordsV1{
 let names:string[]=[];
 try{names=readdirSync(directory).sort();}catch{}
 const claims:LagClaimV1[]=[],beats=new Map<number,number>(),outcomes=new Map<number,LagOutcomeV1>();
 for(const name of names.slice(-P.keepClaims*3)){
  const claim=numberOf(name,P.claimPrefix),beat=numberOf(name,P.beatPrefix),outcome=numberOf(name,P.outcomePrefix);
  if(claim!==undefined){const row=readRecord<LagClaimV1>(join(directory,name));claims.push(row?.version===1&&row.number===claim?row:{version:1,number:claim,origin:"unknown",claimedMs:nowMs,joiners:[]});}
  else if(beat!==undefined){const row=readRecord<{atMs?:number}>(join(directory,name));if(typeof row?.atMs==="number")beats.set(beat,row.atMs);}
  else if(outcome!==undefined){const row=readRecord<LagOutcomeV1>(join(directory,name));if(row?.version===1&&row.number===outcome)outcomes.set(outcome,row);}
 }
 return {claims:claims.slice(-P.keepClaims),beats,outcomes};
}

/** 🥇️ Creates the claim exclusively (a temporary file hard-linked to its final name, so no reader sees a half-written claim); `true` for the one winner of this number, `false` when it exists. */
export function claimLagSnapshotV1(directory:string,claim:LagClaimV1):boolean{
 const file=join(directory,`${P.claimPrefix}${pad(claim.number)}.json`),temporary=`${file}.${process.pid}.${claim.origin.length}.tmp`;
 mkdirSync(directory,{recursive:true});writeFileSync(temporary,JSON.stringify(claim));
 try{linkSync(temporary,file);return true;}
 catch(error){
  if((error as NodeJS.ErrnoException).code==="EEXIST")return false;
  try{writeFileSync(file,JSON.stringify(claim),{flag:"wx"});return true;}catch(second){if((second as NodeJS.ErrnoException).code==="EEXIST")return false;throw second;}
 }finally{try{rmSync(temporary,{force:true});}catch{}}
}

/** 💓️ Renews the sign of life of a claim (only the holder writes it). */
export const beatLagSnapshotV1=(directory:string,number:number,origin:string,atMs:number):void=>writeAtomic(join(directory,`${P.beatPrefix}${pad(number)}.json`),JSON.stringify({version:1,number,origin,atMs}));

/** 🏁️ Ends a claim. */
export const endLagSnapshotV1=(directory:string,outcome:LagOutcomeV1):void=>writeAtomic(join(directory,`${P.outcomePrefix}${pad(outcome.number)}.json`),JSON.stringify(outcome));

/** 🧹️ Removes the records of the claims older than the newest `keepClaims` numbers. */
export function pruneLagRecordsV1(directory:string):number{
 let removed=0;
 try{
  const numbers=[...new Set(readdirSync(directory).flatMap(name=>[numberOf(name,P.claimPrefix),numberOf(name,P.beatPrefix),numberOf(name,P.outcomePrefix)].filter((value):value is number=>value!==undefined)))].sort((left,right)=>left-right);
  const doomed=new Set(numbers.slice(0,Math.max(0,numbers.length-P.keepClaims)));
  for(const name of readdirSync(directory)){const number=numberOf(name,P.claimPrefix)??numberOf(name,P.beatPrefix)??numberOf(name,P.outcomePrefix);if(number!==undefined&&doomed.has(number)){rmSync(join(directory,name),{force:true});removed++;}}
 }catch{}
 return removed;
}

export type LagStatusV1=Readonly<{version:1;origin:string;atMs:number;state:"watching"|"none"|"cooldown"|"ineligible"|"held"|"backoff"|"staggering"|"publishing"|"published"|"failed"|"cancelled";number:number|null;joiners:readonly Pick<LagJoinerV1,"origin"|"behindEvents"|"ratePerMinute"|"minutes"|"verdict">[]}>;

/** 🔌️ The effects of one runner: the store and the origin, the clock, what the host knows of the store (heads, attestations, the newest snapshot, its own state) and the publication itself, which writes the snapshot under the given signal and progress sink and answers the file and the entries (or `undefined` when there is nothing to write). */
export type LagSnapshotPortsV1=Readonly<{
 storeRoot:string;originId:string;now():number;signal?:AbortSignal;policy?:LagSnapshotPolicyV1;
 heads():Promise<ReadonlyMap<string,FleetHeadV1|undefined>>;
 attestations():Promise<Readonly<Record<string,LagAttestationV1>>>;
 newest():Promise<Pick<SnapshotRefV1,"cursors">|undefined>;
 own():Promise<Readonly<{sync:boolean;behindEvents:number;freeBytes:number|null}>>;
 publish(signal:AbortSignal|undefined,progress:(done:number,total:number)=>void):Promise<Readonly<{file:string;entries:number}>|undefined>;
 say(line:string):void;report?(request:Readonly<{cause:string;failures:number}>):unknown;
}>;

/** 🔁️ One runner of a host: every `tick` judges the joiners, decides (a host waits its place from the latest of: when it first saw the need, the end of the back-off after a failure, the end of the cool-down after a published snapshot, the end of the lease of an abandoned claim, so a failed or finished round starts the election afresh and the order, not the race of the ticks, picks the next publisher), and when this host wins the claim publishes the snapshot (beating the claim, forwarding progress, honouring the signal) and ends the claim with its outcome; it writes `lag-snapshot.json` of its origin so the fleet sees what each host thinks. A tick while a publication runs only answers `publishing`. Never throws.
 * @see ./🧬️schema/🔣️.json */
export function createLagSnapshotV1(ports:LagSnapshotPortsV1):Readonly<{tick():Promise<LagStatusV1["state"]>;joiners():readonly LagJoinerV1[]}>{
 const Q=ports.policy??P,samples=new Map<string,LagSampleV1[]>(),said=new Set<string>();
 let busy=false,needSince:number|null=null,last:readonly LagJoinerV1[]=[],lastTickMs=-Infinity;
 const status=(state:LagStatusV1["state"],number:number|null):void=>{
  const row:LagStatusV1={version:1,origin:ports.originId,atMs:ports.now(),state,number,joiners:last.slice(0,64).map(({origin,behindEvents,ratePerMinute,minutes,verdict})=>({origin,behindEvents,ratePerMinute,minutes,verdict}))};
  try{writeAtomic(join(ports.storeRoot,"v1","origins",ports.originId,Q.statusName),JSON.stringify(row));}catch{}
 };
 const once=(key:string,line:string):void=>{if(!said.has(key)){said.add(key);if(said.size>256)said.clear();ports.say(line);}};
 return {
  joiners:()=>last,
  tick:async()=>{
   try{
    if(busy)return "publishing";
    const now=ports.now();
    if(now-lastTickMs<Q.tickMilliseconds)return "watching";
    lastTickMs=now;
    const heads=await ports.heads(),attestations=await ports.attestations(),newest=await ports.newest();
    last=lagJoinersV1({self:ports.originId,nowMs:now,attestations,heads,newest,samples},Q);
    for(const row of last.filter(item=>item.verdict!=="ok")){
     const action=row.verdict==="switch"?fill(Q.texts.actionSwitch.en,{saves:row.newestSavesEvents??0})+" / "+fill(Q.texts.actionSwitch.de,{saves:row.newestSavesEvents??0}):`${Q.texts.actionPublish.en} / ${Q.texts.actionPublish.de}`;
     const values={origin:row.origin,behind:row.behindEvents,minutes:row.minutes===null?"?":Math.round(row.minutes),events:Q.lagEvents,limit:Q.catchUpMinutes,action};
     once(`joiner|${row.origin}|${row.verdict}`,`${fill(Q.texts.joiner.en,{...values,action:action.split(" / ")[0]!})} / ${fill(Q.texts.joiner.de,{...values,action:action.split(" / ")[1]!})}`);
    }
    const hopeless=last.filter(row=>row.verdict==="publish"),needed=hopeless.length>0;
    needSince=needed?needSince??now:null;
    const directory=lagDirectoryV1(ports.storeRoot),view=lagViewV1(readLagRecordsV1(directory,now),now,Q),own=await ports.own();
    const eligible=own.sync&&own.behindEvents<=Q.eligibleBehindEvents&&(own.freeBytes===null||own.freeBytes>=Q.minimumFreeBytes);
    const number=(view.latest?.number??0)+1,gates=[needSince,view.failures.lastMs===null?null:view.failures.lastMs+lagBackoffV1(view.failures.count,Q),view.lastPublishedMs===null?null:view.lastPublishedMs+Q.cooldownMilliseconds,view.latest!==null&&view.latest.outcome===null?view.latest.lastBeatMs+Q.leaseMilliseconds:null].filter((value):value is number=>value!==null);
    const decision=lagDecideV1({nowMs:now,needed,eligible,rank:lagRankV1(number,ports.originId,view.failures.count,Q),readySinceMs:gates.length===0?null:Math.max(...gates),view},Q);
    if(decision.action==="staggering")once(`staggering|${number}`,`${fill(Q.texts.staggering.en,{seconds:Math.ceil(Q.electionWindowMilliseconds/1000)})} / ${fill(Q.texts.staggering.de,{seconds:Math.ceil(Q.electionWindowMilliseconds/1000)})}`);
    if(decision.action==="held")once(`held|${decision.number}`,`${fill(Q.texts.held.en,{origin:view.latest?.origin??"?",number:decision.number??0})} / ${fill(Q.texts.held.de,{origin:view.latest?.origin??"?",number:decision.number??0})}`);
    if(decision.action!=="claim"){const state=decision.action==="none"?(last.length>0?"watching":"none"):decision.action;status(state,decision.number??null);return state;}
    const claimed=claimLagSnapshotV1(directory,{version:1,number:decision.number!,origin:ports.originId,claimedMs:now,joiners:hopeless.map(row=>row.origin).slice(0,64)});
    if(!claimed){status("held",decision.number!);return "held";}
    busy=true;status("publishing",decision.number!);
    const origins=hopeless.map(row=>row.origin).join(", "),values={origins,number:decision.number!};
    ports.say(`${fill(Q.texts.claimed.en,values)} / ${fill(Q.texts.claimed.de,values)}`);
    void (async()=>{
     const startedMs=ports.now(),beat=setInterval(()=>{try{beatLagSnapshotV1(directory,decision.number!,ports.originId,ports.now());}catch{}},Q.beatMilliseconds);beat.unref?.();
     let outcome:LagOutcomeV1;
     try{
      beatLagSnapshotV1(directory,decision.number!,ports.originId,ports.now());
      const made=await ports.publish(ports.signal,(done,total)=>{const line={done,total};once(`progress|${decision.number}|${Math.floor(done/Math.max(1,total)*10)}`,`${fill(Q.texts.progress.en,line)} / ${fill(Q.texts.progress.de,line)}`);});
      outcome=made===undefined?{version:1,number:decision.number!,origin:ports.originId,state:"failed",atMs:ports.now(),startedMs,cause:"nothing to write",file:null,entries:0}:{version:1,number:decision.number!,origin:ports.originId,state:"published",atMs:ports.now(),startedMs,cause:"",file:made.file,entries:made.entries};
      if(ports.signal?.aborted===true)outcome={...outcome,state:"cancelled"};
     }catch(error){
      const cancelled=ports.signal?.aborted===true;
      outcome={version:1,number:decision.number!,origin:ports.originId,state:cancelled?"cancelled":"failed",atMs:ports.now(),startedMs,cause:String((error as Error)?.message??error).slice(0,300),file:null,entries:0};
     }finally{clearInterval(beat);}
     try{endLagSnapshotV1(directory,outcome);pruneLagRecordsV1(directory);}catch{}
     if(outcome.state==="published")ports.say(`${fill(Q.texts.published.en,{file:outcome.file??"",entries:outcome.entries})} / ${fill(Q.texts.published.de,{file:outcome.file??"",entries:outcome.entries})}`);
     else if(outcome.state==="cancelled")ports.say(`${Q.texts.cancelled.en} / ${Q.texts.cancelled.de}`);
     else{
      const failures=view.failures.count+1,seconds=Math.round(lagBackoffV1(failures,Q)/1000);
      ports.say(`${fill(Q.texts.failed.en,{cause:outcome.cause,seconds})} / ${fill(Q.texts.failed.de,{cause:outcome.cause,seconds})}`);
      if(failures>=Q.maximumAttempts)try{const result=ports.report?.({cause:outcome.cause,failures});if(result instanceof Promise)result.catch(()=>{});}catch{}
     }
     status(outcome.state,decision.number!);busy=false;
    })();
    return "publishing";
   }catch{return "watching";}
  },
 };
}
