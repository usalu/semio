import type { MutationEnvelope } from "@semio-tech/framework-replication";
import receiptSchema from "../../../../../../../🔨️modules/🛰️backbone/📨️worker-messages/📬️archive-receipt.schema.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {archiveBinding} from "../../🚦️document-status/🟦️.ts";
import {operationId} from "../../📮️hub-outbox/🟦️.ts";
import {acknowledgeStoredFolderMutationsV1} from "../✍️write/🟦️.ts";
import { artifacts, emitEvent, type ArtifactState } from "../../🧾️document-state/🟦️.ts";
import { trackLegacySendV1, TRACKED_LEGACY_SEND_MAXIMUM_V1 } from "../../📬️tracked-legacy-send/🟦️.ts";

type Receipt = Readonly<{ clientInstanceId: string; receiptId: number; status: "applied" | "unavailable"; coveredLocalEditIds?: readonly string[] }>;
type Pending = Readonly<{ client: string; current: () => boolean; settle: (applied: boolean) => void; covered: readonly Readonly<{id:string;envelope:MutationEnvelope}>[] }>;
const pending = new WeakMap<ArtifactState, Map<number, Pending>>();
let nextReceipt = 1;

/** 📬️ Holds the actual actor until the same renderer applies the published archive. */
export function publishTrackedArchiveV1(state: ArtifactState, archive: Uint8Array): void {
  const client = state.openClientInstanceId, rows = pending.get(state) ?? new Map<number, Pending>();
  if (!client || state.closed || state.docAbort.signal.aborted || !Number.isSafeInteger(nextReceipt) || rows.size >= TRACKED_LEGACY_SEND_MAXIMUM_V1) {
    void trackLegacySendV1(state, client, async () => {}, undefined, () => false).catch(() => {});
    throw Error("Bounded live archive receipt required");
  }
  const receiptId = nextReceipt++;
  pending.set(state, rows);
  let resolve!: (applied: boolean) => void;
  const result = new Promise<boolean>(done => { resolve = done; });
  const abort = () => settle(false);
  const settle = (applied: boolean) => {
    if (!rows.delete(receiptId)) return;
    state.docAbort.signal.removeEventListener("abort", abort);
    if (!rows.size) pending.delete(state);
    resolve(applied);
  };
  const current = () => !state.docAbort.signal.aborted && artifacts.get(state.runtimeKey) === state && !state.closed && state.openClientInstanceId === client;
  const binding=archiveBinding(state.config),follower=binding?.kind==="browser"&&binding.epoch===undefined||state.followedPeer||state.follows?.();
  const covered = follower ? state.pendingMutations.map(envelope => ({id:operationId(state,envelope),envelope})) : [];
  rows.set(receiptId, { client, current, settle, covered });
  state.docAbort.signal.addEventListener("abort", abort, { once: true });
  let confirmed = false;
  void trackLegacySendV1(state, client, async () => { confirmed = await result; }, undefined, () => confirmed).catch(() => {});
  if (state.docAbort.signal.aborted) { settle(false); return; }
  try { emitEvent(state, { kind: "documentArchiveReplaced", archive }, receiptId, covered.length ? true : undefined); }
  catch (error) { settle(false); throw error; }
}

/** ✅️ Settles only the exact pending receipt for the still-current client and actor. */
export function receiveArchiveApplicationV1(state: ArtifactState, receipt: Receipt): boolean {
  const row = pending.get(state)?.get(receipt.receiptId);
  if (!row || row.client !== receipt.clientInstanceId || state.openClientInstanceId !== row.client || !["applied", "unavailable"].includes(receipt.status)) return false;
  if (receipt.coveredLocalEditIds !== undefined && validateJsonSchemaSubset(receiptSchema.properties.coveredLocalEditIds,receipt.coveredLocalEditIds).length) return false;
  if (!row.current()) { row.settle(false); return false; }
  if (receipt.status === "applied" && receipt.coveredLocalEditIds?.length) {
    const ids=new Set(receipt.coveredLocalEditIds),current=new Set(state.pendingMutations),covered=row.covered.filter(item=>ids.has(item.id)&&current.has(item.envelope)).map(item=>item.envelope);
    if(covered.length)acknowledgeStoredFolderMutationsV1(state,covered);
  }
  row.settle(receipt.status === "applied");
  return true;
}
