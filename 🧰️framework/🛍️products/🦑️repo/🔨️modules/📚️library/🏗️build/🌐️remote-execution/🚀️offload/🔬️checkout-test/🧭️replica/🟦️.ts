import {setTimeout as delay} from "node:timers/promises";
import {runBoundedOffloadPhaseV1} from "../../🔌️client/⏱️phase/🟦️.ts";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {storeGateV1} from "../../../../../../../../../🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts";
import {resolve} from "node:path";
import {headJudgementV1,unprovenHeadsV1,type HeadJudgementMemoryV1} from "./⚖️judgement/🟦️.ts";
import {listOriginsV1} from "../../../../../../🤝️shared-worktree/📒️journal/🟦️.ts";
import {fleetManifestDivergedOriginsV1,freshSecondsV1,headAuthorityV1,readAttestationV1} from "../../../../../../🤝️shared-worktree/🩺️attest/🟦️.ts";
import {readNativeReplicaCutV1,readReplicaCutV1} from "../../../../../../🤝️shared-worktree/🔁️replica/✂️live-cut/🟦️.ts";
import {readFleetMachineV1} from "../../../../🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {collectReadyWorkersV1,hasStoredWorkersAsyncV1,readNamedReadyWorkerV1,type ReadyWorkerRowV1} from "../../../🛰️sidecar/🚦️ready/🩺️workers/🟦️.ts";
import observation from "./🧬️schema/🔣️.json" with {type:"json"};
import {READY_CENSUS_POLICY_V1,readReadyCensusV1,readyCensusV1} from "./🗃️census/🟦️.ts";
import type {CheckoutWaitFactsV1} from "./🕰️wait/🟦️.ts";
import {checkoutPeerLagV1,orderPeersByLagV1,type PeerReplicaV1} from "./🪜️lag/🟦️.ts";
import {checkoutPeerEligibilityV1,checkoutPeerTakesV1,checkoutPeerWhyV1,peerPollsFromMachinesV1,type PeerExpectationV1,type PeerPollV1,type PeerWhyRowV1} from "./🪪️eligibility/🟦️.ts";
import {CHECKOUT_TEST_POLICY_V1,checkoutReadyPlatformV1,checkoutTestBehindDetailV1,checkoutTestCoversV1,type CheckoutTestCutV1,type CheckoutExecutionPlatformV1} from "../📐️policy/🟦️.ts";
import {readySilencePolicyV1} from "../../../🛰️sidecar/🚦️ready/💔️silence/🟦️.ts";
import {readyCapabilityAdmittedV1} from "../../../🛰️sidecar/🚦️ready/🩹️degraded/🟦️.ts";

/** 🧭️ What this machine knows about its own place in the fleet: who it is, which replica cut it has applied (`undefined` while it has published none), whether it is Ready, the digest of a checkout file (`undefined` when it has none) and the other machines of its platform that are Ready now (`peers`, in the order to try them; absent where the fleet is not asked, then the scheduler picks). The one seam of the checkout test offload that touches the replica and the readiness records, so tests replace it. */
type ReplicaReadinessV1=Readonly<{ready:boolean;detail:string}>;
type ObservationSourceV1=keyof typeof observation.messages.en.sources;
type ObservationReadV1=<T>(source:ObservationSourceV1,work:()=>Promise<T>)=>Promise<T>;

export type CheckoutTestReplicaV1=Readonly<{origin:string;cut(signal?:AbortSignal):Promise<CheckoutTestCutV1|undefined>;ready(signal?:AbortSignal):Promise<ReplicaReadinessV1>;roster?(signal?:AbortSignal):Promise<readonly string[]>;namedSetup?(identity:Readonly<{origin:string;capability:string;platform?:CheckoutExecutionPlatformV1}>,signal:AbortSignal):Promise<ReplicaReadinessV1>;digest(file:string):string|undefined;peers?(platform?:CheckoutExecutionPlatformV1,signal?:AbortSignal,origin?:string,capability?:string):Promise<readonly string[]>;refused?(platform?:CheckoutExecutionPlatformV1,signal?:AbortSignal,origin?:string,capability?:string):Promise<Readonly<{en:string;de:string}>>}>;

