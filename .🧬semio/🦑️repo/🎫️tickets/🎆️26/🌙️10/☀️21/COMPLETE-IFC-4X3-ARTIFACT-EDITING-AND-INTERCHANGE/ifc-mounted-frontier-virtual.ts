/** 🧩 Extracts the exact worker quiescence routine and adds a virtual scoped copy-only guard. */
export function mountedFrontierVirtualV1(source:string):string {
 const start="async function acknowledgedDocumentHeadV1(",end="\n}\n\nconst settlingDocuments";
 if(source.split(start).length!==2||source.split(end).length!==2)throw Error("mounted-frontier.preimage");
 const offset=source.indexOf(start),limit=source.indexOf(end,offset);if(limit<0)throw Error("mounted-frontier.preimage");
 const original=source.slice(offset,limit+2);
 return original+`
async function captureMountedFrontierV1(owner: {scope: DocumentScope;clientInstanceId:string}, current:()=>boolean,signal:AbortSignal):Promise<WireFrontierSummary|null>{
  const mounted=artifactState(owner.scope.documentId,owner.scope.spaceId),lease=mounted?.executionTargetLease,reservation=mounted?.browserActorReservation;
  if(!mounted||!lease||!reservation)return null;
  const live=()=>{try{if(signal.aborted||!current()||artifactState(owner.scope.documentId,owner.scope.spaceId)!==mounted||mounted.closed||mounted.openClientInstanceId!==owner.clientInstanceId||mounted.executionTargetLease!==lease||!lease.live||mounted.browserActorReservation!==reservation||reservation.suspended)return false;lease.assertBrowserActorCurrent();return true;}catch{return false;}};
  if(!live())return null;
  const head=await acknowledgedDocumentHeadV1(owner,live);
  if(!head||!live()||mounted.status.remote.kind!=="live"||mounted.pendingBatches.size!==0||mounted.outbox.length!==0||mounted.pendingMutations.length!==0||!mounted.frontier||!sameOriginalFrontier(head,mounted.frontier))return null;
  return structuredClone(head);
 }`;
}
