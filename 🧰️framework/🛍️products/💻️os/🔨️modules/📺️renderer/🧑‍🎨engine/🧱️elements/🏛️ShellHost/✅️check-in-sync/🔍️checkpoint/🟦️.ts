import type { DocumentScope } from "@semio-tech/framework/document/scope";
import type { RendererCheckpointEvidenceV1 } from "../../🔍️checkpoint-observation/🟦️.ts";

export type CheckpointVerificationStateV1 = Readonly<{kind:"idle"|"checking"|"unavailable"}> | Readonly<{kind:"verified";evidence:RendererCheckpointEvidenceV1}>;
type Observe = (scope:DocumentScope,signal:AbortSignal)=>Promise<RendererCheckpointEvidenceV1>;

/** 🔎️ Owns one user's cancellable checkpoint verification in the shared-document Sync panel. */
export class CheckpointVerificationV1 {
 private readonly scope:DocumentScope;
 private active:AbortController|null=null;
 private closed=false;
 constructor(scope:DocumentScope,private readonly observe:Observe,private readonly publish:(state:CheckpointVerificationStateV1)=>void){this.scope={spaceId:scope.spaceId,documentId:scope.documentId};}
 async start():Promise<void>{
  if(this.closed)return;
  this.active?.abort();const controller=new AbortController();this.active=controller;this.publish({kind:"checking"});
  try{
   const evidence=await this.observe(this.scope,controller.signal);
   if(this.closed||controller.signal.aborted||this.active!==controller)return;
   if(evidence.spaceId!==this.scope.spaceId||evidence.documentId!==this.scope.documentId)throw Error("checkpoint.scope");
   const {spaceId,documentId,checkpointId,descriptorDigestV1,head,aggregateSha256}=evidence;
   this.publish({kind:"verified",evidence:{spaceId,documentId,checkpointId,descriptorDigestV1,head,aggregateSha256}});
  }catch{
   if(!this.closed&&!controller.signal.aborted&&this.active===controller)this.publish({kind:"unavailable"});
  }finally{if(this.active===controller)this.active=null;}
 }
 cancel():void{if(this.closed||!this.active)return;this.active.abort();this.active=null;this.publish({kind:"idle"});}
 close():void{this.closed=true;this.active?.abort();this.active=null;}
}