/** 📡️ Reads the live polls of the workers at the scheduler (by origin) and what this machine itself runs: the sealed code digest and the platform key of its own poll. `undefined` when the scheduler does not answer; a worker is then eligible by a fresh readiness record only. */
export type CheckoutPollReadV1=(signal:AbortSignal,origin:string)=>Promise<Readonly<{own:PeerExpectationV1;polls:ReadonlyMap<string,PeerPollV1>}>|undefined>;

/** 📡️ The poll reader of the scheduler load table of this fleet (one second at most; the table rows of the machines name their last poll, platform key and sealed code digest). */
export function checkoutPollReadV1(root:string,environment:Readonly<Record<string,string|undefined>>,observe?:(table:NonNullable<Awaited<ReturnType<typeof import("../../../🚢️status/🟦️.ts").readRemoteExecutionFleetLoadV1>>>["table"],started:number)=>void):CheckoutPollReadV1{
 return async(signal,origin)=>{
  const started=performance.now();
  const {readRemoteExecutionFleetLoadV1}=await import("../../../🚢️status/🟦️.ts"),table=(await readRemoteExecutionFleetLoadV1({root,environment,signal,timeoutMilliseconds:1000}))?.table;
  signal.throwIfAborted();
  if(table===undefined)return undefined;
  observe?.(table,started);
  return peerPollsFromMachinesV1(table.machines,origin);
 };
}

/** 🗣️ Keeps both localized readiness diagnostics through placement and display. */
export class CheckoutReplicaObservationErrorV1 extends Error{
 readonly en: string;
 readonly de: string;
 constructor(en:string,de:string){super(en+" / "+de); this.en=en;this.de=de;}
}

/** 🧭️ The bilingual error of a fleet observation that cannot finish: it names the missing part (all worker records or those of one origin), the source that did not answer (the fleet store or the launcher-bound reader, with its path) and the cause (the source holds no worker record, or the reader ended without a complete answer).
 * @see ./🧬️schema/🔣️.json */
export function checkoutReplicaIncompleteV1(input:Readonly<{part:"part.fleet"|"part.worker";source:"source.store"|"source.reader";cause:"cause.empty"|"cause.unanswered";origin?:string;path:string}>):Error{
 const say=(language:"en"|"de"):string=>{
  const text=observation.messages[language];
  const values={origin:input.origin??"",path:input.path};
  const fill=(template:string)=>template.replace(/\{(origin|path)\}/gu,(_,key:keyof typeof values)=>values[key]);
  const fields={part:fill(text[input.part]),source:fill(text[input.source]),cause:text[input.cause]};
  return text.incomplete.replace(/\{(part|source|cause)\}/gu,(_,key:keyof typeof fields)=>fields[key]);
 };
 return new CheckoutReplicaObservationErrorV1(say("en"),say("de"));
}

/** 🔏️ The SHA-256 of one file of a checkout, `undefined` when it cannot be read. */
export function checkoutTestFileDigestV1(root:string,file:string):string|undefined{
 try{return createHash("sha256").update(readFileSync(resolve(root,...file.split("/")))).digest("hex");}catch{return undefined;}
}

