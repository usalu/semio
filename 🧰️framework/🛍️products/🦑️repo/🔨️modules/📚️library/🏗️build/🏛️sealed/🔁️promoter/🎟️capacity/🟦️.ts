import{readLiveHostCapacityReservationV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import{declareHostCapacityNeedV1}from"../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🌡️host-capacity/🟦️.ts";
import{sealedPolicyV1}from"../../🟦️.ts";
import{reserveRootCommandCapacityV1,upgradeBuildCapacityV1}from"../../../🌡️host-capacity/🟦️.ts";
import{BUILD_HOST_CAPACITY_POLICY_V1,createCapacityControlV1,refuseCapacityV1}from"../../../🌡️host-capacity/🎛️control/🟦️.ts";

type Environment=Readonly<Record<string,string|undefined>>;
type Ports=Readonly<{read?:typeof readLiveHostCapacityReservationV1;reserve?:typeof reserveRootCommandCapacityV1;declare?:typeof declareHostCapacityNeedV1;upgrade?:typeof upgradeBuildCapacityV1}>;

/** 🎟️ Accounts for live source capture, validation and publication before taking the promotion lock. */
export async function withSealedPromotionCapacityV1<T>(environment:Environment,write:(text:string)=>void,signal:AbortSignal|undefined,work:(admitted:Environment,stop:AbortSignal)=>Promise<T>,ports:Ports={}):Promise<T>{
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
   return await work(environment,stop);
  }
  const clean={...environment};
  delete clean.SEMIO_HOST_CAPACITY_GRANT;
  delete clean.SEMIO_HOST_CAPACITY_PLAN;
  const reservation=(ports.reserve??reserveRootCommandCapacityV1)({label:"tooling publication",megabytes:sealedPolicyV1.promotion.verify.stageMegabytes,priority:"batch",environment:clean,write:line=>write(line+"\n"),signal:stop,requireAdmission:true,retainReservation:true});
  try{
   const grant=await reservation.granted;
   stop.throwIfAborted();
   if(!grant)throw refuseCapacityV1("cancelled","root-wait-cancelled");
   if(grant.megabytes<sealedPolicyV1.promotion.verify.stageMegabytes)throw new RangeError("The tooling reservation is too small to capture. / Die Zusage für die Werkzeuge ist zu klein für die Erfassung.");
   return await work({...clean,...grant.environment},stop);
  }finally{reservation.release();await reservation.ended();}
 }finally{own?.dispose();}
}
