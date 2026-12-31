import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧪️tests/🧫️fixtures/🔏️document-execution-target-lease-v1/🔣️.json";
import { sameExecutionTargetV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📇️directory/🧬️schema/🔏️document-open/🟦️.ts";
import { sameOriginalFrontier } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🪪️original-frontier/🟦️.ts";
import { sameBrowserDocumentQuery, type BrowserDocumentQueryOwner } from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🔍️document-query/🟦️.ts";
import type { DocumentExecutionTargetLeaseFieldsV1 } from "@semio-tech/framework/directory/schema";
import type { WireFrontierSummary } from "@semio-tech/framework-replication";

type Selection = { owner: BrowserDocumentQueryOwner; principal: object; target: DocumentExecutionTargetLeaseFieldsV1 };
type Context = { owner: BrowserDocumentQueryOwner; principal: object; lease: DocumentExecutionTargetLeaseFieldsV1; frontier: WireFrontierSummary; signal: AbortSignal; current(): boolean; read(signal: AbortSignal): Promise<Selection> };

/** 🧩 Builds a guarded in-memory resolver cut; this is not an installed Hub endpoint. */
export function virtualHubObservationCutV1(source: string): string {
  const start="pub async fn issue_document_open_plan_inner(";
  const end="\npub async fn issue_document_open_plan(";
  const issue="state.document_open_plans.issue(authority, issued_at_ms, expires_at_ms).map(DirectoryJson).map_err(document_open_plan_exchange_error)";
  if (source.split(start).length!==2 || source.split(end).length!==2 || source.split(issue).length!==2) throw Error("observation-cut.preimage");
  const part=source.slice(source.indexOf(start),source.indexOf(end));
  if (!part.includes(issue)) throw Error("observation-cut.preimage");
  return part.replace(start,"pub async fn resolve_document_observation_authority_v1(").replace("Result<DirectoryJson<DocumentOpenPlanV1>, DocumentOpenPlanRouteError>","Result<DocumentOpenPlanAuthorityV1, DocumentOpenPlanRouteError>").replace(issue,"Ok(authority)");
}

/** 🪪 Models the client-side custody checks using injected, untrusted test transport. */
export async function inspectSelectionCandidateV1(context: Context) {
  const current=()=>{context.signal.throwIfAborted();if(!context.current())throw Error("observation.retired");};
  current();
  const result=await new Promise<Selection>((resolve,reject)=>{
    const aborted=()=>reject(context.signal.reason ?? Error("observation.cancelled"));
    context.signal.addEventListener("abort",aborted,{once:true});
    if(context.signal.aborted) aborted();
    else void Promise.resolve().then(()=>{context.signal.throwIfAborted();return context.read(context.signal);}).then(resolve,reject).finally(()=>context.signal.removeEventListener("abort",aborted));
  });
  current();
  if (result.principal!==context.principal || !sameBrowserDocumentQuery(result.owner,context.owner) || !sameExecutionTargetV1(context.lease,result.target)) throw Error("observation.owner");
  const cp=result.target.checkpoint;
  if (!cp) throw Error("observation.checkpoint");
  const f=cp.baselineFrontier;
  const selected:WireFrontierSummary={document_id:f.documentId,head_edit_ordinal:f.headEditOrdinal,head_edit_id:f.headEditId,last_commit_seq:f.lastCommitSeq,chain_hash:f.chainHash};
  if(context.owner.spaceId!==result.target.scope.spaceId || context.owner.documentId!==result.target.scope.documentId || !sameOriginalFrontier(selected,context.frontier)) throw Error("observation.frontier");
  current();
  return structuredClone(cp);
}

/** 🧪 Runs one neutral fixture vector against the real framework comparison. */
export async function evaluateObservationCaseV1(row: {change:string}): Promise<boolean> {
  const lease=structuredClone(fixture.manifest) as unknown as DocumentExecutionTargetLeaseFieldsV1;
  const target=structuredClone(lease) as DocumentExecutionTargetLeaseFieldsV1;
  const owner:BrowserDocumentQueryOwner={spaceId:lease.scope.spaceId,documentId:lease.scope.documentId,clientInstanceId:"client",verifiedSurfaceId:lease.surface.surfaceId,activationGeneration:"1",surfaceKey:"body",surfaceRevision:1};
  const proposed={...owner}, principal={}, authenticated= row.change==="subject" ? {} : principal;
  const f=lease.checkpoint!.baselineFrontier;
  const frontier:WireFrontierSummary={document_id:f.documentId,head_edit_ordinal:f.headEditOrdinal,head_edit_id:row.change==="frontier-identity"?"foreign":f.headEditId,last_commit_seq:f.lastCommitSeq,chain_hash:[...f.chainHash]};
  const signal=new AbortController();
  if(row.change==="space") proposed.spaceId="foreign";
  if(row.change==="document") proposed.documentId="foreign";
  if(row.change==="target") (target as any).descriptorDigestV1="a".repeat(64);
  if(row.change==="checkpoint-old") (target.checkpoint!.baselineFrontier as any).lastCommitSeq--;
  if(row.change==="revision") proposed.surfaceRevision++;
  if(row.change==="cancelled") signal.abort();
  try {
    await inspectSelectionCandidateV1({owner,principal,lease,frontier,signal:signal.signal,current:()=>row.change!=="retired-session"&&row.change!=="retired-actor",async read(){return {owner:proposed,principal:authenticated,target};}});
    return true;
  } catch {return false;}
}
