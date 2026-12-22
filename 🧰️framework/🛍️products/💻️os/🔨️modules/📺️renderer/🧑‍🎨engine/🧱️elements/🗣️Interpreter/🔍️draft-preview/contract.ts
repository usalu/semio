/** 🪪️ Correlation for a query against one live document actor. */
export interface DraftQueryIdentity { readonly owner: string; readonly window: string; readonly revision: string; readonly sequence: number }

/** 🚦️ Accepts only the response of the still-live request. */
export function admitsDraftResponse(expected: DraftQueryIdentity, actual: DraftQueryIdentity, active: boolean): boolean {
  return active && expected.owner === actual.owner && expected.window === actual.window && expected.revision === actual.revision && expected.sequence === actual.sequence;
}

/** 🧮️ One request to an exact document actor. */
export interface DocumentDraftQuery extends DraftQueryIdentity { readonly sheet: string; readonly row: number; readonly column: number; readonly formula: string }
/** 📬️ An actor response carries the same correlation as its request. */
export interface DocumentDraftAnswer extends DraftQueryIdentity { readonly status: "value" | "unresolved" | "unsupported" | "cancelled"; readonly value?: string }

/** 🔒️ Resolves the actor again after its response and refuses retired or replaced authorities. */
export async function queryDocumentDraft(
  request: DocumentDraftQuery,
  signal: AbortSignal,
  current: () => { readonly identity: DraftQueryIdentity; readonly active: boolean },
  send: (request: DocumentDraftQuery, signal: AbortSignal) => Promise<DocumentDraftAnswer | undefined>,
): Promise<DocumentDraftAnswer | undefined> {
  const before = current();
  if (signal.aborted || !admitsDraftResponse(request, before.identity, before.active)) return undefined;
  const result = await send(request, signal);
  const after = current();
  return result && !signal.aborted && admitsDraftResponse(request, after.identity, after.active) && admitsDraftResponse(request, result, true) ? result : undefined;
}
