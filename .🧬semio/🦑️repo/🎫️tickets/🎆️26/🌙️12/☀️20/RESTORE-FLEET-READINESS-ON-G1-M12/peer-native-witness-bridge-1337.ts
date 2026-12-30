import {witnessedResume} from "./acceptance-witness.ts";
import {readVerifiedRecoveryCheckpointV1,verifyRecoveryCutEvidenceV1} from "./recovery-checkpoint.ts";
import {qualifiesPeerOwner} from "./peer-native-owner-wire-1333.ts";

type CutFiles=Readonly<{snapshot:string;store:string;maximumSnapshotBytes:number}>;

/** 🔗 Check the peer evidence only after witnessed acceptance and physical cut verification. */
export async function qualifiesWitnessedPeerNative(
 witness:Parameters<typeof witnessedResume>,document:string,signature:string,observed:unknown,
 files:CutFiles,maximumAgeMs:number,signal:AbortSignal,clock:()=>number=Date.now,
):Promise<boolean>{
 try{
  if(signal.aborted)return false;
  const accepted=await witnessedResume(...witness);
  if(!accepted)return false;
  const issuer=readVerifiedRecoveryCheckpointV1(accepted.checkpoint);
  if(!issuer)return false;
  let invalid=false;
  const current=()=>{
   if(invalid)return false;
   try{
    const state=accepted.port(),verified=readVerifiedRecoveryCheckpointV1(accepted.checkpoint);
    invalid=signal.aborted||!state||!verified||state.version!==1||state.state!=="accepted"||state.role!=="admin"||
     state.group!==issuer.group||state.authority!==issuer.authority||state.authorityKey!==issuer.authorityKey||state.checkpointSha256!==issuer.digest||
     verified.digest!==issuer.digest||verified.authorityKey!==issuer.authorityKey;
   }catch{invalid=true;}
   return !invalid;
  };
  if(!current()||!await verifyRecoveryCutEvidenceV1(accepted.checkpoint,files.snapshot,files.store,files.maximumSnapshotBytes,signal)||!current())return false;
  const checked=await qualifiesPeerOwner(document,signature,observed,{group:issuer.group,issuer:issuer.authority,authorityKey:issuer.authorityKey,
   acceptedSourceCutSha256:issuer.digest,maximumAgeMs,isCurrent:current},clock);
  return checked&&current();
 }catch{return false;}
}
