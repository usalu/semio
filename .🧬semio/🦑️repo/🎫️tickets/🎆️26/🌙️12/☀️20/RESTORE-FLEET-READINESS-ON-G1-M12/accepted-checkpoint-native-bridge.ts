import {readVerifiedRecoveryCheckpointV1,verifyRecoveryCutEvidenceV1,type RecoveryCheckpointV1} from "./recovery-checkpoint.ts";
import {verifyNativeExpectedV1,type VerifiedNativeExpectedV1} from "./native-policy-authority.ts";

export type AcceptedCheckpointV1=Readonly<{version:1;state:"accepted";group:string;authority:string;role:"admin";authorityKey:string;checkpointSha256:string}>;
export type AcceptedCheckpointPortV1=()=>AcceptedCheckpointV1|undefined;

/** 🔗 Binds a checkpoint capability to an independently accepted durable cut and a native expectation. */
export async function verifyAcceptedCheckpointNativeV1(checkpoint:RecoveryCheckpointV1,document:string,signature:string,accepted:AcceptedCheckpointPortV1,files:Readonly<{snapshot:string;store:string;maximumSnapshotBytes:number}>,maximumAgeMs:number,signal:AbortSignal,clock:()=>number=Date.now):Promise<VerifiedNativeExpectedV1|undefined>{
 const issuer=readVerifiedRecoveryCheckpointV1(checkpoint);
 if(!issuer)return undefined;
 let invalid=false;
 const current=()=>{
  if(invalid)return false;
  try{
   const verified=readVerifiedRecoveryCheckpointV1(checkpoint),state=accepted();
   if(signal.aborted||!verified||!state||Object.keys(state).sort().join(",")!=="authority,authorityKey,checkpointSha256,group,role,state,version"||state.version!==1||state.state!=="accepted"||state.role!=="admin"||state.group!==issuer.group||state.authority!==issuer.authority||state.authorityKey!==issuer.authorityKey||state.checkpointSha256!==issuer.digest||verified.digest!==issuer.digest||verified.authorityKey!==issuer.authorityKey){invalid=true;return false;}
   return true;
  }catch{invalid=true;return false;}
 };
 if(!current()||!await verifyRecoveryCutEvidenceV1(checkpoint,files.snapshot,files.store,files.maximumSnapshotBytes,signal)||!current())return undefined;
 const token=await verifyNativeExpectedV1(document,signature,{group:issuer.group,issuer:issuer.authority,authorityKey:issuer.authorityKey,acceptedSourceCutSha256:issuer.digest,maximumAgeMs,isCurrent:current},clock);
 return current()?token:undefined;
}
