import{HOST_WARDEN_POLICY_V1,type HostWardenStateV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import{memoryMovingNowV1}from"../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🌊️pressure/🟦️.ts";

type Grant=Readonly<{id:string;pid:number;reservedMegabytes:number;retainReservation?:boolean;lentSinceMs?:number}>;
type Ports=Readonly<{id:string;pid:number;grant:()=>Grant|undefined;footprint:()=>number|null;warden:()=>HostWardenStateV1|null;now:()=>number;every:(run:()=>void)=>()=>void;learn?:(peakMegabytes:number,outgrown:boolean)=>void}>;

/** 🛡️ Cooperatively stops an owned fresh promotion when its kernel footprint exceeds its live grant while memory is moving, and reports the peak footprint it saw (and whether it had to stop the run) so the next reservation is sized from what the run really held. */
export function promotionMemoryGuardV1(parent:AbortSignal,ports:Ports):Readonly<{signal:AbortSignal;close:()=>void}>{
 const controller=new AbortController(),signal=AbortSignal.any([parent,controller.signal]),policy=HOST_WARDEN_POLICY_V1;
 const grant=()=>{const row=ports.grant();return row?.id===ports.id&&row.pid===ports.pid&&row.retainReservation===true&&row.lentSinceMs===undefined&&Number.isSafeInteger(row.reservedMegabytes)&&row.reservedMegabytes>0?row:undefined;};
 let cancel=()=>{},peak=0,reported=false;const report=(outgrown:boolean)=>{if(reported&&!outgrown||peak<=0)return;reported=true;try{ports.learn?.(Math.ceil(peak),outgrown);}catch{}};const sample=()=>{try{const current=grant(),bytes=ports.footprint();if(!current||bytes===null||!Number.isSafeInteger(bytes)||bytes<0){cancel();return;}peak=Math.max(peak,bytes/1048576);const state=ports.warden(),age=state?ports.now()-state.atMs:-1;if(!state||age<0||age>policy.staleMilliseconds)return;const excess=bytes/1048576-current.reservedMegabytes,threshold=Math.max(policy.grantOverMinimumMegabytes,Math.floor(current.reservedMegabytes*policy.grantOverBasisPoints/10000));if(excess>=threshold&&(state.level!=="calm"||memoryMovingNowV1(policy,state.host,false))){report(true);controller.abort(Error("Tooling publication exceeded its memory reservation. / Die Veröffentlichung der Werkzeuge hat ihre Speicherzusage überschritten."));cancel();}}catch{cancel();}};
 try{const first=grant();if(first){const bytes=ports.footprint();if(bytes!==null&&Number.isSafeInteger(bytes)&&bytes>=0){sample();if(!signal.aborted)cancel=ports.every(sample);}}}catch{}
 return Object.freeze({signal,close:()=>{cancel();report(false);}});
}
