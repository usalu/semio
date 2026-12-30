import {witnessedResume} from "./acceptance-witness.ts";
import {readVerifiedRecoveryCheckpointV1,verifyRecoveryCutEvidenceV1} from "./recovery-checkpoint.ts";
import {qualifiesPeerOwner,type PeerNativeAuthority,type PeerNativeEvidence} from "./peer-native-owner-wire-1333.ts";

const tokens=new WeakMap<object,{record:PeerNativeEvidence;current:()=>boolean}>();
type CutFiles=Readonly<{snapshot:string;store:string;maximumSnapshotBytes:number}>;

/** 🧪 Mint only an in-process scratch capability for a witnessed cut and signed five-owner expectation. */
export async function scratchFiveAuthority(witness:Parameters<typeof witnessedResume>,document:string,signature:string,files:CutFiles,maximumAgeMs:number,signal:AbortSignal,clock:()=>number=Date.now){
 try{
  if(signal.aborted)return undefined;
  const accepted=await witnessedResume(...witness);if(!accepted)return undefined;
  const issuer=readVerifiedRecoveryCheckpointV1(accepted.checkpoint);if(!issuer)return undefined;
  const row=JSON.parse(document) as PeerNativeAuthority;let invalid=false;
  const current=()=>{try{
   if(invalid)return false;
   const state=accepted.port(),verified=readVerifiedRecoveryCheckpointV1(accepted.checkpoint),now=clock();
   if(signal.aborted||!state||!verified||state.version!==1||state.state!=="accepted"||state.role!=="admin"||state.group!==issuer.group||state.authority!==issuer.authority||state.authorityKey!==issuer.authorityKey||state.checkpointSha256!==issuer.digest||verified.digest!==issuer.digest||verified.authorityKey!==issuer.authorityKey||!Number.isSafeInteger(now)||now<row.issuedAtMs||now>=row.expiresAtMs){invalid=true;return false;}
   return true;
  }catch{invalid=true;return false;}};
  if(!current()||!await verifyRecoveryCutEvidenceV1(accepted.checkpoint,files.snapshot,files.store,files.maximumSnapshotBytes,signal)||!current())return undefined;
  if(!await qualifiesPeerOwner(document,signature,row.expected,{group:issuer.group,issuer:issuer.authority,authorityKey:issuer.authorityKey,acceptedSourceCutSha256:issuer.digest,maximumAgeMs,isCurrent:current},clock)||!current())return undefined;
  const record=Object.freeze({...row.expected,policies:Object.freeze({...row.expected.policies})}),token=Object.freeze({});
  tokens.set(token,{record,current});return token;
 }catch{return undefined;}
}

/** 🪪 Read a still-current capability; this record is expected evidence, not the child observation. */
export function readFiveOwnerToken(token:unknown):PeerNativeEvidence|undefined{
 if(!token||typeof token!=="object")return undefined;
 const row=tokens.get(token);if(row?.current())return row.record;tokens.delete(token);return undefined;
}
