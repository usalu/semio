import type { DocumentExecutionTargetLeaseFieldsV1 } from "@semio-tech/framework/directory/schema";
import { admitCheckpointSelectionV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🚪️io/🧱️binary/🪢️checkpoint-pair/🟦️.ts";

/** 🧩 Proposes a guarded source cut without writing production source. */
export function virtualGuardedProjectionCutV1(source:string):string {
  const start="pub async fn issue_document_open_plan_inner(",end="\npub async fn issue_document_open_plan(";
  const signature="Result<DirectoryJson<DocumentOpenPlanV1>, DocumentOpenPlanRouteError>";
  const descriptor="    let descriptor =\n        state.directory.get_document_descriptor(&scope)";
  const issue="    state.document_open_plans.issue(authority, issued_at_ms, expires_at_ms).map(DirectoryJson).map_err(document_open_plan_exchange_error)";
  if(source.split(start).length!==2||source.split(end).length!==2)throw Error("projection.preimage");
  let part=source.slice(source.indexOf(start),source.indexOf(end));
  const replace=(before:string,after:string)=>{if(part.split(before).length!==2)throw Error("projection.preimage");part=part.replace(before,after);};
  replace(start,"pub async fn resolve_checkpoint_observation_v1(");
  replace(signature,"Result<(DocumentScope, DocumentOpenCheckpointV1, String, String, u64), DocumentOpenPlanRouteError>");
  replace(descriptor,'    let observation_revision_before = state.directory.head_seq().await.map_err(|_| document_open_plan_exchange_error(DocumentOpenPlanErrorCodeV1::DeadlineExceeded))?;\n'+descriptor);
  replace(issue,'    let observation_revision_final = state.directory.head_seq().await.map_err(|_| document_open_plan_exchange_error(DocumentOpenPlanErrorCodeV1::DeadlineExceeded))?;\n    if observation_revision_before != directory_revision || observation_revision_final != directory_revision { return Err(document_open_plan_exchange_error(DocumentOpenPlanErrorCodeV1::Stale)); }\n    Ok((authority.scope.clone(), authority.checkpoint.clone(), authority.descriptor_digest_v1.clone(), authority.catalog.generation_id.clone(), directory_revision))');
  return part;
}

/** 🪪 Models the bounded nonsecret projection; the caller owns actual server guards. */
export function projectObservationV1(target:DocumentExecutionTargetLeaseFieldsV1,before:number,after:number,current:()=>boolean) {
  if(!current()||!Number.isSafeInteger(before)||before<1||before!==after||!target.checkpoint)throw Error("observation.stale");
  const cp=target.checkpoint,f=cp.baselineFrontier, hash=(v:string)=>/^[a-f0-9]{64}$/u.test(v), text=(v:string)=>typeof v==="string"&&v.length>0&&new TextEncoder().encode(v).byteLength<=256;
  admitCheckpointSelectionV1(cp);
  if(!text(target.scope.spaceId)||!text(target.scope.documentId)||!text(f.documentId)||f.documentId!==target.scope.documentId||cp.descriptorDigestV1!==target.descriptorDigestV1||!hash(target.descriptorDigestV1)||!hash(target.catalog.generationId)||!Number.isSafeInteger(f.headEditOrdinal)||f.headEditOrdinal<0||!Number.isSafeInteger(f.lastCommitSeq)||f.lastCommitSeq<0||typeof f.headEditId!=="string"||new TextEncoder().encode(f.headEditId).byteLength>256||f.chainHash.length!==32||f.chainHash.some(x=>!Number.isInteger(x)||x<0||x>255))throw Error("observation.invalid");
  const result={scope:{spaceId:target.scope.spaceId,documentId:target.scope.documentId},checkpoint:{checkpointId:cp.checkpointId,descriptorDigestV1:cp.descriptorDigestV1,baselineFrontier:{documentId:f.documentId,headEditOrdinal:f.headEditOrdinal,headEditId:f.headEditId,lastCommitSeq:f.lastCommitSeq,chainHash:[...f.chainHash]},aggregateSha256:cp.aggregateSha256},descriptorDigestV1:target.descriptorDigestV1,catalogGeneration:target.catalog.generationId,directoryRevision:before};
  if(!current())throw Error("observation.retired");
  return result;
}
