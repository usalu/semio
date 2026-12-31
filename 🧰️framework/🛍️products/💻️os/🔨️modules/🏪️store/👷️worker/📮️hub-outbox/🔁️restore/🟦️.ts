/** 🔁️ Binds an open document to the durable outbox and puts what an earlier page left unacknowledged back in front of the
 * outbox. A hub document is bound at `Welcome`, when the signed-in user is known and before the canonical pair is applied, so
 * the pair's install replays the restored edits; a folder document is bound at open and restored after its first read. */
import { UNREPLAYED_CHANNEL_V1, beyondReplayV1 } from "../../../🌐️browser-store/🧱️readable/🟦️.ts";
import type { ExactWireMutationEnvelope, MutationEnvelope } from "@semio-tech/framework-replication";
import { acceptBrowserSessionAuthority, browserSessionAuthority, hubSessionCapability, hubSessionFetch } from "../../🔐️hub-session/🟦️.ts";
import { type ArtifactState, emitEvent } from "../../🧾️document-state/🟦️.ts";
import { documentBackboneMessageFromDomain, emitLocalOnly, opaqueEnvelopeFromWire } from "../../🌉️wire-bridge/🟦️.ts";
import { browserBlobStore } from "../../🧱️blob-cache/🗄️store/🟦️.ts";
import { DraftRecoveryDeferredV1, durableOutbox, type DurableRecord } from "../🗄️durable/🟦️.ts";
import { atomicEditBackbone, bindDurableOutbox, durableOutboxBound, restoreToOutbox } from "../🟦️.ts";
import { restoreAtomicHubEdit } from "../../📦️atomic-hub-group/🟦️.ts";
import { hubBinding } from "../../🧩️actor-wire-helpers/🟦️.ts";
import { documentSharingKeyV1 } from "../../🪪️sharing-key/🟦️.ts";
import { archiveBinding, setStatus } from "../../🚦️document-status/🟦️.ts";
import { type AtomicEdit } from "../../📦️atomic-hub-group/🚿️queue/🟦️.ts";

type Group = Readonly<{ id: string; size: number; parts?: readonly Uint8Array[] }>;
type Payload = Readonly<{ exact: ExactWireMutationEnvelope; group?: Group; localOnly?: true }> | Readonly<{ domain: MutationEnvelope }>;
let shared: ReturnType<typeof durableOutbox> | undefined;
const deferredRecovery = new WeakSet<ArtifactState>();
const outbox = () => {
  if (globalThis.indexedDB === undefined) return undefined;
  if (!shared) {
    shared = durableOutbox({ factory: indexedDB, locks: globalThis.navigator?.locks, blobs: browserBlobStore({ factory: indexedDB }) });
    void shared.recoverPins().catch(() => undefined);
  }
  return shared;
};

async function sessionUser(state: ArtifactState): Promise<string | undefined> {
  if (browserSessionAuthority === null && hubSessionCapability !== undefined) {
    await hubSessionFetch("/auth/sessions/me", { method: "GET" }, { timeoutMs: 2_000, signal: state.docAbort.signal, accept: (response, admission) => acceptBrowserSessionAuthority(response, admission, state.docAbort.signal) }).catch(() => undefined);
  }
  return browserSessionAuthority?.userId;
}

function bind(state: ArtifactState, user: string): void {
  if (durableOutboxBound(state)) return;
  const writer = outbox()!.writer({ user, document: documentSharingKeyV1(state.config.bindings, state.runtimeKey) }, ({ fault }) => {
    if (fault !== undefined) setStatus(state, { writeFailure: { code: "edit-not-stored" } });
    else if (state.status.writeFailure?.code === "edit-not-stored") {
      setStatus(state, { writeFailure: deferredRecovery.has(state) ? { code: "draft-recovery-deferred" } : undefined });
    }
  });
  bindDurableOutbox(state, writer);
  state.docAbort.signal.addEventListener("abort", () => void writer.close(), { once: true });
}

function revive(state: ArtifactState, record: DurableRecord): MutationEnvelope {
  const payload = record.payload as Payload;
  if ("domain" in payload) return payload.domain;
  const envelope = opaqueEnvelopeFromWire(payload.exact);
  state.exactLocalEnvelopes.set(envelope, { envelope: payload.exact, bytes: 0, messages: 0 });
  return envelope;
}

type Restored = Readonly<{ singles: readonly MutationEnvelope[]; edits: readonly AtomicEdit[] }>;

