import * as React from "../../../⚛️react-port/🟦️.ts";
import type { ShellCoreAfterDocumentTransferAndTabs } from "../../📤️document-transfer-tabs/🟦️.tsx";
import { CheckpointVerificationV1, type CheckpointVerificationStateV1 } from "./🟦️.ts";

const labels = {
  en: { title: "Shared checkpoint", check: "Verify shared checkpoint", retry: "Retry", cancel: "Cancel", checking: "Verifying", unavailable: "Checkpoint unavailable", verified: "Last verified", document: "Document", head: "Head", checkpoint: "Checkpoint" },
  de: { title: "Gemeinsamer Prüfpunkt", check: "Gemeinsamen Prüfpunkt prüfen", retry: "Erneut versuchen", cancel: "Abbrechen", checking: "Prüfung läuft", unavailable: "Prüfpunkt nicht verfügbar", verified: "Zuletzt geprüft", document: "Dokument", head: "Stand", checkpoint: "Prüfpunkt" },
} as const;

/** 🔍️ Queries only the current authenticated mounted document's checkpoint. */
export function SharedCheckpointPanelV1({ core, runtimeKey, locale }: { readonly core: ShellCoreAfterDocumentTransferAndTabs; readonly runtimeKey: string | null; readonly locale: string }): React.ReactElement | null {
  const [result, setResult] = React.useState<{ owner: { entry: unknown; retained: unknown; authority: unknown; authorityUserId: string | undefined; userId: string | undefined; runtimeKey: string | null; locale: string; spaceId: string | undefined; documentId: string | undefined }; state: CheckpointVerificationStateV1 } | null>(null);
  const verifier = React.useRef<CheckpointVerificationV1 | null>(null);
  const entry = runtimeKey === null ? undefined : core.openDocumentSessionsRef.current.get(runtimeKey);
  const retained = runtimeKey === null ? undefined : core.browserActorUiByRuntimeKeyRef.current.get(runtimeKey);
  const authority = core.verifiedSessionAuthority;
  const userId = core.identity?.userId;
  const authorityUserId = authority?.userId;
  const scope = entry?.scope;
  const allowed = entry !== undefined && !!scope && !!entry.hubActor && !!retained && !!authority && userId === authority.userId && !core.retiredSessionDocumentOwnersRef?.current.has(entry);
  const spaceId = scope?.spaceId;
  const documentId = scope?.documentId;
  const text = locale === "de" ? labels.de : labels.en;
  const held = result?.owner;
  const state: CheckpointVerificationStateV1 = result && held && held.entry === entry && held.retained === retained && held.authority === authority && held.authorityUserId === authorityUserId && held.userId === userId && held.runtimeKey === runtimeKey && held.locale === locale && held.spaceId === spaceId && held.documentId === documentId ? result.state : { kind: "idle" };

  React.useEffect(() => {
    setResult(null);
    if (!allowed || spaceId === undefined || documentId === undefined) return;
    const owner = { entry, retained, authority, authorityUserId, userId, runtimeKey, locale, spaceId, documentId };
    const current = new CheckpointVerificationV1({ spaceId, documentId }, core.observeMountedCheckpointV1, state => setResult({ owner, state }));
    verifier.current = current;
    return () => { current.close(); if (verifier.current === current) verifier.current = null; };
  }, [allowed, runtimeKey, locale, entry, retained, authority, authorityUserId, userId, spaceId, documentId, core.observeMountedCheckpointV1]);

  if (!allowed) return null;
  const status = state.kind === "checking" ? text.checking : state.kind === "unavailable" ? text.unavailable : state.kind === "verified" ? text.verified : null;
  return <section aria-label={text.title} className="p-double text-sm">
    <h3 className="font-semibold">{text.title}</h3>
    <div role="status" aria-live="polite">{status}</div>
    {state.kind === "verified" && <dl><dt>{text.document}</dt><dd>{state.evidence.documentId}</dd><dt>{text.checkpoint}</dt><dd>{state.evidence.checkpointId}</dd><dt>{text.head}</dt><dd>{state.evidence.head}</dd></dl>}
    <button type="button" className="min-h-medium px-double" onClick={state.kind === "checking" ? () => verifier.current?.cancel() : () => { void verifier.current?.start(); }}>{state.kind === "checking" ? text.cancel : state.kind === "unavailable" ? text.retry : text.check}</button>
  </section>;
}