/** 🏠️ The replica view of this machine: its origin and store from `.cache/f/machine.json`, its applied cut from its own attestation (the cut every other machine compares), its readiness from its own record of the worker ready stages. The records are read from the fleet store itself; `reader` names a launcher-bound native reader and is the only other source. `undefined` when the machine is no member of a fleet. */
export function fleetCheckoutReplicaV1(root:string,now:()=>number=Date.now,reader?:string,pollRead?:CheckoutPollReadV1,attested?:(origin:string,signal:AbortSignal)=>Promise<PeerReplicaV1|undefined>):CheckoutTestReplicaV1|undefined{
 const machine=readFleetMachineV1(root);
 if(machine===undefined||machine.storeRoot===undefined)return undefined;
 const store=machine.storeRoot,origin=machine.originId;
 const workerSource=reader===undefined?"records":"reader";
 const ownCut=(caller?:AbortSignal)=>{const signal=caller??new AbortController().signal;signal.throwIfAborted();return reader===undefined?Promise.resolve(readReplicaCutV1(root,now())):readNativeReplicaCutV1(reader,root,now(),signal,now);};
 const attestedOf=attested??(async(origin:string,signal:AbortSignal):Promise<PeerReplicaV1|undefined>=>{const row=await readAttestationV1(store,origin,signal);return row===undefined?undefined:{cursors:row.cursors,wallMs:row.wallMs};});
 const responsiveFor=(milliseconds:number)=>({stepMilliseconds:observation.responsive.stepMilliseconds,wallMilliseconds:milliseconds*observation.responsive.wallFactor});
 const observe=async<T>(run:(signal:AbortSignal,read:ObservationReadV1)=>Promise<T>,caller?:AbortSignal,milliseconds:number=CHECKOUT_TEST_POLICY_V1.wait.replicaMilliseconds,recorded?:boolean):Promise<T>=>{
  const cancelled=caller??new AbortController().signal;
  const pending=new Set<ObservationSourceV1>();
  let last:ObservationSourceV1="store",unfinished:ObservationSourceV1[]=[];
  const read:ObservationReadV1=async(source,work)=>{
   pending.add(source);last=source;
   try{return await work();}finally{pending.delete(source);}
  };
  const phase=await runBoundedOffloadPhaseV1(async signal=>{
   signal.throwIfAborted();
   signal.addEventListener("abort",()=>{unfinished=[...pending];},{once:true});
   await read("store",async()=>{
    await storeGateV1.settle(store);
    signal.throwIfAborted();
    const skipped=storeGateV1.skip(store);
    if(skipped!==undefined&&!(recorded===true&&skipped.access==="slow"))throw Error(`${skipped.en} / ${skipped.de}`);
   });
   return run(signal,read);
  },{cancelled,milliseconds,responsive:responsiveFor(milliseconds)});
  cancelled.throwIfAborted();
  if(phase.kind==="done")return phase.value;
  const say=(language:"en"|"de")=>{
   const text=observation.messages[language];
   const sources=(unfinished.length?unfinished:[last]).map(source=>text.sources[source].replace("{path}",()=>source==="reader"?(reader??store):store)).join(", ");
   return text.deadline.replace("{milliseconds}",String(milliseconds)).replace("{sources}",()=>sources);
  };
  throw new CheckoutReplicaObservationErrorV1(say("en"),say("de"));
 };
 const readWorkers=async(signal:AbortSignal,selected?:string,requireSidecarBeat?:true)=>{
  const part=selected===undefined?"part.fleet":"part.worker",source=reader===undefined?"source.store":"source.reader";
  const incomplete=(cause:"cause.empty"|"cause.unanswered")=>checkoutReplicaIncompleteV1({part,source,cause,origin:selected,path:reader??store});
  if(reader!==undefined && selected!==undefined){
   const row=await readNamedReadyWorkerV1({store,nowMs:now(),executable:reader,origin:selected,signal});
   if(row===undefined)throw incomplete("cause.unanswered");
   return [row];
  }
  const stop=new AbortController();
  let snapshot:readonly ReadyWorkerRowV1[]|undefined;
  await collectReadyWorkersV1({store,nowMs:now(),...selected===undefined?{origin}:{onlyOrigin:selected},...reader===undefined?{}:{executable:reader},...requireSidecarBeat===true?{requireSidecarBeat}: {},signal:AbortSignal.any([signal,stop.signal]),
   publish:()=>{},ready:(rows,complete)=>{if(complete)snapshot=rows;stop.abort();}});
  signal.throwIfAborted();
  if(snapshot===undefined)throw incomplete("cause.unanswered");
  if(snapshot.length===0){
   if(selected!==undefined&&reader===undefined&&await hasStoredWorkersAsyncV1(store,signal))return [];
   throw incomplete("cause.empty");
  }
  return selected===undefined?snapshot:snapshot.filter(row=>row.origin===selected);
 };
 const censusFile=()=>resolve(root,".cache","f","ready-census.json");
 const recorded=(selected?:string):boolean=>selected===undefined&&readReadyCensusV1(censusFile(),store,now())!==undefined;
 const censusLimit=(selected?:string):number|undefined=>selected===undefined&&!recorded()?READY_CENSUS_POLICY_V1.coldMilliseconds:undefined;
 const storedWorkers=async(signal:AbortSignal):Promise<readonly ReadyWorkerRowV1[]>=>await collectReadyWorkersV1({store,nowMs:now(),origin,signal,publish:()=>{}})??[];
 const liveWorkers=async(signal:AbortSignal,selected?:string,requireSidecarBeat?:true):ReturnType<typeof readWorkers>=>{
  for(let attempt=1;;attempt++){
   const started=performance.now();
   try{return await readWorkers(signal,selected,requireSidecarBeat);}
   catch(error){
    signal.throwIfAborted();
    if(!(error instanceof CheckoutReplicaObservationErrorV1))throw error;
    if(selected===undefined&&reader!==undefined&&performance.now()-started>=READY_CENSUS_POLICY_V1.slowReaderMilliseconds){
     const rows=await storedWorkers(signal);
     signal.throwIfAborted();
     if(rows.length>0)return rows;
    }
    if(attempt>=observation.retry.attempts)throw error;
    await delay(observation.retry.pauseMilliseconds,undefined,{signal});
   }
  }
 };
 const workers=(signal:AbortSignal,selected?:string,requireSidecarBeat?:true):ReturnType<typeof readWorkers>=>selected===undefined?readyCensusV1<ReadyWorkerRowV1>({file:censusFile(),store,now,live:()=>liveWorkers(signal),refresh:storedWorkers}):liveWorkers(signal,selected,requireSidecarBeat);
const judged:HeadJudgementMemoryV1={};
/** 🧭️ The origins the fleet report judges `diverged` in their head content (`manifestHeads`: another head than the authority at equal cursors, or stale puts held back): they claim `sync` but must not take remote work. A report that is not read within `divergence.milliseconds` costs only the machines whose own record does not prove their heads; the last complete judgement is shared by all processes of this checkout (`⚖️judgement`). Without any of them the observation fails, since a machine that may hold another tree never takes a gate.
 * @see ./⚖️judgement/🟦️.ts */
const headDiverged=async(signal:AbortSignal):Promise<ReadonlySet<string>>=>{
  const{milliseconds,freshMilliseconds,staleMilliseconds}=observation.divergence;
  const bounded=async<T>(work:(signal:AbortSignal)=>Promise<T>):Promise<T|undefined>=>{const phase=await runBoundedOffloadPhaseV1(work,{cancelled:signal,milliseconds,responsive:responsiveFor(milliseconds)});return phase.kind==="done"?phase.value:undefined;};
  const origins=await headJudgementV1({memory:judged,file:resolve(root,".cache","f","ready-divergence.json"),store,now,freshMilliseconds,staleMilliseconds,
   full:()=>bounded(active=>fleetManifestDivergedOriginsV1(store,now(),active)),
   unproven:()=>bounded(async active=>unprovenHeadsV1(new Map(await Promise.all((await listOriginsV1(store)).map(async name=>[name,await readAttestationV1(store,name,active)] as const))),headAuthorityV1.origins,now(),freshSecondsV1*1000))});
  signal.throwIfAborted();
  if(origins!==undefined)return origins;
  const say=(language:"en"|"de")=>observation.messages[language].unjudged.replace("{path}",()=>store).replace("{milliseconds}",String(milliseconds));
  throw new CheckoutReplicaObservationErrorV1(say("en"),say("de"));
};
const inspect=(platform:CheckoutExecutionPlatformV1|undefined,caller:AbortSignal|undefined,selected:string|undefined,capability?:string)=>observe(async (signal,read)=>{
  const controller=new AbortController(),active=AbortSignal.any([signal,controller.signal]);
  const [own,listed,live,diverged]=await Promise.all([
   platform===undefined?read("attestation",async()=>(await readAttestationV1(store,origin,active))?.platform):undefined,
   read(workerSource,()=>workers(active,selected)),
   pollRead===undefined?undefined:read("scheduler",()=>pollRead(active,origin).catch(()=>undefined)),
   read("divergence",()=>headDiverged(active)),
  ]).finally(()=>controller.abort());
  signal.throwIfAborted();
  const eligible:ReadyWorkerRowV1[]=[],refused:ReadyWorkerRowV1[]=[];
  for(const row of listed.filter(item=>item.origin!==origin&&(platform===undefined?(own===undefined||item.platform===null||item.platform===own):checkoutReadyPlatformV1(platform,item.platform))))(checkoutPeerEligibilityV1({origin:row.origin,record:{liveness:row.liveness,platform:row.platform,refusal:row.refusal?.code??null},...live?.polls.get(row.origin)===undefined?{}:{poll:live.polls.get(row.origin)!}},live?.own??{code:null,platform:null}).eligible&&!diverged.has(row.origin)&&checkoutPeerTakesV1(row.serving,capability)&&(capability===undefined||readyCapabilityAdmittedV1(row.degraded?.capabilitiesWithheld,capability))?eligible:refused).push(diverged.has(row.origin)?{...row,fault:"replica-diverged"} as ReadyWorkerRowV1:checkoutPeerTakesV1(row.serving,capability)?row:{...row,fault:"not-serving"} as ReadyWorkerRowV1);
  return{eligible,refused};
 },caller,censusLimit(selected),recorded(selected));
 return Object.freeze({
  origin,
  async cut(caller?:AbortSignal){
   const signal=caller??new AbortController().signal;
   signal.throwIfAborted();
   return ownCut(signal);
  },
  async ready(caller?:AbortSignal){
   try{
    const rows=await observe((signal,read)=>read(workerSource,()=>workers(signal,origin)),caller),row=rows.find(item=>item.origin===origin);
    return row===undefined?{ready:false,detail:"no readiness record"}:{ready:row.liveness==="ready",detail:row.liveness};
   }catch(error){caller?.throwIfAborted();return{ready:false,detail:String(error instanceof Error?error.message:error)};}
  },
   async namedSetup(identity,caller){
    try{
     return await observe(async (signal,read)=>{
      const row=(await read(workerSource,()=>workers(signal,identity.origin,true))).find(item=>item.origin===identity.origin);
      const updated=row?.recordUpdatedMs,observed=now();
      if(row===undefined||updated===undefined||updated>observed||observed-updated>=readySilencePolicyV1.offlineMilliseconds)return{ready:false,detail:"setup record is missing or stale / Einrichtungsstand fehlt oder ist veraltet"};
      if(row.recorded!=="ready"||row.refusal?.code==="status-invalid"||!checkoutPeerEligibilityV1({origin:row.origin,record:{liveness:row.liveness,platform:row.platform,refusal:row.refusal?.code??null}},{code:null,platform:null}).eligible)return{ready:false,detail:row.refusal?.code??row.liveness};
      if(identity.platform!==undefined&&!checkoutReadyPlatformV1(identity.platform,row.platform))return{ready:false,detail:"setup platform differs / Einrichtungsplattform weicht ab"};
      if(!readyCapabilityAdmittedV1(row.degraded?.capabilitiesWithheld,identity.capability))return{ready:false,detail:identity.capability};
      if(!checkoutPeerTakesV1(row.serving,identity.capability))return{ready:false,detail:row.serving!.en+" / "+row.serving!.de};
      return{ready:true,detail:"ready"};
     },caller);
    }catch(error){caller.throwIfAborted();return{ready:false,detail:String(error instanceof Error?error.message:error)};}
   },
   digest:file=>checkoutTestFileDigestV1(root,file),
  async roster(caller?:AbortSignal){return(await observe((signal,read)=>read(workerSource,()=>workers(signal)),caller,censusLimit(),recorded())).map(row=>row.origin).filter(name=>name!==origin);},
  async peers(platform?:CheckoutExecutionPlatformV1,caller?:AbortSignal,selected?:string,capability?:string){
   const rows=(await inspect(platform,caller,selected,capability)).eligible.map(row=>row.origin);
   for(let at=rows.length-1;at>0;at--){const other=Math.floor(Math.random()*(at+1));[rows[at],rows[other]]=[rows[other]!,rows[at]!];}
   if(rows.length<2)return rows;
   const need=await ownCut(caller).catch(error=>{caller?.throwIfAborted();return undefined;});
   if(need===undefined)return rows;
   const lag=await observe((signal,read)=>Promise.all(rows.map(async origin=>[origin,checkoutPeerLagV1(origin,need,await read("attestation",()=>attestedOf(origin,signal)).catch(()=>undefined),now())] as const)),caller).then(pairs=>new Map(pairs)).catch(error=>{caller?.throwIfAborted();return undefined;});
   return lag===undefined?rows:orderPeersByLagV1(rows.map(origin=>({origin})),lag).map(row=>row.origin);
  },
  async refused(platform?:CheckoutExecutionPlatformV1,caller?:AbortSignal,selected?:string,capability?:string){
   const rows=(await inspect(platform,caller,selected,capability)).refused.map((row):PeerWhyRowV1=>({origin:row.origin,liveness:row.liveness==="absent"?null:row.liveness,stage:row.stage,stageIndex:row.stageIndex,stageCount:row.stageCount,fault:row.fault,lastFault:row.lastFault,...row.degraded!==undefined&&row.degraded!==null&&capability!==undefined&&!readyCapabilityAdmittedV1(row.degraded.capabilitiesWithheld,capability)?{withheld:row.degraded.capabilitiesWithheld}:{}}));
   return{en:checkoutPeerWhyV1(rows,"en"),de:checkoutPeerWhyV1(rows,"de")};
  },
 });
}