/** 🧷️ Takes back stored atomic groups whole; a group with a missing row stays stored, unsent and reported. */
function restoreEdits(state: ArtifactState, records: readonly DurableRecord[], replayed: boolean): AtomicEdit[] {
  const groups = new Map<string, DurableRecord[]>();
  for (const record of records) {
    const group = (record.payload as { group?: Group }).group;
    if (group) groups.set(group.id, [...(groups.get(group.id) ?? []), record]);
  }
  const edits: AtomicEdit[] = [];
  for (const [editId, members] of groups) {
    const { size } = (members[0]!.payload as { group: Group }).group;
    const parts = members.map(record => (record.payload as { group: Group }).group.parts).find(found => found !== undefined);
    if (members.length !== size || parts === undefined) {
      setStatus(state, { writeFailure: { code: "edit-not-stored" } });
      continue;
    }
    const edit = { editId, rows: members.map(record => revive(state, record)), parts };
    if (hubBinding(state.config) !== null && !restoreAtomicHubEdit(state, edit)) continue;
    state.pendingMutations.push(...edit.rows);
    if (replayed) for (const record of members) state.ingestedMutationIds.add(record.id);
    edits.push(edit);
  }
  return edits;
}

async function adopt(state: ArtifactState, replayed: boolean): Promise<Restored> {
  let records: DurableRecord[];
  try {
    records = await durableOutboxBound(state)!.adopt();
  } catch (error) {
    if (!state.closed) {
      if (error instanceof DraftRecoveryDeferredV1) {
        deferredRecovery.add(state);
        if (state.status.writeFailure?.code !== "edit-not-stored") setStatus(state, { writeFailure: { code: "draft-recovery-deferred" } });
      } else {
        console.error("[backbone-worker] the durable outbox could not be read", state.config.documentId, error);
        setStatus(state, { writeFailure: { code: "edit-not-stored" } });
      }
    }
    return { singles: [], edits: [] };
  }
  if (state.closed) return { singles: [], edits: [] };
  deferredRecovery.delete(state);
  if (state.status.writeFailure?.code === "draft-recovery-deferred") setStatus(state, { writeFailure: undefined });
  if (beyondReplayV1(records)) {
    const channel = new BroadcastChannel(UNREPLAYED_CHANNEL_V1);
    const { user, document, writer } = records[0]!;
    const through = records.reduce((last, record) => Math.max(last, record.sequence ?? 0), 0);
    channel.postMessage({ user, document, writer, through });
    channel.close();
    return { singles: [], edits: [] };
  }
  const held = records.filter(record => (record.payload as { localOnly?: true }).localOnly === true);
  for (const record of held) {
    state.localOnly.set(record.id, (record.payload as { exact: ExactWireMutationEnvelope }).exact);
    if (replayed) state.ingestedMutationIds.add(record.id);
  }
  if (held.length) setStatus(state, { localOnly: state.localOnly.size });
  if (held.length && !replayed) emitLocalOnly(state);
  const singles = restoreToOutbox(state, records.filter(record => !held.includes(record) && !(record.payload as { group?: Group }).group).map(record => revive(state, record)), replayed);
  const edits = restoreEdits(state, records, replayed);
  if (singles.length || edits.length) setStatus(state, { pendingMutations: state.pendingMutations.length });
  return { singles, edits };
}

/** ⏱️ Answers `undefined` without yielding where the runtime has no IndexedDB, so frame handling keeps its turn order. */
export function restoreHubOutbox(state: ArtifactState, replayed: boolean): Promise<void> | undefined {
  return outbox() && restore(state, replayed);
}

async function restore(state: ArtifactState, replayed: boolean): Promise<void> {
  const user = await sessionUser(state);
  if (state.closed) return;
  if (user === undefined) return setStatus(state, { writeFailure: { code: "edit-not-stored" } });
  if (!durableOutboxBound(state) && state.status.writeFailure?.code === "edit-not-stored") setStatus(state, { writeFailure: undefined });
  bind(state, user);
  await adopt(state, replayed);
}

export async function restoreFolderOutbox(state: ArtifactState): Promise<void> {
  if (!outbox() || archiveBinding(state.config) === null) return;
  bind(state, "local");
  while (!state.folderBootstrapped && !state.docAbort.signal.aborted) await new Promise(resolve => setTimeout(resolve, 25));
  if (state.docAbort.signal.aborted) return;
  const { singles, edits } = await adopt(state, true);
  emitLocalOnly(state);
  if (singles.length) emitEvent(state, { kind: "documentBackbone", message: documentBackboneMessageFromDomain(state, singles) });
  for (const message of edits.flatMap(atomicEditBackbone)) emitEvent(state, { kind: "documentBackbone", message });
}
