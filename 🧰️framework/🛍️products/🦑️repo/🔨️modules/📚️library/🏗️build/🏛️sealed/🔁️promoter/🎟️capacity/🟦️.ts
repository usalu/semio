import{declareHostCapacityNeedV1,hostCapacityDirectoryV1,readLiveHostCapacityReservationV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import{hostEstimateLineageV1,hostOutgrownFixedMegabytesV1,readHostEstimateStoreV1,recordHostOutcomeV1,updateHostEstimateStoreV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📐️estimates/🟦️.ts";
import{sealedPolicyV1}from"../../🟦️.ts";
import{reserveRootCommandCapacityV1,upgradeBuildCapacityV1}from"../../../🌡️host-capacity/🟦️.ts";
import{BUILD_HOST_CAPACITY_POLICY_V1,createCapacityControlV1,refuseCapacityV1}from"../../../🌡️host-capacity/🎛️control/🟦️.ts";

type Environment=Readonly<Record<string,string|undefined>>;
type Ports=Readonly<{phased?:boolean;check?:(directory:string,megabytes:number,ceilingMegabytes:number)=>number;read?:typeof readLiveHostCapacityReservationV1;reserve?:typeof reserveRootCommandCapacityV1;declare?:typeof declareHostCapacityNeedV1;upgrade?:typeof upgradeBuildCapacityV1;taught?:(directory:string,megabytes:number)=>number;guard?:(environment:Environment,signal:AbortSignal,directory:string,learn?:(peakMegabytes:number,outgrown:boolean)=>void)=>Promise<Readonly<{signal:AbortSignal;close:()=>void}>|undefined>}>;

const PUBLICATION_LINEAGE_V1=hostEstimateLineageV1("command","tooling-publication"),CHECK_LINEAGE_V1=hostEstimateLineageV1("command","tooling-check");

/** 🎓️ Sizes the tooling reservation from what earlier publications of this machine held: the stored peak plus the class margin when it exceeds the flat stage size, bounded by the fallback ceiling of the policy. */
function taughtPublicationMegabytesV1(directory:string,megabytes:number):number{
 const policy=BUILD_HOST_CAPACITY_POLICY_V1;
 return hostOutgrownFixedMegabytesV1(policy,readHostEstimateStoreV1(directory),PUBLICATION_LINEAGE_V1,megabytes,policy.estimates.fallbackCeilingMegabytes);
}

/** 🔎️ Sizes the reservation of the freshness check from what earlier checks that promoted nothing held: the stored peak plus the class margin when it exceeds the flat check size, bounded by the publication size and by the quiet maximum of the policy, so a check never reserves what a promotion needs.
 * @see ./🧪️tests/🟦️.ts */
export function taughtCheckMegabytesV1(directory:string,megabytes:number,ceilingMegabytes:number):number{
 const policy=BUILD_HOST_CAPACITY_POLICY_V1;
 return hostOutgrownFixedMegabytesV1(policy,readHostEstimateStoreV1(directory),CHECK_LINEAGE_V1,megabytes,Math.min(ceilingMegabytes,policy.estimates.quietMaximumMegabytes));
}

/** 📒️ Stores the peak one run held under the class it belongs to: the publication class when a promotion was due (the reservation was upgraded or the run outgrew it), the check class when it found nothing to promote. */
function recordPeakV1(directory:string,peak:number,publication:boolean,started:number):void{
 const at=Date.now(),policy=BUILD_HOST_CAPACITY_POLICY_V1,verify=sealedPolicyV1.promotion.verify;
 void updateHostEstimateStoreV1(directory,policy,store=>recordHostOutcomeV1(policy,store,publication?PUBLICATION_LINEAGE_V1:CHECK_LINEAGE_V1,{operation:"command",jobs:1,peakMegabytes:peak,defaultMegabytes:publication?verify.publicationMegabytes:verify.checkMegabytes,activeMilliseconds:Math.max(1,at-started),peakAtMilliseconds:Math.max(1,at-started),endedAtMs:at,keepPeak:true}),{now:Date.now});
}

async function freshPromotionGuardV1(environment:Environment,signal:AbortSignal,directory:string,learn:(peakMegabytes:number,outgrown:boolean)=>void){
 if(process.platform!=="darwin")return;
 const [{systemDarwinFootprintPortV1},{readLiveHostGrantV1},{readHostWardenStateV1},{promotionMemoryGuardV1}]=await Promise.all([import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🍏️native-footprint/🟦️.ts"),import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts"),import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"),import("./🛡️memory.ts")]);
 const port=systemDarwinFootprintPortV1(),id=environment.SEMIO_HOST_CAPACITY_GRANT;if(!port||!id)return;
 return promotionMemoryGuardV1(signal,{id,pid:process.pid,grant:()=>readLiveHostGrantV1(environment,id,BUILD_HOST_CAPACITY_POLICY_V1),footprint:()=>port.footprint(process.pid),warden:()=>readHostWardenStateV1(directory),now:Date.now,every:run=>{const timer=setInterval(run,2000);timer.unref();return()=>clearInterval(timer);},learn:learn});
}

/** 🎟️ Accounts for live source capture, validation and publication around the promotion lock in two phases. With `phased` a standalone start is admitted quiet at the small, learned size of a freshness check and `work` receives `due`, which it awaits once a promotion is really due: it upgrades the reservation to the learned publication size in the fair queue (`upgradeBuildCapacityV1`) and returns when the grown reservation is held, so a check that finds nothing to promote never waits for or holds the publication memory. Without `phased` (an explicit promotion) the publication size is reserved up front and `due` returns at once. The peak of a finished run is stored under the check class, or under the publication class when it was upgraded.
 * @see ./🧪️tests/🟦️.ts */
export async function withSealedPromotionCapacityV1<T>(environment:Environment,write:(text:string)=>void,signal:AbortSignal|undefined,work:(admitted:Environment,stop:AbortSignal,due:()=>Promise<void>)=>Promise<T>,ports:Ports={}):Promise<T>{
 const own=signal===undefined?createCapacityControlV1():undefined,stop=signal??own!.control.signal;
 try{
  stop.throwIfAborted();
  const policy=BUILD_HOST_CAPACITY_POLICY_V1;
  const inherited=(ports.read??readLiveHostCapacityReservationV1)(environment,policy);
  if(inherited!==undefined&&inherited.id===environment.SEMIO_HOST_CAPACITY_GRANT){
   const minimum=sealedPolicyV1.promotion.verify.stageMegabytes;
   if(inherited.reservedMegabytes<minimum){if(!(ports.declare??declareHostCapacityNeedV1)(environment,minimum))throw new RangeError("Cannot declare the capture capacity need. / Der Speicherbedarf für die Erfassung kann nicht angemeldet werden.");await (ports.upgrade??upgradeBuildCapacityV1)(stop,environment);}
   const actual=(ports.read??readLiveHostCapacityReservationV1)(environment,policy);
   if(actual===undefined||actual.id!==inherited.id||actual.reservedMegabytes<minimum||actual.cpu<policy.kinds.script.cpu)throw new RangeError("The enclosing reservation is too small to publish the tooling. / Die übergeordnete Zusage ist zu klein, um die Werkzeuge zu veröffentlichen.");
   return await work(environment,stop,()=>Promise.resolve());
  }
  const clean={...environment};
  delete clean.SEMIO_HOST_CAPACITY_GRANT;
  delete clean.SEMIO_HOST_CAPACITY_PLAN;
  delete clean.SEMIO_HOST_CAPACITY_HANDOVER;
  const directory=hostCapacityDirectoryV1(clean);
  const readWarden=ports.reserve===undefined?(await import("../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts")).readHostWardenStateV1:undefined;
  stop.throwIfAborted();
  const verify=sealedPolicyV1.promotion.verify,started=Date.now(),need=(ports.taught??(ports.reserve===undefined?taughtPublicationMegabytesV1:(_directory,megabytes)=>megabytes))(directory,verify.publicationMegabytes);
  const check=ports.phased===true?(ports.check??(ports.reserve===undefined?taughtCheckMegabytesV1:(_directory,megabytes)=>megabytes))(directory,verify.checkMegabytes,need):undefined,phased=check!==undefined&&check<need;
  let published=!phased,reported=false;
  const reservation=(ports.reserve??reserveRootCommandCapacityV1)({label:phased?"tooling freshness check":"tooling publication",megabytes:need,...phased?{quietMegabytes:check}:{},learn:run=>{if(!reported&&(run.status==="ok"||run.executed===true))recordPeakV1(directory,run.peakMegabytes,published||run.executed===true,started);},priority:"batch",environment:clean,directory,...readWarden?{warden:()=>readWarden(directory)}:{},write:line=>write(line+"\n"),signal:stop,requireAdmission:true,retainReservation:true});
  try{
   const grant=await reservation.granted;
   stop.throwIfAborted();
   if(!grant)throw refuseCapacityV1("cancelled","root-wait-cancelled");
   if(!grant.environment?.SEMIO_HOST_CAPACITY_GRANT)throw new RangeError("Tooling capture requires a managed host reservation. / Die Erfassung der Werkzeuge benötigt eine verwaltete Zusage.");
   if(grant.megabytes<need)throw new RangeError("The tooling reservation is too small to capture. / Die Zusage für die Werkzeuge ist zu klein für die Erfassung.");
   const admitted={...clean,...grant.environment},guard=await (ports.guard??(ports.reserve===undefined?freshPromotionGuardV1:async()=>undefined))(admitted,stop,directory,(peak,outgrown)=>{reported=true;recordPeakV1(directory,peak,published||outgrown,started);});
   try{
    const actual=guard?.signal??stop;actual.throwIfAborted();
    let grown:Promise<void>|undefined;
    const due=():Promise<void>=>grown??=phased?(async()=>{
     if(!(ports.declare??declareHostCapacityNeedV1)(admitted,need))throw new RangeError("Cannot declare the publication capacity need. / Der Speicherbedarf für die Veröffentlichung kann nicht angemeldet werden.");
     if(await (ports.upgrade??upgradeBuildCapacityV1)(actual,admitted)==="absent")throw new RangeError("The tooling reservation is gone and cannot grow to the publication size. / Die Zusage für die Werkzeuge ist entfallen und kann nicht auf die Größe der Veröffentlichung wachsen.");
     published=true;
    })():Promise.resolve();
    return await work(admitted,actual,due);
   }finally{guard?.close();}
  }finally{reservation.release();await reservation.ended();}
 }finally{own?.dispose();}
}