/** ⏳️ Waits until this replica holds the revision of a request: its cut covers the requester's cut and its copy of the file has the requester's digest (with `bases`, every listed file has its digest, `undefined` meaning absent, instead of the one file). Polls every `pollMilliseconds` for at most `waitMilliseconds` (an outstanding observation ends with the wait); a zero wait observes exactly once, bounded by one poll interval; a replica that stays behind is not served, never guessed. The answer names what is missing in English and German-neutral terms (origins, file). */
export async function awaitCheckoutRevisionV1(input:Readonly<{replica:CheckoutTestReplicaV1;need:CheckoutTestCutV1;file:string;fileSha256:string;bases?:readonly Readonly<{file:string;sha256:string|undefined}>[];waitMilliseconds?:number;pollMilliseconds?:number;now?:()=>number;sleep?:(milliseconds:number,signal?:AbortSignal)=>Promise<void>;signal?:AbortSignal;onWait?:(facts:CheckoutWaitFactsV1)=>void}>):Promise<Readonly<{held:true}>|Readonly<{held:false;reason:"behind"|"file";detail:string}>>{
 const wait=input.waitMilliseconds??CHECKOUT_TEST_POLICY_V1.wait.replicaMilliseconds,poll=input.pollMilliseconds??CHECKOUT_TEST_POLICY_V1.wait.pollMilliseconds,now=input.now??Date.now,sleep=input.sleep??((milliseconds:number,signal?:AbortSignal)=>delay(milliseconds,undefined,{signal})),until=now()+wait;
 let last:Readonly<{held:false;reason:"behind"|"file";detail:string}>={held:false,reason:"behind",detail:checkoutTestBehindDetailV1(input.need,undefined)};
 const cancelled=input.signal??new AbortController().signal;
 const phase=await runBoundedOffloadPhaseV1(async signal=>{
  for(;;){
   signal.throwIfAborted();
   const have=await input.replica.cut(signal);
   signal.throwIfAborted();
   const covers=have===undefined?undefined:checkoutTestCoversV1(input.need,have);
   if(covers?.covered===true){
    const differing=input.bases!==undefined?input.bases.filter(row=>input.replica.digest(row.file)!==row.sha256).map(row=>row.file):input.replica.digest(input.file)===input.fileSha256?[]:[input.file];
    if(differing.length===0)return{held:true} as const;
    last={held:false,reason:"file",detail:differing.slice(0,6).join(", ")};
   }else last={held:false,reason:"behind",detail:checkoutTestBehindDetailV1(input.need,have,covers?.behind)};
   if(wait===0||now()+poll>until)return last;
   input.onWait?.({waitedMilliseconds:wait-(until-now()),leftMilliseconds:until-now(),detail:last.detail});
   await sleep(poll,signal);
  }
 },{cancelled,milliseconds:wait===0?Math.max(CHECKOUT_TEST_POLICY_V1.wait.passMilliseconds,poll):wait===0?Math.max(1,poll):wait});
 cancelled.throwIfAborted();
 return phase.kind==="done"?phase.value:last;
}
