/** 🧩 In-memory extraction of the real Check In frontier reader; no wire is registered. */
const original = `async function acknowledgedDocumentHeadV1(owner: { readonly scope: DocumentScope; readonly clientInstanceId: string }, current: () => boolean): Promise<WireFrontierSummary | null> {
  const quiescentBy = Date.now() + DOCUMENT_CHECK_IN_QUIESCENCE_MS;
  const mounted = artifactState(owner.scope.documentId, owner.scope.spaceId);
  while (current()) {
    const state = artifactState(owner.scope.documentId, owner.scope.spaceId);
    if (state === undefined || state !== mounted || state.closed || state.openClientInstanceId !== owner.clientInstanceId) return null;
    if (state.frontier !== null && state.status.remote.kind === "live" && state.pendingBatches.size === 0 && state.outbox.length === 0 && state.pendingMutations.length === 0) return state.frontier;
    if (Date.now() >= quiescentBy) return null;
    await new Promise<void>(resolve => setTimeout(resolve, DOCUMENT_CHECK_IN_POLL_MS));
  }
  return null;
}`;

/** 🧷 Refuses source drift and preserves both existing callers while returning a detached frontier. */
export function quiescentFrontierOverlayV1(source:string):string {
  if(source.includes("export async function acknowledgedDocumentHeadV1") || source.split(original).length!==2 || source.split("await acknowledgedDocumentHeadV1(").length!==3) throw Error("quiescent.preimage");
  const extracted="export "+original.replace("return state.frontier;","return structuredClone(state.frontier);");
  return source.replace(original,extracted);
}
