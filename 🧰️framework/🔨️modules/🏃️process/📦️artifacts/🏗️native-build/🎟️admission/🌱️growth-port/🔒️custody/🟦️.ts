import { refuseNativeBuildV1 } from "../../../📖️texts/🟦️.ts";
type HeldGrowth = Readonly<{release:()=>void;revoked?:AbortSignal}>;
export type SettleRevokedCompilerV1 = (reason:unknown)=>Promise<void>;
export type CompilerGrowthCustodyV1 = Readonly<{release:()=>void;revoke?:(reason:unknown)=>void}>;

/** 🔒️ Keeps revoked capacity booked until the actual compiler owner confirms settlement. */
export function retainCompilerGrowthV1(lease:HeldGrowth, settle: SettleRevokedCompilerV1|undefined):CompilerGrowthCustodyV1{
 const signal=lease.revoked;
 if(signal===undefined)return {release:lease.release};
 if(!settle){
  lease.release();
  throw refuseNativeBuildV1("failed","admission.native-growth-requires-a-compiler-owner-that");
 }
 let settlement:Promise<void>|undefined,released=false;
 const revoke=(reason:unknown):void=>{if(!released)settlement??=settle(reason);};
 const received=()=>revoke(signal.reason);
 signal.addEventListener("abort",received,{once:true});
 if(signal.aborted)received();
 return {
  revoke,
  release:()=>{
   if(released)return;
   released=true;
   signal.removeEventListener("abort",received);
   if(settlement===undefined)lease.release();
   else void settlement.then(lease.release,()=>undefined);
  },
 };
}
