import{declareHostCapacityNeedV1,hostCapacityDirectoryV1,readLiveHostCapacityReservationV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import{hostEstimateLineageV1,hostOutgrownFixedMegabytesV1,readHostEstimateStoreV1,recordHostOutcomeV1,updateHostEstimateStoreV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import{hostProfileV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🪞️profile/🟦️.ts";
import{sealedPolicyV1}from"../../🟦️.ts";
import{backgroundPromotionV1}from"../../🚦️trampoline/🌡️background/🟦️.ts";
import{ownTreeMegabytesV1,publicationLimitGuardV1,publicationRestingTextV1,publicationRetryV1,publicationStoppedV1,readPublicationStopsV1,writePublicationStopsV1}from"./🧯️limit/🟦️.ts";
import{publicationCurrentStopsV1,publicationDeferralV1,publicationRungV1,publicationSizeV1,publicationWatchV1,type PublicationRulesV1,type PublicationSizeV1}from"./📐️size/🟦️.ts";
import{reserveRootCommandCapacityV1,upgradeBuildCapacityV1}from"../../../🌡️host-capacity/🟦️.ts";
import{BUILD_HOST_CAPACITY_POLICY_V1,createCapacityControlV1,refuseCapacityV1}from"../../../🌡️host-capacity/🎛️control/🟦️.ts";
import type{HostScheduleV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📋️contract/🟦️.ts";

type Environment=Readonly<Record<string,string|undefined>>;
/** 🪜️ The mode a publication runs in: with the memory of its size (`full`) or with the smaller size it degraded to (`segmented`: one entry at a time, the read generation of each released before the next). */
export type PublicationModeV1="full"|"segmented";
/** 🔔️ What `work` calls when a promotion is due; it answers the mode once the memory is held. */
export type PublicationDueV1=(()=>Promise<void>)&Readonly<{mode:()=>PublicationModeV1;idle:(wait:()=>Promise<void>)=>Promise<void>}>;
/** 🧩️ What a caller may know of `due`: the call itself, and the mode when its capacity wrapper answers one. */
export type PublicationDueLikeV1=(()=>Promise<void>)&Partial<Readonly<{mode:()=>PublicationModeV1;idle:(wait:()=>Promise<void>)=>Promise<void>}>>;
/** 🧩️ Whether the publication behind `due` runs segmented; a `due` of a caller that knows no modes never does. */
export const publicationSegmentedV1=(due:PublicationDueLikeV1|undefined):boolean=>due?.mode?.()==="segmented";
type ClockV1=Pick<HostScheduleV1,"now"|"after">;
const wallClockV1:ClockV1=Object.freeze({now:()=>Date.now(),after:(run:()=>void,milliseconds:number)=>{const timer=setTimeout(run,milliseconds);return()=>clearTimeout(timer);}});
type Ports=Readonly<{schedule?:ClockV1;background?:boolean;asked?:boolean;held?:()=>Promise<number>;every?:(run:()=>void)=>()=>void;rules?:PublicationRulesV1;phased?:boolean;progressiveGrowth?:boolean;check?:(directory:string,megabytes:number,ceilingMegabytes:number)=>number;read?:typeof readLiveHostCapacityReservationV1;reserve?:typeof reserveRootCommandCapacityV1;declare?:typeof declareHostCapacityNeedV1;upgrade?:typeof upgradeBuildCapacityV1;size?:(directory:string,environment:Environment,megabytes:number)=>PublicationSizeV1;guard?:(environment:Environment,signal:AbortSignal,directory:string,learn?:(peakMegabytes:number,outgrown:boolean)=>void)=>Promise<Readonly<{signal:AbortSignal;close:()=>void}>|undefined>}>;

const PUBLICATION_LINEAGE_V1=hostEstimateLineageV1("command","tooling-publication"),CHECK_LINEAGE_V1=hostEstimateLineageV1("command","tooling-check"),STOPPED_LINEAGE_V1=hostEstimateLineageV1("command","tooling-publication-stopped"),SEGMENTED_LINEAGE_V1=hostEstimateLineageV1("command","tooling-publication-segmented");

/** 🎓️ Sizes the publication of this machine from what its earlier publications held: the learned peak plus a bounded margin, capped by a fraction of its physical memory (`publicationSizeV1`); the peaks of the full runs the memory guard stopped are a separate class, so a stop teaches a lower bound and never compounds the next reservation, and only as long as it is current (`publicationCurrentStopsV1`); the peaks of sectional runs, stopped or not, are another, which right-sizes a section from what one entry really held.
 * @see ./📐️size/🟦️.ts */
export function sizedPublicationV1(directory:string,environment:Environment,megabytes:number):PublicationSizeV1{
 const policy=BUILD_HOST_CAPACITY_POLICY_V1,store=readHostEstimateStoreV1(directory),samples=(lineage:readonly string[])=>store.classes[lineage[lineage.length-1]!]?.samples??[],peaks=(lineage:readonly string[])=>samples(lineage).flatMap(sample=>sample.peakMegabytes===undefined?[]:[sample.peakMegabytes]);
 const succeeded=[...samples(PUBLICATION_LINEAGE_V1),...samples(SEGMENTED_LINEAGE_V1)].map(sample=>sample.atMs),stopped=publicationCurrentStopsV1(samples(STOPPED_LINEAGE_V1),{nowMs:Date.now(),...succeeded.length===0?{}:{succeededAtMs:Math.max(...succeeded)}});
 return publicationSizeV1({totalMegabytes:hostProfileV1(environment as NodeJS.ProcessEnv).totalMegabytes,flatMegabytes:megabytes,ceilingMegabytes:policy.estimates.fallbackCeilingMegabytes,completed:peaks(PUBLICATION_LINEAGE_V1),stopped,segmented:peaks(SEGMENTED_LINEAGE_V1)});
}

/** 🔎️ Sizes the reservation of the freshness check from what earlier checks that promoted nothing held: the stored peak plus the class margin when it exceeds the flat check size, bounded by the publication size and by the quiet maximum of the policy, so a check never reserves what a promotion needs.
 * @see ./🧪️tests/🟦️.ts */
export function taughtCheckMegabytesV1(directory:string,megabytes:number,ceilingMegabytes:number):number{
 const policy=BUILD_HOST_CAPACITY_POLICY_V1;
 return hostOutgrownFixedMegabytesV1(policy,readHostEstimateStoreV1(directory),CHECK_LINEAGE_V1,megabytes,Math.min(ceilingMegabytes,policy.estimates.quietMaximumMegabytes));
}

/** 📒️ Stores the peak one run held under the class it belongs to: the publication class when a full publication completed, the stopped class when the memory guard had to end the run (a lower bound), the segmented class when a segmented run completed or was stopped, the check class when it found nothing to promote. */
function recordPeakV1(directory:string,peak:number,kind:"publication"|"stopped"|"segmented"|"check",started:number):void{
 const at=Date.now(),policy=BUILD_HOST_CAPACITY_POLICY_V1,verify=sealedPolicyV1.promotion.verify;
 void updateHostEstimateStoreV1(directory,policy,store=>recordHostOutcomeV1(policy,store,kind==="publication"?PUBLICATION_LINEAGE_V1:kind==="stopped"?STOPPED_LINEAGE_V1:kind==="segmented"?SEGMENTED_LINEAGE_V1:CHECK_LINEAGE_V1,{operation:"command",jobs:1,peakMegabytes:peak,defaultMegabytes:kind==="check"?verify.checkMegabytes:verify.publicationMegabytes,activeMilliseconds:Math.max(1,at-started),peakAtMilliseconds:Math.max(1,at-started),endedAtMs:at,keepPeak:true}),{now:Date.now});
}

async function freshPromotionGuardV1(environment:Environment,signal:AbortSignal,directory:string,learn:(peakMegabytes:number,outgrown:boolean)=>void){
 if(process.platform!=="darwin")return;
 const [{systemDarwinFootprintPortV1},{readLiveHostGrantV1},{readHostWardenStateV1},{promotionMemoryGuardV1}]=await Promise.all([import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🍏️native-footprint/🟦️.ts"),import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts"),import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"),import("./🛡️memory.ts")]);
 const port=systemDarwinFootprintPortV1(),id=environment.SEMIO_HOST_CAPACITY_GRANT;if(!port||!id)return;
 return promotionMemoryGuardV1(signal,{id,pid:process.pid,grant:()=>readLiveHostGrantV1(environment,id,BUILD_HOST_CAPACITY_POLICY_V1),footprint:()=>port.footprint(process.pid),warden:()=>readHostWardenStateV1(directory),now:Date.now,every:run=>{const timer=setInterval(run,2000);timer.unref();return()=>clearInterval(timer);},learn:learn});
}

/** 📣️ The sentence of a publication that gave up waiting for its memory, in both languages; a parent recognises it by `deferredPattern`.
 * @see ../../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🍽️serves/🧬️schema/🔣️.json */
export const publicationDeferredTextV1=(megabytes:number,seconds:number):string=>`The tooling publication did not get ${megabytes} MB in ${seconds} s and is deferred. / Die Veröffentlichung der Werkzeuge hat in ${seconds} s keine ${megabytes} MB erhalten und wird zurückgestellt.`;

/** 📣️ The typed refusal of a publication whose memory did not come: it says so in the sentence the checkout worker recognises, with the size asked and the seconds waited, followed by `detail`. */
export const publicationDeferredV1=(megabytes:number,seconds:number,detail:string=""):RangeError=>Object.assign(new RangeError(publicationDeferredTextV1(megabytes,seconds)+detail),{code:"SEMIO_PUBLICATION_DEFERRED"});

/** 🪜️ The rungs a publication of this size asks for, largest first: its size (in sections when the machine never completed a full one) and, when it is smaller, one section.
 * @see ./📐️size/🟦️.ts */
export const publicationRungsV1=(size:PublicationSizeV1):readonly(readonly[megabytes:number,mode:PublicationModeV1])[]=>{const first:readonly[number,PublicationModeV1]=[size.megabytes,size.sections===true?"segmented":"full"];return size.segmentMegabytes<size.megabytes?[first,[size.segmentMegabytes,"segmented"]]:[first];};

/** 🪜️ Asks for the memory of a publication rung by rung instead of waiting for ever: the full size until `degradeAfterMilliseconds`, then the smaller segmented size, then the typed refusal `SEMIO_PUBLICATION_DEFERRED` after `deferAfterMilliseconds` (the start then runs on the snapshot it has; a command that needs the new code stops with the refusal and the background promoter asks again). `attempt` withdraws its own wait when its signal aborts. A size that has no smaller one asks once until the deferral. The deferral does not discard an attempt whose queue progressed: after `deferAfterMilliseconds` the wait goes on while a request ahead left, a grant ended or the spare memory grew within `progressWindowMilliseconds` (`publicationDeferralV1`), up to `deferMaximumMilliseconds`.
 * @see ./📐️size/🟦️.ts */
async function degradingV1<T>(clock:ClockV1,size:PublicationSizeV1,rules:PublicationRulesV1,stop:AbortSignal,attempt:(megabytes:number,signal:AbortSignal)=>Promise<T>,watch?:ReturnType<typeof publicationWatchV1>,rungs=publicationRungsV1(size)):Promise<Readonly<{value:T;megabytes:number;mode:PublicationModeV1}>>{
 const started=clock.now();
 for(const[index,[megabytes,mode]]of rungs.entries()){
  const until=index===rungs.length-1?rules.deferAfterMilliseconds:rules.degradeAfterMilliseconds;
  if(publicationRungV1(clock.now()-started,rules)==="deferred"&&publicationDeferralV1({waitedMilliseconds:clock.now()-started,...watch?.since()===undefined?{}:{sinceProgressMilliseconds:watch.since()!}},rules)==="defer")break;
  const controller=new AbortController(),signal=AbortSignal.any([stop,controller.signal]),last=index===rungs.length-1;let expired=false,cancel:(()=>void)|undefined;
  const check=():void=>{
   const waited=clock.now()-started,since=watch?.since();
   if(!last||publicationDeferralV1({waitedMilliseconds:waited,...since===undefined?{}:{sinceProgressMilliseconds:since}},rules)==="defer"){expired=true;controller.abort(new RangeError("The publication rung expired. / Die Stufe der Veröffentlichung ist abgelaufen."));return;}
   cancel=clock.after(check,Math.max(1,Math.min(rules.deferMaximumMilliseconds-waited,waited<until?until-waited:rules.progressWindowMilliseconds-(since??0))));
  };
  cancel=clock.after(check,Math.max(1,until-(clock.now()-started)));watch?.reset();
  try{return{value:await attempt(megabytes,signal),megabytes,mode};}catch(error){if(stop.aborted||!expired)throw error;}finally{cancel?.();}
 }
 throw publicationDeferredV1(size.segmentMegabytes,Math.round((clock.now()-started)/1000));
}

/** 🧯️ Runs `body` under the own limit of a publication: it remembers a stop, says it once, and forgets earlier stops when the run stayed inside. A guard is only set where the run is real (or a test measures it). */
async function limitedV1<T>(ports:Ports,directory:string,write:(text:string)=>void,signal:AbortSignal,booked:()=>number,body:(stop:AbortSignal)=>Promise<T>):Promise<T>{
 if(ports.held===undefined&&ports.reserve!==undefined)return body(signal);
 const limit=publicationLimitGuardV1(signal,{booked,held:ports.held??ownTreeMegabytesV1,every:ports.every??(run=>{const timer=setInterval(run,sealedPolicyV1.promotion.ownLimit.sampleMilliseconds);timer.unref();return()=>clearInterval(timer);}),stopped:(peakMegabytes,text)=>{writePublicationStopsV1(directory,publicationStoppedV1(readPublicationStopsV1(directory),{now:Date.now(),peakMegabytes}));write(text+"\n");}});
 try{const value=await body(limit.signal);if(!limit.over())writePublicationStopsV1(directory,undefined);return value;}finally{limit.close();}
}

/** 🛡️ Runs `body` under the same guards as every publication that reserved its own memory: the memory guard of its grant, which also reports what the run held (so the next one is sized from it), and the own limit of its process tree. For a publication whose memory was admitted before it began.
 * @see ../../🚦️trampoline/🌡️background/🟦️.ts */
export async function guardedPublicationV1<T>(environment:Environment,megabytes:number,mode:PublicationModeV1,signal:AbortSignal,write:(text:string)=>void,body:(stop:AbortSignal)=>Promise<T>,ports:Pick<Ports,"guard"|"held"|"every">={}):Promise<T>{
 const directory=hostCapacityDirectoryV1(environment),started=Date.now();
 const guard=await (ports.guard??freshPromotionGuardV1)(environment,signal,directory,(peak,outgrown)=>recordPeakV1(directory,peak,mode==="segmented"?"segmented":outgrown?"stopped":"publication",started));
 try{return await limitedV1(ports,directory,write,guard===undefined?signal:AbortSignal.any([signal,guard.signal]),()=>megabytes,body);}finally{guard?.close();}
}

/** 🎟️ Accounts for live source capture, validation and publication around the promotion lock in two phases. With `phased` a standalone start is admitted quiet at the small, learned size of a freshness check and `work` receives `due`, which it awaits once a promotion is really due: it upgrades the reservation to the size of the publication in the fair queue (`upgradeBuildCapacityV1`) and returns when the grown reservation is held (a machine that otherwise idles grows it partially, to what is free: the mode is then `segmented`); a size not granted within `degradeAfterMilliseconds` gives the check back and asks outright, holding nothing while it waits, for one section (the same size when there is no smaller one), giving up with the typed refusal after `deferAfterMilliseconds` (with `progressiveGrowth` and no smaller size the funded growth keeps its place, check held, as long as the queue moves). In `promote` mode the wait for the check ends with the same refusal at the same limit (a start waits for its check until it is cancelled), so a check that finds nothing to promote never waits for or holds the publication memory. Every start, and every promote run with no suite to verify (a renewal), is phased, so one that waited looks again before it takes the memory of a publication; without `phased` (a promotion that runs a suite) the publication size is reserved up front and `due` returns at once. The size is the learned peak plus a bounded margin under a per-machine cap (`publicationSizeV1`), the wait degrades in every path (`degradingV1`), an enclosing reservation that holds one section publishes in sections, and `due.mode()` answers `segmented` when less than the full size was granted. `background` requests the memory in the `background` class, which holds back no work of the fleet (`Protocol.classes` of the host capacity schema); a publication a command waits for stays `batch` and keeps its precedence. The peak of a finished full run is stored under the check class, or under the publication class when it was upgraded; a stopped run teaches its own class, a segmented run teaches nothing.
 * @see ./🧪️tests/🟦️.ts */
export async function withSealedPromotionCapacityV1<T>(environment:Environment,write:(text:string)=>void,signal:AbortSignal|undefined,work:(admitted:Environment,stop:AbortSignal,due:PublicationDueV1)=>Promise<T>,ports:Ports={}):Promise<T>{
 const own=signal===undefined?createCapacityControlV1():undefined,stop=signal??own!.control.signal;
 try{
  stop.throwIfAborted();
  const policy=BUILD_HOST_CAPACITY_POLICY_V1;
  const inherited=(ports.read??readLiveHostCapacityReservationV1)(environment,policy);
  const verify=sealedPolicyV1.promotion.verify,rules=ports.rules??verify.publication,clock=ports.schedule??wallClockV1;
  const renewal=environment[sealedPolicyV1.modeVariable]==="promote";
  const withSegment=(megabytes:number):PublicationSizeV1=>({megabytes,segmentMegabytes:Math.min(rules.segmentMegabytes,megabytes),capMegabytes:megabytes,basis:"flat"});
  const sized=(directory:string,admission:Environment):PublicationSizeV1=>(ports.size??(ports.reserve===undefined?sizedPublicationV1:(_directory,_environment,megabytes)=>withSegment(megabytes)))(directory,admission,verify.publicationMegabytes);
  if(inherited!==undefined&&inherited.id===environment.SEMIO_HOST_CAPACITY_GRANT){
   const size=sized(hostCapacityDirectoryV1(environment),environment),minimum=size.segmentMegabytes;
   const began=Date.now(),small=" The enclosing reservation is too small to publish the tooling. / Die übergeordnete Zusage ist zu klein, um die Werkzeuge zu veröffentlichen.";
   if(inherited.reservedMegabytes<minimum)await degradingV1(clock,{...size,megabytes:minimum},rules,stop,async(megabytes,rung)=>{
    if(!(ports.declare??declareHostCapacityNeedV1)(environment,megabytes))throw new RangeError("Cannot declare the capture capacity need. / Der Speicherbedarf für die Erfassung kann nicht angemeldet werden.");
    await (ports.upgrade??upgradeBuildCapacityV1)(rung,environment);
   });
   const actual=(ports.read??readLiveHostCapacityReservationV1)(environment,policy);
   if(actual===undefined||actual.id!==inherited.id||actual.cpu<policy.kinds.script.cpu)throw new RangeError(small.trim());
   if(actual.reservedMegabytes<minimum)throw publicationDeferredV1(minimum,Math.round((Date.now()-began)/1000),small);
   const enclosed:PublicationModeV1=size.sections===true||actual.reservedMegabytes<size.megabytes?"segmented":"full";
   const entire:PublicationDueV1=Object.assign(()=>Promise.resolve(),{mode:():PublicationModeV1=>enclosed,idle:(wait:()=>Promise<void>)=>wait()});
   return await limitedV1(ports,hostCapacityDirectoryV1(environment),write,stop,()=>actual.reservedMegabytes,limited=>work(environment,limited,entire));
  }
  const clean={...environment};
  delete clean.SEMIO_HOST_CAPACITY_GRANT;
  delete clean.SEMIO_HOST_CAPACITY_PLAN;
  delete clean.SEMIO_HOST_CAPACITY_HANDOVER;
  const directory=hostCapacityDirectoryV1(clean);
  const asked=ports.asked??(environment[sealedPolicyV1.modeVariable]==="promote"&&!backgroundPromotionV1(environment));
  const retry=ports.held===undefined&&ports.reserve!==undefined?undefined:publicationRetryV1(readPublicationStopsV1(directory),{now:Date.now(),asked});
  if(retry!==undefined&&(retry.action==="wait"||retry.action==="stopped"))throw Object.assign(new RangeError(publicationRestingTextV1(Math.ceil(retry.waitMilliseconds/1000))),{code:"SEMIO_PUBLICATION_DEFERRED"});
  const readWarden=ports.reserve===undefined?(await import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts")).readHostWardenStateV1:undefined;
  stop.throwIfAborted();
  const started=Date.now(),size=sized(directory,clean),need=size.megabytes;
  const check=ports.phased===true?(ports.check??(ports.reserve===undefined?taughtCheckMegabytesV1:(_directory,megabytes)=>megabytes))(directory,verify.checkMegabytes,need):undefined,phased=check!==undefined&&check<need;
  let published=!phased,reported=false,mode:PublicationModeV1="full";
  const running=():PublicationModeV1=>retry?.action==="segmented"?"segmented":mode;const watch=publicationWatchV1(rules,clock.now);
  const kind=(outgrown:boolean,executed:boolean=false)=>mode==="segmented"?"segmented" as const:outgrown?"stopped" as const:published||executed?"publication" as const:"check" as const;
  const reserveAt=(megabytes:number,inheritedSignal:AbortSignal,outright=false)=>(ports.reserve??reserveRootCommandCapacityV1)({label:phased&&!outright?"tooling freshness check":"tooling publication",megabytes,...phased&&!outright?{quietMegabytes:check}:{},learn:run=>{if(!reported&&(run.status==="ok"||run.executed===true))recordPeakV1(directory,run.peakMegabytes,kind(false,run.executed===true),started);},priority:(ports.background??backgroundPromotionV1(environment))?"background":"tooling",onWait:facts=>watch.observe(facts),environment:clean,directory,...readWarden?{warden:()=>readWarden(directory)}:{},write:line=>write(line+"\n"),signal:inheritedSignal,requireAdmission:true,retainReservation:true});
  let reservation:ReturnType<typeof reserveAt>|undefined,requested=need;
  try{
   const answered=async(held:ReturnType<typeof reserveAt>,rung:AbortSignal)=>{
    try{const answer=await held.granted;rung.throwIfAborted();if(!answer)throw refuseCapacityV1("cancelled","root-wait-cancelled");reservation=held;return answer;}
    catch(error){held.release();await held.ended().catch(()=>undefined);throw error;}
   };
   const checked=async()=>renewal?(await degradingV1(clock,{...size,megabytes:check!,segmentMegabytes:check!},rules,stop,(_megabytes,rung)=>answered(reserveAt(need,rung),rung))).value:await answered(reserveAt(need,stop),stop);
   const take=async()=>phased?{value:await checked(),megabytes:need,mode:"full" as PublicationModeV1}:await degradingV1(clock,size,rules,stop,(megabytes,rung)=>answered(reserveAt(megabytes,rung),rung),watch);
   const taken=await take();
   const grant=taken.value;requested=taken.megabytes;mode=taken.mode;
   stop.throwIfAborted();
   if(!grant.environment?.SEMIO_HOST_CAPACITY_GRANT)throw new RangeError("Tooling capture requires a managed host reservation. / Die Erfassung der Werkzeuge benötigt eine verwaltete Zusage.");
   if(grant.megabytes<requested)throw new RangeError("The tooling reservation is too small to capture. / Die Zusage für die Werkzeuge ist zu klein für die Erfassung.");
   const admitted:Record<string,string|undefined>={...clean,...grant.environment},overran=new AbortController();
   const watched=async()=>{const held=await (ports.guard??(ports.reserve===undefined?freshPromotionGuardV1:async()=>undefined))(admitted,stop,directory,(peak,outgrown)=>{reported=true;recordPeakV1(directory,peak,kind(outgrown),started);});held?.signal.addEventListener("abort",()=>overran.abort(held.signal.reason),{once:true});return held;};
   let guard=await watched();
   try{
    const actual=guard===undefined?stop:AbortSignal.any([stop,overran.signal]);actual.throwIfAborted();
    const grow=async()=>{
     const rungs=publicationRungsV1(size);let held=true;
     const taken=await degradingV1(clock,size,rules,actual,async(megabytes,rung)=>{
      if(!held){
       guard?.close();guard=undefined;reservation?.release();await reservation?.ended();reservation=undefined;
       Object.assign(admitted,(await answered(reserveAt(megabytes,rung,true),rung)).environment);
       guard=await watched();
      }
      held=false;
      if(!(ports.declare??declareHostCapacityNeedV1)(admitted,megabytes))throw new RangeError("Cannot declare the publication capacity need. / Der Speicherbedarf für die Veröffentlichung kann nicht angemeldet werden.");
      if(await (ports.upgrade??upgradeBuildCapacityV1)(rung,admitted)==="absent")throw new RangeError("The tooling reservation is gone and cannot grow to the publication size. / Die Zusage für die Werkzeuge ist entfallen und kann nicht auf die Größe der Veröffentlichung wachsen.");
     },ports.progressiveGrowth===true?watch:undefined,rungs.length>1||ports.progressiveGrowth===true?rungs:[rungs[0]!,rungs[0]!]);
     const live=(ports.read??readLiveHostCapacityReservationV1)(admitted,policy);
     mode=taken.mode==="segmented"||live!==undefined&&live.reservedMegabytes<need?"segmented":"full";published=true;
    };
    let grown:Promise<void>|undefined;
    const idle=async(wait:()=>Promise<void>)=>{
     guard?.close();guard=undefined;reservation?.release();await reservation?.ended();reservation=undefined;
     await wait();actual.throwIfAborted();
     const again=await take();
     mode=again.mode;
     Object.assign(admitted,again.value.environment);
     if(phased&&published)await grow();
     guard=await watched();
    };
    const due:PublicationDueV1=Object.assign((()=>grown??=phased?grow():Promise.resolve()),{mode:running,idle});
    return await limitedV1(ports,directory,write,actual,()=>(ports.read??readLiveHostCapacityReservationV1)(admitted,policy)?.reservedMegabytes??requested,limited=>work(admitted,limited,due));
   }finally{guard?.close();}
  }finally{reservation?.release();await reservation?.ended();}
 }finally{own?.dispose();}
}
